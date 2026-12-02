//! Phase 01 Rust binding spike: core capabilities exercised from Rust.
//! Spike code only. Not product code. See docs/10-validation/phase-01-rust-spike.md.
use sha2::{Digest, Sha256};
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};

/// Streaming SHA-256 of a file, opened read-only.
pub fn sha256_file(path: &Path) -> io::Result<String> {
    let mut f = File::open(path)?;
    let mut h = Sha256::new();
    let mut buf = vec![0u8; 1 << 20];
    loop {
        let n = f.read(&mut buf)?;
        if n == 0 {
            break;
        }
        h.update(&buf[..n]);
    }
    Ok(h.finalize()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect::<String>())
}

/// Recursive discovery (files only), sorted.
pub fn discover(root: &Path) -> io::Result<Vec<PathBuf>> {
    let mut out = Vec::new();
    let mut stack = vec![root.to_path_buf()];
    while let Some(d) = stack.pop() {
        for e in fs::read_dir(&d)? {
            let e = e?;
            let p = e.path();
            if e.file_type()?.is_dir() {
                stack.push(p);
            } else {
                out.push(p);
            }
        }
    }
    out.sort();
    Ok(out)
}

#[derive(Debug, PartialEq, Eq)]
pub enum Put {
    Created,
    AlreadyPresent,
}

/// Write-once content-addressed put. Copies `src` to a temp file, fsyncs, then publishes with
/// `hard_link`, which fails if the address already exists (it never replaces an object).
pub fn store_put(store: &Path, src: &Path) -> io::Result<(String, Put)> {
    let hash = sha256_file(src)?;
    let target = store.join(&hash);
    if target.exists() {
        return Ok((hash, Put::AlreadyPresent));
    }
    let tmp = store.join(format!("{hash}.tmp{}", std::process::id()));
    {
        let mut inp = File::open(src)?;
        let mut out = OpenOptions::new().write(true).create_new(true).open(&tmp)?;
        io::copy(&mut inp, &mut out)?;
        out.flush()?;
        out.sync_all()?;
    }
    let res = match fs::hard_link(&tmp, &target) {
        Ok(()) => Put::Created,
        Err(e) if e.kind() == io::ErrorKind::AlreadyExists => Put::AlreadyPresent,
        Err(e) => {
            let _ = fs::remove_file(&tmp);
            return Err(e);
        }
    };
    fs::remove_file(&tmp)?;
    // Verify what was published (detects corruption during the copy).
    if sha256_file(&target)? != hash {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "stored object hash mismatch",
        ));
    }
    let mut perm = fs::metadata(&target)?.permissions();
    perm.set_readonly(true);
    fs::set_permissions(&target, perm)?;
    Ok((hash, res))
}

pub const SCHEMA_VERSION: &str = "1.0";

/// Open the catalog in WAL mode and ensure the schema_version row exists.
pub fn open_catalog(path: &Path) -> rusqlite::Result<rusqlite::Connection> {
    let c = rusqlite::Connection::open(path)?;
    c.busy_timeout(std::time::Duration::from_millis(200))?;
    let mode: String = c.query_row("PRAGMA journal_mode=WAL", [], |r| r.get(0))?;
    assert_eq!(mode.to_lowercase(), "wal");
    c.execute_batch(
        "CREATE TABLE IF NOT EXISTS meta(k TEXT PRIMARY KEY, v TEXT NOT NULL);
         CREATE TABLE IF NOT EXISTS asset(id INTEGER PRIMARY KEY, object_hash TEXT NOT NULL, tier TEXT NOT NULL);",
    )?;
    c.execute(
        "INSERT OR IGNORE INTO meta(k,v) VALUES('schema_version', ?1)",
        [SCHEMA_VERSION],
    )?;
    Ok(c)
}

#[cfg(windows)]
pub mod job {
    use std::os::windows::io::AsRawHandle;
    use std::process::{Child, Command};
    use windows_sys::Win32::Foundation::{CloseHandle, HANDLE};
    use windows_sys::Win32::System::JobObjects::*;

    pub struct Job(HANDLE);
    impl Job {
        /// Job with kill-on-close, an active-process limit and a per-process memory ceiling.
        pub fn new(active_processes: u32, mem_bytes: usize) -> std::io::Result<Job> {
            unsafe {
                let h = CreateJobObjectW(std::ptr::null(), std::ptr::null());
                if h.is_null() {
                    return Err(std::io::Error::last_os_error());
                }
                let mut info: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = std::mem::zeroed();
                info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE
                    | JOB_OBJECT_LIMIT_ACTIVE_PROCESS
                    | JOB_OBJECT_LIMIT_PROCESS_MEMORY;
                info.BasicLimitInformation.ActiveProcessLimit = active_processes;
                info.ProcessMemoryLimit = mem_bytes;
                let ok = SetInformationJobObject(
                    h,
                    JobObjectExtendedLimitInformation,
                    &info as *const _ as *const _,
                    std::mem::size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
                );
                if ok == 0 {
                    return Err(std::io::Error::last_os_error());
                }
                Ok(Job(h))
            }
        }
        pub fn spawn(&self, cmd: &mut Command) -> std::io::Result<Child> {
            let child = cmd.spawn()?;
            let ok = unsafe { AssignProcessToJobObject(self.0, child.as_raw_handle() as HANDLE) };
            if ok == 0 {
                return Err(std::io::Error::last_os_error());
            }
            Ok(child)
        }
    }
    impl Drop for Job {
        fn drop(&mut self) {
            unsafe { CloseHandle(self.0) };
        }
    }
}
