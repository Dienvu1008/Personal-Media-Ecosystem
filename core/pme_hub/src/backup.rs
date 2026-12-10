//! The Interim_Backup and the Protection_Receipt (increment 02.3; phase-02-3-proposal.md IB-1 to
//! IB-7, PR-1 to PR-4; restore-and-protection-policy.md section 4).
//!
//! * Configure and check: the target qualifies only with versioning, Object Lock, a COMPLIANCE
//!   default retention of at least 30 days, and a refused delete of a locked version made with the
//!   Hub's own credential (conditions 2 to 4).
//! * Run: every HEALTHY stored object without a copy is encrypted (PMEOBJ1, its own data key),
//!   written under an opaque name, read back, decrypted and checked against its content hash
//!   (condition 5). Then the run's index is written: the wrapped keys, the manifest and the
//!   metadata export, so that the bucket and the Recovery_Code alone are enough (condition 1).
//!   The writer never deletes (conditions 2, 3).
//! * Receipts: a revision that a Device sent gets a signed Protection_Receipt when its Hub Replica
//!   is HEALTHY and its interim copy verified (Standard minimum).
//! * Restore: from the bucket and the Recovery_Code only, into an empty folder. The report says
//!   "interim copy, restore tested", never "validated".

use crate::hub::{Conn, Hub, HubError, Inner, Reply, Scope, State, json, random_hex, refusal};
use crate::s3::{S3, S3Config, S3Error};
use pme_catalog::{
    CatalogWriter, ContentHash, Lifecycle, MetadataStatus, NewComponent, NewMetadata, Privacy,
    Provenance, RestoredAsset, RestoredRevision, Role, Tier, TimeSource,
};
use pme_keys::{Key, RecoverySecret, hex, label, object, unhex};
use pme_link::protocol::{
    BackupInfo, PROTOCOL_VERSION, ProtectionReceipt, RECEIPT_FORMAT, RECEIPT_STATEMENT,
    ReceiptCopy, ReceiptEntry, Receipts, SetBackupKey, reason,
};
use pme_storage::{OriginalObjects, OriginalStore};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::io::Write;
use std::path::{Path, PathBuf};

/// The target credential, stored like the identity key (never in the Catalog or a log).
pub const CREDENTIAL: &str = "backup-credential.key";
/// Tier row 9, Standard: deleted content stays at least 30 days.
pub const RETENTION_DAYS: u32 = 30;
/// The Replica location of the Hub's own store (pme_import).
const LOCATION: &str = "local-primary";
const INDEX_LABEL: &[u8] = b"pme-interim-index-v1";
const BACKUP_STAGING: &str = "backup-staging";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckReport {
    pub qualified: bool,
    pub findings: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunReport {
    pub run_id: String,
    pub objects_written: u64,
    pub bytes_written: u64,
    /// False when nothing changed since the last run index this process wrote.
    pub index_written: bool,
    pub receipts_issued: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RestoreReport {
    pub run_id: String,
    pub assets: u64,
    pub revisions: u64,
    pub objects: u64,
    pub bytes: u64,
    pub failures: Vec<String>,
    /// "interim copy, restore tested on <date> ...". Never "validated".
    pub statement: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BackupStatus {
    pub configured: bool,
    pub endpoint: Option<String>,
    pub bucket: Option<String>,
    pub qualified: bool,
    pub check_result: Option<String>,
    pub key_id: Option<String>,
    pub objects: u64,
    pub verified: u64,
    pub receipts: u64,
}

#[derive(Serialize, Deserialize)]
struct Credential {
    access_key: String,
    secret_key: String,
}

#[derive(Serialize, Deserialize)]
struct KeyStoreDoc {
    format: String,
    run_id: String,
    created_at: i64,
    key_id: String,
    kb_under_recovery: String,
    verifier: String,
    /// The `Index`, sealed with KB.
    index: String,
}

#[derive(Serialize, Deserialize)]
struct Index {
    format: String,
    run_id: String,
    created_at: i64,
    objects: Vec<IndexObject>,
    assets: Vec<IndexAsset>,
}

#[derive(Serialize, Deserialize)]
struct IndexObject {
    name: String,
    content_hash: String,
    size: u64,
    dek_under_kb: String,
}

#[derive(Serialize, Deserialize)]
struct IndexAsset {
    asset_id: String,
    lifecycle: String,
    privacy: String,
    tier: String,
    tombstoned: bool,
    revisions: Vec<IndexRevision>,
}

#[derive(Serialize, Deserialize)]
struct IndexRevision {
    revision_id: String,
    number: u32,
    provenance: String,
    captured_at: Option<String>,
    captured_source: Option<String>,
    content_hash: String,
    size: u64,
    role: String,
    original_name: String,
    metadata_status: Option<String>,
    metadata_extractor: Option<String>,
    duration_ms: Option<u64>,
    width: Option<u32>,
    height: Option<u32>,
}

fn s3err(e: S3Error) -> HubError {
    HubError::Io(std::io::Error::other(e.to_string()))
}

fn other(e: impl std::fmt::Display) -> HubError {
    HubError::Io(std::io::Error::other(e.to_string()))
}

/// A writer that hashes what passes through it.
struct Hashing<W: Write> {
    inner: W,
    hash: Sha256,
    len: u64,
}

impl<W: Write> Write for Hashing<W> {
    fn write(&mut self, b: &[u8]) -> std::io::Result<usize> {
        let n = self.inner.write(b)?;
        self.hash.update(&b[..n]);
        self.len += n as u64;
        Ok(n)
    }
    fn flush(&mut self) -> std::io::Result<()> {
        self.inner.flush()
    }
}

fn hashing<W: Write>(w: W) -> Hashing<W> {
    Hashing {
        inner: w,
        hash: Sha256::new(),
        len: 0,
    }
}

fn index_key_name(kb: &Key, hash: &str) -> String {
    format!(
        "objects/{}",
        kb.derive(&format!("{}:{hash}", label::OBJECT_NAME)).id()
    )
}

/// Decrypts `encrypted` with `dek` and returns (SHA-256, length) of the plaintext, writing the
/// plaintext to `out` when given.
fn decrypt_and_hash(
    dek: &Key,
    encrypted: &Path,
    out: Option<&Path>,
) -> Result<(String, u64), HubError> {
    let mut input = std::io::BufReader::new(std::fs::File::open(encrypted)?);
    match out {
        Some(p) => {
            let mut w = hashing(std::io::BufWriter::new(std::fs::File::create(p)?));
            object::decrypt(dek, &mut input, &mut w).map_err(other)?;
            w.flush()?;
            Ok((hex(&w.hash.clone().finalize()), w.len))
        }
        None => {
            let mut w = hashing(std::io::sink());
            object::decrypt(dek, &mut input, &mut w).map_err(other)?;
            Ok((hex(&w.hash.clone().finalize()), w.len))
        }
    }
}

/// Checks a target against conditions 2 to 4, with the credential the Hub will use.
pub fn check_target(s3: &S3) -> CheckReport {
    let mut f = Vec::new();
    match s3.versioning() {
        Ok(v) if v == "Enabled" => {}
        Ok(v) => f.push(format!("versioning is not enabled ({v:?})")),
        Err(e) => f.push(format!("versioning could not be read: {e}")),
    }
    match s3.lock_configuration() {
        Ok((true, mode, days)) if mode == "COMPLIANCE" && days >= RETENTION_DAYS => {}
        Ok((true, mode, days)) => f.push(format!(
            "default retention must be COMPLIANCE for at least {RETENTION_DAYS} days (found {mode:?}, {days} days)"
        )),
        Ok((false, ..)) => f.push("Object Lock is not enabled on the bucket".into()),
        Err(e) => f.push(format!("Object Lock configuration could not be read: {e}")),
    }
    if f.is_empty() {
        // The Hub's own credential must not be able to remove a locked version (condition 4).
        let key = format!("probe/{}", random_hex(8));
        match s3.put_bytes(&key, b"pme interim backup probe".to_vec()) {
            Ok(v) if !v.is_empty() => match s3.delete(&key, Some(&v)) {
                Ok(()) => f.push("the Hub's credential deleted a locked object version".into()),
                Err(S3Error::Status { status, .. }) if (400..500).contains(&status) => {
                    if s3.get_bytes(&key).ok().as_deref() != Some(b"pme interim backup probe") {
                        f.push("the probe object could not be read back".into());
                    }
                }
                Err(e) => f.push(format!("the delete probe did not complete: {e}")),
            },
            Ok(_) => f.push("the target gave no version id".into()),
            Err(e) => f.push(format!("the probe object could not be written: {e}")),
        }
    }
    CheckReport {
        qualified: f.is_empty(),
        findings: f,
    }
}

impl Inner {
    fn credential(&self) -> Result<Credential, HubError> {
        let (b, _) = pme_identity::load_secret(&self.dir.join(CREDENTIAL))?
            .ok_or_else(|| other("no backup credential is stored"))?;
        serde_json::from_slice(&b).map_err(other)
    }

    fn s3(&self) -> Result<S3, HubError> {
        let t = self
            .lock()
            .library
            .catalog()
            .backup_target()?
            .ok_or_else(|| other("no Interim_Backup target is configured"))?;
        let c = self.credential()?;
        S3::new(S3Config {
            endpoint: t.endpoint,
            region: t.region,
            bucket: t.bucket,
            access_key: c.access_key,
            secret_key: c.secret_key,
        })
        .map_err(s3err)
    }

    /// PR-1: a qualifying target and a backup key exist.
    pub(crate) fn protection_path(&self, st: &State) -> bool {
        let c = st.library.catalog();
        c.backup_target()
            .ok()
            .flatten()
            .is_some_and(|t| t.qualified)
            && c.backup_key().ok().flatten().is_some()
    }

    fn kb(&self) -> Result<Key, HubError> {
        let rec = self.lock().library.catalog().backup_key()?.ok_or_else(|| {
            other("no backup key yet: the Recovery_Code was not confirmed on a Device")
        })?;
        let kb = self
            .seal
            .wrapping_key()
            .unwrap(label::KB_UNDER_HUB, &rec.kb_under_hub)
            .map_err(other)?;
        if kb.id() != rec.key_id {
            return Err(other("the backup key does not match its id"));
        }
        Ok(kb)
    }

    pub(crate) fn backup_info(&self, conn: &Conn, what: &str, bearer: Option<&str>) -> Reply {
        let mut st = self.lock();
        if let Err(r) = self.authorize(&mut st, conn, what, bearer, Scope::Sync) {
            return r;
        }
        let c = st.library.catalog();
        let t = c.backup_target().ok().flatten();
        let k = c.backup_key().ok().flatten();
        json(
            200,
            &BackupInfo {
                protocol: PROTOCOL_VERSION,
                configured: t.is_some(),
                qualified: t.is_some_and(|t| t.qualified),
                key_set: k.is_some(),
                key_id: k.map(|k| k.key_id),
                seal_public: hex(&self.seal.public()),
            },
        )
    }

    /// K1-4: KB arrives sealed to the Hub, after the Recovery_Code was confirmed on the Device.
    pub(crate) fn set_backup_key(
        &self,
        conn: &Conn,
        what: &str,
        bearer: Option<&str>,
        body: &[u8],
    ) -> Reply {
        let now = self.clock.now();
        let mut st = self.lock();
        let device = match self.authorize(&mut st, conn, what, bearer, Scope::Ingest) {
            Ok((d, _)) => d,
            Err(r) => return r,
        };
        let req: SetBackupKey = match self.parse(&mut st, conn, what, body) {
            Ok(r) => r,
            Err(r) => return r,
        };
        if st.library.catalog().backup_key().ok().flatten().is_some() {
            self.audit_refusal(
                &mut st,
                &conn.fingerprint,
                conn.peer,
                what,
                "backup-key-set",
            );
            return refusal(409, reason::BACKUP_KEY_SET);
        }
        let opened = unhex(&req.kb_sealed).and_then(|s| self.seal.open_sealed(&s).ok());
        let wrapped = unhex(&req.kb_under_recovery);
        let (Some(mut kb_bytes), Some(wrapped)) = (opened, wrapped) else {
            self.audit_refusal(
                &mut st,
                &conn.fingerprint,
                conn.peer,
                what,
                "bad-backup-key",
            );
            return refusal(400, reason::BAD_REQUEST);
        };
        let arr: Option<[u8; 32]> = kb_bytes.as_slice().try_into().ok();
        zeroize::Zeroize::zeroize(&mut kb_bytes);
        let Some(arr) = arr else {
            return refusal(400, reason::BAD_REQUEST);
        };
        let kb = Key::from_bytes(arr);
        if kb.id() != req.key_id || req.verifier.len() != 64 || wrapped.len() != 24 + 32 + 16 {
            self.audit_refusal(
                &mut st,
                &conn.fingerprint,
                conn.peer,
                what,
                "bad-backup-key",
            );
            return refusal(400, reason::BAD_REQUEST);
        }
        let under_hub = self.seal.wrapping_key().wrap(label::KB_UNDER_HUB, &kb);
        let actor = format!("device:{}", device.device_id);
        match st.library.catalog_mut().set_backup_key(
            &req.key_id,
            &under_hub,
            &wrapped,
            &req.verifier,
            &actor,
            now,
        ) {
            Ok(()) => json(
                200,
                &serde_json::json!({"protocol": PROTOCOL_VERSION, "key_id": req.key_id}),
            ),
            Err(_) => refusal(500, reason::REFUSED),
        }
    }

    pub(crate) fn receipts(
        &self,
        conn: &Conn,
        what: &str,
        bearer: Option<&str>,
        query: Option<&str>,
    ) -> Reply {
        let mut st = self.lock();
        let device = match self.authorize(&mut st, conn, what, bearer, Scope::Sync) {
            Ok((d, _)) => d,
            Err(r) => return r,
        };
        let after = query
            .and_then(|q| q.split('&').find_map(|kv| kv.strip_prefix("after=")))
            .and_then(|v| v.parse::<u64>().ok())
            .unwrap_or(0);
        let Ok(list) = st
            .library
            .catalog()
            .receipts_for_device(&device.device_id, after)
        else {
            return refusal(500, reason::REFUSED);
        };
        let Ok(pk) = self.identity.public_key() else {
            return refusal(500, reason::REFUSED);
        };
        json(
            200,
            &Receipts {
                protocol: PROTOCOL_VERSION,
                hub_public_key: hex(&pk),
                receipts: list
                    .into_iter()
                    .map(|r| ReceiptEntry {
                        seq: r.seq,
                        hub_revision_id: r.revision_id,
                        receipt: r.receipt,
                        signature: r.signature,
                    })
                    .collect(),
            },
        )
    }

    fn export(&self, cat: &CatalogWriter) -> Result<Vec<IndexAsset>, HubError> {
        let mut out = Vec::new();
        for id in cat.all_asset_ids()? {
            let Some(a) = cat.get_asset(&id)? else {
                continue;
            };
            let mut revisions = Vec::new();
            for r in cat.list_revisions(&id)? {
                let m = cat.get_metadata(&r.revision_id)?;
                revisions.push(IndexRevision {
                    revision_id: r.revision_id,
                    number: r.revision_number,
                    provenance: r.provenance.as_str().into(),
                    captured_at: r.captured.as_ref().map(|c| c.0.clone()),
                    captured_source: r.captured.as_ref().map(|c| c.1.as_str().to_string()),
                    content_hash: r.content_hash.as_str().into(),
                    size: r.size,
                    role: r.role.as_str().into(),
                    original_name: r.original_name,
                    metadata_status: m.as_ref().map(|m| m.status.as_str().to_string()),
                    metadata_extractor: m.as_ref().map(|m| m.extractor.clone()),
                    duration_ms: m.as_ref().and_then(|m| m.duration_ms),
                    width: m.as_ref().and_then(|m| m.width),
                    height: m.as_ref().and_then(|m| m.height),
                });
            }
            out.push(IndexAsset {
                tombstoned: cat.is_tombstoned(&id)?,
                asset_id: id,
                lifecycle: a.lifecycle.as_str().into(),
                privacy: a.privacy.as_str().into(),
                tier: a.tier.as_str().into(),
                revisions,
            });
        }
        Ok(out)
    }

    fn issue_receipts(&self, endpoint: &str, bucket: &str) -> Result<u64, HubError> {
        let now = self.clock.now();
        let cands = self.lock().library.catalog().receipt_candidates(LOCATION)?;
        let mut n = 0;
        for c in cands {
            let r = ProtectionReceipt {
                format: RECEIPT_FORMAT.into(),
                receipt_id: random_hex(16),
                receipt_revision: 1,
                hub_asset_id: c.asset_id,
                hub_revision_id: c.revision_id.clone(),
                content_hash: c.content_hash,
                size: c.size,
                tier: c.tier.as_str().into(),
                copies: vec![
                    ReceiptCopy {
                        kind: "hub-primary".into(),
                        destination: format!("hub store, {}", c.replica_location),
                        verified_at: c.replica_verified_at,
                    },
                    ReceiptCopy {
                        kind: "interim-backup".into(),
                        destination: format!("{endpoint}/{bucket}/{}", c.backup_object),
                        verified_at: crate::s3::amz_date(c.backup_verified_at),
                    },
                ],
                issued_at: now,
                statement: RECEIPT_STATEMENT.into(),
            };
            let text = serde_json::to_string(&r).map_err(other)?;
            let sig = self.identity.sign(text.as_bytes())?;
            self.lock().library.catalog_mut().insert_receipt(
                &c.revision_id,
                &text,
                &hex(&sig),
                now,
            )?;
            n += 1;
        }
        Ok(n)
    }
}

impl Hub {
    /// `pme_hub backup configure`: records the target and the credential, optionally creates the
    /// bucket with Object Lock and the default retention, then checks it.
    #[allow(clippy::too_many_arguments)]
    pub fn backup_configure(
        &self,
        endpoint: &str,
        region: &str,
        bucket: &str,
        access_key: &str,
        secret_key: &str,
        create: bool,
        actor: &str,
    ) -> Result<CheckReport, HubError> {
        let s3 = S3::new(S3Config {
            endpoint: endpoint.into(),
            region: region.into(),
            bucket: bucket.into(),
            access_key: access_key.into(),
            secret_key: secret_key.into(),
        })
        .map_err(s3err)?;
        if create {
            s3.create_bucket_with_lock().map_err(s3err)?;
            s3.put_default_retention(RETENTION_DAYS).map_err(s3err)?;
        }
        let cred = serde_json::to_vec(&Credential {
            access_key: access_key.into(),
            secret_key: secret_key.into(),
        })
        .map_err(other)?;
        pme_identity::save_secret(&self.inner.dir.join(CREDENTIAL), &cred, true)?;
        let now = self.inner.clock.now();
        self.inner
            .lock()
            .library
            .catalog_mut()
            .set_backup_target(endpoint, region, bucket, actor, now)?;
        self.backup_check()
    }

    /// `pme_hub backup check`: conditions 2 to 4 against the stored target and credential.
    pub fn backup_check(&self) -> Result<CheckReport, HubError> {
        let s3 = self.inner.s3()?;
        let r = check_target(&s3);
        let now = self.inner.clock.now();
        let text = if r.qualified {
            "qualified".to_string()
        } else {
            r.findings.join("; ")
        };
        self.inner
            .lock()
            .library
            .catalog_mut()
            .record_backup_check(r.qualified, &text, now)?;
        Ok(r)
    }

    pub fn backup_status(&self) -> Result<BackupStatus, HubError> {
        let st = self.inner.lock();
        let c = st.library.catalog();
        let t = c.backup_target()?;
        let objs = c.backup_objects()?;
        Ok(BackupStatus {
            configured: t.is_some(),
            endpoint: t.as_ref().map(|t| t.endpoint.clone()),
            bucket: t.as_ref().map(|t| t.bucket.clone()),
            qualified: t.as_ref().is_some_and(|t| t.qualified),
            check_result: t.and_then(|t| t.check_result),
            key_id: c.backup_key()?.map(|k| k.key_id),
            objects: objs.len() as u64,
            verified: objs.iter().filter(|o| o.verified_at.is_some()).count() as u64,
            receipts: c.count_receipts()?,
        })
    }

    /// `pme_hub backup run`: one Interim_Backup run, then the receipts it makes possible.
    /// Nothing is written without a qualifying target and the backup key (02-A12).
    pub fn backup_run(&self) -> Result<RunReport, HubError> {
        let inner = &self.inner;
        let mut last = inner.backup_lock.lock().unwrap_or_else(|p| p.into_inner());
        let check = self.backup_check()?;
        if !check.qualified {
            return Err(other(format!(
                "the target does not qualify: {}",
                check.findings.join("; ")
            )));
        }
        let kb = inner.kb()?;
        let s3 = inner.s3()?;
        let now = inner.clock.now();
        let run_id = format!("{now:012}-{}", random_hex(4));
        let (todo, key) = {
            let st = inner.lock();
            let c = st.library.catalog();
            (
                c.objects_to_back_up(LOCATION)?,
                c.backup_key()?.ok_or_else(|| other("no key"))?,
            )
        };
        inner
            .lock()
            .library
            .catalog_mut()
            .start_backup_run(&run_id, now)?;
        let result = self.write_run(&s3, &kb, &key, &run_id, &todo, &mut last);
        let now = inner.clock.now();
        let (ok, written, bytes, index_written, detail) = match &result {
            Ok((w, b, true)) => (true, *w, *b, true, "completed".to_string()),
            Ok((w, b, false)) => (
                true,
                *w,
                *b,
                false,
                "completed; nothing changed since the last index, none written".to_string(),
            ),
            Err(e) => (false, 0, 0, false, e.to_string()),
        };
        inner
            .lock()
            .library
            .catalog_mut()
            .finish_backup_run(&run_id, ok, written, &detail, now)?;
        result?;
        let t = s3.config();
        let receipts = inner.issue_receipts(&t.endpoint, &t.bucket)?;
        Ok(RunReport {
            run_id,
            objects_written: written,
            bytes_written: bytes,
            index_written,
            receipts_issued: receipts,
        })
    }

    fn write_run(
        &self,
        s3: &S3,
        kb: &Key,
        key: &pme_catalog::BackupKeyRecord,
        run_id: &str,
        todo: &[(ContentHash, u64)],
        last_index: &mut Option<String>,
    ) -> Result<(u64, u64, bool), HubError> {
        let inner = &self.inner;
        let store = OriginalStore::open(&inner.dir.join("originals")).map_err(other)?;
        let staging = inner.dir.join(BACKUP_STAGING);
        std::fs::create_dir_all(&staging)?;
        let (mut written, mut bytes) = (0u64, 0u64);
        for (hash, size) in todo {
            let name = index_key_name(kb, hash.as_str());
            let dek = Key::generate();
            let wrapped = kb.wrap(label::DEK, &dek);
            let enc = staging.join(format!("{}.enc", random_hex(8)));
            let back = staging.join(format!("{}.back", random_hex(8)));
            let r = (|| -> Result<String, HubError> {
                let mut src = std::io::BufReader::new(store.open(hash).map_err(other)?);
                let mut w = hashing(std::io::BufWriter::new(std::fs::File::create(&enc)?));
                object::encrypt(&dek, &mut src, &mut w).map_err(other)?;
                w.flush()?;
                let sha = hex(&w.hash.clone().finalize());
                drop(w);
                let version = s3.put_file(&name, &enc, &sha).map_err(s3err)?;
                // Condition 5: read back, decrypt, compare with the content hash.
                s3.get_to_file(&name, &back).map_err(s3err)?;
                let (h, n) = decrypt_and_hash(&dek, &back, None)?;
                if h != hash.as_str() || n != *size {
                    return Err(other(format!(
                        "the copy of {} did not verify",
                        hash.as_str()
                    )));
                }
                Ok(version)
            })();
            let _ = std::fs::remove_file(&enc);
            let _ = std::fs::remove_file(&back);
            let version = r?;
            let now = inner.clock.now();
            inner.lock().library.catalog_mut().record_backup_object(
                hash.as_str(),
                &name,
                &kb.id(),
                &wrapped,
                &version,
                *size,
                run_id,
                now,
            )?;
            written += 1;
            bytes += size;
        }
        // The run's index: the key store, the manifest and the metadata export (condition 1).
        let (objects, assets) = {
            let st = inner.lock();
            let c = st.library.catalog();
            (c.backup_objects()?, inner.export(c)?)
        };
        let objects: Vec<IndexObject> = objects
            .iter()
            .filter(|o| o.verified_at.is_some())
            .map(|o| IndexObject {
                name: o.object_name.clone(),
                content_hash: o.content_hash.clone(),
                size: o.size,
                dek_under_kb: hex(&o.dek_under_kb),
            })
            .collect();
        // A run that adds nothing and changes nothing writes no new index (the 10-minute loop
        // would otherwise add one locked object per run).
        let digest = hex(&Sha256::digest(
            serde_json::to_vec(&(&objects, &assets)).map_err(other)?,
        ));
        if todo.is_empty() && last_index.as_deref() == Some(digest.as_str()) {
            return Ok((0, 0, false));
        }
        let now = inner.clock.now();
        let index = Index {
            format: "pme-interim-index-v1".into(),
            run_id: run_id.into(),
            created_at: now,
            objects,
            assets,
        };
        let sealed = kb.seal(INDEX_LABEL, &serde_json::to_vec(&index).map_err(other)?);
        let doc = KeyStoreDoc {
            format: "pme-interim-keystore-v1".into(),
            run_id: run_id.into(),
            created_at: now,
            key_id: key.key_id.clone(),
            kb_under_recovery: hex(&key.kb_under_recovery),
            verifier: key.verifier.clone(),
            index: hex(&sealed),
        };
        let name = format!("runs/{run_id}/index.json");
        let text = serde_json::to_vec(&doc).map_err(other)?;
        s3.put_bytes(&name, text.clone()).map_err(s3err)?;
        if s3.get_bytes(&name).map_err(s3err)? != text {
            return Err(other("the run index did not read back"));
        }
        *last_index = Some(digest);
        Ok((written, bytes, true))
    }

    /// `pme_hub backup verify`: reads every copy back and checks it (condition 5, periodic part).
    /// Returns (verified, failed).
    pub fn backup_verify(&self) -> Result<(u64, u64), HubError> {
        let inner = &self.inner;
        let _one = inner.backup_lock.lock().unwrap_or_else(|p| p.into_inner());
        let kb = inner.kb()?;
        let s3 = inner.s3()?;
        let objects = inner.lock().library.catalog().backup_objects()?;
        let staging = inner.dir.join(BACKUP_STAGING);
        std::fs::create_dir_all(&staging)?;
        let (mut ok, mut bad) = (0, 0);
        for o in objects {
            let back = staging.join(format!("{}.verify", random_hex(8)));
            let good = (|| -> Result<bool, HubError> {
                s3.get_to_file(&o.object_name, &back).map_err(s3err)?;
                let dek = kb.unwrap(label::DEK, &o.dek_under_kb).map_err(other)?;
                let (h, n) = decrypt_and_hash(&dek, &back, None)?;
                Ok(h == o.content_hash && n == o.size)
            })()
            .unwrap_or(false);
            let _ = std::fs::remove_file(&back);
            let now = inner.clock.now();
            inner
                .lock()
                .library
                .catalog_mut()
                .record_backup_verification(&o.content_hash, good, now)?;
            if good { ok += 1 } else { bad += 1 }
        }
        Ok((ok, bad))
    }
}

fn parse_time_source(s: &str) -> Option<TimeSource> {
    TimeSource::parse(s)
}

/// `pme_hub restore`: rebuilds a library in `to` (missing or empty) from the bucket and the
/// Recovery_Code only. No Hub, no live Catalog, no replication component is used.
pub fn restore(cfg: S3Config, code: &str, to: &Path) -> Result<RestoreReport, HubError> {
    if to.exists() && std::fs::read_dir(to)?.next().is_some() {
        return Err(other(
            "restore needs an empty folder; nothing is ever overwritten",
        ));
    }
    let s3 = S3::new(cfg).map_err(s3err)?;
    let mut runs: Vec<String> = s3
        .list("runs/")
        .map_err(s3err)?
        .into_iter()
        .filter(|k| k.ends_with("/index.json"))
        .collect();
    runs.sort();
    let latest = runs
        .pop()
        .ok_or_else(|| other("the target holds no backup run"))?;
    let doc: KeyStoreDoc =
        serde_json::from_slice(&s3.get_bytes(&latest).map_err(s3err)?).map_err(other)?;
    let kr = RecoverySecret::check(code, &doc.verifier).map_err(other)?;
    let kb = kr
        .kek()
        .unwrap(
            label::KB_UNDER_RECOVERY,
            &unhex(&doc.kb_under_recovery).ok_or_else(|| other("bad key store"))?,
        )
        .map_err(other)?;
    drop(kr);
    if kb.id() != doc.key_id {
        return Err(other("the key store does not match its key id"));
    }
    let index: Index = serde_json::from_slice(
        &kb.open(
            INDEX_LABEL,
            &unhex(&doc.index).ok_or_else(|| other("bad index"))?,
        )
        .map_err(other)?,
    )
    .map_err(other)?;

    std::fs::create_dir_all(to)?;
    let mut catalog = CatalogWriter::open(&to.join("catalog.db"))?;
    let store = OriginalStore::open(&to.join("originals")).map_err(other)?;
    let staging: PathBuf = to.join("restore-staging");
    std::fs::create_dir_all(&staging)?;
    let mut report = RestoreReport {
        run_id: doc.run_id.clone(),
        assets: 0,
        revisions: 0,
        objects: 0,
        bytes: 0,
        failures: Vec::new(),
        statement: String::new(),
    };
    let mut restored = std::collections::HashSet::new();
    for o in &index.objects {
        let enc = staging.join("object.enc");
        let plain = staging.join("object.plain");
        let r = (|| -> Result<(), HubError> {
            s3.get_to_file(&o.name, &enc).map_err(s3err)?;
            let dek = kb
                .unwrap(
                    label::DEK,
                    &unhex(&o.dek_under_kb).ok_or_else(|| other("bad key"))?,
                )
                .map_err(other)?;
            let (h, n) = decrypt_and_hash(&dek, &enc, Some(&plain))?;
            if h != o.content_hash || n != o.size {
                return Err(other("checksum mismatch"));
            }
            let expected = ContentHash::parse(&o.content_hash)?;
            let mut f = std::fs::File::open(&plain)?;
            store.put(&mut f, Some(&expected)).map_err(other)?;
            Ok(())
        })();
        let _ = std::fs::remove_file(&enc);
        let _ = std::fs::remove_file(&plain);
        match r {
            Ok(()) => {
                restored.insert(o.content_hash.clone());
                report.objects += 1;
                report.bytes += o.size;
            }
            Err(e) => report
                .failures
                .push(format!("object {}: {e}", o.content_hash)),
        }
    }
    let _ = std::fs::remove_dir(&staging);
    for a in &index.assets {
        if let Some(missing) = a
            .revisions
            .iter()
            .find(|r| !restored.contains(&r.content_hash))
        {
            report.failures.push(format!(
                "asset {}: object {} not restored",
                a.asset_id, missing.content_hash
            ));
            continue;
        }
        let bad = || other(format!("asset {} has an unknown value", a.asset_id));
        let asset = RestoredAsset {
            asset_id: a.asset_id.clone(),
            lifecycle: Lifecycle::parse(&a.lifecycle).ok_or_else(bad)?,
            privacy: Privacy::parse(&a.privacy).ok_or_else(bad)?,
            tier: Tier::parse(&a.tier).ok_or_else(bad)?,
            revisions: a
                .revisions
                .iter()
                .map(|r| {
                    Ok(RestoredRevision {
                        revision_id: r.revision_id.clone(),
                        number: r.number,
                        provenance: Provenance::parse(&r.provenance).ok_or_else(bad)?,
                        captured: match (
                            &r.captured_at,
                            r.captured_source.as_deref().and_then(parse_time_source),
                        ) {
                            (Some(t), Some(s)) => Some((t.clone(), s)),
                            _ => None,
                        },
                        component: NewComponent {
                            content_hash: ContentHash::parse(&r.content_hash)?,
                            size: r.size,
                            role: Role::parse(&r.role).ok_or_else(bad)?,
                            original_name: r.original_name.clone(),
                        },
                        metadata: NewMetadata {
                            status: r
                                .metadata_status
                                .as_deref()
                                .and_then(MetadataStatus::parse)
                                .unwrap_or(MetadataStatus::FileTimeOnly),
                            reason: None,
                            extractor: r
                                .metadata_extractor
                                .clone()
                                .unwrap_or_else(|| "restore".into()),
                            duration_ms: r.duration_ms,
                            width: r.width,
                            height: r.height,
                        },
                    })
                })
                .collect::<Result<Vec<_>, HubError>>()?,
        };
        match catalog.commit_restored_asset(&asset, LOCATION, &doc.run_id) {
            Ok(()) => {
                report.assets += 1;
                report.revisions += a.revisions.len() as u64;
            }
            Err(e) => report.failures.push(format!("asset {}: {e}", a.asset_id)),
        }
    }
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    report.statement = format!(
        "interim copy, restore tested on {}: {} assets, {} revisions and {} objects restored from run {} with {} failures",
        &crate::s3::amz_date(now)[..8],
        report.assets,
        report.revisions,
        report.objects,
        report.run_id,
        report.failures.len()
    );
    catalog.append_audit(
        "restore.completed",
        &report.run_id,
        &pme_catalog::json_string(&report.statement),
    )?;
    Ok(report)
}
