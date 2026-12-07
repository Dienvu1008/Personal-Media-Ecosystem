//! The sandboxed metadata worker (decision H12). It runs inside the platform sandbox (an
//! AppContainer on Windows, Landlock plus seccomp on Linux). Its only input is the read-only file
//! it inherited as standard input, and its only output is one protocol line on standard output.
//! It is the only caller of `pme_mp4`.
//!
//! Exit codes: 0 metadata written; 3 the reader rejected the input; 4 no usable input; 64 unknown
//! mode.

#[cfg(any(windows, target_os = "linux"))]
fn main() {
    use pme_import::protocol::{WorkerMeta, format_line};
    use std::io::Write;

    let mode = std::env::args().nth(1).unwrap_or_default();
    if mode != "mp4" {
        std::process::exit(64);
    }
    let Some(mut input) = stdin_file() else {
        std::process::exit(4);
    };
    match pme_mp4::read_from(&mut input) {
        Ok(info) => {
            let line = format_line(&WorkerMeta {
                duration_ms: info.duration_ms,
                width: (info.width > 0).then_some(info.width),
                height: (info.height > 0).then_some(info.height),
                creation_unix: info.creation_unix,
            });
            let _ = std::io::stdout().write_all(line.as_bytes());
        }
        Err(_) => std::process::exit(3),
    }
}

/// Standard input as a seekable file (a copy of the inherited handle or descriptor).
#[cfg(windows)]
fn stdin_file() -> Option<std::fs::File> {
    use std::os::windows::io::AsHandle;
    std::io::stdin()
        .as_handle()
        .try_clone_to_owned()
        .ok()
        .map(std::fs::File::from)
}

#[cfg(target_os = "linux")]
fn stdin_file() -> Option<std::fs::File> {
    use std::os::fd::AsFd;
    std::io::stdin()
        .as_fd()
        .try_clone_to_owned()
        .ok()
        .map(std::fs::File::from)
}

#[cfg(not(any(windows, target_os = "linux")))]
fn main() {}
