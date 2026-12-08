//! Windows launcher for the untrusted-media parser worker (Phase 01, decisions H7 and H11).
//!
//! A worker runs in an AppContainer with **no capabilities** (no network, no access to the user's
//! files or to the Catalog and object store) and inside a Job Object (kill on close, one process,
//! memory and CPU limits), with a wall-clock timeout and capped output. It receives at most one
//! inherited **read-only file handle** as its standard input, so it never needs a path.
//!
//! This is the only crate of the product that contains `unsafe` code. It reduces the blast radius of
//! a parser flaw. It is not a defence against a kernel exploit or an administrator, runs as the same
//! user, and is Windows only.
#![cfg(windows)]
#![allow(unsafe_code)]

use std::ffi::OsStr;
use std::fs::File;
use std::io::Read;
use std::os::windows::ffi::OsStrExt;
use std::os::windows::io::{AsRawHandle, FromRawHandle};
use std::path::Path;
use std::process::Command;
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
/// HRESULT_FROM_WIN32(ERROR_ALREADY_EXISTS)
const E_ALREADY_EXISTS: i32 = 0x8007_00B7_u32 as i32;

#[derive(Debug)]
pub enum Error {
    Os(&'static str, u32),
    Io(std::io::Error),
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::Os(what, code) => write!(f, "{what} failed (Windows error {code})"),
            Error::Io(e) => write!(f, "sandbox I/O error: {e}"),
        }
    }
}

impl std::error::Error for Error {}

impl From<std::io::Error> for Error {
    fn from(e: std::io::Error) -> Error {
        Error::Io(e)
    }
}

pub type Result<T> = std::result::Result<T, Error>;

fn last(what: &'static str) -> Error {
    Error::Os(what, unsafe { GetLastError() })
}

fn wide(s: &str) -> Vec<u16> {
    OsStr::new(s).encode_wide().chain(Some(0)).collect()
}

/// An AppContainer profile with no capabilities. The profile persists between runs.
pub struct Container {
    sid: PSID,
    sid_string: String,
    name: Vec<u16>,
}

impl Container {
    /// Creates the profile, or reuses it when it already exists. Creation is serialised inside the
    /// process and retried briefly: concurrent creation of the same profile was observed to fail
    /// with unrelated error codes (for example 0x8007007A).
    pub fn ensure(name: &str) -> Result<Container> {
        static CREATE: std::sync::Mutex<()> = std::sync::Mutex::new(());
        let _guard = CREATE.lock().unwrap_or_else(|p| p.into_inner());
        let mut last_error = None;
        for attempt in 0..5u64 {
            match Self::ensure_once(name) {
                Ok(c) => return Ok(c),
                Err(e) => {
                    last_error = Some(e);
                    std::thread::sleep(Duration::from_millis(50 * (attempt + 1)));
                }
            }
        }
        Err(last_error.expect("at least one attempt"))
    }

    fn ensure_once(name: &str) -> Result<Container> {
        let wname = wide(name);
        unsafe {
            let mut sid: PSID = null_mut();
            let hr = CreateAppContainerProfile(
                wname.as_ptr(),
                wname.as_ptr(),
                wname.as_ptr(),
                null(),
                0,
                &mut sid,
            );
            if hr == E_ALREADY_EXISTS {
                let hr2 = DeriveAppContainerSidFromAppContainerName(wname.as_ptr(), &mut sid);
                if hr2 != 0 {
                    return Err(Error::Os(
                        "DeriveAppContainerSidFromAppContainerName",
                        hr2 as u32,
                    ));
                }
            } else if hr != 0 {
                return Err(Error::Os("CreateAppContainerProfile", hr as u32));
            }
            let mut p: *mut u16 = null_mut();
            if ConvertSidToStringSidW(sid, &mut p) == 0 {
                return Err(last("ConvertSidToStringSidW"));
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

    /// The container SID in string form, for access control entries.
    pub fn sid_string(&self) -> &str {
        &self.sid_string
    }

    /// Removes this profile from the machine (see `delete_profile_named`).
    pub fn delete_profile(&self) {
        unsafe {
            DeleteAppContainerProfile(self.name.as_ptr());
        }
    }
}

/// HRESULT_FROM_WIN32(ERROR_NOT_FOUND) and HRESULT_FROM_WIN32(ERROR_FILE_NOT_FOUND).
const E_NOT_FOUND: [i32; 2] = [0x8007_0490_u32 as i32, 0x8007_0002_u32 as i32];

/// Removes an AppContainer profile by name: its registry mapping and its folder under
/// `%LOCALAPPDATA%\Packages`. Returns `Ok(false)` when no such profile existed.
pub fn delete_profile_named(name: &str) -> Result<bool> {
    let existed = profile_exists(name)?;
    let hr = unsafe { DeleteAppContainerProfile(wide(name).as_ptr()) };
    if hr != 0 && !E_NOT_FOUND.contains(&hr) {
        return Err(Error::Os("DeleteAppContainerProfile", hr as u32));
    }
    if profile_exists(name)? {
        return Err(Error::Os("DeleteAppContainerProfile left the profile", 0));
    }
    Ok(existed)
}

/// The profile SID for a name, derived without creating anything.
pub fn sid_for_name(name: &str) -> Result<String> {
    let wname = wide(name);
    unsafe {
        let mut sid: PSID = null_mut();
        let hr = DeriveAppContainerSidFromAppContainerName(wname.as_ptr(), &mut sid);
        if hr != 0 {
            return Err(Error::Os(
                "DeriveAppContainerSidFromAppContainerName",
                hr as u32,
            ));
        }
        let mut p: *mut u16 = null_mut();
        let ok = ConvertSidToStringSidW(sid, &mut p);
        FreeSid(sid);
        if ok == 0 {
            return Err(last("ConvertSidToStringSidW"));
        }
        let mut len = 0;
        while *p.add(len) != 0 {
            len += 1;
        }
        let s = String::from_utf16_lossy(std::slice::from_raw_parts(p, len));
        LocalFree(p as _);
        Ok(s)
    }
}

/// Whether a profile of this name is registered for the current user. Reads the registry only.
pub fn profile_exists(name: &str) -> Result<bool> {
    let key = format!(
        r"HKCU\Software\Classes\Local Settings\Software\Microsoft\Windows\CurrentVersion\AppContainer\Mappings\{}",
        sid_for_name(name)?
    );
    let out = Command::new("reg").args(["query", &key]).output()?;
    Ok(out.status.success())
}

impl Container {
    /// Gives the container read and execute rights on `dir` and everything created in it later.
    /// Phase 01 uses `icacls`; a direct security API call is a later improvement.
    pub fn grant_read_execute(&self, dir: &Path) -> Result<()> {
        let out = Command::new("icacls")
            .arg(dir)
            .arg("/grant")
            .arg(format!("*{}:(OI)(CI)(RX)", self.sid_string))
            .output()?;
        if out.status.success() {
            Ok(())
        } else {
            Err(Error::Os(
                "icacls grant",
                out.status.code().unwrap_or(-1) as u32,
            ))
        }
    }
}

// SAFETY: the SID is a heap allocation owned by this value alone, read only through `&self` and
// freed once in `drop`. Windows ties no thread affinity to a SID, so moving the value to another
// thread, or reading it from several threads, is sound. The Hub holds the importer, and with it
// this value, behind a mutex shared by its request threads (increment 02.2).
unsafe impl Send for Container {}
unsafe impl Sync for Container {}

impl Drop for Container {
    fn drop(&mut self) {
        unsafe {
            FreeSid(self.sid);
        }
    }
}

/// Job Object limits applied to every worker. All fields are required: there is no unlimited mode.
#[derive(Debug, Clone, Copy)]
pub struct Limits {
    pub memory_bytes: usize,
    pub cpu_seconds: u64,
    pub active_processes: u32,
}

impl Limits {
    /// 256 MiB, 10 s of CPU, a single process.
    pub const DEFAULT: Limits = Limits {
        memory_bytes: 256 * 1024 * 1024,
        cpu_seconds: 10,
        active_processes: 1,
    };
}

pub struct Spec<'a> {
    pub exe: &'a Path,
    pub args: Vec<String>,
    /// The worker's working directory. It must be readable by the container.
    pub cwd: &'a Path,
    pub container: &'a Container,
    pub limits: Limits,
    /// Opened by the caller read-only. It becomes the worker's standard input.
    pub input: Option<&'a File>,
    pub wall: Duration,
    pub max_output: usize,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Outcome {
    /// The worker ended by itself. A non-zero code covers crashes and kills by a limit.
    Exited { code: u32, stdout: Vec<u8> },
    /// The wall-clock timeout fired and the job was killed.
    TimedOut,
    /// The worker wrote more than `max_output` bytes and the job was killed.
    OutputTooLarge,
}

#[derive(Debug)]
pub struct Run {
    pub outcome: Outcome,
    pub child_pid: u32,
    pub elapsed: Duration,
}

/// Runs the worker and waits for it. The caller must treat everything in `Outcome` as untrusted.
pub fn run(spec: &Spec) -> Result<Run> {
    let started = Instant::now();
    unsafe {
        let sa = SECURITY_ATTRIBUTES {
            nLength: std::mem::size_of::<SECURITY_ATTRIBUTES>() as u32,
            lpSecurityDescriptor: null_mut(),
            bInheritHandle: 1,
        };
        let (mut r, mut w): (HANDLE, HANDLE) = (null_mut(), null_mut());
        if CreatePipe(&mut r, &mut w, &sa, 0) == 0 {
            return Err(last("CreatePipe"));
        }
        SetHandleInformation(r, HANDLE_FLAG_INHERIT, 0);

        let job = CreateJobObjectW(null(), null());
        if job.is_null() {
            CloseHandle(r);
            CloseHandle(w);
            return Err(last("CreateJobObjectW"));
        }
        let mut info: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = std::mem::zeroed();
        info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE
            | JOB_OBJECT_LIMIT_ACTIVE_PROCESS
            | JOB_OBJECT_LIMIT_PROCESS_MEMORY
            | JOB_OBJECT_LIMIT_PROCESS_TIME;
        info.BasicLimitInformation.ActiveProcessLimit = spec.limits.active_processes;
        info.ProcessMemoryLimit = spec.limits.memory_bytes;
        info.BasicLimitInformation.PerProcessUserTimeLimit =
            (spec.limits.cpu_seconds * 10_000_000) as i64;
        if SetInformationJobObject(
            job,
            JobObjectExtendedLimitInformation,
            &info as *const _ as *const _,
            std::mem::size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
        ) == 0
        {
            let e = last("SetInformationJobObject");
            CloseHandle(r);
            CloseHandle(w);
            CloseHandle(job);
            return Err(e);
        }

        // The optional input file becomes inheritable only for the duration of this call.
        let input_handle: HANDLE = spec
            .input
            .map_or(null_mut(), |f| f.as_raw_handle() as HANDLE);
        if !input_handle.is_null() {
            SetHandleInformation(input_handle, HANDLE_FLAG_INHERIT, HANDLE_FLAG_INHERIT);
        }
        let finish_input = || {
            if !input_handle.is_null() {
                SetHandleInformation(input_handle, HANDLE_FLAG_INHERIT, 0);
            }
        };

        let mut size = 0usize;
        InitializeProcThreadAttributeList(null_mut(), 2, 0, &mut size);
        let mut buf = vec![0u8; size];
        let list = buf.as_mut_ptr() as LPPROC_THREAD_ATTRIBUTE_LIST;
        if InitializeProcThreadAttributeList(list, 2, 0, &mut size) == 0 {
            let e = last("InitializeProcThreadAttributeList");
            finish_input();
            CloseHandle(r);
            CloseHandle(w);
            CloseHandle(job);
            return Err(e);
        }
        // Exactly these handles are inherited: the stdout pipe and, if given, the input file.
        let mut inherited = vec![w];
        if !input_handle.is_null() {
            inherited.push(input_handle);
        }
        let caps = SECURITY_CAPABILITIES {
            AppContainerSid: spec.container.sid,
            Capabilities: null_mut(),
            CapabilityCount: 0,
            Reserved: 0,
        };
        let attrs_ok = UpdateProcThreadAttribute(
            list,
            0,
            ATTR_HANDLE_LIST,
            inherited.as_ptr() as *const _,
            std::mem::size_of_val(inherited.as_slice()),
            null_mut(),
            null(),
        ) != 0
            && UpdateProcThreadAttribute(
                list,
                0,
                ATTR_SECURITY_CAPABILITIES,
                &caps as *const _ as *const _,
                std::mem::size_of::<SECURITY_CAPABILITIES>(),
                null_mut(),
                null(),
            ) != 0;
        if !attrs_ok {
            let e = last("UpdateProcThreadAttribute");
            DeleteProcThreadAttributeList(list);
            finish_input();
            CloseHandle(r);
            CloseHandle(w);
            CloseHandle(job);
            return Err(e);
        }

        let mut cmdline = format!("\"{}\"", spec.exe.display());
        for a in &spec.args {
            cmdline.push_str(&format!(" \"{}\"", a.replace('"', "")));
        }
        let mut cmd = wide(&cmdline);
        let cwd = wide(&spec.cwd.display().to_string());
        let mut si: STARTUPINFOEXW = std::mem::zeroed();
        si.StartupInfo.cb = std::mem::size_of::<STARTUPINFOEXW>() as u32;
        si.StartupInfo.dwFlags = STARTF_USESTDHANDLES;
        si.StartupInfo.hStdInput = input_handle;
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
            EXTENDED_STARTUPINFO_PRESENT | CREATE_SUSPENDED | CREATE_NO_WINDOW,
            null(),
            cwd.as_ptr(),
            &si.StartupInfo,
            &mut pi,
        );
        let create_error = if ok == 0 {
            Some(last("CreateProcessW"))
        } else {
            None
        };
        finish_input();
        CloseHandle(w); // the parent's copy of the write end
        DeleteProcThreadAttributeList(list);
        if let Some(e) = create_error {
            CloseHandle(r);
            CloseHandle(job);
            return Err(e);
        }
        if AssignProcessToJobObject(job, pi.hProcess) == 0 {
            let e = last("AssignProcessToJobObject");
            TerminateProcess(pi.hProcess, 1);
            CloseHandle(pi.hProcess);
            CloseHandle(pi.hThread);
            CloseHandle(r);
            CloseHandle(job);
            return Err(e);
        }
        ResumeThread(pi.hThread);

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

        let deadline = Instant::now() + spec.wall;
        let (mut timed_out, mut too_large) = (false, false);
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
        let child_pid = pi.dwProcessId;
        CloseHandle(pi.hProcess);
        CloseHandle(pi.hThread);
        CloseHandle(job); // kill on close reaps anything left

        let outcome = if too_large {
            Outcome::OutputTooLarge
        } else if timed_out {
            Outcome::TimedOut
        } else {
            Outcome::Exited { code, stdout: out }
        };
        Ok(Run {
            outcome,
            child_pid,
            elapsed: started.elapsed(),
        })
    }
}
