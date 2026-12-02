//! IS-1..IS-8 spike harness: runs a "parser worker" in a Job Object, optionally inside an
//! AppContainer, with bounded output and a wall-clock timeout. Spike code, not product code.
#![cfg(windows)]

pub mod mp4;

use std::ffi::OsStr;
use std::fs::File;
use std::io::Read;
use std::os::windows::ffi::OsStrExt;
use std::os::windows::io::FromRawHandle;
use std::path::Path;
use std::ptr::{null, null_mut};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::Security::Authorization::ConvertSidToStringSidW;
use windows_sys::Win32::Security::Isolation::*;
use windows_sys::Win32::Security::*;
use windows_sys::Win32::System::JobObjects::*;
use windows_sys::Win32::System::Pipes::CreatePipe;
use windows_sys::Win32::System::Threading::*;

const ATTR_SECURITY_CAPABILITIES: usize = 0x0002_0009;
const ATTR_HANDLE_LIST: usize = 0x0002_0002;

fn wide(s: &str) -> Vec<u16> {
    OsStr::new(s).encode_wide().chain(Some(0)).collect()
}

/// An AppContainer profile with no capabilities. Deleted on drop.
pub struct Container {
    sid: PSID,
    pub sid_string: String,
    name: Vec<u16>,
}

impl Container {
    pub fn create(name: &str) -> Result<Container, String> {
        let wname = wide(name);
        unsafe {
            DeleteAppContainerProfile(wname.as_ptr());
            let mut sid: PSID = null_mut();
            let hr = CreateAppContainerProfile(
                wname.as_ptr(),
                wname.as_ptr(),
                wname.as_ptr(),
                null(),
                0,
                &mut sid,
            );
            if hr != 0 {
                return Err(format!("CreateAppContainerProfile hr=0x{:08X}", hr as u32));
            }
            let mut p: *mut u16 = null_mut();
            if ConvertSidToStringSidW(sid, &mut p) == 0 {
                return Err("ConvertSidToStringSidW failed".into());
            }
            let mut len = 0;
            while *p.add(len) != 0 {
                len += 1;
            }
            let sid_string = String::from_utf16_lossy(std::slice::from_raw_parts(p, len));
            LocalFree(p as _);
            Ok(Container {
                sid,
                sid_string,
                name: wname,
            })
        }
    }
}

impl Drop for Container {
    fn drop(&mut self) {
        unsafe {
            DeleteAppContainerProfile(self.name.as_ptr());
            FreeSid(self.sid);
        }
    }
}

#[derive(Clone, Copy)]
pub struct Limits {
    pub memory_bytes: usize,
    pub cpu_seconds: u64,
    pub active_processes: u32,
}

pub struct Spec<'a> {
    pub exe: &'a Path,
    pub args: Vec<String>,
    pub cwd: &'a Path,
    /// `None` runs the worker unsandboxed (control runs only).
    pub container: Option<&'a Container>,
    /// `None` applies no Job Object limits (control runs only). A job is still used for kill.
    pub limits: Option<Limits>,
    pub wall: Duration,
    pub max_output: usize,
}

#[derive(Debug, PartialEq)]
pub enum Outcome {
    /// Exit 0 and output passed the schema check.
    Parsed {
        size: u64,
        magic: String,
    },
    /// Process ended with a non-zero exit code or was terminated by a limit.
    Crashed(u32),
    TimedOut,
    OutputTooLarge,
    InvalidOutput(String),
}

impl Outcome {
    /// Reason recorded in the import report when a file is marked `unparseable`.
    pub fn unparseable_reason(&self) -> Option<String> {
        match self {
            Outcome::Parsed { .. } => None,
            Outcome::Crashed(c) => Some(format!("worker crashed or was killed (exit 0x{c:08X})")),
            Outcome::TimedOut => Some("worker timed out".into()),
            Outcome::OutputTooLarge => Some("worker output exceeded the cap".into()),
            Outcome::InvalidOutput(m) => Some(format!("worker output invalid: {m}")),
        }
    }
}

pub struct Run {
    pub outcome: Outcome,
    pub child_pid: u32,
    pub elapsed: Duration,
}

/// Schema: a JSON object with exactly `size` (unsigned integer) and `magic` (string, <= 64 chars).
pub fn validate(bytes: &[u8]) -> Result<(u64, String), String> {
    let v: serde_json::Value =
        serde_json::from_slice(bytes).map_err(|e| format!("not JSON: {e}"))?;
    let o = v.as_object().ok_or("not an object")?;
    if o.len() != 2 {
        return Err("unexpected keys".into());
    }
    let size = o.get("size").and_then(|x| x.as_u64()).ok_or("bad size")?;
    let magic = o.get("magic").and_then(|x| x.as_str()).ok_or("bad magic")?;
    if magic.len() > 64 {
        return Err("magic too long".into());
    }
    Ok((size, magic.to_string()))
}

pub fn run(spec: &Spec) -> Result<Run, String> {
    let started = Instant::now();
    unsafe {
        // Pipe for stdout (and stderr). Only the write end is inherited.
        let sa = SECURITY_ATTRIBUTES {
            nLength: std::mem::size_of::<SECURITY_ATTRIBUTES>() as u32,
            lpSecurityDescriptor: null_mut(),
            bInheritHandle: 1,
        };
        let (mut r, mut w): (HANDLE, HANDLE) = (null_mut(), null_mut());
        if CreatePipe(&mut r, &mut w, &sa, 0) == 0 {
            return Err("CreatePipe failed".into());
        }
        SetHandleInformation(r, HANDLE_FLAG_INHERIT, 0);

        // Job Object.
        let job = CreateJobObjectW(null(), null());
        let mut info: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = std::mem::zeroed();
        info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
        if let Some(l) = spec.limits {
            info.BasicLimitInformation.LimitFlags |= JOB_OBJECT_LIMIT_ACTIVE_PROCESS
                | JOB_OBJECT_LIMIT_PROCESS_MEMORY
                | JOB_OBJECT_LIMIT_PROCESS_TIME;
            info.BasicLimitInformation.ActiveProcessLimit = l.active_processes;
            info.ProcessMemoryLimit = l.memory_bytes;
            info.BasicLimitInformation.PerProcessUserTimeLimit =
                (l.cpu_seconds * 10_000_000) as i64;
        }
        if SetInformationJobObject(
            job,
            JobObjectExtendedLimitInformation,
            &info as *const _ as *const _,
            std::mem::size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
        ) == 0
        {
            return Err("SetInformationJobObject failed".into());
        }

        // Attribute list: inherit exactly one handle; optionally AppContainer.
        let n_attr = if spec.container.is_some() { 2 } else { 1 };
        let mut size = 0usize;
        InitializeProcThreadAttributeList(null_mut(), n_attr, 0, &mut size);
        let mut buf = vec![0u8; size];
        let list = buf.as_mut_ptr() as LPPROC_THREAD_ATTRIBUTE_LIST;
        if InitializeProcThreadAttributeList(list, n_attr, 0, &mut size) == 0 {
            return Err("InitializeProcThreadAttributeList failed".into());
        }
        let handles = [w];
        if UpdateProcThreadAttribute(
            list,
            0,
            ATTR_HANDLE_LIST,
            handles.as_ptr() as *const _,
            std::mem::size_of_val(&handles),
            null_mut(),
            null(),
        ) == 0
        {
            return Err("handle list attribute failed".into());
        }
        let caps = SECURITY_CAPABILITIES {
            AppContainerSid: spec.container.map_or(null_mut(), |c| c.sid),
            Capabilities: null_mut(),
            CapabilityCount: 0,
            Reserved: 0,
        };
        if spec.container.is_some()
            && UpdateProcThreadAttribute(
                list,
                0,
                ATTR_SECURITY_CAPABILITIES,
                &caps as *const _ as *const _,
                std::mem::size_of::<SECURITY_CAPABILITIES>(),
                null_mut(),
                null(),
            ) == 0
        {
            return Err("security capabilities attribute failed".into());
        }

        let mut cmdline = format!("\"{}\"", spec.exe.display());
        for a in &spec.args {
            cmdline.push_str(&format!(" \"{}\"", a));
        }
        let mut cmd = wide(&cmdline);
        let cwd = wide(&spec.cwd.display().to_string());
        let mut si: STARTUPINFOEXW = std::mem::zeroed();
        si.StartupInfo.cb = std::mem::size_of::<STARTUPINFOEXW>() as u32;
        si.StartupInfo.dwFlags = STARTF_USESTDHANDLES;
        si.StartupInfo.hStdOutput = w;
        si.StartupInfo.hStdError = w;
        si.lpAttributeList = list;
        let mut pi: PROCESS_INFORMATION = std::mem::zeroed();
        let ok = CreateProcessW(
            null(),
            cmd.as_mut_ptr(),
            null(),
            null(),
            1,
            EXTENDED_STARTUPINFO_PRESENT | CREATE_SUSPENDED,
            null(),
            cwd.as_ptr(),
            &si.StartupInfo,
            &mut pi,
        );
        CloseHandle(w); // parent's copy of the write end
        if ok == 0 {
            let e = GetLastError();
            CloseHandle(r);
            return Err(format!("CreateProcessW failed, GetLastError={e}"));
        }
        if AssignProcessToJobObject(job, pi.hProcess) == 0 {
            TerminateProcess(pi.hProcess, 1);
            return Err("AssignProcessToJobObject failed".into());
        }
        ResumeThread(pi.hThread);

        // Bounded reader thread.
        let overflow = Arc::new(AtomicBool::new(false));
        let ov = overflow.clone();
        let cap = spec.max_output;
        let mut pipe = File::from_raw_handle(r as _);
        let reader = std::thread::spawn(move || {
            let mut out = Vec::new();
            let mut chunk = [0u8; 8192];
            loop {
                match pipe.read(&mut chunk) {
                    Ok(0) | Err(_) => break,
                    Ok(n) => {
                        out.extend_from_slice(&chunk[..n]);
                        if out.len() > cap {
                            ov.store(true, Ordering::SeqCst);
                            break;
                        }
                    }
                }
            }
            out
        });

        // Wait for exit, overflow or wall-clock timeout.
        let deadline = Instant::now() + spec.wall;
        let mut timed_out = false;
        let mut too_large = false;
        loop {
            if WaitForSingleObject(pi.hProcess, 20) == WAIT_OBJECT_0 {
                break;
            }
            if overflow.load(Ordering::SeqCst) {
                too_large = true;
                TerminateJobObject(job, 1);
                break;
            }
            if Instant::now() >= deadline {
                timed_out = true;
                TerminateJobObject(job, 1);
                break;
            }
        }
        WaitForSingleObject(pi.hProcess, 5_000);
        let mut code = 0u32;
        GetExitCodeProcess(pi.hProcess, &mut code);
        let out = reader.join().unwrap_or_default();
        if overflow.load(Ordering::SeqCst) {
            too_large = true;
        }
        CloseHandle(pi.hProcess);
        CloseHandle(pi.hThread);
        CloseHandle(job); // kill-on-close reaps anything left
        DeleteProcThreadAttributeList(list);

        let outcome = if too_large {
            Outcome::OutputTooLarge
        } else if timed_out {
            Outcome::TimedOut
        } else if code != 0 {
            Outcome::Crashed(code)
        } else {
            match validate(&out) {
                Ok((size, magic)) => Outcome::Parsed { size, magic },
                Err(m) => Outcome::InvalidOutput(m),
            }
        };
        Ok(Run {
            outcome,
            child_pid: pi.dwProcessId,
            elapsed: started.elapsed(),
        })
    }
}
