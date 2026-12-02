//! The sandboxed metadata worker (decision H12). It runs inside an AppContainer with no
//! capabilities. Its only input is the read-only file handle it inherited as standard input, and its
//! only output is one protocol line on standard output. It is the only caller of `pme_mp4`.
//!
//! Exit codes: 0 metadata written; 3 the reader rejected the input; 4 no usable input handle;
//! 64 unknown mode.

#[cfg(windows)]
fn main() {
    use pme_import::protocol::{WorkerMeta, format_line};
    use std::fs::File;
    use std::io::Write;
    use std::os::windows::io::AsHandle;

    let mode = std::env::args().nth(1).unwrap_or_default();
    if mode != "mp4" {
        std::process::exit(64);
    }
    let Some(mut input) = std::io::stdin()
        .as_handle()
        .try_clone_to_owned()
        .ok()
        .map(File::from)
    else {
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

#[cfg(not(windows))]
fn main() {}
