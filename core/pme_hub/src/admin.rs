//! The Hub's local administration interface (Reviewer decision Q5; device-identity 3.3).
//!
//! Requests and answers are one JSON object per line. On Unix the interface is a socket file
//! `admin.sock` in the Hub data folder, which is mode 0700, and the socket itself is 0600: being
//! able to open it means being the Hub's owner account (or root) on the Hub host. The actor written
//! to the audit log is `local-admin:uid=<n>`, from the socket's peer credentials. This is the
//! "Hub's own administrator credential" of A-I05 in 02.1; a separate credential is later work.

use crate::hub::Hub;
use pme_catalog::{AssetSummary, ConfirmResult, DeviceRecord, Privacy, RevocationReason};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "cmd", rename_all = "snake_case")]
pub enum AdminRequest {
    Fingerprint,
    PairStart,
    PairList,
    PairConfirm {
        device_id: String,
    },
    PairReject {
        device_id: String,
    },
    Devices,
    Revoke {
        device_id: String,
        reason: String,
    },
    /// Normal assets; Hidden and Vault ones are only counted (02-A8).
    Assets,
    Asset {
        asset_id: String,
    },
    Trash {
        asset_id: String,
    },
    Restore {
        asset_id: String,
    },
    DeleteNow {
        asset_id: String,
    },
    Privacy {
        asset_id: String,
        privacy: String,
    },
    /// Shows, or with `days` sets, the Maximum_Offline_Period of a Device class.
    OfflinePeriod {
        class: String,
        days: Option<i64>,
    },
    /// Records the Interim_Backup target and credential, optionally creates the bucket, checks it.
    BackupConfigure {
        endpoint: String,
        region: String,
        bucket: String,
        access_key: String,
        secret_key: String,
        create: bool,
    },
    BackupCheck,
    BackupRun,
    BackupVerify,
    BackupStatus,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AdminResponse {
    pub ok: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    #[serde(default)]
    pub result: Value,
}

fn ok(result: Value) -> AdminResponse {
    AdminResponse {
        ok: true,
        error: None,
        result,
    }
}

fn err(e: impl std::fmt::Display) -> AdminResponse {
    AdminResponse {
        ok: false,
        error: Some(e.to_string()),
        result: Value::Null,
    }
}

fn grouped(hex: &str) -> String {
    pme_identity::Fingerprint::parse_hex(hex)
        .map(|f| f.grouped())
        .unwrap_or_default()
}

pub fn device_json(d: &DeviceRecord) -> Value {
    json!({
        "device_id": d.device_id,
        "name": d.display_name,
        "state": d.state.as_str(),
        "fingerprint": d.fingerprint,
        "fingerprint_grouped": grouped(&d.fingerprint),
        "key_protection": d.key_protection,
        "presented_at": d.presented_at,
        "confirm_by": d.confirm_by,
        "paired_at": d.paired_at,
        "paired_by": d.paired_by,
        "credential_expires_at": d.credential_expires_at,
        "last_session_at": d.last_session_at,
        "ended_at": d.ended_at,
        "end_reason": d.end_reason,
        "revocation_list_version": d.revocation_list_version,
    })
}

pub fn asset_json(a: &AssetSummary) -> Value {
    json!({
        "asset_id": a.asset_id,
        "name": a.original_name,
        "state": a.lifecycle.as_str(),
        "privacy": a.privacy.as_str(),
        "tombstoned": a.tombstoned,
        "revisions": a.revisions,
    })
}

impl Hub {
    /// Runs one administration request for `actor`.
    pub fn admin(&self, req: &AdminRequest, actor: &str) -> AdminResponse {
        match req {
            AdminRequest::Fingerprint => ok(json!({
                "fingerprint": self.fingerprint().to_hex(),
                "fingerprint_grouped": self.fingerprint().grouped(),
            })),
            AdminRequest::PairStart => match self.start_pairing(actor) {
                Ok(c) => ok(json!({
                    "code": c.code,
                    "token_id": c.token_id,
                    "expires_at": c.expires_at,
                    "hub_fingerprint_grouped": c.hub.grouped(),
                })),
                Err(e) => err(e),
            },
            AdminRequest::PairList => match self.pending() {
                Ok(v) => ok(Value::Array(v.iter().map(device_json).collect())),
                Err(e) => err(e),
            },
            AdminRequest::PairConfirm { device_id } => match self.confirm(device_id, actor) {
                Ok(ConfirmResult::Active(d)) => ok(device_json(&d)),
                Ok(ConfirmResult::Expired) => {
                    err("the pairing was not confirmed in time and is now Rejected")
                }
                Err(e) => err(e),
            },
            AdminRequest::PairReject { device_id } => match self.reject(device_id, actor) {
                Ok(()) => ok(Value::Null),
                Err(e) => err(e),
            },
            AdminRequest::Devices => match self.devices() {
                Ok(v) => ok(Value::Array(v.iter().map(device_json).collect())),
                Err(e) => err(e),
            },
            AdminRequest::Revoke { device_id, reason } => {
                let Some(why) = RevocationReason::parse(reason) else {
                    return err("reason must be lost, stolen, suspected-compromise or retired");
                };
                match self.revoke(device_id, why, actor) {
                    Ok(v) => ok(json!({ "revocation_list_version": v })),
                    Err(e) => err(e),
                }
            }
            AdminRequest::Assets => match self.assets() {
                Ok((list, left_out)) => ok(json!({
                    "assets": list.iter().map(asset_json).collect::<Vec<_>>(),
                    "not_listed": left_out,
                })),
                Err(e) => err(e),
            },
            AdminRequest::Asset { asset_id } => match self.asset(asset_id) {
                Ok(Some(a)) => ok(asset_json(&a)),
                Ok(None) => err("no such asset"),
                Err(e) => err(e),
            },
            AdminRequest::Trash { asset_id } => match self.trash(asset_id, actor) {
                Ok(()) => ok(Value::Null),
                Err(e) => err(e),
            },
            AdminRequest::Restore { asset_id } => match self.restore(asset_id, actor) {
                Ok(()) => ok(Value::Null),
                Err(e) => err(e),
            },
            AdminRequest::DeleteNow { asset_id } => match self.delete_now(asset_id, actor) {
                Ok(n) => ok(json!({ "tombstones": n })),
                Err(e) => err(e),
            },
            AdminRequest::Privacy { asset_id, privacy } => match Privacy::parse(privacy) {
                Some(p) => match self.set_privacy(asset_id, p, actor) {
                    Ok(()) => ok(Value::Null),
                    Err(e) => err(e),
                },
                None => err("privacy must be Normal, Hidden or Vault"),
            },
            AdminRequest::BackupConfigure {
                endpoint,
                region,
                bucket,
                access_key,
                secret_key,
                create,
            } => match self.backup_configure(
                endpoint, region, bucket, access_key, secret_key, *create, actor,
            ) {
                Ok(r) => ok(json!({ "qualified": r.qualified, "findings": r.findings })),
                Err(e) => err(e),
            },
            AdminRequest::BackupCheck => match self.backup_check() {
                Ok(r) => ok(json!({ "qualified": r.qualified, "findings": r.findings })),
                Err(e) => err(e),
            },
            AdminRequest::BackupRun => match self.backup_run() {
                Ok(r) => ok(json!({
                    "run_id": r.run_id,
                    "objects_written": r.objects_written,
                    "bytes_written": r.bytes_written,
                    "receipts_issued": r.receipts_issued,
                })),
                Err(e) => err(e),
            },
            AdminRequest::BackupVerify => match self.backup_verify() {
                Ok((good, bad)) => ok(json!({ "verified": good, "failed": bad })),
                Err(e) => err(e),
            },
            AdminRequest::BackupStatus => match self.backup_status() {
                Ok(s) => ok(json!({
                    "configured": s.configured,
                    "endpoint": s.endpoint,
                    "bucket": s.bucket,
                    "qualified": s.qualified,
                    "check_result": s.check_result,
                    "key_id": s.key_id,
                    "objects": s.objects,
                    "verified": s.verified,
                    "receipts": s.receipts,
                })),
                Err(e) => err(e),
            },
            AdminRequest::OfflinePeriod { class, days } => {
                if let Some(d) = days
                    && let Err(e) = self.set_offline_period(class, d * 86_400, actor)
                {
                    return err(e);
                }
                match self.offline_period(class) {
                    Ok(s) => ok(json!({ "class": class, "days": s / 86_400 })),
                    Err(e) => err(e),
                }
            }
        }
    }
}

#[cfg(unix)]
pub mod socket {
    //! The Unix socket transport of the administration interface.

    use super::{AdminRequest, AdminResponse, err};
    use crate::hub::Hub;
    use std::path::Path;
    use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
    use tokio::net::{UnixListener, UnixStream};

    pub const SOCKET: &str = "admin.sock";
    const MAX_LINE: usize = 16 * 1024;

    /// Binds `<dir>/admin.sock` (mode 0600) and serves requests until the runtime stops.
    pub async fn serve(hub: Hub, dir: &Path) -> std::io::Result<()> {
        use std::os::unix::fs::PermissionsExt;
        let path = dir.join(SOCKET);
        // A socket file left by a stopped Hub is replaced; a running Hub still answers on it.
        if path.exists() {
            if UnixStream::connect(&path).await.is_ok() {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::AddrInUse,
                    "another Hub is serving this folder",
                ));
            }
            std::fs::remove_file(&path)?;
        }
        let listener = UnixListener::bind(&path)?;
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600))?;
        loop {
            let (stream, _) = listener.accept().await?;
            let hub = hub.clone();
            tokio::spawn(async move {
                let _ = one(hub, stream).await;
            });
        }
    }

    async fn one(hub: Hub, stream: UnixStream) -> std::io::Result<()> {
        let actor = match stream.peer_cred() {
            Ok(c) => format!("local-admin:uid={}", c.uid()),
            Err(_) => "local-admin:uid=unknown".to_string(),
        };
        let (r, mut w) = stream.into_split();
        let mut line = String::new();
        let mut reader = BufReader::new(r).take(MAX_LINE as u64);
        reader.read_line(&mut line).await?;
        let resp = match serde_json::from_str::<AdminRequest>(&line) {
            // The registry work is short and synchronous; it runs off the async threads.
            Ok(req) => tokio::task::spawn_blocking(move || hub.admin(&req, &actor))
                .await
                .unwrap_or_else(err),
            Err(e) => err(format!("bad request: {e}")),
        };
        let mut out = serde_json::to_vec(&resp).unwrap_or_default();
        out.push(b'\n');
        w.write_all(&out).await?;
        w.shutdown().await
    }

    /// Sends one request to a running Hub and returns its answer (blocking).
    pub fn call(dir: &Path, req: &AdminRequest) -> std::io::Result<AdminResponse> {
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_io()
            .build()?;
        rt.block_on(async {
            let stream = UnixStream::connect(dir.join(SOCKET)).await?;
            let (r, mut w) = stream.into_split();
            let mut out = serde_json::to_vec(req)?;
            out.push(b'\n');
            w.write_all(&out).await?;
            let mut line = String::new();
            BufReader::new(r).read_line(&mut line).await?;
            serde_json::from_str(&line).map_err(std::io::Error::other)
        })
    }
}
