//! Sync and Ingest_Receipt in the Catalog (schema 1.4, increment 02.2; phase-02-2-sync-proposal.md
//! S2 to S14).
//!
//! Hub role: ingest operations with their state, trash, restore and Tombstones, the change log
//! read by the manifest, offline periods and Device checkpoints. Device role: one sync offer per
//! local revision and the Device's view of the Hub assets it sent. Every change is one transaction
//! together with its audit event. Times are Unix seconds supplied by the caller.

use crate::audit;
use crate::import::{NewMetadata, RevisionCommitted, insert_revision, record_parts};
use crate::{
    CatalogWriter, Committed, Error, Lifecycle, NewComponent, NewOriginal, Privacy, Result, Tier,
    TimeSource, insert_original, json_string,
};
use rusqlite::{Connection, OptionalExtension, TransactionBehavior, params};

/// The Authority_Epoch of the Catalog Authority_Domain. Phase 02 has one authority holder and no
/// failover, so it is 1 for every Tombstone (deletion-lifecycle 2.1).
pub const AUTHORITY_EPOCH: i64 = 1;

/// Largest number of chunks in one operation (A-SY04: about 60 GiB at 4 MiB).
pub const MAX_CHUNKS: usize = 15_000;

fn is_hex(s: &str, len: usize) -> bool {
    s.len() == len
        && s.bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

// ---- Hub: ingest operations ------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IngestState {
    Receiving,
    Staged,
    Committed,
    Rejected,
}

impl IngestState {
    pub fn as_str(self) -> &'static str {
        match self {
            IngestState::Receiving => "Receiving",
            IngestState::Staged => "Staged",
            IngestState::Committed => "Committed",
            IngestState::Rejected => "Rejected",
        }
    }
    fn parse(s: &str) -> Option<IngestState> {
        match s {
            "Receiving" => Some(IngestState::Receiving),
            "Staged" => Some(IngestState::Staged),
            "Committed" => Some(IngestState::Committed),
            "Rejected" => Some(IngestState::Rejected),
            _ => None,
        }
    }
}

/// An `IngestOffer` from a Device (device-sync section 4, step 1).
#[derive(Debug, Clone)]
pub struct NewIngestOffer<'a> {
    pub op_id: &'a str,
    pub device_id: &'a str,
    /// The Hub asset a later revision belongs to; `None` for an Original.
    pub target_asset: Option<&'a str>,
    pub content_hash: &'a str,
    pub size: u64,
    pub chunk_size: u64,
    pub chunk_hashes: &'a [String],
    pub original_name: &'a str,
    pub source_mtime_ns: i64,
    pub privacy: Privacy,
    pub now: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IngestRecord {
    pub op_id: String,
    pub device_id: String,
    pub target_asset: Option<String>,
    pub content_hash: String,
    pub size: u64,
    pub chunk_size: u64,
    pub chunk_hashes: Vec<String>,
    pub received: Vec<bool>,
    pub original_name: String,
    pub source_mtime_ns: i64,
    pub privacy: Privacy,
    pub state: IngestState,
    pub offered_at: i64,
    pub receipt_id: Option<String>,
    pub staged_at: Option<i64>,
    pub asset_id: Option<String>,
    pub revision_id: Option<String>,
    pub reject_reason: Option<String>,
}

impl IngestRecord {
    /// Indexes of the chunks the Hub does not hold yet.
    pub fn missing(&self) -> Vec<u32> {
        self.received
            .iter()
            .enumerate()
            .filter(|(_, r)| !**r)
            .map(|(i, _)| i as u32)
            .collect()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OfferOutcome {
    /// A new operation, recorded as Receiving.
    New(IngestRecord),
    /// The identifier is known with the same Device and content: its recorded state is returned
    /// and nothing is applied again (device-sync section 2, rule 2).
    Existing(IngestRecord),
    /// The identifier is known with another Device or other content (rule 4). Nothing recorded.
    Conflict,
}

const INGEST_COLUMNS: &str = "op_id, device_id, target_asset, content_hash, size, chunk_size,
    chunk_hashes, received, original_name, source_mtime_ns, privacy_class, state, offered_at,
    receipt_id, staged_at, asset_id, revision_id, reject_reason";

fn ingest_row(r: &rusqlite::Row) -> rusqlite::Result<IngestRecord> {
    let hashes: String = r.get(6)?;
    let received: Vec<u8> = r.get(7)?;
    let privacy: String = r.get(10)?;
    let state: String = r.get(11)?;
    let bad =
        |i| rusqlite::Error::InvalidColumnType(i, "value".into(), rusqlite::types::Type::Text);
    Ok(IngestRecord {
        op_id: r.get(0)?,
        device_id: r.get(1)?,
        target_asset: r.get(2)?,
        content_hash: r.get(3)?,
        size: r.get::<_, i64>(4)? as u64,
        chunk_size: r.get::<_, i64>(5)? as u64,
        chunk_hashes: hashes
            .as_bytes()
            .chunks(64)
            .map(|c| String::from_utf8_lossy(c).into_owned())
            .collect(),
        received: received.into_iter().map(|b| b == 1).collect(),
        original_name: r.get(8)?,
        source_mtime_ns: r.get(9)?,
        privacy: Privacy::parse(&privacy).ok_or_else(|| bad(10))?,
        state: IngestState::parse(&state).ok_or_else(|| bad(11))?,
        offered_at: r.get(12)?,
        receipt_id: r.get(13)?,
        staged_at: r.get(14)?,
        asset_id: r.get(15)?,
        revision_id: r.get(16)?,
        reject_reason: r.get(17)?,
    })
}

pub(crate) fn ingest_operation(conn: &Connection, op_id: &str) -> Result<Option<IngestRecord>> {
    Ok(conn
        .query_row(
            &format!("SELECT {INGEST_COLUMNS} FROM ingest_operation WHERE op_id = ?1"),
            [op_id],
            ingest_row,
        )
        .optional()?)
}

/// Number of chunks for `size` bytes in chunks of `chunk_size`.
pub fn chunk_count(size: u64, chunk_size: u64) -> u64 {
    if chunk_size == 0 {
        return 0;
    }
    size.div_ceil(chunk_size)
}

/// One revision committed from an ingest operation (device-sync 4.2).
#[derive(Debug, Clone)]
pub struct IngestCommit<'a> {
    pub op_id: &'a str,
    pub component: NewComponent,
    pub captured: Option<(String, TimeSource)>,
    pub metadata: NewMetadata,
    pub tier: Tier,
    pub replica_location: &'a str,
    pub now: i64,
}

// ---- Hub: assets, Tombstones, changes ---------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TombstoneRecord {
    pub asset_ref: String,
    pub revision_ref: String,
    pub authority_epoch: i64,
    pub deletion_time: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChangeRecord {
    pub seq: u64,
    pub asset_id: String,
    pub kind: String,
    pub at: i64,
}

/// One asset as the Hub's command-line listing shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssetSummary {
    pub asset_id: String,
    pub lifecycle: Lifecycle,
    pub privacy: Privacy,
    pub tombstoned: bool,
    pub revisions: u32,
    pub original_name: String,
}

pub(crate) fn is_tombstoned(conn: &Connection, asset_id: &str) -> Result<bool> {
    Ok(conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM tombstone WHERE asset_ref = ?1)",
        [asset_id],
        |r| r.get(0),
    )?)
}

pub(crate) fn tombstones(conn: &Connection) -> Result<Vec<TombstoneRecord>> {
    let mut stmt = conn.prepare(
        "SELECT asset_ref, revision_ref, authority_epoch, deletion_time FROM tombstone
         ORDER BY tombstone_id",
    )?;
    let rows = stmt.query_map([], |r| {
        Ok(TombstoneRecord {
            asset_ref: r.get(0)?,
            revision_ref: r.get(1)?,
            authority_epoch: r.get(2)?,
            deletion_time: r.get(3)?,
        })
    })?;
    Ok(rows.collect::<std::result::Result<Vec<_>, _>>()?)
}

/// Changes after `after` for assets that are Normal now. Hidden and Vault assets never appear
/// (INV-005, 02-A8).
pub(crate) fn changes_after(
    conn: &Connection,
    after: u64,
    limit: u32,
) -> Result<Vec<ChangeRecord>> {
    let mut stmt = conn.prepare(
        "SELECT c.seq, c.asset_id, c.kind, c.at FROM sync_change c
         JOIN media_asset a ON a.asset_id = c.asset_id
         WHERE c.seq > ?1 AND a.privacy_class = 'Normal'
         ORDER BY c.seq LIMIT ?2",
    )?;
    let rows = stmt.query_map(params![after as i64, limit], |r| {
        Ok(ChangeRecord {
            seq: r.get::<_, i64>(0)? as u64,
            asset_id: r.get(1)?,
            kind: r.get(2)?,
            at: r.get(3)?,
        })
    })?;
    Ok(rows.collect::<std::result::Result<Vec<_>, _>>()?)
}

pub(crate) fn head_change(conn: &Connection) -> Result<u64> {
    let n: i64 = conn.query_row("SELECT ifnull(max(seq), 0) FROM sync_change", [], |r| {
        r.get(0)
    })?;
    Ok(n as u64)
}

const SUMMARY: &str = "SELECT a.asset_id, a.lifecycle_state, a.privacy_class,
        EXISTS(SELECT 1 FROM tombstone t WHERE t.asset_ref = a.asset_id),
        (SELECT COUNT(*) FROM media_revision r WHERE r.asset_id = a.asset_id),
        (SELECT c.original_name FROM media_revision r
           JOIN media_component c ON c.revision_id = r.revision_id AND c.component_id = 1
          WHERE r.asset_id = a.asset_id AND r.is_original = 1)
     FROM media_asset a";

fn summary_row(r: &rusqlite::Row) -> rusqlite::Result<(AssetSummary, String, String)> {
    Ok((
        AssetSummary {
            asset_id: r.get(0)?,
            lifecycle: Lifecycle::Active,
            privacy: Privacy::Normal,
            tombstoned: r.get(3)?,
            revisions: r.get::<_, i64>(4)? as u32,
            original_name: r.get::<_, Option<String>>(5)?.unwrap_or_default(),
        },
        r.get(1)?,
        r.get(2)?,
    ))
}

fn finish_summary(x: (AssetSummary, String, String)) -> Result<AssetSummary> {
    let (mut s, lc, pv) = x;
    s.lifecycle = Lifecycle::parse(&lc).ok_or(Error::NotACatalog)?;
    s.privacy = Privacy::parse(&pv).ok_or(Error::NotACatalog)?;
    Ok(s)
}

/// Normal assets only, in creation order. Hidden and Vault assets are counted, not listed.
pub(crate) fn list_assets(conn: &Connection) -> Result<(Vec<AssetSummary>, u64)> {
    let mut stmt = conn.prepare(&format!(
        "{SUMMARY} WHERE a.privacy_class = 'Normal' ORDER BY a.created_at, a.asset_id"
    ))?;
    let rows = stmt.query_map([], summary_row)?;
    let mut out = Vec::new();
    for row in rows {
        out.push(finish_summary(row?)?);
    }
    let hidden: i64 = conn.query_row(
        "SELECT COUNT(*) FROM media_asset WHERE privacy_class <> 'Normal'",
        [],
        |r| r.get(0),
    )?;
    Ok((out, hidden as u64))
}

pub(crate) fn asset_summary(conn: &Connection, asset_id: &str) -> Result<Option<AssetSummary>> {
    let row = conn
        .query_row(
            &format!("{SUMMARY} WHERE a.asset_id = ?1"),
            [asset_id],
            summary_row,
        )
        .optional()?;
    row.map(finish_summary).transpose()
}

pub(crate) fn offline_period(conn: &Connection, class: &str) -> Result<i64> {
    // A class with no value uses the most restrictive configured one (deletion-lifecycle 3.1).
    Ok(conn.query_row(
        "SELECT ifnull((SELECT seconds FROM offline_period WHERE device_class = ?1),
                       (SELECT min(seconds) FROM offline_period))",
        [class],
        |r| r.get(0),
    )?)
}

fn change(conn: &Connection, asset_id: &str, kind: &str, at: i64) -> Result<()> {
    conn.execute(
        "INSERT INTO sync_change(asset_id, kind, at) VALUES (?1, ?2, ?3)",
        params![asset_id, kind, at],
    )?;
    Ok(())
}

fn lifecycle_of(conn: &Connection, asset_id: &str) -> Result<String> {
    conn.query_row(
        "SELECT lifecycle_state FROM media_asset WHERE asset_id = ?1",
        [asset_id],
        |r| r.get(0),
    )
    .optional()?
    .ok_or(Error::NotFound)
}

// ---- Device: offers ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OfferState {
    Queued,
    Staged,
    Committed,
    Conflict,
    LocalOnly,
}

impl OfferState {
    pub fn as_str(self) -> &'static str {
        match self {
            OfferState::Queued => "queued",
            OfferState::Staged => "staged",
            OfferState::Committed => "committed",
            OfferState::Conflict => "conflict",
            OfferState::LocalOnly => "local-only",
        }
    }
    fn parse(s: &str) -> Option<OfferState> {
        match s {
            "queued" => Some(OfferState::Queued),
            "staged" => Some(OfferState::Staged),
            "committed" => Some(OfferState::Committed),
            "conflict" => Some(OfferState::Conflict),
            "local-only" => Some(OfferState::LocalOnly),
            _ => None,
        }
    }
}

/// A local revision waiting to be sent, with what the engine needs to send it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingOffer {
    pub revision_id: String,
    pub op_id: String,
    pub asset_id: String,
    pub revision_number: u32,
    pub content_hash: String,
    pub size: u64,
    pub original_name: String,
    pub source_mtime_ns: i64,
    pub privacy: Privacy,
    /// The Hub asset of this asset's Original, once it was committed there.
    pub hub_asset_id: Option<String>,
    pub state: OfferState,
}

/// The sync state of one local asset, for the asset screen.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct AssetSyncState {
    pub revisions: u32,
    pub committed: u32,
    pub pending: u32,
    pub conflict: u32,
    pub local_only: u32,
    /// Revisions with a verified Protection_Receipt (02.3).
    pub protected: u32,
    /// The newest issue time (Unix seconds) of those receipts.
    pub protected_at: Option<i64>,
    /// `active`, `trashed` or `tombstoned` as last seen in the manifest.
    pub hub_state: Option<String>,
}

/// A local asset the user has to decide about (deletion-lifecycle 5.4).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SyncConflict {
    pub asset_id: String,
    pub original_name: String,
    pub note: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConflictChoice {
    /// Send every revision again as a new asset (new operation identifiers).
    SendAsNew,
    /// Keep the asset only on this Device; it is not offered again.
    KeepLocal,
}

pub(crate) fn pending_offers(conn: &Connection) -> Result<Vec<PendingOffer>> {
    let mut stmt = conn.prepare(
        "SELECT o.revision_id, o.op_id, r.asset_id, r.revision_number, c.content_hash, s.size,
                c.original_name,
                ifnull((SELECT m.source_mtime_ns FROM media_source m
                         WHERE m.revision_id = r.revision_id ORDER BY m.source_id LIMIT 1), 0),
                a.privacy_class,
                (SELECT o2.hub_asset_id FROM sync_offer o2
                   JOIN media_revision r2 ON r2.revision_id = o2.revision_id
                  WHERE r2.asset_id = r.asset_id AND r2.is_original = 1
                    AND o2.state = 'committed'),
                o.state
         FROM sync_offer o
         JOIN media_revision r ON r.revision_id = o.revision_id
         JOIN media_component c ON c.revision_id = r.revision_id AND c.component_id = 1
         JOIN stored_object s ON s.content_hash = c.content_hash
         JOIN media_asset a ON a.asset_id = r.asset_id
         WHERE o.state IN ('queued', 'staged') AND a.lifecycle_state = 'Active'
           AND a.privacy_class <> 'Vault'
         ORDER BY a.created_at, r.asset_id, r.revision_number",
    )?;
    let rows = stmt.query_map([], |r| {
        Ok((
            PendingOffer {
                revision_id: r.get(0)?,
                op_id: r.get(1)?,
                asset_id: r.get(2)?,
                revision_number: r.get::<_, i64>(3)? as u32,
                content_hash: r.get(4)?,
                size: r.get::<_, i64>(5)? as u64,
                original_name: r.get(6)?,
                source_mtime_ns: r.get(7)?,
                privacy: Privacy::Normal,
                hub_asset_id: r.get(9)?,
                state: OfferState::Queued,
            },
            r.get::<_, String>(8)?,
            r.get::<_, String>(10)?,
        ))
    })?;
    let mut out = Vec::new();
    for row in rows {
        let (mut p, pv, st) = row?;
        p.privacy = Privacy::parse(&pv).ok_or(Error::NotACatalog)?;
        p.state = OfferState::parse(&st).ok_or(Error::NotACatalog)?;
        out.push(p);
    }
    Ok(out)
}

pub(crate) fn asset_sync_state(conn: &Connection, asset_id: &str) -> Result<AssetSyncState> {
    let mut s = AssetSyncState::default();
    let mut stmt = conn.prepare(
        "SELECT ifnull(o.state, 'none'), EXISTS(SELECT 1 FROM held_receipt h
                 WHERE h.hub_revision_id = o.hub_revision_id),
                (SELECT json_extract(h.receipt, '$.issued_at') FROM held_receipt h
                 WHERE h.hub_revision_id = o.hub_revision_id)
         FROM media_revision r
         LEFT JOIN sync_offer o ON o.revision_id = r.revision_id
         WHERE r.asset_id = ?1",
    )?;
    let rows = stmt.query_map([asset_id], |r| {
        Ok((
            r.get::<_, String>(0)?,
            r.get::<_, bool>(1)?,
            r.get::<_, Option<i64>>(2)?,
        ))
    })?;
    for row in rows {
        s.revisions += 1;
        let (state, protected, issued) = row?;
        if protected {
            s.protected += 1;
            s.protected_at = s.protected_at.max(issued);
        }
        match state.as_str() {
            "committed" => s.committed += 1,
            "queued" | "staged" => s.pending += 1,
            "conflict" => s.conflict += 1,
            "local-only" => s.local_only += 1,
            _ => {}
        }
    }
    s.hub_state = conn
        .query_row(
            "SELECT state FROM hub_asset WHERE local_asset_id = ?1 ORDER BY rowid DESC LIMIT 1",
            [asset_id],
            |r| r.get(0),
        )
        .optional()?;
    Ok(s)
}

pub(crate) fn sync_conflicts(conn: &Connection) -> Result<Vec<SyncConflict>> {
    let mut stmt = conn.prepare(
        "SELECT a.asset_id,
                (SELECT c.original_name FROM media_revision r
                   JOIN media_component c ON c.revision_id = r.revision_id AND c.component_id = 1
                  WHERE r.asset_id = a.asset_id AND r.is_original = 1),
                (SELECT o.note FROM sync_offer o JOIN media_revision r ON r.revision_id = o.revision_id
                  WHERE r.asset_id = a.asset_id AND o.state = 'conflict' LIMIT 1)
         FROM media_asset a
         WHERE a.lifecycle_state = 'Active' AND EXISTS (
             SELECT 1 FROM sync_offer o JOIN media_revision r ON r.revision_id = o.revision_id
              WHERE r.asset_id = a.asset_id AND o.state = 'conflict')
         ORDER BY a.created_at, a.asset_id",
    )?;
    let rows = stmt.query_map([], |r| {
        Ok(SyncConflict {
            asset_id: r.get(0)?,
            original_name: r.get::<_, Option<String>>(1)?.unwrap_or_default(),
            note: r.get::<_, Option<String>>(2)?.unwrap_or_default(),
        })
    })?;
    Ok(rows.collect::<std::result::Result<Vec<_>, _>>()?)
}

fn offer_local_asset(conn: &Connection, revision_id: &str) -> Result<String> {
    conn.query_row(
        "SELECT asset_id FROM media_revision WHERE revision_id = ?1",
        [revision_id],
        |r| r.get(0),
    )
    .optional()?
    .ok_or(Error::NotFound)
}

impl CatalogWriter {
    // ---- Hub: ingest operations --------------------------------------------------------------

    /// Records an offer, or returns the recorded state of a known identifier.
    pub fn record_ingest_offer(&mut self, o: &NewIngestOffer) -> Result<OfferOutcome> {
        if !is_hex(o.op_id, 32) || !is_hex(o.content_hash, 64) {
            return Err(Error::Invalid("operation id or content hash is malformed"));
        }
        if o.chunk_size == 0
            || o.chunk_hashes.len() as u64 != chunk_count(o.size, o.chunk_size)
            || o.chunk_hashes.len() > MAX_CHUNKS
            || o.chunk_hashes.iter().any(|h| !is_hex(h, 64))
        {
            return Err(Error::Invalid("the chunk list does not match the size"));
        }
        if o.privacy == Privacy::Vault {
            return Err(Error::Invalid("Vault assets are not accepted before K1"));
        }
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        if let Some(rec) = ingest_operation(&tx, o.op_id)? {
            let same = rec.device_id == o.device_id
                && rec.content_hash == o.content_hash
                && rec.size == o.size
                && rec.target_asset.as_deref() == o.target_asset;
            if !same {
                audit::append(
                    &tx,
                    "ingest.conflict",
                    o.op_id,
                    &format!(
                        "{{\"device\":{},\"hash\":{}}}",
                        json_string(o.device_id),
                        json_string(o.content_hash)
                    ),
                )?;
                tx.commit()?;
                return Ok(OfferOutcome::Conflict);
            }
            return Ok(OfferOutcome::Existing(rec));
        }
        tx.execute(
            "INSERT INTO ingest_operation(op_id, device_id, target_asset, content_hash, size,
                 chunk_size, chunk_hashes, received, original_name, source_mtime_ns,
                 privacy_class, state, offered_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, zeroblob(?8), ?9, ?10, ?11, 'Receiving', ?12)",
            params![
                o.op_id,
                o.device_id,
                o.target_asset,
                o.content_hash,
                o.size as i64,
                o.chunk_size as i64,
                o.chunk_hashes.concat(),
                o.chunk_hashes.len() as i64,
                o.original_name,
                o.source_mtime_ns,
                o.privacy.as_str(),
                o.now
            ],
        )?;
        audit::append(
            &tx,
            "ingest.offered",
            o.op_id,
            &format!(
                "{{\"device\":{},\"hash\":{},\"size\":{},\"chunks\":{},\"target\":{}}}",
                json_string(o.device_id),
                json_string(o.content_hash),
                o.size,
                o.chunk_hashes.len(),
                o.target_asset
                    .map(json_string)
                    .unwrap_or_else(|| "null".into())
            ),
        )?;
        let rec = ingest_operation(&tx, o.op_id)?.ok_or(Error::NotFound)?;
        tx.commit()?;
        Ok(OfferOutcome::New(rec))
    }

    /// Marks one chunk as held after the caller verified and wrote it.
    pub fn mark_chunk_received(&mut self, op_id: &str, index: u32) -> Result<IngestRecord> {
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let rec = ingest_operation(&tx, op_id)?.ok_or(Error::NotFound)?;
        if rec.state != IngestState::Receiving {
            return Err(Error::Invalid("the operation is not receiving chunks"));
        }
        let i = index as usize;
        if i >= rec.received.len() {
            return Err(Error::Invalid("no such chunk"));
        }
        let mut bytes: Vec<u8> = rec.received.iter().map(|&b| b as u8).collect();
        bytes[i] = 1;
        tx.execute(
            "UPDATE ingest_operation SET received = ?2 WHERE op_id = ?1",
            params![op_id, bytes],
        )?;
        let rec = ingest_operation(&tx, op_id)?.ok_or(Error::NotFound)?;
        tx.commit()?;
        Ok(rec)
    }

    /// The whole-content checksum did not match: every chunk is dropped and the operation goes
    /// back to waiting for all of them (device-sync 3.4).
    pub fn reset_ingest_chunks(&mut self, op_id: &str, found_hash: &str) -> Result<()> {
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let rec = ingest_operation(&tx, op_id)?.ok_or(Error::NotFound)?;
        if rec.state != IngestState::Receiving {
            return Err(Error::Invalid("the operation is not receiving chunks"));
        }
        tx.execute(
            "UPDATE ingest_operation SET received = zeroblob(length(received)) WHERE op_id = ?1",
            [op_id],
        )?;
        audit::append(
            &tx,
            "ingest.checksum-mismatch",
            op_id,
            &format!(
                "{{\"expected\":{},\"found\":{}}}",
                json_string(&rec.content_hash),
                json_string(found_hash)
            ),
        )?;
        tx.commit()?;
        Ok(())
    }

    /// Every chunk is held and the whole content verified and synced to disk: records the
    /// Ingest_Receipt (device-sync 4.1). Transport evidence only; never protection.
    pub fn stage_ingest(
        &mut self,
        op_id: &str,
        receipt_id: &str,
        now: i64,
    ) -> Result<IngestRecord> {
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let rec = ingest_operation(&tx, op_id)?.ok_or(Error::NotFound)?;
        if rec.state != IngestState::Receiving || rec.received.iter().any(|r| !r) {
            return Err(Error::Invalid("the operation is not complete"));
        }
        tx.execute(
            "UPDATE ingest_operation SET state = 'Staged', receipt_id = ?2, staged_at = ?3
             WHERE op_id = ?1",
            params![op_id, receipt_id, now],
        )?;
        audit::append(
            &tx,
            "ingest.staged",
            op_id,
            &format!(
                "{{\"receipt\":{},\"hash\":{}}}",
                json_string(receipt_id),
                json_string(&rec.content_hash)
            ),
        )?;
        let rec = ingest_operation(&tx, op_id)?.ok_or(Error::NotFound)?;
        tx.commit()?;
        Ok(rec)
    }

    /// The commit gate refused the operation. Nothing is created; the staged bytes are kept.
    pub fn reject_ingest(&mut self, op_id: &str, reason: &str) -> Result<()> {
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let n = tx.execute(
            "UPDATE ingest_operation SET state = 'Rejected', reject_reason = ?2
             WHERE op_id = ?1 AND state IN ('Receiving', 'Staged')",
            params![op_id, reason],
        )?;
        if n == 0 {
            return Err(Error::Invalid("the operation cannot be rejected"));
        }
        audit::append(
            &tx,
            "ingest.rejected",
            op_id,
            &format!("{{\"reason\":{}}}", json_string(reason)),
        )?;
        tx.commit()?;
        Ok(())
    }

    /// The ingest commit gate (device-sync 4.2): a new asset for an Original, or revision N+1 of
    /// the target asset, with its metadata, Replica, change entry and audit event, and the
    /// operation marked Committed, all in ONE transaction. A retry after a crash finds the
    /// operation Committed and creates nothing (INV-006).
    pub fn commit_ingest(&mut self, c: &IngestCommit) -> Result<RevisionCommitted> {
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let rec = ingest_operation(&tx, c.op_id)?.ok_or(Error::NotFound)?;
        if rec.state != IngestState::Staged {
            return Err(Error::Invalid("only a Staged operation can be committed"));
        }
        if c.component.content_hash.as_str() != rec.content_hash || c.component.size != rec.size {
            return Err(Error::Invalid(
                "the committed bytes are not the staged bytes",
            ));
        }
        let state: String = tx.query_row(
            "SELECT state FROM device WHERE device_id = ?1",
            [&rec.device_id],
            |r| r.get(0),
        )?;
        if state != "Active" {
            return Err(Error::Invalid("the Device is not Active"));
        }
        let (asset_id, revision_id, number, kind) = match &rec.target_asset {
            None => {
                let mut original = NewOriginal::new(c.tier, vec![c.component.clone()]);
                original.privacy = rec.privacy;
                original.captured = c.captured.clone();
                let Committed {
                    asset_id,
                    revision_id,
                } = insert_original(&tx, &original)?;
                (asset_id, revision_id, 1, "ingested")
            }
            Some(target) => {
                if is_tombstoned(&tx, target)? {
                    return Err(Error::Invalid("the target asset is tombstoned"));
                }
                let (rid, n) = insert_revision(&tx, target, &c.component, c.captured.as_ref())?;
                (target.clone(), rid, n, "revision-added")
            }
        };
        record_parts(
            &tx,
            &revision_id,
            &c.component,
            None,
            &c.metadata,
            c.replica_location,
        )?;
        tx.execute(
            "UPDATE ingest_operation SET state = 'Committed', asset_id = ?2, revision_id = ?3
             WHERE op_id = ?1",
            params![c.op_id, asset_id, revision_id],
        )?;
        change(&tx, &asset_id, kind, c.now)?;
        audit::append(
            &tx,
            "ingest.committed",
            &asset_id,
            &format!(
                "{{\"op\":{},\"revision\":{},\"hash\":{},\"device\":{},\"metadata\":{}}}",
                json_string(c.op_id),
                number,
                json_string(&rec.content_hash),
                json_string(&rec.device_id),
                json_string(c.metadata.status.as_str())
            ),
        )?;
        tx.commit()?;
        Ok(RevisionCommitted {
            asset_id,
            revision_id,
            revision_number: number as u32,
        })
    }

    // ---- assets: privacy, trash, Tombstones (both roles for privacy) ---------------------------

    /// Sets the Privacy_Class of an asset. Audited. On the Hub the change log records it.
    pub fn set_privacy(
        &mut self,
        asset_id: &str,
        privacy: Privacy,
        actor: &str,
        now: i64,
    ) -> Result<()> {
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        lifecycle_of(&tx, asset_id)?;
        tx.execute(
            "UPDATE media_asset SET privacy_class = ?2 WHERE asset_id = ?1",
            params![asset_id, privacy.as_str()],
        )?;
        change(&tx, asset_id, "privacy-changed", now)?;
        audit::append(
            &tx,
            "asset.privacy-changed",
            asset_id,
            &format!(
                "{{\"privacy\":{},\"actor\":{}}}",
                json_string(privacy.as_str()),
                json_string(actor)
            ),
        )?;
        tx.commit()?;
        Ok(())
    }

    /// Step 2 of the deletion lifecycle: Active to Trashed. Bytes and Replicas stay.
    pub fn trash_asset(&mut self, asset_id: &str, actor: &str, now: i64) -> Result<()> {
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        if lifecycle_of(&tx, asset_id)? != "Active" {
            return Err(Error::Invalid("only an Active asset can be trashed"));
        }
        tx.execute(
            "UPDATE media_asset SET lifecycle_state = 'Trashed' WHERE asset_id = ?1",
            [asset_id],
        )?;
        change(&tx, asset_id, "trashed", now)?;
        audit::append(
            &tx,
            "asset.trashed",
            asset_id,
            &format!("{{\"actor\":{}}}", json_string(actor)),
        )?;
        tx.commit()?;
        Ok(())
    }

    /// Restore from trash, possible only before a Tombstone (deletion-lifecycle 1.1 rule 5).
    pub fn restore_asset(&mut self, asset_id: &str, actor: &str, now: i64) -> Result<()> {
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        if lifecycle_of(&tx, asset_id)? != "Trashed" {
            return Err(Error::Invalid("only a Trashed asset can be restored"));
        }
        if is_tombstoned(&tx, asset_id)? {
            return Err(Error::Invalid("a tombstoned asset cannot be restored"));
        }
        tx.execute(
            "UPDATE media_asset SET lifecycle_state = 'Active' WHERE asset_id = ?1",
            [asset_id],
        )?;
        change(&tx, asset_id, "restored", now)?;
        audit::append(
            &tx,
            "asset.restored",
            asset_id,
            &format!("{{\"actor\":{}}}", json_string(actor)),
        )?;
        tx.commit()?;
        Ok(())
    }

    /// Step 3: "delete now". Trashes an Active asset first, then commits one Tombstone per
    /// revision. Append-only; bytes are not removed in 02.2. Returns the number of Tombstones.
    pub fn tombstone_asset(
        &mut self,
        asset_id: &str,
        actor: &str,
        command_id: &str,
        now: i64,
    ) -> Result<usize> {
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        match lifecycle_of(&tx, asset_id)?.as_str() {
            "Active" => {
                tx.execute(
                    "UPDATE media_asset SET lifecycle_state = 'Trashed' WHERE asset_id = ?1",
                    [asset_id],
                )?;
                change(&tx, asset_id, "trashed", now)?;
            }
            "Trashed" => {}
            _ => return Err(Error::Invalid("this asset cannot be deleted")),
        }
        if is_tombstoned(&tx, asset_id)? {
            return Err(Error::Invalid("the asset is already tombstoned"));
        }
        let n = tx.execute(
            "INSERT INTO tombstone(asset_ref, revision_ref, authority_epoch, deletion_time, actor,
                                   command_id)
             SELECT asset_id, revision_id, ?2, ?3, ?4, ?5 FROM media_revision WHERE asset_id = ?1",
            params![asset_id, AUTHORITY_EPOCH, now, actor, command_id],
        )?;
        change(&tx, asset_id, "tombstoned", now)?;
        audit::append(
            &tx,
            "asset.tombstoned",
            asset_id,
            &format!(
                "{{\"revisions\":{n},\"epoch\":{AUTHORITY_EPOCH},\"actor\":{},\"command\":{}}}",
                json_string(actor),
                json_string(command_id)
            ),
        )?;
        tx.commit()?;
        Ok(n)
    }

    // ---- Hub: offline periods and checkpoints ---------------------------------------------------

    /// The governed change of a Maximum_Offline_Period (deletion-lifecycle 3.1 rule 1).
    pub fn set_offline_period(&mut self, class: &str, seconds: i64, actor: &str) -> Result<()> {
        if !matches!(class, "desktop" | "phone") || seconds <= 0 {
            return Err(Error::Invalid(
                "unknown device class or a period that is not positive",
            ));
        }
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let old = offline_period(&tx, class)?;
        tx.execute(
            "INSERT INTO offline_period(device_class, seconds) VALUES (?1, ?2)
             ON CONFLICT(device_class) DO UPDATE SET seconds = excluded.seconds",
            params![class, seconds],
        )?;
        audit::append(
            &tx,
            "config.offline-period",
            class,
            &format!(
                "{{\"from\":{old},\"to\":{seconds},\"actor\":{}}}",
                json_string(actor)
            ),
        )?;
        tx.commit()?;
        Ok(())
    }

    /// Marks a Device as having to reconcile before it may submit anything.
    pub fn require_reconcile(&mut self, device_id: &str, offline_for: i64) -> Result<()> {
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let n = tx.execute(
            "UPDATE device SET reconcile_required = 1
             WHERE device_id = ?1 AND state = 'Active' AND reconcile_required = 0",
            [device_id],
        )?;
        if n == 1 {
            audit::append(
                &tx,
                "device.reconcile-required",
                device_id,
                &format!("{{\"offline_seconds\":{offline_for}}}"),
            )?;
        }
        tx.commit()?;
        Ok(())
    }

    /// The Device confirmed the manifest up to `seq`: a completed sync. With `reconciled`, the
    /// reconciliation requirement is cleared. The checkpoint never moves backward.
    pub fn confirm_checkpoint(
        &mut self,
        device_id: &str,
        seq: u64,
        reconciled: bool,
        now: i64,
    ) -> Result<()> {
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        if seq > head_change(&tx)? {
            return Err(Error::Invalid("the checkpoint is beyond the change log"));
        }
        let n = tx.execute(
            "UPDATE device SET checkpoint_seq = max(checkpoint_seq, ?2), last_sync_at = ?3,
                 reconcile_required = CASE WHEN ?4 THEN 0 ELSE reconcile_required END
             WHERE device_id = ?1 AND state = 'Active'",
            params![device_id, seq as i64, now, reconciled],
        )?;
        if n == 0 {
            return Err(Error::Invalid("only an Active device has a checkpoint"));
        }
        audit::append(
            &tx,
            "device.checkpoint",
            device_id,
            &format!("{{\"seq\":{seq},\"reconciled\":{reconciled}}}"),
        )?;
        tx.commit()?;
        Ok(())
    }

    // ---- Device: offers -----------------------------------------------------------------------

    /// Queues one offer for every revision of every Active asset that is not Vault and has none
    /// yet. Returns how many were added. The stable operation identifier is made here, once.
    pub fn queue_sync_offers(&mut self) -> Result<u64> {
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let n = tx.execute(
            "INSERT INTO sync_offer(revision_id)
             SELECT r.revision_id FROM media_revision r
             JOIN media_asset a ON a.asset_id = r.asset_id
             WHERE a.lifecycle_state = 'Active' AND a.privacy_class <> 'Vault'
               AND NOT EXISTS (SELECT 1 FROM sync_offer o WHERE o.revision_id = r.revision_id)
             ORDER BY a.created_at, r.revision_number",
            [],
        )?;
        if n > 0 {
            audit::append(
                &tx,
                "sync.queued",
                "library",
                &format!("{{\"revisions\":{n}}}"),
            )?;
        }
        tx.commit()?;
        Ok(n as u64)
    }

    /// The Hub staged the bytes and sent an Ingest_Receipt. Stored as received, read-only.
    pub fn record_sync_staged(&mut self, revision_id: &str, receipt: &str) -> Result<()> {
        let n = self.conn.execute(
            "UPDATE sync_offer SET state = 'staged', receipt = ?2,
                 updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
             WHERE revision_id = ?1 AND state IN ('queued', 'staged')",
            params![revision_id, receipt],
        )?;
        if n == 0 {
            return Err(Error::Invalid("no pending offer for this revision"));
        }
        Ok(())
    }

    /// The Hub committed the revision. Records the Hub ids, and the Hub asset as active.
    pub fn record_sync_committed(
        &mut self,
        revision_id: &str,
        hub_asset_id: &str,
        hub_revision_id: &str,
        receipt: &str,
    ) -> Result<()> {
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let local = offer_local_asset(&tx, revision_id)?;
        let n = tx.execute(
            "UPDATE sync_offer SET state = 'committed', hub_asset_id = ?2, hub_revision_id = ?3,
                 receipt = ?4, note = NULL, updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
             WHERE revision_id = ?1 AND state IN ('queued', 'staged')",
            params![revision_id, hub_asset_id, hub_revision_id, receipt],
        )?;
        if n == 0 {
            return Err(Error::Invalid("no pending offer for this revision"));
        }
        tx.execute(
            "INSERT OR IGNORE INTO hub_asset(hub_asset_id, local_asset_id, state)
             VALUES (?1, ?2, 'active')",
            params![hub_asset_id, local],
        )?;
        audit::append(
            &tx,
            "sync.committed-at-hub",
            &local,
            &format!(
                "{{\"revision\":{},\"hub_asset\":{},\"hub_revision\":{}}}",
                json_string(revision_id),
                json_string(hub_asset_id),
                json_string(hub_revision_id)
            ),
        )?;
        tx.commit()?;
        Ok(())
    }

    /// The Hub refused an offer in a way only the user can resolve.
    pub fn record_sync_conflict(&mut self, revision_id: &str, note: &str) -> Result<()> {
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let local = offer_local_asset(&tx, revision_id)?;
        tx.execute(
            "UPDATE sync_offer SET state = 'conflict', note = ?2,
                 updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
             WHERE revision_id = ?1 AND state IN ('queued', 'staged')",
            params![revision_id, note],
        )?;
        audit::append(
            &tx,
            "sync.conflict",
            &local,
            &format!(
                "{{\"revision\":{},\"note\":{}}}",
                json_string(revision_id),
                json_string(note)
            ),
        )?;
        tx.commit()?;
        Ok(())
    }

    /// Applies one manifest change for a Hub asset this Device sent. A Tombstone turns the
    /// asset's pending offers into conflicts (deletion-lifecycle 5.4). Unknown assets are ignored.
    pub fn apply_hub_change(&mut self, hub_asset_id: &str, kind: &str, seq: u64) -> Result<bool> {
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let local: Option<(String, String)> = tx
            .query_row(
                "SELECT local_asset_id, state FROM hub_asset WHERE hub_asset_id = ?1",
                [hub_asset_id],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()?;
        let Some((local, current)) = local else {
            return Ok(false);
        };
        let next = match (kind, current.as_str()) {
            (_, "tombstoned") => "tombstoned",
            ("tombstoned", _) => "tombstoned",
            ("trashed", _) => "trashed",
            ("restored", _) => "active",
            _ => current.as_str(),
        }
        .to_string();
        tx.execute(
            "UPDATE hub_asset SET state = ?2, seen_seq = max(seen_seq, ?3) WHERE hub_asset_id = ?1",
            params![hub_asset_id, next, seq as i64],
        )?;
        if next == "tombstoned" && current != "tombstoned" {
            tx.execute(
                "UPDATE sync_offer SET state = 'conflict', note = 'deleted at the Hub',
                     updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
                 WHERE state IN ('queued', 'staged') AND revision_id IN
                     (SELECT revision_id FROM media_revision WHERE asset_id = ?1)",
                [&local],
            )?;
            audit::append(
                &tx,
                "sync.deleted-at-hub",
                &local,
                &format!("{{\"hub_asset\":{}}}", json_string(hub_asset_id)),
            )?;
        }
        tx.commit()?;
        Ok(true)
    }

    /// The user's choice for an asset in conflict (S14). Nothing is deleted on the Device.
    pub fn resolve_sync_conflict(&mut self, asset_id: &str, choice: ConflictChoice) -> Result<u64> {
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let n = match choice {
            ConflictChoice::SendAsNew => tx.execute(
                "UPDATE sync_offer SET state = 'queued', op_id = lower(hex(randomblob(16))),
                     hub_asset_id = NULL, hub_revision_id = NULL, receipt = NULL,
                     note = 'sent again as a new asset after it was deleted at the Hub',
                     updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
                 WHERE revision_id IN (SELECT revision_id FROM media_revision WHERE asset_id = ?1)
                   AND (state IN ('conflict', 'queued', 'staged')
                        OR (state = 'committed' AND hub_asset_id IN
                            (SELECT hub_asset_id FROM hub_asset WHERE state = 'tombstoned')))",
                [asset_id],
            )?,
            ConflictChoice::KeepLocal => tx.execute(
                "UPDATE sync_offer SET state = 'local-only', note = 'kept only on this device',
                     updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
                 WHERE state IN ('conflict', 'queued', 'staged') AND revision_id IN
                     (SELECT revision_id FROM media_revision WHERE asset_id = ?1)",
                [asset_id],
            )?,
        };
        if n == 0 {
            return Err(Error::Invalid("this asset has nothing to resolve"));
        }
        audit::append(
            &tx,
            "sync.conflict-resolved",
            asset_id,
            &format!(
                "{{\"choice\":{},\"revisions\":{n}}}",
                json_string(match choice {
                    ConflictChoice::SendAsNew => "send-as-new",
                    ConflictChoice::KeepLocal => "keep-local",
                })
            ),
        )?;
        tx.commit()?;
        Ok(n as u64)
    }
}
