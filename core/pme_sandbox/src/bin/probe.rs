//! Test helper for `pme_sandbox`: a stand-in worker that reports what it is able to do. It is not
//! part of the product; the tests launch it through the sandbox and through nothing, and compare.
#[cfg(windows)]
#[allow(unsafe_code)] // test helper: registry probes call the Win32 API directly
fn main() {
    use std::fs::{self, File};
    use std::io::{Read, Write};
    use std::net::{SocketAddr, TcpStream};
    use std::os::windows::io::AsHandle;
    use std::time::Duration;

    let a: Vec<String> = std::env::args().collect();
    let mode = a.get(1).map(String::as_str).unwrap_or("");
    let arg = a.get(2).cloned().unwrap_or_default();
    let yes = |b: bool| println!("{}", if b { "ok" } else { "denied" });
    let stdin_file = || -> Option<File> {
        std::io::stdin()
            .as_handle()
            .try_clone_to_owned()
            .ok()
            .map(File::from)
    };
    match mode {
        "pid" => println!("{}", std::process::id()),
        "stdin-len" => match stdin_file().and_then(|f| f.metadata().ok()) {
            Some(m) => println!("{}", m.len()),
            None => println!("no-stdin"),
        },
        "stdin-sum" => {
            let mut buf = Vec::new();
            match stdin_file().map(|mut f| f.read_to_end(&mut buf)) {
                Some(Ok(n)) => println!("{n} {}", buf.iter().map(|b| *b as u64).sum::<u64>()),
                _ => println!("no-stdin"),
            }
        }
        "stdin-write" => yes(stdin_file().is_some_and(|mut f| f.write_all(b"tamper").is_ok())),
        "read" => yes(fs::read(&arg).is_ok()),
        "write" => yes(fs::write(&arg, b"x").is_ok()),
        "net" => {
            let addr: SocketAddr = ([127, 0, 0, 1], arg.parse().unwrap_or(1)).into();
            yes(TcpStream::connect_timeout(&addr, Duration::from_millis(1500)).is_ok());
        }
        "reg-read" => yes(registry(&arg, false)),
        "reg-write" => yes(registry(&arg, true)),
        "pipe" => yes(fs::OpenOptions::new()
            .read(true)
            .write(true)
            .open(format!(r"\\.\pipe\{arg}"))
            .is_ok()),
        "spawn" => yes(std::process::Command::new("cmd.exe")
            .args(["/c", "exit", "0"])
            .status()
            .map(|s| s.success())
            .unwrap_or(false)),
        "hang" => loop {
            std::thread::sleep(Duration::from_secs(1));
        },
        "cpu" => {
            let mut x = 1u64;
            loop {
                x = x.wrapping_mul(6364136223846793005).wrapping_add(1);
                std::hint::black_box(x);
            }
        }
        "oom" => {
            let mut keep = Vec::new();
            for _ in 0..64 {
                let mut chunk = vec![0u8; 16 * 1024 * 1024];
                for i in (0..chunk.len()).step_by(4096) {
                    chunk[i] = 1;
                }
                keep.push(chunk);
            }
            println!("allocated {}", keep.len());
        }
        "flood" => {
            let chunk = vec![b'x'; 65536];
            let mut out = std::io::stdout();
            for _ in 0..1024 {
                if out.write_all(&chunk).is_err() {
                    break;
                }
            }
        }
        _ => std::process::exit(64),
    }
}

/// Opens (or, with `write`, creates a subkey under) `HKCU\<subkey>`. True when it succeeds.
#[cfg(windows)]
#[allow(unsafe_code)]
fn registry(subkey: &str, write: bool) -> bool {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::System::Registry::*;
    let path: Vec<u16> = std::ffi::OsStr::new(subkey)
        .encode_wide()
        .chain(Some(0))
        .collect();
    let mut key: HKEY = std::ptr::null_mut();
    let rc = unsafe {
        if write {
            RegCreateKeyExW(
                HKEY_CURRENT_USER,
                path.as_ptr(),
                0,
                std::ptr::null(),
                REG_OPTION_VOLATILE,
                KEY_WRITE,
                std::ptr::null(),
                &mut key,
                std::ptr::null_mut(),
            )
        } else {
            RegOpenKeyExW(HKEY_CURRENT_USER, path.as_ptr(), 0, KEY_READ, &mut key)
        }
    };
    if rc == 0 {
        unsafe { RegCloseKey(key) };
    }
    rc == 0
}

/// Linux modes, matching the Windows ones where both exist.
#[cfg(target_os = "linux")]
#[allow(unsafe_code)] // test helper: the signal probe calls kill directly
fn main() {
    use std::fs::{self, File};
    use std::io::{Read, Write};
    use std::net::{SocketAddr, TcpStream};
    use std::os::fd::AsFd;
    use std::time::Duration;

    let a: Vec<String> = std::env::args().collect();
    let mode = a.get(1).map(String::as_str).unwrap_or("");
    let arg = a.get(2).cloned().unwrap_or_default();
    let yes = |b: bool| println!("{}", if b { "ok" } else { "denied" });
    let stdin_file = || {
        std::io::stdin()
            .as_fd()
            .try_clone_to_owned()
            .ok()
            .map(File::from)
    };
    match mode {
        "pid" => println!("{}", std::process::id()),
        "stdin-len" => match stdin_file().and_then(|f| f.metadata().ok()) {
            Some(m) if m.is_file() => println!("{}", m.len()),
            _ => println!("no-stdin"),
        },
        "stdin-sum" => {
            let mut b = Vec::new();
            match stdin_file().map(|mut f| f.read_to_end(&mut b)) {
                Some(Ok(n)) => println!("{n} {}", b.iter().map(|x| *x as u64).sum::<u64>()),
                _ => println!("no-stdin"),
            }
        }
        "stdin-write" => yes(stdin_file().is_some_and(|mut f| f.write_all(b"tamper").is_ok())),
        "read" => yes(fs::read(&arg).is_ok()),
        "write" => yes(fs::write(&arg, b"x").is_ok()),
        "listdir" => yes(fs::read_dir(&arg).is_ok()),
        "net" => {
            let addr: SocketAddr = ([127, 0, 0, 1], arg.parse().unwrap_or(1)).into();
            yes(TcpStream::connect_timeout(&addr, Duration::from_millis(1500)).is_ok());
        }
        "unix" => yes(std::os::unix::net::UnixStream::connect(&arg).is_ok()),
        // Sends signal 0 (existence check only) to another process.
        "signal" => {
            let pid: i32 = arg.parse().unwrap_or(1);
            yes(unsafe { libc::kill(pid, 0) } == 0);
        }
        "spawn" => yes(std::process::Command::new("/bin/sh")
            .args(["-c", "exit 0"])
            .status()
            .map(|s| s.success())
            .unwrap_or(false)),
        "thread" => yes(std::thread::Builder::new()
            .spawn(|| 1)
            .ok()
            .and_then(|h| h.join().ok())
            .is_some()),
        "abort" => std::process::abort(),
        "hang" => loop {
            std::thread::sleep(Duration::from_secs(1));
        },
        "cpu" => {
            let mut x = 1u64;
            loop {
                x = x.wrapping_mul(6364136223846793005).wrapping_add(1);
                std::hint::black_box(x);
            }
        }
        "oom" => {
            let mut keep = Vec::new();
            for _ in 0..64 {
                let mut c = vec![0u8; 16 * 1024 * 1024];
                for i in (0..c.len()).step_by(4096) {
                    c[i] = 1;
                }
                keep.push(c);
            }
            println!("allocated {}", keep.len());
        }
        "flood" => {
            let c = vec![b'x'; 65536];
            let mut o = std::io::stdout();
            for _ in 0..1024 {
                if o.write_all(&c).is_err() {
                    break;
                }
            }
        }
        _ => std::process::exit(64),
    }
}

#[cfg(not(any(windows, target_os = "linux")))]
fn main() {}
