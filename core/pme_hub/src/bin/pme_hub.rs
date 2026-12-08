//! `pme_hub`: runs the Hub and administers it from the Hub host (Reviewer decision Q5).
//!
//! ```text
//! pme_hub [--dir <folder>] serve [--listen <addr:port>]
//! pme_hub [--dir <folder>] fingerprint
//! pme_hub [--dir <folder>] pair start | pair list | pair confirm <device-id> | pair reject <device-id>
//! pme_hub [--dir <folder>] devices
//! pme_hub [--dir <folder>] revoke <device-id> <lost|stolen|suspected-compromise|retired>
//! ```
//!
//! The folder defaults to `$PME_HUB_DIR`, else `~/.local/share/pme-hub`. Administration commands
//! talk to the running Hub through `<folder>/admin.sock` (Unix only).

// Outside Unix only `serve` and `fingerprint` work, so the display helpers go unused there.
#![cfg_attr(not(unix), allow(dead_code))]

use pme_hub::{AdminRequest, AdminResponse, Hub, HubOptions, Running, SystemClock};
use serde_json::Value;
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::Arc;

const DEFAULT_LISTEN: &str = "0.0.0.0:7443";

fn usage() -> ExitCode {
    eprintln!(
        "usage: pme_hub [--dir <folder>] <command>\n\
         commands:\n  \
           serve [--listen <addr:port>]   run the Hub (default {DEFAULT_LISTEN})\n  \
           fingerprint                    show the Hub fingerprint\n  \
           pair start                     issue a one-time pairing code (15 minutes)\n  \
           pair list                      Devices waiting for confirmation\n  \
           pair confirm <device-id>       confirm after comparing fingerprints\n  \
           pair reject <device-id>        decline a pairing\n  \
           devices                        every registry entry\n  \
           revoke <device-id> <reason>    reason: lost, stolen, suspected-compromise, retired"
    );
    ExitCode::from(2)
}

fn default_dir() -> PathBuf {
    if let Some(d) = std::env::var_os("PME_HUB_DIR") {
        return PathBuf::from(d);
    }
    let home = std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    home.join(".local").join("share").join("pme-hub")
}

/// Days since 1970-01-01 to a civil date (H. Hinnant's algorithm), for UTC display only.
fn utc(t: i64) -> String {
    let (days, secs) = (t.div_euclid(86_400), t.rem_euclid(86_400));
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!(
        "{y:04}-{m:02}-{d:02} {:02}:{:02}:{:02} UTC",
        secs / 3600,
        secs / 60 % 60,
        secs % 60
    )
}

fn s<'a>(v: &'a Value, k: &str) -> &'a str {
    v.get(k).and_then(Value::as_str).unwrap_or("")
}

fn print_device(d: &Value) {
    println!(
        "{}  {:<10} {}\n    fingerprint {}\n    key {}",
        s(d, "device_id"),
        s(d, "state"),
        s(d, "name"),
        s(d, "fingerprint_grouped"),
        s(d, "key_protection")
    );
    if let Some(t) = d.get("confirm_by").and_then(Value::as_i64)
        && s(d, "state") == "Enrolling"
    {
        println!("    confirm before {}", utc(t));
    }
    if s(d, "key_protection") == "owner-only-file" {
        println!("    note: this Device keeps its key in a file, not in a platform key store");
    }
    if let Some(r) = d.get("end_reason").and_then(Value::as_str) {
        println!("    ended: {r}");
    }
}

fn show(req: &AdminRequest, resp: &AdminResponse) -> ExitCode {
    if !resp.ok {
        eprintln!("error: {}", resp.error.as_deref().unwrap_or("unknown"));
        return ExitCode::FAILURE;
    }
    let r = &resp.result;
    match req {
        AdminRequest::Fingerprint => println!("Hub fingerprint: {}", s(r, "fingerprint_grouped")),
        AdminRequest::PairStart => {
            let until = r.get("expires_at").and_then(Value::as_i64).unwrap_or(0);
            println!("Pairing code (one use, valid until {}):", utc(until));
            println!("  {}", s(r, "code"));
            println!(
                "Hub fingerprint, which the Device shows too: {}",
                s(r, "hub_fingerprint_grouped")
            );
            println!("Then run `pme_hub pair list` and compare the Device fingerprint.");
        }
        AdminRequest::PairList | AdminRequest::Devices => {
            let list = r.as_array().cloned().unwrap_or_default();
            if list.is_empty() {
                println!("(none)");
            }
            for d in &list {
                print_device(d);
            }
        }
        AdminRequest::PairConfirm { .. } => {
            println!("Paired. Device {} is Active.", s(r, "name"));
        }
        AdminRequest::PairReject { device_id } => println!("Pairing of {device_id} rejected."),
        AdminRequest::Revoke { device_id, .. } => println!(
            "Device {device_id} revoked (revocation list version {}).",
            r.get("revocation_list_version")
                .and_then(Value::as_u64)
                .unwrap_or(0)
        ),
    }
    ExitCode::SUCCESS
}

#[cfg(unix)]
fn admin(dir: &std::path::Path, req: AdminRequest) -> ExitCode {
    match pme_hub::admin::socket::call(dir, &req) {
        Ok(resp) => show(&req, &resp),
        Err(e) => {
            eprintln!(
                "error: cannot reach the running Hub at {}: {e}\n(start it with `pme_hub serve`)",
                dir.join("admin.sock").display()
            );
            ExitCode::FAILURE
        }
    }
}

#[cfg(not(unix))]
fn admin(_dir: &std::path::Path, _req: AdminRequest) -> ExitCode {
    eprintln!("error: the administration interface runs on the Hub host (Linux) only");
    ExitCode::FAILURE
}

fn serve(dir: PathBuf, listen: &str) -> ExitCode {
    let Ok(addr) = listen.parse() else {
        eprintln!("error: --listen needs <addr:port>, got {listen}");
        return ExitCode::from(2);
    };
    let hub = match Hub::open(&dir, Arc::new(SystemClock), HubOptions::default()) {
        Ok(h) => h,
        Err(e) => {
            eprintln!("error: {e}");
            return ExitCode::FAILURE;
        }
    };
    let fp = hub.fingerprint();
    let running = match Running::start(hub.clone(), addr) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("error: cannot listen on {listen}: {e}");
            return ExitCode::FAILURE;
        }
    };
    println!("Hub listening on {}", running.address);
    println!("Hub fingerprint: {}", fp.grouped());
    println!("Data folder: {}", dir.display());
    #[cfg(unix)]
    {
        let result = running
            .runtime()
            .block_on(pme_hub::admin::socket::serve(hub, &dir));
        if let Err(e) = result {
            eprintln!("error: administration socket: {e}");
            return ExitCode::FAILURE;
        }
    }
    #[cfg(not(unix))]
    {
        let _ = hub;
        eprintln!("note: no administration interface on this system; pairing is not possible");
        loop {
            std::thread::park();
        }
    }
    #[allow(unreachable_code)]
    ExitCode::SUCCESS
}

fn fingerprint(dir: &std::path::Path) -> ExitCode {
    match pme_identity::load(&dir.join("identity.key")) {
        Ok(Some((id, _))) => {
            println!("Hub fingerprint: {}", id.fingerprint().grouped());
            ExitCode::SUCCESS
        }
        Ok(None) => {
            eprintln!(
                "error: no Hub identity in {} yet (run `pme_hub serve`)",
                dir.display()
            );
            ExitCode::FAILURE
        }
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}

fn main() -> ExitCode {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let mut dir = default_dir();
    if args.first().map(String::as_str) == Some("--dir") {
        if args.len() < 2 {
            return usage();
        }
        dir = PathBuf::from(args[1].clone());
        args.drain(..2);
    }
    let a: Vec<&str> = args.iter().map(String::as_str).collect();
    match a.as_slice() {
        ["serve"] => serve(dir, DEFAULT_LISTEN),
        ["serve", "--listen", l] => serve(dir, l),
        ["fingerprint"] => fingerprint(&dir),
        ["pair", "start"] => admin(&dir, AdminRequest::PairStart),
        ["pair", "list"] => admin(&dir, AdminRequest::PairList),
        ["pair", "confirm", id] => admin(
            &dir,
            AdminRequest::PairConfirm {
                device_id: id.to_string(),
            },
        ),
        ["pair", "reject", id] => admin(
            &dir,
            AdminRequest::PairReject {
                device_id: id.to_string(),
            },
        ),
        ["devices"] => admin(&dir, AdminRequest::Devices),
        ["revoke", id, reason] => admin(
            &dir,
            AdminRequest::Revoke {
                device_id: id.to_string(),
                reason: reason.to_string(),
            },
        ),
        _ => usage(),
    }
}
