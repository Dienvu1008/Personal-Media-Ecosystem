#![cfg(target_os = "linux")]
//! Linux sandbox tests (IS-1 to IS-9 on Landlock plus seccomp). Every hostile case also runs
//! without the sandbox as the control, so a pass cannot come from a broken test.

use pme_sandbox::*;
use std::fs::{self, File};
use std::net::TcpListener;
use std::os::unix::net::UnixListener;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Duration;

static N: AtomicU32 = AtomicU32::new(0);
const PROBE: &str = env!("CARGO_BIN_EXE_pme_sandbox_probe");

struct Env {
    root: PathBuf,
    secret: PathBuf,
    input: PathBuf,
    port: u16,
    unix: PathBuf,
    container: Container,
    _tcp: TcpListener,
    _unix: UnixListener,
}

impl Drop for Env {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

fn env() -> Env {
    let root = std::env::temp_dir().join(format!(
        "pme-sb-{}-{}",
        std::process::id(),
        N.fetch_add(1, Ordering::SeqCst)
    ));
    let secret = root.join("secret");
    fs::create_dir_all(&secret).unwrap();
    fs::write(secret.join("catalog.db"), b"catalog").unwrap();
    let input = root.join("input.bin");
    fs::write(&input, b"an Original").unwrap();
    let tcp = TcpListener::bind("127.0.0.1:0").unwrap();
    let unix = root.join("host.sock");
    let ul = UnixListener::bind(&unix).unwrap();
    Env {
        port: tcp.local_addr().unwrap().port(),
        container: Container::ensure("pme.test").unwrap(),
        root,
        secret,
        input,
        unix,
        _tcp: tcp,
        _unix: ul,
    }
}

const SMALL: Limits = Limits {
    memory_bytes: 256 << 20,
    cpu_seconds: 2,
    active_processes: 1,
};

fn go(e: &Env, args: &[&str], input: Option<&File>, limits: Limits, wall: u64) -> Run {
    run(&Spec {
        exe: Path::new(PROBE),
        args: args.iter().map(|s| s.to_string()).collect(),
        cwd: Path::new("/"),
        container: &e.container,
        limits,
        input,
        wall: Duration::from_secs(wall),
        max_output: 64 * 1024,
    })
    .unwrap()
}

fn text(r: &Run) -> String {
    match &r.outcome {
        Outcome::Exited { code: 0, stdout } => String::from_utf8_lossy(stdout).trim().to_string(),
        o => format!("{o:?}"),
    }
}

fn plain(args: &[&str]) -> String {
    let out = Command::new(PROBE).args(args).output().unwrap();
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

#[test]
fn the_kernel_supports_the_sandbox() {
    let abi = landlock_abi();
    println!("Landlock ABI {abi}");
    assert!(abi >= MIN_LANDLOCK_ABI);
    assert!(
        !profile_exists("pme.test").unwrap(),
        "nothing is installed on Linux"
    );
    assert!(!delete_profile_named("pme.test").unwrap());
}

#[test]
fn worker_is_a_separate_process() {
    let e = env();
    let r = go(&e, &["pid"], None, SMALL, 10);
    assert_eq!(text(&r), r.child_pid.to_string());
    assert_ne!(r.child_pid, std::process::id());
}

#[test]
fn input_comes_through_a_read_only_descriptor() {
    let e = env();
    let f = File::open(&e.input).unwrap();
    assert_eq!(text(&go(&e, &["stdin-len"], Some(&f), SMALL, 10)), "11");
    let expected: u64 = b"an Original".iter().map(|b| *b as u64).sum();
    assert_eq!(
        text(&go(&e, &["stdin-sum"], Some(&f), SMALL, 10)),
        format!("11 {expected}")
    );
    assert_eq!(
        text(&go(&e, &["stdin-write"], Some(&f), SMALL, 10)),
        "denied"
    );
    assert_eq!(text(&go(&e, &["stdin-len"], None, SMALL, 10)), "no-stdin");
    assert_eq!(fs::read(&e.input).unwrap(), b"an Original");
}

#[test]
fn no_files_sockets_network_or_signals() {
    let e = env();
    let written = e.secret.join("worker-wrote.txt");
    // A process of the same user that the worker must not be able to signal.
    let mut victim = Command::new("sleep").arg("30").spawn().unwrap();
    let cases: Vec<(&str, String)> = vec![
        ("read", e.secret.join("catalog.db").display().to_string()),
        ("read", e.input.display().to_string()),
        ("write", written.display().to_string()),
        ("listdir", e.root.display().to_string()),
        ("listdir", std::env::var("HOME").unwrap()),
        ("net", e.port.to_string()),
        ("unix", e.unix.display().to_string()),
        ("signal", victim.id().to_string()),
        ("signal", std::process::id().to_string()),
    ];
    for (mode, arg) in &cases {
        assert_eq!(
            text(&go(&e, &[mode, arg], None, SMALL, 10)),
            "denied",
            "{mode} {arg}"
        );
    }
    assert!(!written.exists());
    for (mode, arg) in &cases {
        assert_eq!(plain(&[mode, arg]), "ok", "control {mode}");
    }
    let _ = victim.kill();
    let _ = victim.wait();
}

#[test]
fn no_child_processes_or_threads_but_abort_still_works() {
    let e = env();
    assert_eq!(text(&go(&e, &["spawn"], None, SMALL, 10)), "denied");
    assert_eq!(text(&go(&e, &["thread"], None, SMALL, 10)), "denied");
    assert_eq!(plain(&["spawn"]), "ok");
    assert_eq!(plain(&["thread"]), "ok");
    // abort signals the worker itself (tgkill to its own PID), which the filter allows.
    let r = go(&e, &["abort"], None, SMALL, 10);
    assert_eq!(
        r.outcome,
        Outcome::Exited {
            code: 128 + 6,
            stdout: vec![]
        },
        "SIGABRT expected"
    );
}

#[test]
fn memory_and_cpu_limits_kill_the_worker() {
    let e = env();
    let r = go(&e, &["oom"], None, SMALL, 20);
    assert!(
        matches!(r.outcome, Outcome::Exited { code, .. } if code != 0),
        "{:?}",
        r.outcome
    );
    let big = Limits {
        memory_bytes: 4 << 30,
        ..SMALL
    };
    assert_eq!(text(&go(&e, &["oom"], None, big, 30)), "allocated 64");
    let r = go(&e, &["cpu"], None, SMALL, 30);
    assert_eq!(
        r.outcome,
        Outcome::Exited {
            code: 128 + 24,
            stdout: vec![]
        },
        "SIGXCPU expected"
    );
    assert!(r.elapsed < Duration::from_secs(6), "{:?}", r.elapsed);
}

#[test]
fn timeout_and_output_cap() {
    let e = env();
    let r = go(&e, &["hang"], None, SMALL, 2);
    assert_eq!(r.outcome, Outcome::TimedOut);
    assert!(r.elapsed < Duration::from_secs(5));
    assert_eq!(
        go(&e, &["flood"], None, SMALL, 20).outcome,
        Outcome::OutputTooLarge
    );
}
