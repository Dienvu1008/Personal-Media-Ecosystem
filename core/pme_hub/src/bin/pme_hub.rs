//! `pme_hub`: runs the Hub and administers it from the Hub host (Reviewer decision Q5).
//!
//! ```text
//! pme_hub [--dir <folder>] serve [--listen <addr:port>]
//! pme_hub [--dir <folder>] fingerprint
//! pme_hub [--dir <folder>] pair start | pair list | pair confirm <device-id> | pair reject <device-id>
//! pme_hub [--dir <folder>] devices
//! pme_hub [--dir <folder>] revoke <device-id> <lost|stolen|suspected-compromise|retired>
//! pme_hub [--dir <folder>] assets | asset <show|trash|restore|delete-now|hide|unhide> <asset-id>
//! pme_hub [--dir <folder>] config offline-period <desktop|phone> [days]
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
           revoke <device-id> <reason>    reason: lost, stolen, suspected-compromise, retired
  \
           assets                         Normal assets (Hidden and Vault are only counted)
  \
           asset show <asset-id>
  \
           asset trash|restore <asset-id>
  \
           asset delete-now <asset-id>    commits a Tombstone per revision; no restore after it
  \
           asset hide|unhide <asset-id>   Privacy_Class Hidden or Normal
  \
           config offline-period <desktop|phone> [days]
  backup configure --endpoint <http://host:port> --bucket <b> --access-key <k> [--region <r>] [--create-bucket]
                                 secret key from PME_S3_SECRET_KEY
  backup check | run | verify | status
  restore --endpoint <e> --bucket <b> --access-key <k> [--region <r>] --to <empty folder>
                                 needs no running Hub; Recovery_Code on standard input"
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

fn print_asset(a: &Value) {
    println!(
        "{}  {:<8} {:<7} {} revision(s){}  {}",
        s(a, "asset_id"),
        s(a, "state"),
        s(a, "privacy"),
        a["revisions"],
        if a["tombstoned"].as_bool() == Some(true) {
            " deleted"
        } else {
            ""
        },
        s(a, "name")
    );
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
        AdminRequest::Assets => {
            for a in r["assets"].as_array().cloned().unwrap_or_default() {
                print_asset(&a);
            }
            println!("({} Hidden or Vault assets not listed)", r["not_listed"]);
        }
        AdminRequest::Asset { .. } => print_asset(r),
        AdminRequest::Trash { asset_id } => println!("Asset {asset_id} is in the trash."),
        AdminRequest::Restore { asset_id } => println!("Asset {asset_id} restored."),
        AdminRequest::DeleteNow { asset_id } => println!(
            "Asset {asset_id} deleted: {} Tombstones. Its bytes stay until a later increment removes them.",
            r["tombstones"]
        ),
        AdminRequest::Privacy { asset_id, privacy } => {
            println!("Asset {asset_id} is now {privacy}.")
        }
        AdminRequest::OfflinePeriod { .. } => println!(
            "Maximum offline period of {} Devices: {} days",
            s(r, "class"),
            r["days"]
        ),
        AdminRequest::BackupConfigure { .. } | AdminRequest::BackupCheck => {
            if r["qualified"].as_bool() == Some(true) {
                println!("The Interim_Backup target qualifies.");
            } else {
                println!("The Interim_Backup target does NOT qualify; ingestion stays off:");
                for f in r["findings"].as_array().cloned().unwrap_or_default() {
                    println!("  - {}", f.as_str().unwrap_or(""));
                }
            }
        }
        AdminRequest::BackupRun => println!(
            "Run {}: {} objects written and verified ({} bytes), {} Protection_Receipts issued.",
            s(r, "run_id"),
            r["objects_written"],
            r["bytes_written"],
            r["receipts_issued"]
        ),
        AdminRequest::BackupVerify => println!(
            "Read back: {} copies verified, {} failed.",
            r["verified"], r["failed"]
        ),
        AdminRequest::BackupStatus => {
            println!(
                "Target: {} {}",
                r["endpoint"].as_str().unwrap_or("(none)"),
                r["bucket"].as_str().unwrap_or("")
            );
            println!(
                "Qualified: {} ({})",
                r["qualified"],
                r["check_result"].as_str().unwrap_or("not checked")
            );
            println!(
                "Backup key: {}",
                r["key_id"]
                    .as_str()
                    .unwrap_or("not set (confirm a Recovery_Code in the app)")
            );
            println!(
                "Copies: {} ({} verified). Protection_Receipts: {}.",
                r["objects"], r["verified"], r["receipts"]
            );
            println!("This is an interim copy: restore tested, never 'validated'.");
        }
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
    // The Interim_Backup runs every 10 minutes once it is configured and has a key.
    {
        let hub = hub.clone();
        std::thread::spawn(move || {
            loop {
                std::thread::sleep(std::time::Duration::from_secs(600));
                let Ok(s) = hub.backup_status() else { continue };
                if s.configured && s.key_id.is_some() {
                    match hub.backup_run() {
                        Ok(r) => println!(
                            "backup run {}: {} objects, {} receipts",
                            r.run_id, r.objects_written, r.receipts_issued
                        ),
                        Err(e) => eprintln!("backup run failed: {e}"),
                    }
                }
            }
        });
    }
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

/// Options of `backup configure` and `restore`.
struct Opts {
    endpoint: String,
    region: String,
    bucket: String,
    access_key: String,
    create: bool,
    to: Option<PathBuf>,
}

impl Opts {
    fn parse(a: &[&str]) -> Option<Opts> {
        let mut o = Opts {
            endpoint: String::new(),
            region: "us-east-1".into(),
            bucket: String::new(),
            access_key: String::new(),
            create: false,
            to: None,
        };
        let mut i = 0;
        while i < a.len() {
            let v = a.get(i + 1).map(|s| s.to_string());
            match a[i] {
                "--create-bucket" => {
                    o.create = true;
                    i += 1;
                    continue;
                }
                "--endpoint" => o.endpoint = v?,
                "--region" => o.region = v?,
                "--bucket" => o.bucket = v?,
                "--access-key" => o.access_key = v?,
                "--to" => o.to = Some(PathBuf::from(v?)),
                _ => return None,
            }
            i += 2;
        }
        (!o.endpoint.is_empty() && !o.bucket.is_empty() && !o.access_key.is_empty()).then_some(o)
    }
}

/// The target's secret key is read from `PME_S3_SECRET_KEY`, never from the command line, so it
/// stays out of shell history and process lists.
fn secret_from_env() -> Option<String> {
    match std::env::var("PME_S3_SECRET_KEY") {
        Ok(s) if !s.is_empty() => Some(s),
        _ => {
            eprintln!("error: set PME_S3_SECRET_KEY to the target's secret key");
            None
        }
    }
}

/// `pme_hub restore`: needs no Hub. The Recovery_Code is read from standard input.
fn restore(rest: &[&str]) -> ExitCode {
    let Some(o) = Opts::parse(rest) else {
        return usage();
    };
    let Some(to) = o.to.clone() else {
        eprintln!("error: restore needs --to <empty folder>");
        return ExitCode::from(2);
    };
    let Some(secret) = secret_from_env() else {
        return ExitCode::from(2);
    };
    eprintln!("Type the Recovery_Code and press Enter:");
    let mut code = String::new();
    if std::io::stdin().read_line(&mut code).is_err() {
        return ExitCode::FAILURE;
    }
    let cfg = pme_hub::s3::S3Config {
        endpoint: o.endpoint,
        region: o.region,
        bucket: o.bucket,
        access_key: o.access_key,
        secret_key: secret,
    };
    match pme_hub::backup::restore(cfg, code.trim(), &to) {
        Ok(r) => {
            println!("{}", r.statement);
            for f in &r.failures {
                println!("  failed: {f}");
            }
            if r.failures.is_empty() {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            }
        }
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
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
        ["assets"] => admin(&dir, AdminRequest::Assets),
        ["asset", verb, id] => {
            let asset_id = id.to_string();
            let req = match *verb {
                "show" => AdminRequest::Asset { asset_id },
                "trash" => AdminRequest::Trash { asset_id },
                "restore" => AdminRequest::Restore { asset_id },
                "delete-now" => AdminRequest::DeleteNow { asset_id },
                "hide" => AdminRequest::Privacy {
                    asset_id,
                    privacy: "Hidden".into(),
                },
                "unhide" => AdminRequest::Privacy {
                    asset_id,
                    privacy: "Normal".into(),
                },
                _ => return usage(),
            };
            admin(&dir, req)
        }
        ["config", "offline-period", class] => admin(
            &dir,
            AdminRequest::OfflinePeriod {
                class: class.to_string(),
                days: None,
            },
        ),
        ["config", "offline-period", class, days] => match days.parse::<i64>() {
            Ok(d) if d > 0 => admin(
                &dir,
                AdminRequest::OfflinePeriod {
                    class: class.to_string(),
                    days: Some(d),
                },
            ),
            _ => usage(),
        },
        ["backup", "configure", rest @ ..] => {
            let Some(o) = Opts::parse(rest) else {
                return usage();
            };
            let Some(secret) = secret_from_env() else {
                return ExitCode::from(2);
            };
            admin(
                &dir,
                AdminRequest::BackupConfigure {
                    endpoint: o.endpoint,
                    region: o.region,
                    bucket: o.bucket,
                    access_key: o.access_key,
                    secret_key: secret,
                    create: o.create,
                },
            )
        }
        ["backup", "check"] => admin(&dir, AdminRequest::BackupCheck),
        ["backup", "run"] => admin(&dir, AdminRequest::BackupRun),
        ["backup", "verify"] => admin(&dir, AdminRequest::BackupVerify),
        ["backup", "status"] => admin(&dir, AdminRequest::BackupStatus),
        ["restore", rest @ ..] => restore(rest),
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
