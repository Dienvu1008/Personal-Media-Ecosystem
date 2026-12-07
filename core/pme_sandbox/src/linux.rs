//! Linux backend: Landlock plus seccomp (decisions X1 to X5 of `linux-sandbox-v1.md`).
//!
//! The worker stays in the host namespaces. Before it runs, the child process limits memory and
//! CPU, starts a new session, asks to die with its parent, gives up new privileges, enters a
//! Landlock domain that allows only reading and executing the worker and its shared libraries, and
//! loads a seccomp filter that refuses sockets, process and thread creation, namespaces, tracing
//! and signals to any process but itself. Nothing is created on the machine.

use std::ffi::CString;
use std::fs::File;
use std::io::{self, Read};
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd, RawFd};
use std::os::unix::ffi::OsStrExt;
use std::os::unix::process::{CommandExt, ExitStatusExt};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

#[derive(Debug)]
pub enum Error {
    Os(&'static str, u32),
    Io(io::Error),
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::Os(what, code) => write!(f, "{what} (code {code})"),
            Error::Io(e) => write!(f, "sandbox I/O error: {e}"),
        }
    }
}

impl std::error::Error for Error {}

impl From<io::Error> for Error {
    fn from(e: io::Error) -> Error {
        Error::Io(e)
    }
}

pub type Result<T> = std::result::Result<T, Error>;

// ---- Landlock --------------------------------------------------------------------------------

const SYS_LANDLOCK_CREATE_RULESET: libc::c_long = 444;
const SYS_LANDLOCK_ADD_RULE: libc::c_long = 445;
const SYS_LANDLOCK_RESTRICT_SELF: libc::c_long = 446;
const LANDLOCK_CREATE_RULESET_VERSION: u32 = 1;
const LANDLOCK_RULE_PATH_BENEATH: i32 = 1;
const FS_EXECUTE: u64 = 1;
const FS_READ_FILE: u64 = 4;
const NET_BIND_TCP: u64 = 1;
const NET_CONNECT_TCP: u64 = 2;
const SCOPE_ABSTRACT_UNIX_SOCKET: u64 = 1;
const SCOPE_SIGNAL: u64 = 2;
/// The lowest ABI the sandbox accepts (decision X2).
pub const MIN_LANDLOCK_ABI: i64 = 3;

/// Filesystem rights known to each ABI. Handling all of them denies whatever is not granted.
fn fs_rights(abi: i64) -> u64 {
    match abi {
        ..=1 => (1 << 13) - 1,  // EXECUTE .. MAKE_SYM
        2 => (1 << 14) - 1,     // + REFER
        3 | 4 => (1 << 15) - 1, // + TRUNCATE
        _ => (1 << 16) - 1,     // + IOCTL_DEV (ABI 5)
    }
}

#[repr(C)]
struct RulesetAttr {
    handled_access_fs: u64,
    handled_access_net: u64,
    scoped: u64,
}

#[repr(C, packed)]
struct PathBeneath {
    allowed_access: u64,
    parent_fd: i32,
}

/// The Landlock ABI of the running kernel, or a negative value when Landlock is unavailable.
pub fn landlock_abi() -> i64 {
    unsafe {
        libc::syscall(
            SYS_LANDLOCK_CREATE_RULESET,
            std::ptr::null::<u8>(),
            0usize,
            LANDLOCK_CREATE_RULESET_VERSION,
        )
    }
}

fn landlock_ruleset(abi: i64, files: &[PathBuf]) -> io::Result<OwnedFd> {
    let attr = RulesetAttr {
        handled_access_fs: fs_rights(abi),
        handled_access_net: if abi >= 4 {
            NET_BIND_TCP | NET_CONNECT_TCP
        } else {
            0
        },
        scoped: if abi >= 6 {
            SCOPE_ABSTRACT_UNIX_SOCKET | SCOPE_SIGNAL
        } else {
            0
        },
    };
    // Older kernels reject a larger structure, so pass only the fields the ABI knows.
    let size = match abi {
        ..=3 => 8,
        4 | 5 => 16,
        _ => std::mem::size_of::<RulesetAttr>(),
    };
    let fd = unsafe {
        libc::syscall(
            SYS_LANDLOCK_CREATE_RULESET,
            &attr as *const RulesetAttr,
            size,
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

// ---- seccomp ---------------------------------------------------------------------------------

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
/// Offset of the low 32 bits of the first argument in `struct seccomp_data` (little endian).
const ARG0_LOW: u32 = 16;
/// Placeholder replaced by the worker's PID in the child.
const PID_SLOT: u32 = 0xFFFF_FFFE;

#[cfg(target_arch = "x86_64")]
const AUDIT_ARCH: u32 = 0xC000_003E;
#[cfg(target_arch = "aarch64")]
const AUDIT_ARCH: u32 = 0xC000_00B7;

fn errno(e: i32) -> u32 {
    0x0005_0000 | (e as u32 & 0xffff)
}

#[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
fn denied() -> Vec<(libc::c_long, u32)> {
    use libc::*;
    let mut v = vec![
        (SYS_socket, errno(EACCES)),
        (SYS_io_uring_setup, errno(EPERM)),
        (SYS_clone, errno(EPERM)),
        (SYS_clone3, errno(ENOSYS)),
        (SYS_unshare, errno(EPERM)),
        (SYS_setns, errno(EPERM)),
        (SYS_ptrace, errno(EPERM)),
        (SYS_process_vm_readv, errno(EPERM)),
        (SYS_process_vm_writev, errno(EPERM)),
        (SYS_bpf, errno(EPERM)),
        (SYS_perf_event_open, errno(EPERM)),
        (SYS_keyctl, errno(EPERM)),
        (SYS_add_key, errno(EPERM)),
        (SYS_request_key, errno(EPERM)),
        (SYS_mount, errno(EPERM)),
        (SYS_pivot_root, errno(EPERM)),
    ];
    #[cfg(target_arch = "x86_64")]
    v.extend([(SYS_fork, errno(EPERM)), (SYS_vfork, errno(EPERM))]);
    v
}

/// The filter, with `PID_SLOT` where the worker's own PID goes.
#[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
fn seccomp_program() -> Vec<SockFilter> {
    let ins = |code, jt, jf, k| SockFilter { code, jt, jf, k };
    let mut p = vec![
        ins(LD_ABS_W, 0, 0, 4), // arch
        ins(JEQ_K, 1, 0, AUDIT_ARCH),
        ins(RET_K, 0, 0, RET_KILL_PROCESS),
        ins(LD_ABS_W, 0, 0, 0), // system call number
    ];
    #[cfg(target_arch = "x86_64")]
    {
        p.push(ins(JGE_K, 0, 1, 0x4000_0000)); // x32 ABI
        p.push(ins(RET_K, 0, 0, RET_KILL_PROCESS));
    }
    for (nr, action) in denied() {
        p.push(ins(JEQ_K, 0, 1, nr as u32));
        p.push(ins(RET_K, 0, 0, action));
    }
    // kill(own pid or 0), tkill(own pid), tgkill(own pid, ...): anything else is refused.
    for (nr, allow_zero) in [
        (libc::SYS_kill, true),
        (libc::SYS_tkill, false),
        (libc::SYS_tgkill, false),
    ] {
        // if nr != this call: skip the block
        let block = if allow_zero { 5 } else { 4 };
        p.push(ins(JEQ_K, 0, block, nr as u32));
        p.push(ins(LD_ABS_W, 0, 0, ARG0_LOW));
        p.push(ins(JEQ_K, if allow_zero { 2 } else { 1 }, 0, PID_SLOT));
        if allow_zero {
            p.push(ins(JEQ_K, 1, 0, 0));
        }
        p.push(ins(RET_K, 0, 0, errno(libc::EPERM)));
        p.push(ins(RET_K, 0, 0, RET_ALLOW));
    }
    p.push(ins(RET_K, 0, 0, RET_ALLOW));
    p
}

// ---- public API ------------------------------------------------------------------------------

/// On Linux nothing is installed. `ensure` checks that the sandbox can work here and records the
/// Landlock ABI; the name exists only to keep one API with Windows (decision X1).
pub struct Container {
    abi: i64,
    name: String,
}

impl Container {
    /// Fails when Landlock is missing or older than ABI 3, or the architecture is not supported.
    /// The caller then parses nothing (decision X2).
    pub fn ensure(name: &str) -> Result<Container> {
        if !cfg!(any(target_arch = "x86_64", target_arch = "aarch64")) {
            return Err(Error::Os(
                "seccomp filter not available for this architecture",
                0,
            ));
        }
        let abi = landlock_abi();
        if abi < MIN_LANDLOCK_ABI {
            return Err(Error::Os(
                "Landlock ABI 3 or later is required",
                abi.max(0) as u32,
            ));
        }
        Ok(Container {
            abi,
            name: name.to_string(),
        })
    }

    pub fn landlock_abi(&self) -> i64 {
        self.abi
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    /// Nothing to grant on Linux: the Landlock domain is built per launch.
    pub fn grant_read_execute(&self, _dir: &Path) -> Result<()> {
        Ok(())
    }

    /// Nothing to delete on Linux.
    pub fn delete_profile(&self) {}
}

/// Nothing is created on Linux, so there is nothing to delete.
pub fn delete_profile_named(_name: &str) -> Result<bool> {
    Ok(false)
}

/// Always false on Linux: no profile exists.
pub fn profile_exists(_name: &str) -> Result<bool> {
    Ok(false)
}

#[derive(Debug, Clone, Copy)]
pub struct Limits {
    pub memory_bytes: usize,
    pub cpu_seconds: u64,
    /// Kept for one API with Windows. On Linux the seccomp filter allows no new process at all.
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
    /// Ignored on Linux: the worker always starts in `/`.
    pub cwd: &'a Path,
    pub container: &'a Container,
    pub limits: Limits,
    pub input: Option<&'a File>,
    pub wall: Duration,
    pub max_output: usize,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Outcome {
    /// A worker killed by a signal reports 128 plus the signal number.
    Exited {
        code: u32,
        stdout: Vec<u8>,
    },
    TimedOut,
    OutputTooLarge,
}

#[derive(Debug)]
pub struct Run {
    pub outcome: Outcome,
    pub child_pid: u32,
    pub elapsed: Duration,
}

/// The worker and every shared object it loads, as absolute paths (from `ldd`).
fn runtime_files(exe: &Path) -> io::Result<Vec<PathBuf>> {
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

fn cached_runtime_files(exe: &Path) -> io::Result<Vec<PathBuf>> {
    use std::collections::HashMap;
    use std::sync::{Mutex, OnceLock};
    static CACHE: OnceLock<Mutex<HashMap<PathBuf, Vec<PathBuf>>>> = OnceLock::new();
    let cache = CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    if let Some(v) = cache.lock().unwrap_or_else(|p| p.into_inner()).get(exe) {
        return Ok(v.clone());
    }
    let v = runtime_files(exe)?;
    cache
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .insert(exe.to_path_buf(), v.clone());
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

/// Runs the worker and waits for it. Everything in `Outcome` is untrusted.
pub fn run(spec: &Spec) -> Result<Run> {
    let started = Instant::now();
    let exe = std::path::absolute(spec.exe)?;
    let files = cached_runtime_files(&exe)?;
    let ruleset = landlock_ruleset(spec.container.abi, &files)?;
    let rfd = ruleset.as_raw_fd();
    // The filter lives in the parent's memory; the child patches its own copy (copy on write)
    // with its PID before loading it, so nothing is allocated after fork.
    let mut program = seccomp_program();
    let prog_ptr = program.as_mut_ptr() as usize;
    let prog_len = program.len();
    let limits = spec.limits;

    let mut cmd = Command::new(&exe);
    cmd.args(&spec.args).env_clear().current_dir("/");
    unsafe {
        cmd.pre_exec(move || {
            let mem = limits.memory_bytes as u64;
            set_limit(libc::RLIMIT_AS, mem, mem)?;
            set_limit(libc::RLIMIT_CPU, limits.cpu_seconds, limits.cpu_seconds + 1)?;
            let pid = libc::getpid() as u32;
            let filter = std::slice::from_raw_parts_mut(prog_ptr as *mut SockFilter, prog_len);
            for ins in filter.iter_mut() {
                if ins.code == JEQ_K && ins.k == PID_SLOT {
                    ins.k = pid;
                }
            }
            let fprog = SockFprog {
                len: prog_len as u16,
                filter: prog_ptr as *const SockFilter,
            };
            if libc::setsid() < 0
                || libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGKILL) != 0
                || libc::prctl(libc::PR_SET_NO_NEW_PRIVS, 1, 0, 0, 0) != 0
                || libc::syscall(SYS_LANDLOCK_RESTRICT_SELF, rfd, 0u32) != 0
                || libc::prctl(libc::PR_SET_SECCOMP, 2, &fprog as *const SockFprog) != 0
            {
                return Err(io::Error::last_os_error());
            }
            Ok(())
        });
    }
    cmd.stdout(Stdio::piped()).stderr(Stdio::null());
    match spec.input {
        Some(f) => cmd.stdin(Stdio::from(f.try_clone()?)),
        None => cmd.stdin(Stdio::null()),
    };
    let mut child = cmd.spawn()?;
    drop(ruleset);
    drop(program);
    let child_pid = child.id();

    let overflow = Arc::new(AtomicBool::new(false));
    let ov = overflow.clone();
    let cap = spec.max_output;
    let mut out = child.stdout.take().expect("stdout is piped");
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
        let code = match (status.code(), status.signal()) {
            (Some(c), _) => c as u32,
            (None, Some(s)) => 128 + s as u32,
            (None, None) => 255,
        };
        Outcome::Exited { code, stdout }
    };
    Ok(Run {
        outcome,
        child_pid,
        elapsed: started.elapsed(),
    })
}
