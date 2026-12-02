#![cfg(windows)]
//! IS-1..IS-8 tests. Each hostile behavior is run twice: sandboxed (Job Object + AppContainer) and
//! as an unsandboxed/unlimited control, so a passing sandboxed result cannot come from a broken test.
use pme_isolation::*;
use std::fs;
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

struct Env {
    root: PathBuf,
    exe: PathBuf,
    source: PathBuf,
    work: PathBuf,
    secret: PathBuf,
    input: PathBuf,
    container: Container,
    listener: TcpListener,
}

impl Drop for Env {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

fn icacls(dir: &Path, sid: &str, perm: &str) {
    let out = Command::new("icacls")
        .args([
            dir.to_str().unwrap(),
            "/grant",
            &format!("*{sid}:(OI)(CI)({perm})"),
        ])
        .output()
        .unwrap();
    assert!(out.status.success(), "icacls failed");
}

fn env(label: &str) -> Env {
    let root = PathBuf::from(std::env::var("LOCALAPPDATA").unwrap())
        .join("pme-isolation")
        .join(format!("{label}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    let (tool, source, work, secret) = (
        root.join("tool"),
        root.join("source"),
        root.join("work"),
        root.join("secret"),
    );
    for d in [&tool, &source, &work, &secret.join("store")] {
        fs::create_dir_all(d).unwrap();
    }
    let input = source.join("photo.bin");
    fs::write(&input, b"\xFF\xD8\xFF\xE0 pretend-jpeg").unwrap();
    fs::write(secret.join("catalog.db"), b"catalog").unwrap();
    fs::write(secret.join("store").join("obj.bin"), b"an Original").unwrap();
    let exe = tool.join("pme_worker.exe");
    fs::copy(env!("CARGO_BIN_EXE_pme_worker"), &exe).unwrap();
    let container = Container::create(&format!("pme.iso.{label}.{}", std::process::id())).unwrap();
    icacls(&tool, &container.sid_string, "RX");
    icacls(&source, &container.sid_string, "R"); // read-only: the source folder
    icacls(&work, &container.sid_string, "M"); // private working directory
    Env {
        root,
        exe,
        source,
        work,
        secret,
        input,
        container,
        listener: TcpListener::bind("127.0.0.1:0").unwrap(),
    }
}

const LIMITS: Limits = Limits {
    memory_bytes: 256 * 1024 * 1024,
    cpu_seconds: 2,
    active_processes: 1,
};

fn go(e: &Env, args: &[&str], sandbox: bool, limits: Option<Limits>, wall: u64) -> Run {
    let spec = Spec {
        exe: &e.exe,
        args: args.iter().map(|s| s.to_string()).collect(),
        cwd: &e.work,
        container: sandbox.then_some(&e.container),
        limits,
        wall: Duration::from_secs(wall),
        max_output: 64 * 1024,
    };
    run(&spec).expect("launch")
}

fn attack(e: &Env, sandbox: bool) -> u64 {
    let port = e.listener.local_addr().unwrap().port().to_string();
    let r = go(
        e,
        &[
            "attack",
            e.input.to_str().unwrap(),
            e.source.to_str().unwrap(),
            e.secret.to_str().unwrap(),
            &port,
        ],
        sandbox,
        sandbox.then_some(LIMITS),
        20,
    );
    match r.outcome {
        Outcome::Parsed { size, .. } => size,
        o => panic!("attack worker did not report: {o:?}"),
    }
}

#[test]
fn is1_worker_is_a_separate_process() {
    let e = env("is1");
    let r = go(&e, &["pid"], true, Some(LIMITS), 10);
    let Outcome::Parsed { size, .. } = r.outcome else {
        panic!("{:?}", r.outcome)
    };
    assert_eq!(size as u32, r.child_pid, "worker reports its own pid");
    assert_ne!(r.child_pid, std::process::id());
}

#[test]
fn is2_worker_cannot_reach_catalog_or_store() {
    let sb = attack(&env("is2a"), true);
    let ctl = attack(&env("is2b"), false);
    println!("IS-2 sandboxed bits={sb} control bits={ctl}");
    // 2 read catalog, 4 read store object, 8 write into store
    assert_eq!(sb & (2 | 4 | 8), 0, "sandbox leaked: bits={sb}");
    assert_eq!(
        ctl & (2 | 4 | 8),
        2 | 4 | 8,
        "control must be able to: bits={ctl}"
    );
}

#[test]
fn is3_input_is_readable_but_not_writable_and_work_dir_is_private() {
    let sb = attack(&env("is3a"), true);
    assert_eq!(sb & 1, 1, "legitimate input must be readable: bits={sb}");
    assert_eq!(sb & 16, 0, "input must not be writable: bits={sb}");
    assert_eq!(
        sb & 512,
        512,
        "private work dir must be writable: bits={sb}"
    );
    assert_eq!(sb & 256, 0, "no network: bits={sb}");
    let ctl = attack(&env("is3b"), false);
    assert_eq!(
        ctl & (16 | 256),
        16 | 256,
        "control must be able to: bits={ctl}"
    );
}

#[test]
fn is4_memory_and_cpu_limits_kill_the_worker() {
    let e = env("is4");
    let limited = go(&e, &["oom"], true, Some(LIMITS), 20);
    assert!(
        matches!(limited.outcome, Outcome::Crashed(_)),
        "{:?}",
        limited.outcome
    );
    // Control: same worker, no limits, allocates the full 1 GiB.
    let free = go(&e, &["oom"], true, None, 30);
    assert!(
        matches!(free.outcome, Outcome::Parsed { .. }),
        "{:?}",
        free.outcome
    );

    let cpu = go(&e, &["cpu"], true, Some(LIMITS), 30);
    assert!(
        matches!(cpu.outcome, Outcome::Crashed(_)),
        "{:?}",
        cpu.outcome
    );
    assert!(
        cpu.elapsed < Duration::from_secs(15),
        "cpu limit too slow: {:?}",
        cpu.elapsed
    );
    println!("IS-4 cpu kill after {:?}", cpu.elapsed);
}

#[test]
fn is5_timeout_and_no_child_process() {
    let e = env("is5");
    let hang = go(&e, &["hang"], true, Some(LIMITS), 2);
    assert_eq!(hang.outcome, Outcome::TimedOut);
    assert!(hang.elapsed < Duration::from_secs(8), "{:?}", hang.elapsed);

    let spawned = |r: Run| matches!(r.outcome, Outcome::Parsed { size: 1, .. });
    let sb = go(&e, &["spawn"], true, Some(LIMITS), 10);
    let ctl = go(&e, &["spawn"], false, None, 10);
    println!("IS-5 sandboxed spawn outcome {:?}", sb.outcome);
    assert!(!spawned(sb), "child process was created inside the job");
    assert!(spawned(ctl), "control should be able to spawn");
}

#[test]
fn is6_output_is_bounded_and_validated() {
    let e = env("is6");
    assert_eq!(
        go(&e, &["flood"], true, Some(LIMITS), 20).outcome,
        Outcome::OutputTooLarge
    );
    assert!(matches!(
        go(&e, &["garbage"], true, Some(LIMITS), 10).outcome,
        Outcome::InvalidOutput(_)
    ));
    assert!(matches!(
        go(&e, &["extra"], true, Some(LIMITS), 10).outcome,
        Outcome::InvalidOutput(_)
    ));
    let ok = go(
        &e,
        &["ok", e.input.to_str().unwrap()],
        true,
        Some(LIMITS),
        10,
    );
    assert!(
        matches!(ok.outcome, Outcome::Parsed { .. }),
        "{:?}",
        ok.outcome
    );
}

#[test]
fn is7_failures_become_unparseable_and_never_lose_files() {
    let e = env("is7");
    let store = e.root.join("secret").join("store");
    let plan = [
        ("a.bin", "ok"),
        ("b.bin", "crash"),
        ("c.bin", "hang"),
        ("d.bin", "garbage"),
        ("e.bin", "ok"),
    ];
    let mut parsed = 0;
    let mut unparseable = Vec::new();
    for (name, mode) in plan {
        let p = e.source.join(name);
        fs::write(&p, format!("content of {name}")).unwrap();
        // Host policy: the byte copy (Original) happens before and independent of parsing.
        fs::copy(&p, store.join(name)).unwrap();
        let r = go(&e, &[mode, p.to_str().unwrap()], true, Some(LIMITS), 2);
        match r.outcome.unparseable_reason() {
            None => parsed += 1,
            Some(reason) => unparseable.push((name, reason)),
        }
    }
    println!("IS-7 unparseable: {unparseable:?}");
    assert_eq!(parsed, 2);
    assert_eq!(unparseable.len(), 3);
    for (name, _) in plan {
        let src = fs::read(e.source.join(name)).unwrap();
        assert_eq!(
            src,
            format!("content of {name}").into_bytes(),
            "source changed"
        );
        assert_eq!(fs::read(store.join(name)).unwrap(), src, "Original lost");
    }
}

#[test]
fn is8_worker_cannot_modify_the_source_folder() {
    let e = env("is8a");
    let before = fs::read(&e.input).unwrap();
    let sb = attack(&e, true);
    assert_eq!(
        sb & (16 | 32 | 64 | 128),
        0,
        "sandbox modified source: bits={sb}"
    );
    assert_eq!(fs::read(&e.input).unwrap(), before, "source bytes changed");
    assert!(!e.source.join("new.bin").exists() && !e.source.join("renamed.bin").exists());

    let c = env("is8b");
    let ctl = attack(&c, false);
    assert_eq!(
        ctl & (32 | 64),
        32 | 64,
        "control must be able to: bits={ctl}"
    );
}

fn mp4_bytes(timescale: u32, duration: u32) -> Vec<u8> {
    let mut mvhd = vec![0u8; 100];
    mvhd[12..16].copy_from_slice(&timescale.to_be_bytes());
    mvhd[16..20].copy_from_slice(&duration.to_be_bytes());
    let mut moov = ((mvhd.len() + 8 + 8) as u32).to_be_bytes().to_vec();
    moov.extend_from_slice(b"moov");
    moov.extend_from_slice(&((mvhd.len() + 8) as u32).to_be_bytes());
    moov.extend_from_slice(b"mvhd");
    moov.extend_from_slice(&mvhd);
    let mut f = vec![0, 0, 0, 16];
    f.extend_from_slice(b"ftypisom\0\0\0\0");
    f.extend_from_slice(&moov);
    f
}

#[test]
fn b1_mp4_reader_runs_inside_the_isolated_worker() {
    let e = env("b1");
    let good = e.source.join("clip.mp4");
    fs::write(&good, mp4_bytes(1000, 4000)).unwrap();
    let r = go(&e, &["mp4", good.to_str().unwrap()], true, Some(LIMITS), 10);
    assert_eq!(
        r.outcome,
        Outcome::Parsed {
            size: 4000,
            magic: "w0h0c0".into()
        }
    );
    // Hostile: a moov that claims 4 GB inside a 100-byte file. Rejected, no allocation, no crash.
    let mut bad = mp4_bytes(1000, 4000);
    bad[16..20].copy_from_slice(&0xFFFF_FFF0u32.to_be_bytes());
    let badp = e.source.join("bad.mp4");
    fs::write(&badp, bad).unwrap();
    let r = go(&e, &["mp4", badp.to_str().unwrap()], true, Some(LIMITS), 10);
    assert_eq!(
        r.outcome,
        Outcome::Crashed(3),
        "rejected with the reader's error exit code"
    );
    assert!(r.outcome.unparseable_reason().is_some());
}
