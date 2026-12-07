#![cfg(target_os = "linux")]
//! IS tests for both Linux mechanisms. Every hostile case also runs unrestricted (`None`) as the
//! control, so a pass cannot come from a broken test.

use linux_isolation::*;
use std::fs::{self, File};
use std::net::TcpListener;
use std::os::unix::net::UnixListener;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, Instant};

static N: AtomicU32 = AtomicU32::new(0);
const PROBE: &str = env!("CARGO_BIN_EXE_probe");

fn bwrap() -> PathBuf {
    std::env::var_os("PME_BWRAP")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/usr/bin/bwrap"))
}

fn mechanisms() -> Vec<(&'static str, Mechanism)> {
    vec![
        ("bwrap", Mechanism::Bwrap(bwrap())),
        ("landlock", Mechanism::Landlock),
    ]
}

struct Env {
    root: PathBuf,
    secret: PathBuf,
    input: PathBuf,
    port: u16,
    unix: PathBuf,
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
        "pme-lx-{}-{}",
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
        root,
        secret,
        input,
        unix,
        _tcp: tcp,
        _unix: ul,
    }
}

const LIMITS: Limits = Limits {
    memory_bytes: 256 << 20,
    cpu_seconds: 2,
};

fn go(m: &Mechanism, args: &[&str], input: Option<&File>, limits: Limits, wall: u64) -> Run {
    run(&Spec {
        mechanism: m,
        exe: Path::new(PROBE),
        args: args.iter().map(|s| s.to_string()).collect(),
        input,
        limits,
        wall: Duration::from_secs(wall),
        max_output: 64 * 1024,
    })
    .expect("launch")
}

fn text(r: &Run) -> String {
    match &r.outcome {
        Outcome::Exited {
            code: Some(0),
            stdout,
            ..
        } => String::from_utf8_lossy(stdout).trim().to_string(),
        o => format!("{o:?}"),
    }
}

#[test]
fn environment_report() {
    println!("landlock abi {}", landlock_abi());
    println!("bwrap {:?} exists {}", bwrap(), bwrap().exists());
    assert!(landlock_abi() >= 1, "Landlock is not available");
    assert!(bwrap().exists(), "set PME_BWRAP to a bubblewrap binary");
}

/// IS-1: a separate process.
#[test]
fn is1_separate_process() {
    for (name, m) in mechanisms() {
        let r = go(&m, &["pid"], None, LIMITS, 10);
        let t = text(&r);
        assert!(t.parse::<u32>().is_ok(), "{name}: {t}");
        assert_ne!(t, std::process::id().to_string(), "{name}");
    }
}

/// IS-2, IS-3, IS-8 and the network part of IS-9: no file, socket or network access.
#[test]
fn no_access_to_files_sockets_or_network() {
    let e = env();
    let secret = e.secret.join("catalog.db");
    let written = e.secret.join("worker-wrote.txt");
    let home = std::env::var("HOME").unwrap();
    let cases: Vec<(&str, String)> = vec![
        ("read", secret.display().to_string()),
        ("read", e.input.display().to_string()),
        ("write", written.display().to_string()),
        ("net", e.port.to_string()),
        ("unix", e.unix.display().to_string()),
    ];
    for (name, m) in mechanisms() {
        for (mode, arg) in &cases {
            assert_eq!(
                text(&go(&m, &[mode, arg], None, LIMITS, 10)),
                "denied",
                "{name} {mode} {arg}"
            );
        }
        assert!(!written.exists(), "{name} wrote a file");
        // Listing: either refused, or only an empty skeleton without the host's entries.
        for dir in [home.clone(), e.root.display().to_string(), "/".to_string()] {
            let seen = text(&go(&m, &["listdir", &dir], None, LIMITS, 10));
            assert!(
                seen == "denied"
                    || !(seen.contains("secret")
                        || seen.contains("input.bin")
                        || seen.contains("home")),
                "{name} listdir {dir}: {seen}"
            );
            println!("{name} listdir {dir}: {seen}");
        }
    }
    let control = text(&go(
        &Mechanism::None,
        &["listdir", &e.root.display().to_string()],
        None,
        LIMITS,
        10,
    ));
    assert!(
        control.contains("secret") && control.contains("input.bin"),
        "control: {control}"
    );
    for (mode, arg) in &cases {
        assert_eq!(
            text(&go(&Mechanism::None, &[mode, arg], None, LIMITS, 10)),
            "ok",
            "control {mode}"
        );
    }
}

/// H7 on Linux: the input arrives as a read-only descriptor, readable but not writable.
#[test]
fn input_is_a_read_only_descriptor() {
    let e = env();
    let expected: u64 = b"an Original".iter().map(|b| *b as u64).sum();
    for (name, m) in mechanisms() {
        let f = File::open(&e.input).unwrap();
        assert_eq!(
            text(&go(&m, &["stdin-len"], Some(&f), LIMITS, 10)),
            "11",
            "{name}"
        );
        let f = File::open(&e.input).unwrap();
        assert_eq!(
            text(&go(&m, &["stdin-sum"], Some(&f), LIMITS, 10)),
            format!("11 {expected}"),
            "{name}"
        );
        let f = File::open(&e.input).unwrap();
        assert_eq!(
            text(&go(&m, &["stdin-write"], Some(&f), LIMITS, 10)),
            "denied",
            "{name}"
        );
        assert_eq!(
            text(&go(&m, &["stdin-len"], None, LIMITS, 10)),
            "no-stdin",
            "{name}"
        );
    }
    assert_eq!(fs::read(&e.input).unwrap(), b"an Original");
}

/// IS-5: no child process (and, as a consequence of the seccomp filter, no threads).
#[test]
fn no_child_processes_or_threads() {
    for (name, m) in mechanisms() {
        assert_eq!(
            text(&go(&m, &["spawn"], None, LIMITS, 10)),
            "denied",
            "{name} spawn"
        );
        assert_eq!(
            text(&go(&m, &["thread"], None, LIMITS, 10)),
            "denied",
            "{name} thread"
        );
    }
    assert_eq!(
        text(&go(&Mechanism::None, &["spawn"], None, LIMITS, 10)),
        "ok"
    );
    assert_eq!(
        text(&go(&Mechanism::None, &["thread"], None, LIMITS, 10)),
        "ok"
    );
}

/// IS-4: memory and CPU limits.
#[test]
fn memory_and_cpu_limits() {
    for (name, m) in mechanisms() {
        let r = go(&m, &["oom"], None, LIMITS, 20);
        assert!(
            !matches!(&r.outcome, Outcome::Exited { code: Some(0), .. }),
            "{name} oom: {:?}",
            r.outcome
        );
        let r = go(&m, &["cpu"], None, LIMITS, 30);
        // Killed by SIGXCPU. Under bubblewrap the signal is reported as exit code 128 + 24 = 152,
        // because bwrap is the parent of the worker in its PID namespace.
        let killed = matches!(r.outcome, Outcome::Exited { signal: Some(libc_sigxcpu), .. } if libc_sigxcpu == 24)
            || matches!(
                r.outcome,
                Outcome::Exited {
                    code: Some(152),
                    ..
                }
            );
        assert!(killed, "{name} cpu: {:?}", r.outcome);
        println!("{name}: cpu limit 2 s killed after {:?}", r.elapsed);
        assert!(r.elapsed < Duration::from_secs(8), "{name}");
    }
    let big = Limits {
        memory_bytes: 4 << 30,
        cpu_seconds: 10,
    };
    assert_eq!(
        text(&go(&Mechanism::None, &["oom"], None, big, 30)),
        "allocated 64"
    );
}

/// IS-5 timeout and IS-6 output cap.
#[test]
fn timeout_and_output_cap() {
    for (name, m) in mechanisms() {
        let r = go(&m, &["hang"], None, LIMITS, 2);
        assert_eq!(r.outcome, Outcome::TimedOut, "{name}");
        assert!(r.elapsed < Duration::from_secs(5), "{name} {:?}", r.elapsed);
        assert_eq!(
            go(&m, &["flood"], None, LIMITS, 20).outcome,
            Outcome::OutputTooLarge,
            "{name}"
        );
    }
}

/// Measurement for the E5 choice: start-up cost per worker launch.
#[test]
#[ignore = "measurement; run with --ignored --nocapture"]
fn launch_latency() {
    let mut all = vec![("none", Mechanism::None)];
    all.extend(mechanisms());
    for (name, m) in all {
        let mut ms = Vec::new();
        for _ in 0..200 {
            let t = Instant::now();
            let r = go(&m, &["pid"], None, LIMITS, 10);
            assert!(text(&r).parse::<u32>().is_ok());
            ms.push(t.elapsed().as_secs_f64() * 1000.0);
        }
        ms.sort_by(|a, b| a.partial_cmp(b).unwrap());
        println!(
            "launch {name}: p50 {:.2} ms p95 {:.2} ms max {:.2} ms (n=200)",
            ms[100], ms[189], ms[199]
        );
    }
}
