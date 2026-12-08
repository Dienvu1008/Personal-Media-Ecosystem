//! A command-line Device for manual runs against a Hub on another machine (increment 02.1, plan
//! item 4). Not shipped; the app is the real Device.
//!
//! ```text
//! cargo run -p pme_link --example device -- <state-folder> pair <host:port> <code> <name>
//! cargo run -p pme_link --example device -- <state-folder> wait
//! cargo run -p pme_link --example device -- <state-folder> check
//! ```

use pme_link::{DeviceDir, LinkError, PairProgress};
use std::path::Path;
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let a: Vec<&str> = args.iter().map(String::as_str).collect();
    let result = match a.as_slice() {
        [dir, "pair", addr, code, name] => pair(Path::new(dir), addr, code, name),
        [dir, "wait"] => wait(Path::new(dir)),
        [dir, "check"] => check(Path::new(dir)),
        _ => {
            eprintln!("usage: device <folder> pair <host:port> <code> <name> | wait | check");
            return ExitCode::from(2);
        }
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}

fn pair(dir: &Path, addr: &str, code: &str, name: &str) -> Result<(), LinkError> {
    let p = DeviceDir::new(dir).begin_pairing(addr, code, name)?;
    println!("Device id:          {}", p.device_id);
    println!("Device fingerprint: {}", p.device.grouped());
    println!("Hub fingerprint:    {}", p.hub.grouped());
    println!("Compare at the Hub, confirm there, then run `wait`.");
    Ok(())
}

fn wait(dir: &Path) -> Result<(), LinkError> {
    let d = DeviceDir::new(dir);
    loop {
        match d.poll_pairing()? {
            PairProgress::Waiting(_) => std::thread::sleep(std::time::Duration::from_secs(2)),
            PairProgress::Paired(pin, grant) => {
                println!(
                    "Paired with {} as {}; session {} until {}",
                    pin.address, pin.device_id, grant.session_id, grant.expires_at
                );
                return Ok(());
            }
            PairProgress::Rejected => {
                println!("Rejected or not confirmed in time; local state removed.");
                return Ok(());
            }
        }
    }
}

fn check(dir: &Path) -> Result<(), LinkError> {
    let d = DeviceDir::new(dir);
    let mut s = d.connect()?;
    println!(
        "Session {} until {}",
        s.grant().session_id,
        s.grant().expires_at
    );
    println!("manifest: {:?}", s.manifest()?);
    println!("ingest:   {:?}", s.ingest()?);
    Ok(())
}
