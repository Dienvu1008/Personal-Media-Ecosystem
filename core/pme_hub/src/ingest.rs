//! Sync and Ingest_Receipt at the Hub (increment 02.2; phase-02-2-sync-proposal.md S2 to S13).
//!
//! The registry and session checks of 02.1 run first on every request. Then:
//! * the offline-period gate: a Device past its Maximum_Offline_Period, or one already marked,
//!   may read Tombstones and the manifest and confirm a checkpoint, and nothing else (INV-030);
//! * offers, chunks and the status of an operation: chunks are verified against their declared
//!   SHA-256 before they are kept; when all are held the whole content is verified, synced to disk,
//!   the Ingest_Receipt recorded, and the commit gate runs (INV-006, INV-008);
//! * the manifest (changes of Normal assets only), the Tombstones and the checkpoint.
//!
//! Catalog writes happen under the Hub lock. Chunk hashing, writing and the whole-file hash happen
//! outside it.

use crate::hub::{Conn, Hub, HubError, Inner, Reply, Scope, State, json, random_hex, refusal};
use pme_catalog::{
    AssetSummary, DeviceRecord, IngestRecord, IngestState, NewIngestOffer, OfferOutcome, Privacy,
};
use pme_link::protocol::{
    CHUNK_SIZE, CheckpointAnswer, CheckpointRequest, IngestOffer, IngestReceipt, IngestStatus,
    Manifest, ManifestEntry, PROTOCOL_VERSION, RECEIPT_MEANING, Tombstone, Tombstones, reason,
};
use sha2::{Digest, Sha256};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::PathBuf;

/// Manifest entries per answer.
const MANIFEST_PAGE: u32 = 1000;

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn is_hex(s: &str, len: usize) -> bool {
    s.len() == len
        && s.bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// `/v1/ingest/<op>/chunks/<n>` into its parts.
pub(crate) fn parse_chunk_path(path: &str) -> Option<(&str, u32)> {
    let rest = path.strip_prefix("/v1/ingest/")?;
    let (op, n) = rest.split_once("/chunks/")?;
    if !is_hex(op, 32) {
        return None;
    }
    Some((op, n.parse().ok()?))
}

fn status_of(rec: &IngestRecord) -> IngestStatus {
    IngestStatus {
        protocol: PROTOCOL_VERSION,
        op_id: rec.op_id.clone(),
        state: rec.state.as_str().to_string(),
        missing: if rec.state == IngestState::Receiving {
            rec.missing()
        } else {
            Vec::new()
        },
        receipt: match (&rec.receipt_id, rec.staged_at) {
            (Some(id), Some(at)) => Some(IngestReceipt {
                receipt_id: id.clone(),
                op_id: rec.op_id.clone(),
                content_hash: rec.content_hash.clone(),
                staged_at: at,
                meaning: RECEIPT_MEANING.to_string(),
            }),
            _ => None,
        },
        hub_asset_id: rec.asset_id.clone(),
        hub_revision_id: rec.revision_id.clone(),
        reject_reason: rec.reject_reason.clone(),
    }
}

impl Inner {
    fn staged_path(&self, op_id: &str) -> PathBuf {
        self.staging.join(format!("{op_id}.part"))
    }

    /// True when the Device must reconcile first. Marks it when its offline time exceeds the
    /// period of its class, measured from the Hub's last completed sync, or from pairing.
    pub(crate) fn offline_check(&self, st: &mut State, rec: &DeviceRecord, now: i64) -> bool {
        if rec.reconcile_required {
            return true;
        }
        let cat = st.library.catalog_mut();
        let Ok(period) = cat.offline_period(&rec.device_class) else {
            return true;
        };
        // No record means "exceeded" (deletion-lifecycle 3.3); pairing is the first record (A-SY03).
        let Some(since) = rec.last_sync_at.or(rec.paired_at) else {
            let _ = cat.require_reconcile(&rec.device_id, -1);
            return true;
        };
        if now - since > period {
            let _ = cat.require_reconcile(&rec.device_id, now - since);
            return true;
        }
        false
    }

    /// Authorization for a change (offer or chunk): the session checks, then the offline gate.
    fn authorize_change(
        &self,
        st: &mut State,
        conn: &Conn,
        what: &str,
        bearer: Option<&str>,
    ) -> Result<DeviceRecord, Reply> {
        let (rec, _) = self.authorize(st, conn, what, bearer, Scope::Ingest)?;
        let now = self.clock.now();
        if self.offline_check(st, &rec, now) {
            self.audit_refusal(st, &conn.fingerprint, conn.peer, what, "reconcile-first");
            return Err(refusal(409, reason::RECONCILE_FIRST));
        }
        Ok(rec)
    }

    pub(crate) fn manifest(
        &self,
        conn: &Conn,
        what: &str,
        bearer: Option<&str>,
        query: Option<&str>,
    ) -> Reply {
        let mut st = self.lock();
        if let Err(r) = self.authorize(&mut st, conn, what, bearer, Scope::Sync) {
            return r;
        }
        let after = query
            .and_then(|q| q.split('&').find_map(|kv| kv.strip_prefix("after=")))
            .and_then(|v| v.parse::<u64>().ok())
            .unwrap_or(0);
        let cat = st.library.catalog();
        let (Ok(changes), Ok(head)) = (
            cat.changes_after(after, MANIFEST_PAGE + 1),
            cat.head_change(),
        ) else {
            return refusal(500, reason::REFUSED);
        };
        let more = changes.len() > MANIFEST_PAGE as usize;
        let entries: Vec<ManifestEntry> = changes
            .into_iter()
            .take(MANIFEST_PAGE as usize)
            .map(|c| ManifestEntry {
                seq: c.seq,
                hub_asset_id: c.asset_id,
                change: c.kind,
                at: c.at,
            })
            .collect();
        // A complete answer is confirmed at the log head, which also covers changes of assets
        // the Device may not see; a partial one at its last entry.
        let head = if more {
            entries.last().map(|e| e.seq).unwrap_or(after)
        } else {
            head.max(after)
        };
        json(
            200,
            &Manifest {
                protocol: PROTOCOL_VERSION,
                entries,
                head,
                more,
            },
        )
    }

    pub(crate) fn tombstones(&self, conn: &Conn, what: &str, bearer: Option<&str>) -> Reply {
        let mut st = self.lock();
        let token = match self.authorize(&mut st, conn, what, bearer, Scope::Sync) {
            Ok((_, t)) => t,
            Err(r) => return r,
        };
        let cat = st.library.catalog();
        let Ok(all) = cat.tombstones() else {
            return refusal(500, reason::REFUSED);
        };
        // Identities of Hidden and Vault assets stay out (INV-005).
        let list: Vec<Tombstone> = all
            .into_iter()
            .filter(|t| {
                cat.get_asset(&t.asset_ref)
                    .ok()
                    .flatten()
                    .is_some_and(|a| a.privacy == Privacy::Normal)
            })
            .map(|t| Tombstone {
                hub_asset_id: t.asset_ref,
                hub_revision_id: t.revision_ref,
                authority_epoch: t.authority_epoch,
                deletion_time: t.deletion_time,
            })
            .collect();
        if let Some(s) = st.sessions.get_mut(&token) {
            s.tombstones_fetched = true;
        }
        json(
            200,
            &Tombstones {
                protocol: PROTOCOL_VERSION,
                tombstones: list,
            },
        )
    }

    /// A completed sync. Reconciliation ends only with a checkpoint at the log head, in a session
    /// that fetched the Tombstones (deletion-lifecycle 5.2).
    pub(crate) fn checkpoint(
        &self,
        conn: &Conn,
        what: &str,
        bearer: Option<&str>,
        body: &[u8],
    ) -> Reply {
        let now = self.clock.now();
        let mut st = self.lock();
        let (rec, token) = match self.authorize(&mut st, conn, what, bearer, Scope::Sync) {
            Ok(x) => x,
            Err(r) => return r,
        };
        let req: CheckpointRequest = match self.parse(&mut st, conn, what, body) {
            Ok(r) => r,
            Err(r) => return r,
        };
        let pending = self.offline_check(&mut st, &rec, now);
        let fetched = st
            .sessions
            .get(&token)
            .is_some_and(|s| s.tombstones_fetched);
        let head = st.library.catalog().head_change().unwrap_or(0);
        let reconciled = pending && fetched && req.seq == head;
        if let Err(e) =
            st.library
                .catalog_mut()
                .confirm_checkpoint(&rec.device_id, req.seq, reconciled, now)
        {
            self.audit_refusal(&mut st, &conn.fingerprint, conn.peer, what, &e.to_string());
            return refusal(400, reason::BAD_REQUEST);
        }
        let after = st.library.catalog().device(&rec.device_id).ok().flatten();
        json(
            200,
            &CheckpointAnswer {
                protocol: PROTOCOL_VERSION,
                checkpoint: after.as_ref().map(|d| d.checkpoint_seq).unwrap_or(req.seq),
                reconcile_required: after.map(|d| d.reconcile_required).unwrap_or(true),
            },
        )
    }

    pub(crate) fn offer(
        &self,
        conn: &Conn,
        what: &str,
        bearer: Option<&str>,
        body: &[u8],
    ) -> Reply {
        let now = self.clock.now();
        let rec = {
            let mut st = self.lock();
            let device = match self.authorize_change(&mut st, conn, what, bearer) {
                Ok(d) => d,
                Err(r) => return r,
            };
            // PR-1, 02-A11: no valuable media into a Hub that cannot protect them.
            if self.opts.require_interim_backup && !self.protection_path(&st) {
                self.audit_refusal(
                    &mut st,
                    &conn.fingerprint,
                    conn.peer,
                    what,
                    "no-protection-path",
                );
                return refusal(409, reason::NO_PROTECTION_PATH);
            }
            let o: IngestOffer = match self.parse(&mut st, conn, what, body) {
                Ok(o) => o,
                Err(r) => return r,
            };
            let privacy = match o.privacy.as_str() {
                "Normal" => Privacy::Normal,
                "Hidden" => Privacy::Hidden,
                _ => {
                    self.audit_refusal(&mut st, &conn.fingerprint, conn.peer, what, "privacy");
                    return refusal(400, reason::BAD_REQUEST);
                }
            };
            if o.chunk_size == 0 || o.chunk_size > CHUNK_SIZE {
                self.audit_refusal(&mut st, &conn.fingerprint, conn.peer, what, "chunk-size");
                return refusal(400, reason::BAD_REQUEST);
            }
            // The target of a later revision must exist, must not be deleted and must not be in
            // the trash (S13). Nothing is recorded for a refused offer.
            if let Some(target) = &o.hub_asset_id {
                let cat = st.library.catalog();
                let why = match cat.asset_summary(target) {
                    Ok(Some(AssetSummary {
                        tombstoned: true, ..
                    })) => Some((409, reason::TOMBSTONED)),
                    Ok(Some(a)) if a.lifecycle != pme_catalog::Lifecycle::Active => {
                        Some((409, reason::ASSET_TRASHED))
                    }
                    Ok(Some(_)) => None,
                    _ => Some((404, reason::NOT_FOUND)),
                };
                if let Some((status, code)) = why {
                    self.audit_refusal(&mut st, &conn.fingerprint, conn.peer, what, code);
                    return refusal(status, code);
                }
            }
            let result = st
                .library
                .catalog_mut()
                .record_ingest_offer(&NewIngestOffer {
                    op_id: &o.op_id,
                    device_id: &device.device_id,
                    target_asset: o.hub_asset_id.as_deref(),
                    content_hash: &o.content_hash,
                    size: o.size,
                    chunk_size: o.chunk_size,
                    chunk_hashes: &o.chunk_hashes,
                    original_name: &o.original_name,
                    source_mtime_ns: o.source_mtime_ns,
                    privacy,
                    now,
                });
            match result {
                Ok(OfferOutcome::New(r)) | Ok(OfferOutcome::Existing(r)) => r,
                Ok(OfferOutcome::Conflict) => {
                    self.audit_refusal(
                        &mut st,
                        &conn.fingerprint,
                        conn.peer,
                        what,
                        "operation-conflict",
                    );
                    return refusal(409, reason::OPERATION_CONFLICT);
                }
                Err(e) => {
                    self.audit_refusal(&mut st, &conn.fingerprint, conn.peer, what, &e.to_string());
                    return refusal(400, reason::BAD_REQUEST);
                }
            }
        };
        // An empty file has no chunks: it is complete at once.
        if rec.state == IngestState::Receiving && rec.missing().is_empty() {
            return json(200, &status_of(&self.finish(&rec)));
        }
        // Staged but not committed (for example the Hub stopped in between): commit now.
        if rec.state == IngestState::Staged {
            return json(200, &status_of(&self.commit_staged(&rec)));
        }
        json(200, &status_of(&rec))
    }

    pub(crate) fn ingest_status(
        &self,
        conn: &Conn,
        what: &str,
        bearer: Option<&str>,
        op_id: &str,
    ) -> Reply {
        let mut st = self.lock();
        let (device, _) = match self.authorize(&mut st, conn, what, bearer, Scope::Ingest) {
            Ok(x) => x,
            Err(r) => return r,
        };
        match st.library.catalog().ingest_operation(op_id) {
            Ok(Some(rec)) if rec.device_id == device.device_id => json(200, &status_of(&rec)),
            _ => {
                self.audit_refusal(&mut st, &conn.fingerprint, conn.peer, what, "not-found");
                refusal(404, reason::NOT_FOUND)
            }
        }
    }

    pub(crate) fn chunk(
        &self,
        conn: &Conn,
        what: &str,
        bearer: Option<&str>,
        op_id: &str,
        index: u32,
        body: &[u8],
    ) -> Reply {
        let rec = {
            let mut st = self.lock();
            let device = match self.authorize_change(&mut st, conn, what, bearer) {
                Ok(d) => d,
                Err(r) => return r,
            };
            match st.library.catalog().ingest_operation(op_id) {
                Ok(Some(rec)) if rec.device_id == device.device_id => rec,
                _ => {
                    self.audit_refusal(&mut st, &conn.fingerprint, conn.peer, what, "not-found");
                    return refusal(404, reason::NOT_FOUND);
                }
            }
        };
        if rec.state == IngestState::Staged {
            return json(200, &status_of(&self.commit_staged(&rec)));
        }
        if rec.state != IngestState::Receiving {
            // A retried chunk of a finished operation gets the recorded outcome (INV-006).
            return json(200, &status_of(&rec));
        }
        let i = index as usize;
        let expected_len = if i + 1 == rec.chunk_hashes.len() {
            rec.size - rec.chunk_size * i as u64
        } else {
            rec.chunk_size
        };
        if i >= rec.chunk_hashes.len()
            || body.len() as u64 != expected_len
            || hex(&Sha256::digest(body)) != rec.chunk_hashes[i]
        {
            let mut st = self.lock();
            self.audit_refusal(
                &mut st,
                &conn.fingerprint,
                conn.peer,
                what,
                "chunk-checksum",
            );
            return refusal(422, reason::CHUNK_CHECKSUM);
        }
        if let Err(e) = self.write_chunk(&rec, index, body) {
            let mut st = self.lock();
            self.audit_refusal(
                &mut st,
                &conn.fingerprint,
                conn.peer,
                what,
                &format!("staging: {e}"),
            );
            return refusal(500, reason::REFUSED);
        }
        let rec = match self
            .lock()
            .library
            .catalog_mut()
            .mark_chunk_received(op_id, index)
        {
            Ok(r) => r,
            // Finished by a concurrent request: report what is recorded.
            Err(_) => match self.lock().library.catalog().ingest_operation(op_id) {
                Ok(Some(r)) => return json(200, &status_of(&r)),
                _ => return refusal(500, reason::REFUSED),
            },
        };
        if rec.missing().is_empty() {
            return json(200, &status_of(&self.finish(&rec)));
        }
        json(200, &status_of(&rec))
    }

    fn write_chunk(&self, rec: &IngestRecord, index: u32, bytes: &[u8]) -> std::io::Result<()> {
        let mut f = std::fs::OpenOptions::new()
            .create(true)
            .truncate(false)
            .write(true)
            .open(self.staged_path(&rec.op_id))?;
        if f.metadata()?.len() != rec.size {
            f.set_len(rec.size)?;
        }
        f.seek(SeekFrom::Start(rec.chunk_size * index as u64))?;
        f.write_all(bytes)
    }

    /// All chunks are held: whole-content check, receipt, commit gate. Returns the new record.
    fn finish(&self, rec: &IngestRecord) -> IngestRecord {
        let path = self.staged_path(&rec.op_id);
        let reread = |inner: &Inner| {
            inner
                .lock()
                .library
                .catalog()
                .ingest_operation(&rec.op_id)
                .ok()
                .flatten()
                .unwrap_or_else(|| rec.clone())
        };
        let whole = (|| -> std::io::Result<String> {
            let mut f = std::fs::OpenOptions::new()
                .create(true)
                .truncate(false)
                .read(true)
                .write(true)
                .open(&path)?;
            if f.metadata()?.len() != rec.size {
                f.set_len(rec.size)?;
            }
            let mut h = Sha256::new();
            let mut buf = vec![0u8; 1 << 20];
            loop {
                let n = f.read(&mut buf)?;
                if n == 0 {
                    break;
                }
                h.update(&buf[..n]);
            }
            // Durable before the receipt says the Hub has the bytes (device-sync 4.1).
            f.sync_all()?;
            Ok(hex(&h.finalize()))
        })();
        let now = self.clock.now();
        let mut st = self.lock();
        let found = match whole {
            Ok(h) => h,
            Err(_) => return reread(self),
        };
        if found != rec.content_hash {
            let _ = st
                .library
                .catalog_mut()
                .reset_ingest_chunks(&rec.op_id, &found);
            drop(st);
            let _ = std::fs::remove_file(&path);
            return reread(self);
        }
        let receipt = random_hex(16);
        let staged = match st
            .library
            .catalog_mut()
            .stage_ingest(&rec.op_id, &receipt, now)
        {
            Ok(r) => r,
            // Already staged by a concurrent request.
            Err(_) => {
                drop(st);
                return reread(self);
            }
        };
        drop(st);
        self.commit_staged(&staged)
    }

    /// The commit gate (S7) for a Staged operation. The library re-checks the bytes while it
    /// stores them. On refusal nothing is created and the staged file is kept (device-sync 4.2).
    fn commit_staged(&self, staged: &IngestRecord) -> IngestRecord {
        let path = self.staged_path(&staged.op_id);
        let now = self.clock.now();
        let mut st = self.lock();
        match st.library.ingest_staged(&path, staged, now) {
            Ok(_) => {
                drop(st);
                let _ = std::fs::remove_file(&path);
            }
            Err(e) => {
                let _ = st
                    .library
                    .catalog_mut()
                    .reject_ingest(&staged.op_id, &e.to_string());
                drop(st);
            }
        }
        self.lock()
            .library
            .catalog()
            .ingest_operation(&staged.op_id)
            .ok()
            .flatten()
            .unwrap_or_else(|| staged.clone())
    }
}

// ---- administration of assets and offline periods (S9, S10, S12) ------------------------------

impl Hub {
    /// Normal assets, and how many Hidden or Vault assets are left out of the listing.
    pub fn assets(&self) -> Result<(Vec<AssetSummary>, u64), HubError> {
        Ok(self.inner.lock().library.catalog().list_assets()?)
    }

    /// One asset by id, in any privacy class.
    pub fn asset(&self, asset_id: &str) -> Result<Option<AssetSummary>, HubError> {
        Ok(self
            .inner
            .lock()
            .library
            .catalog()
            .asset_summary(asset_id)?)
    }

    pub fn trash(&self, asset_id: &str, actor: &str) -> Result<(), HubError> {
        let now = self.inner.clock.now();
        Ok(self
            .inner
            .lock()
            .library
            .catalog_mut()
            .trash_asset(asset_id, actor, now)?)
    }

    pub fn restore(&self, asset_id: &str, actor: &str) -> Result<(), HubError> {
        let now = self.inner.clock.now();
        Ok(self
            .inner
            .lock()
            .library
            .catalog_mut()
            .restore_asset(asset_id, actor, now)?)
    }

    /// "Delete now": a Tombstone per revision. Returns how many.
    pub fn delete_now(&self, asset_id: &str, actor: &str) -> Result<usize, HubError> {
        let now = self.inner.clock.now();
        let command = random_hex(16);
        Ok(self
            .inner
            .lock()
            .library
            .catalog_mut()
            .tombstone_asset(asset_id, actor, &command, now)?)
    }

    pub fn set_privacy(
        &self,
        asset_id: &str,
        privacy: Privacy,
        actor: &str,
    ) -> Result<(), HubError> {
        let now = self.inner.clock.now();
        Ok(self
            .inner
            .lock()
            .library
            .catalog_mut()
            .set_privacy(asset_id, privacy, actor, now)?)
    }

    pub fn offline_period(&self, class: &str) -> Result<i64, HubError> {
        Ok(self.inner.lock().library.catalog().offline_period(class)?)
    }

    pub fn set_offline_period(
        &self,
        class: &str,
        seconds: i64,
        actor: &str,
    ) -> Result<(), HubError> {
        Ok(self
            .inner
            .lock()
            .library
            .catalog_mut()
            .set_offline_period(class, seconds, actor)?)
    }
}
