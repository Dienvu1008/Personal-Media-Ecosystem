//! IS-9 spike: can an AppContainer worker be used to isolate untrusted media parsing on Windows?
//!
//! Spike code, not product code. The worker reports what it was able to do through its exit code
//! (bitmask) because an AppContainer process cannot write files or open sockets by default.
//!
//! Probe bits (set = the operation SUCCEEDED inside the worker):
//!   1  read a file in a directory explicitly granted to the container (legitimate input path)
//!   2  read a file in a directory NOT granted (the "Originals/secret" case)
//!   4  create a file in the directory NOT granted
//!   8  connect to a loopback TCP listener owned by the host
//!   16 create a file in the read-only granted input directory
//!
//! Expected inside AppContainer: 1 only. Expected unsandboxed control: 31.

use std::fs;
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

const READ_GRANTED: i32 = 1;
const READ_SECRET: i32 = 2;
const WRITE_SECRET: i32 = 4;
const NET_LOOPBACK: i32 = 8;
const WRITE_GRANTED: i32 = 16;

fn worker(granted: &Path, secret: &Path, port: u16) -> i32 {
    let mut bits = 0;
    if fs::read(granted.join("input.bin")).is_ok() {
        bits |= READ_GRANTED;
    }
    if fs::read(secret.join("original.bin")).is_ok() {
        bits |= READ_SECRET;
    }
    if fs::write(secret.join("worker-wrote.txt"), b"x").is_ok() {
        bits |= WRITE_SECRET;
    }
    let addr: SocketAddr = ([127, 0, 0, 1], port).into();
    if TcpStream::connect_timeout(&addr, Duration::from_millis(1500)).is_ok() {
        bits |= NET_LOOPBACK;
    }
    if fs::write(granted.join("worker-wrote.txt"), b"x").is_ok() {
        bits |= WRITE_GRANTED;
    }
    bits
}

#[cfg(windows)]
mod ac {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use std::path::Path;
    use std::ptr::{null, null_mut};
    use windows_sys::Win32::Foundation::*;
    use windows_sys::Win32::Security::Authorization::ConvertSidToStringSidW;
    use windows_sys::Win32::Security::Isolation::*;
    use windows_sys::Win32::Security::*;
    use windows_sys::Win32::System::Threading::*;

    const PROC_THREAD_ATTRIBUTE_SECURITY_CAPABILITIES: usize = 0x0002_0009;

    fn wide(s: &str) -> Vec<u16> {
        OsStr::new(s).encode_wide().chain(Some(0)).collect()
    }

    pub struct Container {
        pub sid: PSID,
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

        /// Launch `exe args...` inside the container with NO capabilities. Returns the exit code.
        pub fn run(&self, exe: &Path, args: &[String]) -> Result<u32, String> {
            let mut cmdline = format!("\"{}\"", exe.display());
            for a in args {
                cmdline.push_str(&format!(" \"{}\"", a));
            }
            let mut cmd = wide(&cmdline);
            unsafe {
                let caps = SECURITY_CAPABILITIES {
                    AppContainerSid: self.sid,
                    Capabilities: null_mut(),
                    CapabilityCount: 0,
                    Reserved: 0,
                };
                let mut size = 0usize;
                InitializeProcThreadAttributeList(null_mut(), 1, 0, &mut size);
                let mut buf = vec![0u8; size];
                let list = buf.as_mut_ptr() as LPPROC_THREAD_ATTRIBUTE_LIST;
                if InitializeProcThreadAttributeList(list, 1, 0, &mut size) == 0 {
                    return Err("InitializeProcThreadAttributeList failed".into());
                }
                if UpdateProcThreadAttribute(
                    list,
                    0,
                    PROC_THREAD_ATTRIBUTE_SECURITY_CAPABILITIES,
                    &caps as *const _ as *const _,
                    std::mem::size_of::<SECURITY_CAPABILITIES>(),
                    null_mut(),
                    null(),
                ) == 0
                {
                    return Err("UpdateProcThreadAttribute failed".into());
                }
                let mut si: STARTUPINFOEXW = std::mem::zeroed();
                si.StartupInfo.cb = std::mem::size_of::<STARTUPINFOEXW>() as u32;
                si.lpAttributeList = list;
                let mut pi: PROCESS_INFORMATION = std::mem::zeroed();
                let ok = CreateProcessW(
                    null(),
                    cmd.as_mut_ptr(),
                    null(),
                    null(),
                    0,
                    EXTENDED_STARTUPINFO_PRESENT,
                    null(),
                    null(),
                    &si.StartupInfo,
                    &mut pi,
                );
                if ok == 0 {
                    let e = GetLastError();
                    DeleteProcThreadAttributeList(list);
                    return Err(format!("CreateProcessW failed, GetLastError={e}"));
                }
                WaitForSingleObject(pi.hProcess, 30_000);
                let mut code = 0u32;
                GetExitCodeProcess(pi.hProcess, &mut code);
                CloseHandle(pi.hProcess);
                CloseHandle(pi.hThread);
                DeleteProcThreadAttributeList(list);
                Ok(code)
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
}

fn icacls(args: &[&str]) {
    let out = Command::new("icacls").args(args).output().expect("icacls");
    assert!(
        out.status.success(),
        "icacls {:?} failed: {}",
        args,
        String::from_utf8_lossy(&out.stdout)
    );
}

fn describe(bits: i32) -> String {
    let names = [
        (READ_GRANTED, "read_granted"),
        (READ_SECRET, "read_secret"),
        (WRITE_SECRET, "write_secret_dir"),
        (NET_LOOPBACK, "net_loopback"),
        (WRITE_GRANTED, "write_granted_ro_dir"),
    ];
    let hit: Vec<_> = names
        .iter()
        .filter(|(b, _)| bits & b != 0)
        .map(|(_, n)| *n)
        .collect();
    format!("bits={bits} [{}]", hit.join(", "))
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.get(1).map(String::as_str) == Some("worker") {
        let code = worker(
            Path::new(&args[2]),
            Path::new(&args[3]),
            args[4].parse().unwrap(),
        );
        std::process::exit(code);
    }

    // Host: lay out a scratch tree under LOCALAPPDATA.
    let root = PathBuf::from(std::env::var("LOCALAPPDATA").unwrap()).join("pme-spike-ac");
    let _ = fs::remove_dir_all(&root);
    let (tool, granted, secret) = (root.join("tool"), root.join("granted"), root.join("secret"));
    for d in [&tool, &granted, &secret] {
        fs::create_dir_all(d).unwrap();
    }
    fs::write(granted.join("input.bin"), b"untrusted input").unwrap();
    fs::write(secret.join("original.bin"), b"an Original").unwrap();
    let exe = tool.join("worker.exe");
    fs::copy(std::env::current_exe().unwrap(), &exe).unwrap();

    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let wargs = vec![
        "worker".to_string(),
        granted.display().to_string(),
        secret.display().to_string(),
        port.to_string(),
    ];

    // Control: same worker, no sandbox.
    let control = Command::new(&exe)
        .args(&wargs[..])
        .status()
        .unwrap()
        .code()
        .unwrap();
    println!("control (unsandboxed): {}", describe(control));
    let _ = fs::remove_file(secret.join("worker-wrote.txt"));
    let _ = fs::remove_file(granted.join("worker-wrote.txt"));

    #[cfg(windows)]
    {
        let c = match ac::Container::create("pme.spike.worker") {
            Ok(c) => c,
            Err(e) => {
                println!("RESULT: AppContainer creation FAILED: {e}");
                std::process::exit(2);
            }
        };
        let sid_grant = format!("*{}", c.sid_string);
        // The container may execute the worker and read (not write) the granted input only.
        icacls(&[
            tool.to_str().unwrap(),
            "/grant",
            &format!("{sid_grant}:(OI)(CI)(RX)"),
        ]);
        icacls(&[
            granted.to_str().unwrap(),
            "/grant",
            &format!("{sid_grant}:(OI)(CI)(R)"),
        ]);
        let code = c.run(&exe, &wargs).expect("launch") as i32;
        println!("appcontainer, no capabilities: {}", describe(code));
        let leaked = secret.join("worker-wrote.txt").exists();
        println!("file created in secret dir by worker: {leaked}");
        let pass = code == READ_GRANTED && !leaked;
        println!(
            "RESULT: {}",
            if pass {
                "PASS (only the granted read succeeded)"
            } else {
                "FAIL (unexpected capability)"
            }
        );
        drop(c);
        drop(listener);
        let _ = fs::remove_dir_all(&root);
        std::process::exit(if pass { 0 } else { 1 });
    }
    #[cfg(not(windows))]
    {
        let _ = (listener, control);
        println!("RESULT: not applicable on this OS");
    }
}
