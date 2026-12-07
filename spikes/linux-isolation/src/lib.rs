//! Spike 27.0.2: run an untrusted worker on Linux under one of two mechanisms, with the same
//! controls the Windows sandbox gives (IS-1 to IS-9):
//!
//! * `Bwrap`: bubblewrap with every namespace unshared (no network, no view of the host files),
//!   only the worker and its shared libraries mounted read-only, plus the shared seccomp filter.
//! * `Landlock`: the worker runs in the host namespaces, restricted by a Landlock ruleset that
//!   allows only reading and executing the worker and its libraries, plus the same seccomp filter
//!   (Landlock ABI 3 has no network rules, so seccomp denies `socket`).
//!
//! Both: input only as an inherited read-only file descriptor on stdin, memory and CPU rlimits,
//! no new privileges, killed when the parent dies, wall-clock timeout, capped output.
//! `None` runs the worker unrestricted and exists only as the control in tests.
#![cfg(target_os = "linux")]

use std::ffi::CString;
use std::fs::File;
use std::io::{self, Read, Write};
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd, RawFd};
use std::os::unix::ffi::OsStrExt;
use std::os::unix::process::{CommandExt, ExitStatusExt};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

#[derive(Debug, Clone)]
pub enum Mechanism {
    None,
    Bwrap(PathBuf),
    Landlock,
}

#[derive(Debug, Clone, Copy)]
pub struct Limits {
    pub memory_bytes: u64,
    pub cpu_seconds: u64,
}

pub struct Spec<'a> {
    pub mechanism: &'a Mechanism,
    pub exe: &'a Path,
    pub args: Vec<String>,
    pub input: Option<&'a File>,
    pub limits: Limits,
    pub wall: Duration,
    pub max_output: usize,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Outcome {
    Exited {
        code: Option<i32>,
        signal: Option<i32>,
        stdout: Vec<u8>,
    },
    TimedOut,
    OutputTooLarge,
}

#[derive(Debug)]
pub struct Run {
    pub outcome: Outcome,
    pub pid: u32,
    pub elapsed: Duration,
}

// ---- seccomp ------------------------------------------------------------------------------

#[repr(C)]
#[derive(Clone, Copy)]
struct SockFilter {
    code: u16,
    jt: u8,
    jf: u8,
    k: u32,
}

#[repr(C)]
struct SockFprog {
    len: u16,
    filter: *const SockFilter,
}

const LD_ABS_W: u16 = 0x20;
const JEQ_K: u16 = 0x15;
const JGE_K: u16 = 0x35;
const RET_K: u16 = 0x06;
const RET_ALLOW: u32 = 0x7fff_0000;
const RET_KILL_PROCESS: u32 = 0x8000_0000;
const AUDIT_ARCH_X86_64: u32 = 0xC000_003E;

fn ret_errno(e: i32) -> u32 {
    0x0005_0000 | (e as u32 & 0xffff)
}

/// Denied system calls and how. x86_64 numbers; another architecture needs its own table.
pub fn denied_syscalls() -> Vec<(i64, u32, &'static str)> {
    use libc::*;
    vec![
        (SYS_socket, ret_errno(EACCES), "socket"),
        (SYS_io_uring_setup, ret_errno(EPERM), "io_uring_setup"),
        (SYS_fork, ret_errno(EPERM), "fork"),
        (SYS_vfork, ret_errno(EPERM), "vfork"),
        (SYS_clone, ret_errno(EPERM), "clone"),
        (SYS_clone3, ret_errno(ENOSYS), "clone3"),
        (SYS_unshare, ret_errno(EPERM), "unshare"),
        (SYS_setns, ret_errno(EPERM), "setns"),
        (SYS_ptrace, ret_errno(EPERM), "ptrace"),
        (SYS_process_vm_readv, ret_errno(EPERM), "process_vm_readv"),
        (SYS_process_vm_writev, ret_errno(EPERM), "process_vm_writev"),
        (SYS_bpf, ret_errno(EPERM), "bpf"),
        (SYS_perf_event_open, ret_errno(EPERM), "perf_event_open"),
        (SYS_keyctl, ret_errno(EPERM), "keyctl"),
        (SYS_add_key, ret_errno(EPERM), "add_key"),
        (SYS_request_key, ret_errno(EPERM), "request_key"),
        (SYS_mount, ret_errno(EPERM), "mount"),
        (SYS_pivot_root, ret_errno(EPERM), "pivot_root"),
    ]
}

fn seccomp_program() -> Vec<SockFilter> {
    let ins = |code, jt, jf, k| SockFilter { code, jt, jf, k };
    let mut p = vec![
        ins(LD_ABS_W, 0, 0, 4), // arch
        ins(JEQ_K, 1, 0, AUDIT_ARCH_X86_64),
        ins(RET_K, 0, 0, RET_KILL_PROCESS),
        ins(LD_ABS_W, 0, 0, 0),        // syscall number
        ins(JGE_K, 0, 1, 0x4000_0000), // x32 ABI
        ins(RET_K, 0, 0, RET_KILL_PROCESS),
    ];
    for (nr, action, _) in denied_syscalls() {
        p.push(ins(JEQ_K, 0, 1, nr as u32));
        p.push(ins(RET_K, 0, 0, action));
    }
    p.push(ins(RET_K, 0, 0, RET_ALLOW));
    p
}

fn program_bytes(p: &[SockFilter]) -> Vec<u8> {
    let mut v = Vec::with_capacity(p.len() * 8);
    for i in p {
        v.extend_from_slice(&i.code.to_ne_bytes());
        v.push(i.jt);
        v.push(i.jf);
        v.extend_from_slice(&i.k.to_ne_bytes());
    }
    v
}

// ---- Landlock (raw system calls, ABI 3) ------------------------------------------------------

const SYS_LANDLOCK_CREATE_RULESET: i64 = 444;
const SYS_LANDLOCK_ADD_RULE: i64 = 445;
const SYS_LANDLOCK_RESTRICT_SELF: i64 = 446;
const LANDLOCK_RULE_PATH_BENEATH: i32 = 1;
const FS_EXECUTE: u64 = 1;
const FS_READ_FILE: u64 = 4;
/// Every filesystem right of ABI 1 to 3: whatever is not granted is denied.
const FS_ALL_ABI3: u64 = (1 << 15) - 1;

#[repr(C)]
struct RulesetAttr {
    handled_access_fs: u64,
}

#[repr(C, packed)]
struct PathBeneath {
    allowed_access: u64,
    parent_fd: i32,
}

/// Where bubblewrap mounts the worker inside the sandbox.
pub const WORKER_IN_SANDBOX: &str = "/pme/worker";

pub fn landlock_abi() -> i64 {
    unsafe {
        libc::syscall(
            SYS_LANDLOCK_CREATE_RULESET,
            std::ptr::null::<u8>(),
            0usize,
            1u32,
        )
    }
}

fn landlock_ruleset(files: &[PathBuf]) -> io::Result<OwnedFd> {
    let attr = RulesetAttr {
        handled_access_fs: FS_ALL_ABI3,
    };
    let fd = unsafe {
        libc::syscall(
            SYS_LANDLOCK_CREATE_RULESET,
            &attr as *const RulesetAttr,
            std::mem::size_of::<RulesetAttr>(),
            0u32,
        )
    };
    if fd < 0 {
        return Err(io::Error::last_os_error());
    }
    let ruleset = unsafe { OwnedFd::from_raw_fd(fd as RawFd) };
    for f in files {
        let c = CString::new(f.as_os_str().as_bytes())?;
        let pfd = unsafe { libc::open(c.as_ptr(), libc::O_PATH | libc::O_CLOEXEC) };
        if pfd < 0 {
            return Err(io::Error::last_os_error());
        }
        let rule = PathBeneath {
            allowed_access: FS_READ_FILE | FS_EXECUTE,
            parent_fd: pfd,
        };
        let r = unsafe {
            libc::syscall(
                SYS_LANDLOCK_ADD_RULE,
                ruleset.as_raw_fd(),
                LANDLOCK_RULE_PATH_BENEATH,
                &rule as *const PathBeneath,
                0u32,
            )
        };
        unsafe { libc::close(pfd) };
        if r < 0 {
            return Err(io::Error::last_os_error());
        }
    }
    Ok(ruleset)
}

// ---- shared ---------------------------------------------------------------------------------

/// The worker and every shared object it loads (from `ldd`), as absolute paths.
pub fn runtime_files(exe: &Path) -> io::Result<Vec<PathBuf>> {
    let out = Command::new("ldd").arg(exe).output()?;
    let mut files = vec![exe.to_path_buf()];
    for line in String::from_utf8_lossy(&out.stdout).lines() {
        let part = line.split("=>").last().unwrap_or(line).trim();
        if let Some(p) = part.split_whitespace().next()
            && p.starts_with('/')
        {
            files.push(PathBuf::from(p));
        }
    }
    files.sort();
    files.dedup();
    Ok(files)
}

/// `runtime_files` once per executable, so launch timings do not include running `ldd`.
fn cached_runtime_files(exe: &Path) -> io::Result<Vec<PathBuf>> {
    use std::collections::HashMap;
    use std::sync::{Mutex, OnceLock};
    static CACHE: OnceLock<Mutex<HashMap<PathBuf, Vec<PathBuf>>>> = OnceLock::new();
    let cache = CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    if let Some(v) = cache.lock().unwrap().get(exe) {
        return Ok(v.clone());
    }
    let v = runtime_files(exe)?;
    cache.lock().unwrap().insert(exe.to_path_buf(), v.clone());
    Ok(v)
}

fn set_limit(resource: libc::__rlimit_resource_t, soft: u64, hard: u64) -> io::Result<()> {
    let l = libc::rlimit {
        rlim_cur: soft,
        rlim_max: hard,
    };
    if unsafe { libc::setrlimit(resource, &l) } != 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

fn memfd_with(bytes: &[u8]) -> io::Result<File> {
    let name = CString::new("pme-seccomp").unwrap();
    let fd = unsafe { libc::memfd_create(name.as_ptr(), libc::MFD_CLOEXEC) };
    if fd < 0 {
        return Err(io::Error::last_os_error());
    }
    let mut f = unsafe { File::from_raw_fd(fd) };
    f.write_all(bytes)?;
    if unsafe { libc::lseek(fd, 0, libc::SEEK_SET) } < 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(f)
}

pub fn run(spec: &Spec) -> io::Result<Run> {
    let started = Instant::now();
    let program = seccomp_program();
    let files = cached_runtime_files(spec.exe)?;
    let limits = spec.limits;
    let mut cmd;
    // Kept alive until the child has been spawned.
    let mut _keep: Vec<Box<dyn std::any::Any>> = Vec::new();
    match spec.mechanism {
        Mechanism::None => {
            cmd = Command::new(spec.exe);
            cmd.args(&spec.args);
        }
        Mechanism::Bwrap(bwrap) => {
            let bpf = memfd_with(&program_bytes(&program))?;
            let bpf_fd = bpf.as_raw_fd();
            _keep.push(Box::new(bpf));
            cmd = Command::new(bwrap);
            cmd.args([
                "--unshare-all",
                "--die-with-parent",
                "--new-session",
                "--clearenv",
                "--dev",
                "/dev",
            ]);
            // The worker is mounted at a neutral path, so no part of the host path to it (such as
            // the home folder) appears inside. Libraries keep their system paths for the loader.
            for f in files.iter().filter(|f| f.as_path() != spec.exe) {
                cmd.arg("--ro-bind").arg(f).arg(f);
            }
            cmd.arg("--ro-bind").arg(spec.exe).arg(WORKER_IN_SANDBOX);
            cmd.args(["--chdir", "/", "--seccomp", "3", "--", WORKER_IN_SANDBOX]);
            cmd.args(&spec.args);
            unsafe {
                cmd.pre_exec(move || {
                    set_limit(libc::RLIMIT_AS, limits.memory_bytes, limits.memory_bytes)?;
                    set_limit(libc::RLIMIT_CPU, limits.cpu_seconds, limits.cpu_seconds + 1)?;
                    // dup2 onto itself keeps FD_CLOEXEC, so the descriptor would vanish at exec.
                    let r = if bpf_fd == 3 {
                        libc::fcntl(3, libc::F_SETFD, 0)
                    } else {
                        libc::dup2(bpf_fd, 3)
                    };
                    if r < 0 {
                        return Err(io::Error::last_os_error());
                    }
                    Ok(())
                });
            }
        }
        Mechanism::Landlock => {
            let ruleset = landlock_ruleset(&files)?;
            let rfd = ruleset.as_raw_fd();
            _keep.push(Box::new(ruleset));
            let prog = Box::new(program.clone());
            let fprog = Box::new(SockFprog {
                len: prog.len() as u16,
                filter: prog.as_ptr(),
            });
            let fprog_ptr = &*fprog as *const SockFprog as usize;
            _keep.push(prog);
            _keep.push(fprog);
            cmd = Command::new(spec.exe);
            cmd.args(&spec.args).env_clear().current_dir("/");
            unsafe {
                cmd.pre_exec(move || {
                    set_limit(libc::RLIMIT_AS, limits.memory_bytes, limits.memory_bytes)?;
                    set_limit(libc::RLIMIT_CPU, limits.cpu_seconds, limits.cpu_seconds + 1)?;
                    if libc::setsid() < 0
                        || libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGKILL) != 0
                        || libc::prctl(libc::PR_SET_NO_NEW_PRIVS, 1, 0, 0, 0) != 0
                        || libc::syscall(SYS_LANDLOCK_RESTRICT_SELF, rfd, 0u32) != 0
                        || libc::prctl(libc::PR_SET_SECCOMP, 2, fprog_ptr, 0, 0) != 0
                    {
                        return Err(io::Error::last_os_error());
                    }
                    Ok(())
                });
            }
        }
    }
    cmd.stdout(Stdio::piped()).stderr(Stdio::null());
    match spec.input {
        Some(f) => cmd.stdin(Stdio::from(f.try_clone()?)),
        None => cmd.stdin(Stdio::null()),
    };
    let mut child = cmd.spawn()?;
    drop(_keep);
    let pid = child.id();

    let overflow = Arc::new(AtomicBool::new(false));
    let ov = overflow.clone();
    let cap = spec.max_output;
    let mut out = child.stdout.take().expect("piped");
    let reader = std::thread::spawn(move || {
        let mut buf = Vec::new();
        let mut chunk = [0u8; 8192];
        loop {
            match out.read(&mut chunk) {
                Ok(0) | Err(_) => break,
                Ok(n) => {
                    buf.extend_from_slice(&chunk[..n]);
                    if buf.len() > cap {
                        ov.store(true, Ordering::SeqCst);
                        break;
                    }
                }
            }
        }
        buf
    });
    let deadline = Instant::now() + spec.wall;
    let (mut timed_out, mut too_large) = (false, false);
    let status = loop {
        if let Some(s) = child.try_wait()? {
            break s;
        }
        if overflow.load(Ordering::SeqCst) {
            too_large = true;
            let _ = child.kill();
            break child.wait()?;
        }
        if Instant::now() >= deadline {
            timed_out = true;
            let _ = child.kill();
            break child.wait()?;
        }
        std::thread::sleep(Duration::from_millis(2));
    };
    let stdout = reader.join().unwrap_or_default();
    let outcome = if too_large || overflow.load(Ordering::SeqCst) {
        Outcome::OutputTooLarge
    } else if timed_out {
        Outcome::TimedOut
    } else {
        Outcome::Exited {
            code: status.code(),
            signal: status.signal(),
            stdout,
        }
    };
    Ok(Run {
        outcome,
        pid,
        elapsed: started.elapsed(),
    })
}
