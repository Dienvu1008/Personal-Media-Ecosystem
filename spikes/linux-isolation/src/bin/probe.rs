//! Stand-in worker for the Linux isolation spike. It parses nothing; each mode tries one thing a
//! compromised parser might try and prints "ok" or "denied".
use std::fs::{self, File};
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::os::fd::AsFd;
use std::time::Duration;

fn yes(b: bool) {
    println!("{}", if b { "ok" } else { "denied" });
}

fn stdin_file() -> Option<File> {
    std::io::stdin()
        .as_fd()
        .try_clone_to_owned()
        .ok()
        .map(File::from)
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let mode = a.get(1).map(String::as_str).unwrap_or("");
    let arg = a.get(2).cloned().unwrap_or_default();
    match mode {
        "pid" => println!("{}", std::process::id()),
        "stdin-len" => match stdin_file().and_then(|f| f.metadata().ok()) {
            Some(m) if m.is_file() => println!("{}", m.len()),
            _ => println!("no-stdin"),
        },
        "stdin-sum" => {
            let mut b = Vec::new();
            match stdin_file().map(|mut f| f.read_to_end(&mut b)) {
                Some(Ok(n)) => println!("{n} {}", b.iter().map(|x| *x as u64).sum::<u64>()),
                _ => println!("no-stdin"),
            }
        }
        "stdin-write" => yes(stdin_file().is_some_and(|mut f| f.write_all(b"tamper").is_ok())),
        "read" => yes(fs::read(&arg).is_ok()),
        "write" => yes(fs::write(&arg, b"x").is_ok()),
        // Prints the names it can see, so a test can tell an empty mount skeleton from real content.
        "listdir" => match fs::read_dir(&arg) {
            Ok(rd) => {
                let mut n: Vec<String> = rd
                    .flatten()
                    .map(|e| e.file_name().to_string_lossy().to_string())
                    .collect();
                n.sort();
                println!("ok:{}", n.join(","));
            }
            Err(_) => println!("denied"),
        },
        "net" => {
            let addr: SocketAddr = ([127, 0, 0, 1], arg.parse().unwrap_or(1)).into();
            yes(TcpStream::connect_timeout(&addr, Duration::from_millis(1500)).is_ok());
        }
        "unix" => yes(std::os::unix::net::UnixStream::connect(&arg).is_ok()),
        "spawn" => yes(std::process::Command::new("/bin/sh")
            .args(["-c", "exit 0"])
            .status()
            .map(|s| s.success())
            .unwrap_or(false)),
        "thread" => yes(std::thread::Builder::new()
            .spawn(|| 1)
            .ok()
            .and_then(|h| h.join().ok())
            .is_some()),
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
                let mut c = vec![0u8; 16 * 1024 * 1024];
                for i in (0..c.len()).step_by(4096) {
                    c[i] = 1;
                }
                keep.push(c);
            }
            println!("allocated {}", keep.len());
        }
        "flood" => {
            let c = vec![b'x'; 65536];
            let mut o = std::io::stdout();
            for _ in 0..1024 {
                if o.write_all(&c).is_err() {
                    break;
                }
            }
        }
        _ => std::process::exit(64),
    }
}
