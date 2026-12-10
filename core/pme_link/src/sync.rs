//! The Device sync engine (increment 02.2, proposal S1 to S15).
//!
//! One run: start a session; reconcile when the Hub says so (Tombstones, manifest, checkpoint
//! before anything is sent); apply the manifest; queue every new revision; send each pending one
//! as an operation with its stable identifier, in chunks with a SHA-256 each, sending only the
//! chunks the Hub is missing; record the Ingest_Receipt and the commit; apply the manifest again
//! and confirm the checkpoint.
//!
//! It works on the open library through its single Catalog writer and its store, so in the app it
//! runs on the library's writer thread. An Ingest_Receipt is stored as transport evidence only.

use crate::client::{HubClient, LinkError};
use crate::device::{DeviceDir, Session};
use crate::protocol::{CHUNK_SIZE, IngestOffer, IngestStatus, PROTOCOL_VERSION, reason};
use pme_catalog::{CatalogWriter, ContentHash, OfferState, PendingOffer, Privacy};
use pme_storage::{OriginalObjects, OriginalStore};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::io::{Read, Seek, SeekFrom};

/// Progress of a run, reported after each revision.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SyncProgress {
    /// Revisions waiting at the start of the run.
    pub total: u64,
    pub done: u64,
    /// Committed at the Hub in this run.
    pub committed: u64,
    /// Bytes of chunks sent in this run.
    pub sent_bytes: u64,
    /// Revisions waiting for a decision of the user (deleted at the Hub).
    pub conflicts: u64,
    /// Revisions not sent this time; they are tried again by the next run.
    pub failed: u64,
    /// The run started with a reconciliation.
    pub reconciled: bool,
    /// Protection_Receipts received and verified in this run.
    pub receipts: u64,
    pub finished: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SyncReport {
    pub progress: SyncProgress,
    /// (file name, reason) for every revision not sent.
    pub failures: Vec<(String, String)>,
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn catalog_err(e: pme_catalog::Error) -> LinkError {
    LinkError::Protocol(format!("local catalog: {e}"))
}

fn is_refusal(e: &LinkError, code: &str) -> bool {
    matches!(e, LinkError::Refused { reason, .. } if reason == code)
}

/// One call with the session token; an expired token is renewed once.
fn call<T>(
    s: &mut Session<'_>,
    f: impl Fn(&mut HubClient, &str) -> Result<T, LinkError>,
) -> Result<T, LinkError> {
    match s.call(&f) {
        Err(e) if is_refusal(&e, reason::TOKEN_EXPIRED) => {
            s.renew()?;
            s.call(&f)
        }
        other => other,
    }
}

/// Applies every manifest change after `after`. Returns the sequence to confirm.
fn apply_manifest(
    s: &mut Session<'_>,
    catalog: &mut CatalogWriter,
    mut after: u64,
) -> Result<u64, LinkError> {
    loop {
        let m = call(s, |c, t| c.manifest(t, after))?;
        for e in &m.entries {
            catalog
                .apply_hub_change(&e.hub_asset_id, &e.change, e.seq)
                .map_err(catalog_err)?;
        }
        after = m.head;
        if !m.more {
            return Ok(after);
        }
    }
}

/// Reconciliation mode (deletion-lifecycle 5.2): Tombstones, the whole manifest, then the
/// checkpoint at the head. Nothing is sent before it completes.
fn reconcile(s: &mut Session<'_>, catalog: &mut CatalogWriter) -> Result<(), LinkError> {
    let t = call(s, |c, t| c.tombstones(t))?;
    for x in &t.tombstones {
        catalog
            .apply_hub_change(&x.hub_asset_id, "tombstoned", 0)
            .map_err(catalog_err)?;
    }
    let head = apply_manifest(s, catalog, 0)?;
    let a = call(s, |c, t| c.checkpoint(t, head))?;
    if a.reconcile_required {
        return Err(LinkError::Protocol(
            "the Hub did not accept the reconciliation".into(),
        ));
    }
    Ok(())
}

/// The SHA-256 of every chunk and of the whole object, read from the local store.
fn chunk_hashes(store: &OriginalStore, offer: &PendingOffer) -> Result<Vec<String>, String> {
    let hash = ContentHash::parse(&offer.content_hash).map_err(|e| e.to_string())?;
    let mut f = store.open(&hash).map_err(|e| e.to_string())?;
    let mut whole = Sha256::new();
    let mut out = Vec::new();
    let mut buf = vec![0u8; CHUNK_SIZE as usize];
    let mut total = 0u64;
    loop {
        let mut n = 0;
        while n < buf.len() {
            let r = f.read(&mut buf[n..]).map_err(|e| e.to_string())?;
            if r == 0 {
                break;
            }
            n += r;
        }
        if n == 0 {
            break;
        }
        whole.update(&buf[..n]);
        out.push(hex(&Sha256::digest(&buf[..n])));
        total += n as u64;
    }
    if total != offer.size || hex(&whole.finalize()) != offer.content_hash {
        return Err("the local copy does not match its recorded checksum; it was not sent".into());
    }
    Ok(out)
}

fn read_chunk(store: &OriginalStore, hash: &str, index: u32, len: u64) -> Result<Vec<u8>, String> {
    let hash = ContentHash::parse(hash).map_err(|e| e.to_string())?;
    let mut f = store.open(&hash).map_err(|e| e.to_string())?;
    f.seek(SeekFrom::Start(index as u64 * CHUNK_SIZE))
        .map_err(|e| e.to_string())?;
    let mut buf = vec![0u8; len as usize];
    f.read_exact(&mut buf).map_err(|e| e.to_string())?;
    Ok(buf)
}

enum Sent {
    /// The Hub has no qualifying Interim_Backup yet; nothing more is offered in this run.
    NoPath,
    Committed,
    Conflict,
    Failed(String),
}

fn receipt_json(st: &IngestStatus) -> String {
    st.receipt
        .as_ref()
        .and_then(|r| serde_json::to_string(r).ok())
        .unwrap_or_else(|| "null".into())
}

fn send_one(
    s: &mut Session<'_>,
    catalog: &mut CatalogWriter,
    store: &OriginalStore,
    offer: &PendingOffer,
    hub_asset: Option<String>,
    sent_bytes: &mut u64,
) -> Result<Sent, LinkError> {
    let hashes = match chunk_hashes(store, offer) {
        Ok(h) => h,
        Err(e) => return Ok(Sent::Failed(e)),
    };
    let msg = IngestOffer {
        protocol: PROTOCOL_VERSION,
        op_id: offer.op_id.clone(),
        hub_asset_id: hub_asset,
        content_hash: offer.content_hash.clone(),
        size: offer.size,
        chunk_size: CHUNK_SIZE,
        chunk_hashes: hashes,
        original_name: offer.original_name.clone(),
        source_mtime_ns: offer.source_mtime_ns,
        privacy: offer.privacy.as_str().to_string(),
    };
    let mut status = match call(s, |c, t| c.offer(t, &msg)) {
        Ok(st) => st,
        Err(e) if is_refusal(&e, reason::TOMBSTONED) => {
            catalog
                .record_sync_conflict(&offer.revision_id, "deleted at the Hub")
                .map_err(catalog_err)?;
            return Ok(Sent::Conflict);
        }
        Err(e) if is_refusal(&e, reason::NO_PROTECTION_PATH) => return Ok(Sent::NoPath),
        Err(LinkError::Refused { reason: r, .. }) => return Ok(Sent::Failed(r)),
        Err(e) => return Err(e),
    };
    // Send what is missing, one chunk at a time; a refused chunk is tried once more.
    let mut retried = false;
    while status.state == "Receiving" {
        let Some(&n) = status.missing.first() else {
            // Nothing missing but not finished: ask again once.
            status = call(s, |c, t| c.ingest_status(t, &offer.op_id))?;
            if status.state == "Receiving" && status.missing.is_empty() {
                return Ok(Sent::Failed("the Hub did not finish the transfer".into()));
            }
            continue;
        };
        let len = (offer.size - n as u64 * CHUNK_SIZE).min(CHUNK_SIZE);
        let bytes = match read_chunk(store, &offer.content_hash, n, len) {
            Ok(b) => b,
            Err(e) => return Ok(Sent::Failed(e)),
        };
        match call(s, |c, t| c.put_chunk(t, &offer.op_id, n, bytes.clone())) {
            Ok(st) => {
                *sent_bytes += len;
                status = st;
            }
            Err(e) if is_refusal(&e, reason::CHUNK_CHECKSUM) && !retried => retried = true,
            Err(LinkError::Refused { reason: r, .. }) => return Ok(Sent::Failed(r)),
            Err(e) => return Err(e),
        }
    }
    if status.receipt.is_some() && status.state != "Committed" {
        catalog
            .record_sync_staged(&offer.revision_id, &receipt_json(&status))
            .map_err(catalog_err)?;
    }
    match (
        status.state.as_str(),
        &status.hub_asset_id,
        &status.hub_revision_id,
    ) {
        ("Committed", Some(a), Some(r)) => {
            catalog
                .record_sync_committed(&offer.revision_id, a, r, &receipt_json(&status))
                .map_err(catalog_err)?;
            Ok(Sent::Committed)
        }
        ("Rejected", _, _) => Ok(Sent::Failed(format!(
            "the Hub rejected it: {}",
            status.reject_reason.unwrap_or_default()
        ))),
        (other, _, _) => Ok(Sent::Failed(format!("the transfer ended in state {other}"))),
    }
}

/// One sync run of the open library with the paired Hub.
pub fn run(
    dir: &DeviceDir,
    catalog: &mut CatalogWriter,
    store: &OriginalStore,
    progress: &mut dyn FnMut(&SyncProgress),
) -> Result<SyncReport, LinkError> {
    let mut s = dir.connect()?;
    let mut report = SyncReport::default();
    if s.grant().reconcile_required {
        reconcile(&mut s, catalog)?;
        report.progress.reconciled = true;
    }
    let from = s.grant().checkpoint;
    apply_manifest(&mut s, catalog, from)?;
    catalog.queue_sync_offers().map_err(catalog_err)?;
    let pending = catalog.pending_sync_offers().map_err(catalog_err)?;
    report.progress.total = pending.len() as u64;
    progress(&report.progress);

    // Hub asset of each local asset, as Originals commit during this run.
    let mut hub_of: HashMap<String, String> = HashMap::new();
    let mut no_path = false;
    for offer in &pending {
        if no_path {
            report.progress.failed += 1;
            report.progress.done += 1;
            report.failures.push((
                offer.original_name.clone(),
                reason::NO_PROTECTION_PATH.into(),
            ));
            continue;
        }
        let hub_asset = if offer.revision_number == 1 {
            None
        } else {
            offer
                .hub_asset_id
                .clone()
                .or_else(|| hub_of.get(&offer.asset_id).cloned())
        };
        let outcome = if offer.revision_number > 1 && hub_asset.is_none() {
            Sent::Failed("its Original is not at the Hub yet".into())
        } else if offer.privacy == Privacy::Vault || offer.state == OfferState::LocalOnly {
            Sent::Failed("not sent".into())
        } else {
            let mut sent = 0;
            let r = send_one(&mut s, catalog, store, offer, hub_asset, &mut sent);
            report.progress.sent_bytes += sent;
            match r {
                Err(e) if is_refusal(&e, reason::RECONCILE_FIRST) => {
                    // The period ran out during the run: reconcile, then the next run sends.
                    reconcile(&mut s, catalog)?;
                    report.progress.reconciled = true;
                    Sent::Failed("sent again after reconciliation, in the next run".into())
                }
                other => other?,
            }
        };
        match outcome {
            Sent::Committed => {
                report.progress.committed += 1;
                if offer.revision_number == 1
                    && let Some(st) = catalog
                        .pending_sync_offers()
                        .ok()
                        .and_then(|p| p.into_iter().find(|o| o.asset_id == offer.asset_id))
                    && let Some(a) = st.hub_asset_id
                {
                    hub_of.insert(offer.asset_id.clone(), a);
                }
            }
            Sent::Conflict => report.progress.conflicts += 1,
            Sent::NoPath => {
                no_path = true;
                report.progress.failed += 1;
                report.failures.push((
                    offer.original_name.clone(),
                    reason::NO_PROTECTION_PATH.into(),
                ));
            }
            Sent::Failed(why) => {
                report.progress.failed += 1;
                report.failures.push((offer.original_name.clone(), why));
            }
        }
        report.progress.done += 1;
        progress(&report.progress);
    }
    let head = apply_manifest(&mut s, catalog, from)?;
    call(&mut s, |c, t| c.checkpoint(t, head))?;
    if let Some(pin) = dir.paired()? {
        let (kept, _) = crate::protection::fetch_receipts(&mut s, &pin.hub, catalog)?;
        report.progress.receipts = kept;
    }
    report.progress.conflicts = catalog.sync_conflicts().map_err(catalog_err)?.len() as u64;
    report.progress.finished = true;
    progress(&report.progress);
    Ok(report)
}
