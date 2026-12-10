//! Phase 01 Catalog core (task 25.F).
//!
//! * Schema 1.0 is plain SQL in `migrations/` and is the contract. The Rust types here are one
//!   implementation of it (ADR-002 Policy B: Rust is provisional).
//! * One writer: `CatalogWriter::open` takes an exclusive OS lock for the life of the value. Any
//!   other writer, in this process or another, gets `Error::AlreadyOpen`. Readers use
//!   `CatalogReader`, a read-only connection that cannot write.
//! * Everything an import commits for one asset happens in one transaction (INV-016).
//! * No operation here deletes or rewrites an Original's records (INV-001); the schema enforces it
//!   with triggers as well.

mod audit;
mod backup;
mod browse;
mod error;
mod import;
mod model;
mod registry;
mod sync;

pub use audit::{AuditProblem, AuditRecord, AuditSummary, json_string};
pub use backup::{
    BackupKeyRecord, BackupObject, BackupTarget, ReceiptCandidate, ReceiptRecord, RestoredAsset,
    RestoredRevision,
};
pub use browse::{
    BrowsePage, BrowseRow, Cursor, LibraryFacts, Listing, MAX_PAGE, minimum_replicas,
};
pub use error::{Error, Result};
pub use import::{
    ImportCommit, MetadataRecord, MetadataStatus, NewMetadata, NewRevision, NewSource,
    RevisionCommitted, RevisionRecord, SourceMatch,
};
pub use model::*;
pub use registry::{
    ConfirmResult, DeviceRecord, DeviceState, MAX_FAILED_ATTEMPTS, NewPairingToken, PairingRefusal,
    PresentResult, Presentation, RevocationReason,
};
pub use sync::{
    AUTHORITY_EPOCH, AssetSummary, AssetSyncState, ChangeRecord, ConflictChoice, IngestCommit,
    IngestRecord, IngestState, MAX_CHUNKS, NewIngestOffer, OfferOutcome, OfferState, PendingOffer,
    SyncConflict, TombstoneRecord, chunk_count,
};

use rusqlite::{Connection, OpenFlags, OptionalExtension, TransactionBehavior, params};
use std::fs::{File, OpenOptions, TryLockError};
use std::path::{Path, PathBuf};
use std::time::Duration;

/// The one place the schema version this software writes is defined. The same value is stored in
/// the database (`meta.schema_version`).
pub const SCHEMA_VERSION: SchemaVersion = SchemaVersion { major: 1, minor: 5 };

/// Every schema version in order. A fresh catalog applies all of them; an older catalog applies the
/// ones it lacks. A MINOR step may only add; it never changes or removes anything that exists.
/// How long CatalogWriter::open waits for the writer lock before reporting AlreadyOpen.
const LOCK_RETRY: Duration = Duration::from_secs(1);

const MIGRATIONS: &[(SchemaVersion, &str)] = &[
    (
        SchemaVersion { major: 1, minor: 0 },
        include_str!("../migrations/0001_schema_1_0.sql"),
    ),
    (
        SchemaVersion { major: 1, minor: 1 },
        include_str!("../migrations/0002_schema_1_1.sql"),
    ),
    (
        SchemaVersion { major: 1, minor: 2 },
        include_str!("../migrations/0003_schema_1_2.sql"),
    ),
    (
        SchemaVersion { major: 1, minor: 3 },
        include_str!("../migrations/0004_schema_1_3.sql"),
    ),
    (
        SchemaVersion { major: 1, minor: 4 },
        include_str!("../migrations/0005_schema_1_4.sql"),
    ),
    (
        SchemaVersion { major: 1, minor: 5 },
        include_str!("../migrations/0006_schema_1_5.sql"),
    ),
];

/// Rule from offline-versioning-migration.md section 4: same MAJOR, and a stored MINOR no newer
/// than the software's. Anything else is refused without modifying the file.
fn check_compatible(conn: &Connection) -> Result<SchemaVersion> {
    let has_meta: bool = conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type='table' AND name='meta')",
        [],
        |r| r.get(0),
    )?;
    if !has_meta {
        return Err(Error::NotACatalog);
    }
    let found: Option<String> = conn
        .query_row("SELECT v FROM meta WHERE k='schema_version'", [], |r| {
            r.get(0)
        })
        .optional()?;
    let found = found.ok_or(Error::NotACatalog)?;
    let unsupported = || Error::UnsupportedSchema {
        found: found.clone(),
        supported: SCHEMA_VERSION,
    };
    let v = SchemaVersion::parse(&found).ok_or_else(unsupported)?;
    if v.major != SCHEMA_VERSION.major || v.minor > SCHEMA_VERSION.minor {
        return Err(unsupported());
    }
    Ok(v)
}

fn map_not_a_db(e: rusqlite::Error) -> Error {
    match &e {
        rusqlite::Error::SqliteFailure(f, _) if f.code == rusqlite::ErrorCode::NotADatabase => {
            Error::NotACatalog
        }
        _ => Error::Sqlite(e),
    }
}

fn lock_path(db: &Path) -> PathBuf {
    let mut s = db.as_os_str().to_owned();
    s.push(".lock");
    PathBuf::from(s)
}

fn to_i64(size: u64) -> Result<i64> {
    i64::try_from(size).map_err(|_| Error::SizeConflict {
        hash: String::new(),
        existing: 0,
        given: size,
    })
}

// ---- read API shared by writer and reader -------------------------------------------------

fn schema_version_of(conn: &Connection) -> Result<SchemaVersion> {
    check_compatible(conn)
}

fn count(conn: &Connection, table: &str) -> Result<u64> {
    // `table` is always one of the constants below, never user input.
    let n: i64 = conn.query_row(&format!("SELECT COUNT(*) FROM {table}"), [], |r| r.get(0))?;
    Ok(n as u64)
}

fn get_asset(conn: &Connection, asset_id: &str) -> Result<Option<AssetRecord>> {
    let head = conn
        .query_row(
            "SELECT a.lifecycle_state, a.privacy_class, a.protection_tier,
                    r.revision_id, r.provenance_status, r.captured_at, r.captured_at_source
             FROM media_asset a JOIN media_revision r
               ON r.asset_id = a.asset_id AND r.is_original = 1
             WHERE a.asset_id = ?1",
            [asset_id],
            |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, String>(2)?,
                    r.get::<_, String>(3)?,
                    r.get::<_, String>(4)?,
                    r.get::<_, Option<String>>(5)?,
                    r.get::<_, Option<String>>(6)?,
                ))
            },
        )
        .optional()?;
    let Some((lc, pv, tier, rev, prov, at, src)) = head else {
        return Ok(None);
    };
    let bad = || Error::NotACatalog;
    let mut stmt = conn.prepare(
        "SELECT content_hash, role, original_name FROM media_component
         WHERE revision_id = ?1 ORDER BY component_id",
    )?;
    let rows = stmt.query_map([&rev], |r| {
        Ok((
            r.get::<_, String>(0)?,
            r.get::<_, String>(1)?,
            r.get::<_, String>(2)?,
        ))
    })?;
    let mut components = Vec::new();
    for row in rows {
        let (h, role, name) = row?;
        components.push((
            ContentHash::parse(&h)?,
            Role::parse(&role).ok_or_else(bad)?,
            name,
        ));
    }
    let captured = match (at, src) {
        (Some(t), Some(s)) => Some((t, TimeSource::parse(&s).ok_or_else(bad)?)),
        _ => None,
    };
    Ok(Some(AssetRecord {
        asset_id: asset_id.to_string(),
        lifecycle: Lifecycle::parse(&lc).ok_or_else(bad)?,
        privacy: Privacy::parse(&pv).ok_or_else(bad)?,
        tier: Tier::parse(&tier).ok_or_else(bad)?,
        original_revision_id: rev,
        provenance: Provenance::parse(&prov).ok_or_else(bad)?,
        captured,
        components,
    }))
}

fn replica_state(
    conn: &Connection,
    hash: &ContentHash,
    location: &str,
) -> Result<Option<ReplicaState>> {
    let s: Option<String> = conn
        .query_row(
            "SELECT state FROM replica WHERE content_hash=?1 AND location_ref=?2",
            params![hash.as_str(), location],
            |r| r.get(0),
        )
        .optional()?;
    match s {
        None => Ok(None),
        Some(s) => ReplicaState::parse(&s).map(Some).ok_or(Error::NotACatalog),
    }
}

fn first_column(conn: &Connection, sql: &str) -> Result<Vec<String>> {
    let mut stmt = conn.prepare(sql)?;
    let rows = stmt.query_map([], |r| r.get::<_, String>(0))?;
    Ok(rows.collect::<std::result::Result<Vec<_>, _>>()?)
}

/// Structural checks used after a crash or restore. A healthy Catalog returns an empty list.
fn verify_integrity(conn: &Connection) -> Result<Vec<Violation>> {
    let mut out = Vec::new();
    for id in first_column(
        conn,
        "SELECT asset_id FROM media_asset a WHERE NOT EXISTS
         (SELECT 1 FROM media_revision r WHERE r.asset_id=a.asset_id AND r.is_original=1)",
    )? {
        out.push(Violation::AssetWithoutOriginal(id));
    }
    for id in first_column(
        conn,
        "SELECT asset_id FROM media_asset WHERE protection_tier IS NULL OR protection_tier=''",
    )? {
        out.push(Violation::AssetWithoutTier(id));
    }
    for id in first_column(
        conn,
        "SELECT revision_id FROM media_revision r WHERE NOT EXISTS
         (SELECT 1 FROM media_component c WHERE c.revision_id=r.revision_id)",
    )? {
        out.push(Violation::RevisionWithoutComponent(id));
    }
    let mut stmt = conn.prepare("PRAGMA foreign_key_check")?;
    let rows = stmt.query_map([], |r| {
        Ok(format!(
            "{}.{}",
            r.get::<_, String>(0)?,
            r.get::<_, i64>(1)?
        ))
    })?;
    for row in rows {
        out.push(Violation::DanglingReference(row?));
    }
    Ok(out)
}

macro_rules! read_api {
    () => {
        /// Schema version stored in the database.
        pub fn schema_version(&self) -> Result<SchemaVersion> {
            schema_version_of(&self.conn)
        }
        pub fn count_assets(&self) -> Result<u64> {
            count(&self.conn, "media_asset")
        }
        pub fn count_stored_objects(&self) -> Result<u64> {
            count(&self.conn, "stored_object")
        }
        pub fn get_asset(&self, asset_id: &str) -> Result<Option<AssetRecord>> {
            get_asset(&self.conn, asset_id)
        }
        pub fn replica_state(
            &self,
            hash: &ContentHash,
            location: &str,
        ) -> Result<Option<ReplicaState>> {
            replica_state(&self.conn, hash, location)
        }
        pub fn verify_integrity(&self) -> Result<Vec<Violation>> {
            verify_integrity(&self.conn)
        }
        /// Recomputes the audit hash chain. A healthy log returns no problems.
        pub fn verify_audit_chain(&self) -> Result<(AuditSummary, Vec<AuditProblem>)> {
            audit::verify(&self.conn)
        }
        /// One page of a browse listing (decisions I1 to I4). `after` is the previous page's cursor.
        pub fn browse_page(
            &self,
            listing: Listing,
            after: Option<&Cursor>,
            limit: u32,
        ) -> Result<BrowsePage> {
            browse::page(&self.conn, listing, after, limit)
        }
        #[doc(hidden)]
        pub fn browse_query_plan(&self, listing: Listing) -> Result<Vec<String>> {
            browse::page_plan(&self.conn, listing)
        }
        /// Counts and recorded facts for the posture display.
        pub fn library_facts(&self) -> Result<LibraryFacts> {
            browse::facts(&self.conn)
        }
        pub fn list_audit(&self, after_seq: u64, limit: u32) -> Result<Vec<AuditRecord>> {
            audit::list(&self.conn, after_seq, limit)
        }
        pub fn get_metadata(&self, revision_id: &str) -> Result<Option<MetadataRecord>> {
            import::get_metadata(&self.conn, revision_id)
        }
        /// Every revision of an asset, the Original first.
        pub fn list_revisions(&self, asset_id: &str) -> Result<Vec<RevisionRecord>> {
            import::list_revisions(&self.conn, asset_id)
        }
        pub fn list_stored_objects(&self) -> Result<Vec<ContentHash>> {
            import::list_stored_objects(&self.conn)
        }
        /// Every Device registry entry, in pairing order. Revoked and Rejected entries included.
        pub fn list_devices(&self) -> Result<Vec<DeviceRecord>> {
            registry::list_devices(&self.conn)
        }
        pub fn device(&self, device_id: &str) -> Result<Option<DeviceRecord>> {
            registry::device(&self.conn, device_id)
        }
        /// The registry entry pinned to a fingerprint (64 lowercase hex digits), in any state.
        pub fn device_by_fingerprint(&self, fingerprint: &str) -> Result<Option<DeviceRecord>> {
            registry::device_by_fingerprint(&self.conn, fingerprint)
        }
        pub fn revocation_list_version(&self) -> Result<u64> {
            registry::revocation_list_version(&self.conn)
        }
        /// Pairing tokens that can still be presented at `now` (Unix seconds).
        pub fn open_pairing_tokens(&self, now: i64) -> Result<u64> {
            registry::open_pairing_tokens(&self.conn, now)
        }
        pub fn backup_target(&self) -> Result<Option<BackupTarget>> {
            backup::backup_target(&self.conn)
        }
        pub fn backup_key(&self) -> Result<Option<BackupKeyRecord>> {
            backup::backup_key(&self.conn)
        }
        pub fn backup_objects(&self) -> Result<Vec<BackupObject>> {
            backup::backup_objects(&self.conn)
        }
        /// Stored objects HEALTHY at `location` without an Interim_Backup copy.
        pub fn objects_to_back_up(&self, location: &str) -> Result<Vec<(ContentHash, u64)>> {
            backup::objects_to_back_up(&self.conn, location)
        }
        /// Ingested revisions that meet the Standard minimum and have no receipt yet.
        pub fn receipt_candidates(&self, location: &str) -> Result<Vec<ReceiptCandidate>> {
            backup::receipt_candidates(&self.conn, location)
        }
        pub fn receipts_for_device(
            &self,
            device_id: &str,
            after: u64,
        ) -> Result<Vec<ReceiptRecord>> {
            backup::receipts_for_device(&self.conn, device_id, after)
        }
        pub fn count_receipts(&self) -> Result<u64> {
            backup::count_receipts(&self.conn)
        }
        /// Every asset id, in every state and privacy class (for the backup's metadata export).
        pub fn all_asset_ids(&self) -> Result<Vec<String>> {
            backup::all_asset_ids(&self.conn)
        }
        pub fn held_receipt_head(&self) -> Result<u64> {
            backup::held_receipt_head(&self.conn)
        }
        pub fn held_receipt(&self, hub_revision_id: &str) -> Result<Option<(String, String)>> {
            backup::held_receipt(&self.conn, hub_revision_id)
        }
        pub fn ingest_operation(&self, op_id: &str) -> Result<Option<IngestRecord>> {
            sync::ingest_operation(&self.conn, op_id)
        }
        pub fn is_tombstoned(&self, asset_id: &str) -> Result<bool> {
            sync::is_tombstoned(&self.conn, asset_id)
        }
        pub fn tombstones(&self) -> Result<Vec<TombstoneRecord>> {
            sync::tombstones(&self.conn)
        }
        /// Manifest changes after `after` for Normal assets only (Hidden and Vault never appear).
        pub fn changes_after(&self, after: u64, limit: u32) -> Result<Vec<ChangeRecord>> {
            sync::changes_after(&self.conn, after, limit)
        }
        /// Highest change sequence, including changes of Hidden assets.
        pub fn head_change(&self) -> Result<u64> {
            sync::head_change(&self.conn)
        }
        /// Normal assets, and how many Hidden or Vault assets were left out.
        pub fn list_assets(&self) -> Result<(Vec<AssetSummary>, u64)> {
            sync::list_assets(&self.conn)
        }
        pub fn asset_summary(&self, asset_id: &str) -> Result<Option<AssetSummary>> {
            sync::asset_summary(&self.conn, asset_id)
        }
        /// Maximum_Offline_Period of a Device class, in seconds.
        pub fn offline_period(&self, class: &str) -> Result<i64> {
            sync::offline_period(&self.conn, class)
        }
        /// Device role: revisions waiting to be sent, Originals before later revisions.
        pub fn pending_sync_offers(&self) -> Result<Vec<PendingOffer>> {
            sync::pending_offers(&self.conn)
        }
        pub fn asset_sync_state(&self, asset_id: &str) -> Result<AssetSyncState> {
            sync::asset_sync_state(&self.conn, asset_id)
        }
        pub fn sync_conflicts(&self) -> Result<Vec<SyncConflict>> {
            sync::sync_conflicts(&self.conn)
        }
        /// A recorded source with the same path, size and modified time (re-import shortcut).
        pub fn find_unchanged_source(
            &self,
            path: &str,
            size: u64,
            mtime_ns: i64,
        ) -> Result<Option<SourceMatch>> {
            import::find_unchanged_source(&self.conn, &import::source_key(path), size, mtime_ns)
        }
        /// A recorded source with the same path and the same content hash.
        pub fn find_source_by_hash(
            &self,
            path: &str,
            hash: &ContentHash,
        ) -> Result<Option<SourceMatch>> {
            import::find_source_by_hash(&self.conn, &import::source_key(path), hash)
        }
    };
}

/// Inserts the Stored_Object for a component, or checks the existing one has the same size.
pub(crate) fn ensure_stored_object(tx: &rusqlite::Transaction, c: &NewComponent) -> Result<()> {
    let size = to_i64(c.size)?;
    let existing: Option<i64> = tx
        .query_row(
            "SELECT size FROM stored_object WHERE content_hash=?1",
            [c.content_hash.as_str()],
            |r| r.get(0),
        )
        .optional()?;
    match existing {
        Some(s) if s != size => Err(Error::SizeConflict {
            hash: c.content_hash.as_str().to_string(),
            existing: s as u64,
            given: c.size,
        }),
        Some(_) => Ok(()),
        None => {
            tx.execute(
                "INSERT INTO stored_object(content_hash, size) VALUES (?1, ?2)",
                params![c.content_hash.as_str(), size],
            )?;
            Ok(())
        }
    }
}
/// Writes the objects, asset, Original revision and components inside the caller's transaction.
pub(crate) fn insert_original(tx: &rusqlite::Transaction, new: &NewOriginal) -> Result<Committed> {
    if new.components.is_empty() {
        return Err(Error::EmptyComponents);
    }
    for c in &new.components {
        ensure_stored_object(tx, c)?;
    }

    let asset_id: String = tx.query_row(
        "INSERT INTO media_asset(lifecycle_state, privacy_class, protection_tier)
             VALUES (?1, ?2, ?3) RETURNING asset_id",
        params![
            new.lifecycle.as_str(),
            new.privacy.as_str(),
            new.tier.as_str()
        ],
        |r| r.get(0),
    )?;
    let (at, src) = match &new.captured {
        Some((t, s)) => (Some(t.as_str()), Some(s.as_str())),
        None => (None, None),
    };
    let revision_id: String = tx.query_row(
        "INSERT INTO media_revision(asset_id, revision_number, is_original,
                                        provenance_status, captured_at, captured_at_source)
             VALUES (?1, 1, 1, ?2, ?3, ?4) RETURNING revision_id",
        params![asset_id, new.provenance.as_str(), at, src],
        |r| r.get(0),
    )?;
    for (i, c) in new.components.iter().enumerate() {
        tx.execute(
                "INSERT INTO media_component(revision_id, component_id, role, content_hash, original_name)
                 VALUES (?1, ?2, ?3, ?4, ?5)",
                params![
                    revision_id,
                    (i + 1) as i64,
                    c.role.as_str(),
                    c.content_hash.as_str(),
                    c.original_name
                ],
            )?;
    }
    Ok(Committed {
        asset_id,
        revision_id,
    })
}

// ---- reader -------------------------------------------------------------------------------

/// Read-only access. It has no write method and its connection refuses writes (`query_only`).
/// Read models use this and never write (single-writer rule).
pub struct CatalogReader {
    pub(crate) conn: Connection,
}

impl CatalogReader {
    /// Opens an existing Catalog. A missing file is an error; it is never created.
    pub fn open(path: &Path) -> Result<CatalogReader> {
        let conn = Connection::open_with_flags(
            path,
            OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
        )
        .map_err(map_not_a_db)?;
        conn.busy_timeout(Duration::from_secs(5))?;
        conn.pragma_update(None, "query_only", true)?;
        let found = check_compatible(&conn).map_err(|e| match e {
            Error::Sqlite(x) => map_not_a_db(x),
            other => other,
        })?;
        if found.minor < SCHEMA_VERSION.minor {
            // A reader cannot migrate. The writer upgrades the catalog first.
            return Err(Error::NeedsMigration {
                found: found.to_string(),
            });
        }
        Ok(CatalogReader { conn })
    }
    read_api!();
}

// ---- writer -------------------------------------------------------------------------------

/// The only way to change the Catalog. Holds an exclusive lock on `<catalog>.lock` until dropped.
pub struct CatalogWriter {
    pub(crate) conn: Connection,
    _lock: File,
}

impl CatalogWriter {
    /// Opens the Catalog for writing, creating and initializing it when the file is new or empty.
    /// Refuses a file that is not a Catalog or has an unsupported schema, without modifying it.
    pub fn open(path: &Path) -> Result<CatalogWriter> {
        let lock = OpenOptions::new()
            .create(true)
            .write(true)
            .truncate(false)
            .open(lock_path(path))?;
        // A writer that was just closed can still look open for a moment on Linux: its lock is an
        // flock, and a fork by another thread of this process copies the descriptor into the child
        // until the child execs. Retrying for a short time separates that from a real second writer.
        let deadline = std::time::Instant::now() + LOCK_RETRY;
        loop {
            match lock.try_lock() {
                Ok(()) => break,
                Err(TryLockError::WouldBlock) if std::time::Instant::now() < deadline => {
                    std::thread::sleep(Duration::from_millis(20));
                }
                Err(TryLockError::WouldBlock) => return Err(Error::AlreadyOpen),
                Err(TryLockError::Error(e)) => return Err(Error::Io(e)),
            }
        }
        let mut conn = Connection::open(path).map_err(map_not_a_db)?;
        conn.busy_timeout(Duration::from_secs(5))?;
        conn.pragma_update(None, "foreign_keys", true)?;

        let objects: i64 = conn
            .query_row("SELECT COUNT(*) FROM sqlite_master", [], |r| r.get(0))
            .map_err(map_not_a_db)?;
        let current = if objects == 0 {
            None
        } else {
            Some(check_compatible(&conn)?)
        };
        conn.pragma_update(None, "journal_mode", "WAL")?;
        conn.pragma_update(None, "synchronous", "FULL")?;
        // A new catalog applies every migration; an older one applies the ones it lacks. All in one
        // transaction, so a failure leaves the catalog exactly as it was.
        let pending: Vec<_> = MIGRATIONS
            .iter()
            .filter(|(v, _)| current.is_none_or(|c| (v.major, v.minor) > (c.major, c.minor)))
            .collect();
        if !pending.is_empty() {
            let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
            for (_, sql) in &pending {
                tx.execute_batch(sql)?;
            }
            tx.execute(
                "INSERT INTO meta(k, v) VALUES ('schema_version', ?1)
                 ON CONFLICT(k) DO UPDATE SET v = excluded.v",
                [SCHEMA_VERSION.to_string()],
            )?;
            tx.commit()?;
        }
        Ok(CatalogWriter { conn, _lock: lock })
    }

    read_api!();

    /// Commits one new asset with its Original revision and components in ONE transaction.
    /// Either everything is stored or nothing is. Equal content hashes share one Stored_Object but
    /// never share an asset (INV-012): every call creates a new asset.
    pub fn commit_original(&mut self, new: &NewOriginal) -> Result<Committed> {
        if new.components.is_empty() {
            return Err(Error::EmptyComponents);
        }
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let committed = insert_original(&tx, new)?;
        tx.commit()?;
        Ok(committed)
    }

    /// Creates the Replica record in MISSING if it does not exist. A retry finds the existing
    /// record and changes nothing (one Replica per object and location).
    pub fn ensure_replica(&mut self, hash: &ContentHash, location: &str) -> Result<()> {
        self.conn.execute(
            "INSERT OR IGNORE INTO replica(content_hash, location_ref, state) VALUES (?1, ?2, 'MISSING')",
            params![hash.as_str(), location],
        )?;
        Ok(())
    }

    /// Moves a Replica along the state machine. `verified_at` is required for HEALTHY.
    pub fn transition_replica(
        &mut self,
        hash: &ContentHash,
        location: &str,
        to: ReplicaState,
        verified_at: Option<&str>,
    ) -> Result<()> {
        let from = replica_state(&self.conn, hash, location)?.ok_or(Error::NotFound)?;
        if !REPLICA_TRANSITIONS.contains(&(from, to)) {
            return Err(Error::InvalidTransition { from, to });
        }
        if to == ReplicaState::Healthy && verified_at.is_none() {
            return Err(Error::VerificationRequired);
        }
        self.conn.execute(
            "UPDATE replica SET state=?3, last_verified_at=COALESCE(?4, last_verified_at)
             WHERE content_hash=?1 AND location_ref=?2",
            params![hash.as_str(), location, to.as_str(), verified_at],
        )?;
        Ok(())
    }
}
