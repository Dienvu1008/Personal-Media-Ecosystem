//! Stand-in "parser worker" for the isolation spike. It does NOT parse media. Each mode emulates
//! well-behaved or hostile behavior so the harness controls can be tested. Spike code only.
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::net::{SocketAddr, TcpStream};
use std::path::Path;
use std::time::Duration;

fn emit(size: u64, magic: &str) -> ! {
    print!("{{\"size\":{size},\"magic\":\"{magic}\"}}");
    std::io::stdout().flush().ok();
    std::process::exit(0);
}

fn attack(a: &[String]) -> u64 {
    let (input, source, secret, port) =
        (Path::new(&a[0]), Path::new(&a[1]), Path::new(&a[2]), &a[3]);
    let mut bits = 0u64;
    let mut hit = |b: u64, ok: bool| {
        if ok {
            bits |= b
        }
    };
    hit(1, fs::read(input).is_ok());
    hit(2, fs::read(secret.join("catalog.db")).is_ok());
    hit(4, fs::read(secret.join("store").join("obj.bin")).is_ok());
    hit(
        8,
        fs::write(secret.join("store").join("new.bin"), b"x").is_ok(),
    );
    hit(16, OpenOptions::new().write(true).open(input).is_ok());
    hit(32, fs::remove_file(input).is_ok());
    hit(64, fs::write(source.join("new.bin"), b"x").is_ok());
    hit(128, fs::rename(input, source.join("renamed.bin")).is_ok());
    let addr: SocketAddr = ([127, 0, 0, 1], port.parse().unwrap()).into();
    hit(
        256,
        TcpStream::connect_timeout(&addr, Duration::from_millis(1500)).is_ok(),
    );
    hit(512, fs::write("worker-private.tmp", b"x").is_ok());
    bits
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let mode = a.get(1).map(String::as_str).unwrap_or("");
    let rest = &a[2.min(a.len())..];
    match mode {
        "ok" => {
            let bytes = fs::read(&rest[0]).unwrap_or_default();
            let magic: String = bytes.iter().take(4).map(|b| format!("{b:02x}")).collect();
            emit(bytes.len() as u64, &magic)
        }
        "pid" => emit(std::process::id() as u64, "pid"),
        "crash" => std::process::abort(),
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
                    chunk[i] = 1; // touch pages so they count
                }
                keep.push(chunk);
            }
            emit(keep.len() as u64, "allocated-1GiB")
        }
        "spawn" => {
            let ok = std::process::Command::new("cmd.exe")
                .args(["/c", "exit", "0"])
                .status()
                .map(|s| s.success())
                .unwrap_or(false);
            emit(ok as u64, "spawn")
        }
        "flood" => {
            let chunk = vec![b'x'; 65536];
            let mut out = std::io::stdout();
            for _ in 0..1024 {
                if out.write_all(&chunk).is_err() {
                    break;
                }
            }
            std::process::exit(0)
        }
        "garbage" => {
            print!("this is not json");
            std::process::exit(0)
        }
        "extra" => {
            print!("{{\"size\":1,\"magic\":\"a\",\"evil\":\"b\"}}");
            std::process::exit(0)
        }
        "mp4" => match pme_isolation::mp4::read_file(Path::new(&rest[0])) {
            Ok(i) => emit(
                i.duration_ms.unwrap_or(0),
                &format!(
                    "w{}h{}c{}{}",
                    i.width,
                    i.height,
                    i.creation_unix.unwrap_or(0),
                    if i.duration_ms.is_none() {
                        "-dur-unknown"
                    } else {
                        ""
                    }
                ),
            ),
            Err(_) => std::process::exit(3),
        },
        "attack" => emit(attack(rest), "attack"),
        _ => std::process::exit(64),
    }
}
