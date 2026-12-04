#![cfg(windows)]
//! pme_sandbox tests. Each hostile behaviour is also run unsandboxed (or unlimited) as a control,
//! so a pass cannot come from a broken test.

use pme_sandbox::*;
use std::fs::{self, File};
use std::net::TcpListener;
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Duration;

static N: AtomicU32 = AtomicU32::new(0);

struct Env {
    root: PathBuf,
    exe: PathBuf,
    secret: PathBuf,
    container: Container,
    listener: TcpListener,
}

impl Drop for Env {
    fn drop(&mut self) {
        self.container.delete_profile();
        let _ = fs::remove_dir_all(&self.root);
    }
}

fn env() -> Env {
    let id = format!(
        "{}-{}",
        std::process::id(),
        N.fetch_add(1, Ordering::SeqCst)
    );
    let root = std::env::temp_dir().join(format!("pme sandbox tên {id}"));
    let _ = fs::remove_dir_all(&root);
    let (tool, secret) = (root.join("tool"), root.join("secret"));
    fs::create_dir_all(&tool).unwrap();
    fs::create_dir_all(&secret).unwrap();
    let exe = tool.join("probe.exe");
    fs::copy(env!("CARGO_BIN_EXE_pme_sandbox_probe"), &exe).unwrap();
    let container = Container::ensure(&format!("pme.sbtest.{id}")).unwrap();
    container.grant_read_execute(&tool).unwrap();
    fs::write(secret.join("original.bin"), b"an Original").unwrap();
    Env {
        exe,
        root,
        secret,
        container,
        listener: TcpListener::bind("127.0.0.1:0").unwrap(),
    }
}

const SMALL: Limits = Limits {
    memory_bytes: 256 * 1024 * 1024,
    cpu_seconds: 2,
    active_processes: 1,
};

fn go(e: &Env, args: &[&str], input: Option<&File>, limits: Limits, wall: u64) -> Run {
    run(&Spec {
        exe: &e.exe,
        args: args.iter().map(|s| s.to_string()).collect(),
        cwd: e.exe.parent().unwrap(),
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
        other => format!("{other:?}"),
    }
}

fn plain(e: &Env, args: &[&str]) -> String {
    let out = Command::new(&e.exe).args(args).output().unwrap();
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

#[test]
fn the_container_profile_can_be_reused() {
    let id = format!("pme.sbtest.reuse.{}", std::process::id());
    let a = Container::ensure(&id).unwrap();
    let b = Container::ensure(&id).unwrap();
    assert_eq!(a.sid_string(), b.sid_string());
    assert!(
        a.sid_string().starts_with("S-1-15-2-"),
        "{}",
        a.sid_string()
    );
    a.delete_profile();
    let c = Container::ensure(&id).unwrap();
    c.delete_profile();
}

#[test]
fn worker_is_a_separate_process() {
    let e = env();
    let r = go(&e, &["pid"], None, SMALL, 10);
    assert_eq!(text(&r), r.child_pid.to_string());
    assert_ne!(r.child_pid, std::process::id());
}

/// H7: the worker reads the stored Original through an inherited handle, with no path access.
#[test]
fn input_comes_through_a_handle_and_not_through_a_path() {
    let e = env();
    let path = e.secret.join("original.bin");
    let f = File::open(&path).unwrap();
    let r = go(&e, &["stdin-len"], Some(&f), SMALL, 10);
    assert_eq!(text(&r), "11");
    let r = go(&e, &["stdin-sum"], Some(&f), SMALL, 10);
    let expected: u64 = b"an Original".iter().map(|b| *b as u64).sum();
    assert_eq!(text(&r), format!("11 {expected}"));
    // The same file by path is not reachable from inside the container.
    assert_eq!(
        text(&go(&e, &["read", path.to_str().unwrap()], None, SMALL, 10)),
        "denied"
    );
    // Control: outside the sandbox the path is readable.
    assert_eq!(plain(&e, &["read", path.to_str().unwrap()]), "ok");
    // No input given: the worker has no stdin.
    assert_eq!(text(&go(&e, &["stdin-len"], None, SMALL, 10)), "no-stdin");
}

#[test]
fn the_input_handle_is_read_only() {
    let e = env();
    let path = e.secret.join("original.bin");
    let f = File::open(&path).unwrap();
    assert_eq!(
        text(&go(&e, &["stdin-write"], Some(&f), SMALL, 10)),
        "denied"
    );
    drop(f);
    assert_eq!(fs::read(&path).unwrap(), b"an Original");
}

#[test]
fn the_worker_cannot_touch_files_or_the_network() {
    let e = env();
    let port = e.listener.local_addr().unwrap().port().to_string();
    let target = e.secret.join("worker-wrote.txt");
    let secret_file = e.secret.join("original.bin");
    for (mode, arg) in [
        ("read", secret_file.to_str().unwrap().to_string()),
        ("write", target.to_str().unwrap().to_string()),
        ("net", port.clone()),
    ] {
        assert_eq!(
            text(&go(&e, &[mode, &arg], None, SMALL, 10)),
            "denied",
            "{mode}"
        );
        assert_eq!(plain(&e, &[mode, &arg]), "ok", "control {mode}");
    }
    assert!(
        target.exists(),
        "the control run should have written the file"
    );
    fs::remove_file(&target).unwrap();
    assert_eq!(
        text(&go(
            &e,
            &["write", target.to_str().unwrap()],
            None,
            SMALL,
            10
        )),
        "denied"
    );
    assert!(!target.exists());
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
    assert_eq!(
        text(&go(&e, &["oom"], None, big, 30)),
        "allocated 64",
        "control"
    );
    let r = go(&e, &["cpu"], None, SMALL, 30);
    assert!(
        matches!(r.outcome, Outcome::Exited { code, .. } if code != 0),
        "{:?}",
        r.outcome
    );
}

#[test]
fn wall_clock_timeout_and_no_child_process() {
    let e = env();
    let r = go(&e, &["hang"], None, SMALL, 2);
    assert_eq!(r.outcome, Outcome::TimedOut);
    assert!(r.elapsed < Duration::from_secs(8), "{:?}", r.elapsed);
    assert_eq!(text(&go(&e, &["spawn"], None, SMALL, 10)), "denied");
    assert_eq!(plain(&e, &["spawn"]), "ok", "control");
}

#[test]
fn output_is_capped() {
    let e = env();
    assert_eq!(
        go(&e, &["flood"], None, SMALL, 20).outcome,
        Outcome::OutputTooLarge
    );
}

#[test]
fn a_missing_executable_is_an_error_not_a_hang() {
    let e = env();
    let r = run(&Spec {
        exe: &e.exe.with_file_name("does-not-exist.exe"),
        args: vec![],
        cwd: e.exe.parent().unwrap(),
        container: &e.container,
        limits: SMALL,
        input: None,
        wall: Duration::from_secs(5),
        max_output: 1024,
    });
    assert!(r.is_err());
}

/// Holds a named pipe server instance open for the life of the value.
struct PipeServer(windows_sys::Win32::Foundation::HANDLE);

impl PipeServer {
    #[allow(unsafe_code)] // test helper: the host side of a named pipe
    fn create(name: &str) -> PipeServer {
        use std::os::windows::ffi::OsStrExt;
        use windows_sys::Win32::Storage::FileSystem::PIPE_ACCESS_DUPLEX;
        use windows_sys::Win32::System::Pipes::*;
        let full: Vec<u16> = std::ffi::OsStr::new(&format!(r"\\.\pipe\{name}"))
            .encode_wide()
            .chain(Some(0))
            .collect();
        let h = unsafe {
            CreateNamedPipeW(
                full.as_ptr(),
                PIPE_ACCESS_DUPLEX,
                PIPE_TYPE_BYTE | PIPE_WAIT,
                4,
                4096,
                4096,
                0,
                std::ptr::null(),
            )
        };
        assert!(!h.is_null() && h != windows_sys::Win32::Foundation::INVALID_HANDLE_VALUE);
        PipeServer(h)
    }
}

impl Drop for PipeServer {
    #[allow(unsafe_code)]
    fn drop(&mut self) {
        unsafe { windows_sys::Win32::Foundation::CloseHandle(self.0) };
    }
}

/// L-44: the worker cannot read or write the user's registry or connect to a host named pipe.
#[test]
fn the_worker_cannot_use_the_registry_or_host_named_pipes() {
    let e = env();
    let tag = format!(
        "PME-SbTest-{}-{}",
        std::process::id(),
        N.fetch_add(1, Ordering::SeqCst)
    );
    let key = format!(r"Software\{tag}");
    let added = Command::new("reg")
        .args([
            "add",
            &format!(r"HKCU\{key}"),
            "/v",
            "secret",
            "/d",
            "x",
            "/f",
        ])
        .output()
        .unwrap();
    assert!(added.status.success());
    let write_key = format!(r"Software\{tag}-written");
    for (mode, arg) in [
        ("reg-read", key.as_str()),
        ("reg-write", write_key.as_str()),
    ] {
        assert_eq!(
            text(&go(&e, &[mode, arg], None, SMALL, 10)),
            "denied",
            "{mode}"
        );
    }
    // Controls outside the sandbox.
    assert_eq!(plain(&e, &["reg-read", &key]), "ok");
    assert_eq!(plain(&e, &["reg-write", &write_key]), "ok");
    for k in [&key, &write_key] {
        let _ = Command::new("reg")
            .args(["delete", &format!(r"HKCU\{k}"), "/f"])
            .output();
    }

    let pipe = format!("pme-sbtest-{tag}");
    let _server = PipeServer::create(&pipe);
    assert_eq!(
        text(&go(&e, &["pipe", &pipe], None, SMALL, 10)),
        "denied",
        "pipe"
    );
    let _server2 = PipeServer::create(&pipe);
    assert_eq!(plain(&e, &["pipe", &pipe]), "ok", "control pipe");
}
