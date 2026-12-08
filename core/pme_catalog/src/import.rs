//! Import commit gate and queries added by schema 1.1 (task 25.H, decisions H4 to H6).

use crate::audit::{self, json_string};
use crate::{
    CatalogWriter, Committed, ContentHash, Error, NewComponent, NewOriginal, ReplicaState, Result,
    TimeSource, insert_original,
};
use rusqlite::{Connection, OptionalExtension, TransactionBehavior, params};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MetadataStatus {
    /// Container metadata was read.
    Extracted,
    /// Only the file time is known. No parser applies, or none is implemented for this type.
    FileTimeOnly,
    /// A parser was tried and failed (crash, timeout, bad output, rejected input).
    Unparseable,
    /// The bytes do not look like the type the extension claims. The Original is still kept.
    Unsupported,
}

impl MetadataStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            MetadataStatus::Extracted => "extracted",
            MetadataStatus::FileTimeOnly => "file-time-only",
            MetadataStatus::Unparseable => "unparseable",
            MetadataStatus::Unsupported => "unsupported",
        }
    }
    pub fn parse(s: &str) -> Option<MetadataStatus> {
        [
            MetadataStatus::Extracted,
            MetadataStatus::FileTimeOnly,
            MetadataStatus::Unparseable,
            MetadataStatus::Unsupported,
        ]
        .into_iter()
        .find(|m| m.as_str() == s)
    }
}

#[derive(Debug, Clone)]
pub struct NewSource {
    /// Absolute source path as discovered (display and audit).
    pub path: String,
    pub size: u64,
    /// Source modified time in nanoseconds since the Unix epoch.
    pub mtime_ns: i64,
}

#[derive(Debug, Clone)]
pub struct NewMetadata {
    pub status: MetadataStatus,
    pub reason: Option<String>,
    /// Name and version of whatever produced the values, for example `b1-mp4/0.1`.
    pub extractor: String,
    pub duration_ms: Option<u64>,
    pub width: Option<u32>,
    pub height: Option<u32>,
}

/// Everything committed for one imported file, in one transaction.
#[derive(Debug, Clone)]
pub struct ImportCommit {
    /// Exactly one component in Phase 01 (one file is one component).
    pub original: NewOriginal,
    pub source: NewSource,
    pub metadata: NewMetadata,
    /// Replica location for the stored bytes, for example `local-primary`.
    pub replica_location: String,
    /// Identifies the import run in the audit event.
    pub run_id: String,
}

/// A new revision for an existing asset (one file, one component).
#[derive(Debug, Clone)]
pub struct NewRevision {
    pub asset_id: String,
    pub component: NewComponent,
    /// Only when the edited file carries its own capture time; the asset keeps the Original's.
    pub captured: Option<(String, TimeSource)>,
    pub source: NewSource,
    pub metadata: NewMetadata,
    pub replica_location: String,
    pub run_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RevisionCommitted {
    pub asset_id: String,
    pub revision_id: String,
    pub revision_number: u32,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MetadataRecord {
    pub status: MetadataStatus,
    pub reason: Option<String>,
    pub extractor: String,
    pub duration_ms: Option<u64>,
    pub width: Option<u32>,
    pub height: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceMatch {
    pub asset_id: String,
    pub revision_id: String,
}

/// The key used to compare source paths. Windows: lower-cased with `\` (NTFS is case-insensitive).
/// Elsewhere: the path as given (ext4 and most Unix file systems are case-sensitive).
pub fn source_key(path: &str) -> String {
    if cfg!(windows) {
        path.replace('/', "\\").to_lowercase()
    } else {
        path.to_string()
    }
}

pub(crate) fn find_unchanged_source(
    conn: &Connection,
    key: &str,
    size: u64,
    mtime_ns: i64,
) -> Result<Option<SourceMatch>> {
    Ok(conn
        .query_row(
            "SELECT r.asset_id, s.revision_id FROM media_source s
             JOIN media_revision r ON r.revision_id = s.revision_id
             WHERE s.source_key = ?1 AND s.source_size = ?2 AND s.source_mtime_ns = ?3
             ORDER BY s.source_id DESC LIMIT 1",
            params![key, size as i64, mtime_ns],
            |r| {
                Ok(SourceMatch {
                    asset_id: r.get(0)?,
                    revision_id: r.get(1)?,
                })
            },
        )
        .optional()?)
}

pub(crate) fn find_source_by_hash(
    conn: &Connection,
    key: &str,
    hash: &ContentHash,
) -> Result<Option<SourceMatch>> {
    Ok(conn
        .query_row(
            "SELECT r.asset_id, s.revision_id FROM media_source s
             JOIN media_revision r ON r.revision_id = s.revision_id
             WHERE s.source_key = ?1 AND s.content_hash = ?2",
            params![key, hash.as_str()],
            |r| {
                Ok(SourceMatch {
                    asset_id: r.get(0)?,
                    revision_id: r.get(1)?,
                })
            },
        )
        .optional()?)
}

pub(crate) fn get_metadata(conn: &Connection, revision_id: &str) -> Result<Option<MetadataRecord>> {
    let row = conn
        .query_row(
            "SELECT status, reason, extractor, duration_ms, width, height
             FROM revision_metadata WHERE revision_id = ?1",
            [revision_id],
            |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, Option<String>>(1)?,
                    r.get::<_, String>(2)?,
                    r.get::<_, Option<i64>>(3)?,
                    r.get::<_, Option<i64>>(4)?,
                    r.get::<_, Option<i64>>(5)?,
                ))
            },
        )
        .optional()?;
    row.map(|(s, reason, extractor, d, w, h)| {
        Ok(MetadataRecord {
            status: MetadataStatus::parse(&s).ok_or(Error::NotACatalog)?,
            reason,
            extractor,
            duration_ms: d.map(|x| x as u64),
            width: w.map(|x| x as u32),
            height: h.map(|x| x as u32),
        })
    })
    .transpose()
}

/// One revision of an asset, as listed by `list_revisions`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RevisionRecord {
    pub revision_id: String,
    pub revision_number: u32,
    pub is_original: bool,
    pub provenance: crate::Provenance,
    pub captured: Option<(String, TimeSource)>,
    pub content_hash: ContentHash,
    pub size: u64,
    pub role: crate::Role,
    pub original_name: String,
}

pub(crate) fn list_revisions(conn: &Connection, asset_id: &str) -> Result<Vec<RevisionRecord>> {
    let mut stmt = conn.prepare(
        "SELECT r.revision_id, r.revision_number, r.is_original, r.provenance_status,
                r.captured_at, r.captured_at_source, c.content_hash, o.size, c.role, c.original_name
         FROM media_revision r
         JOIN media_component c ON c.revision_id = r.revision_id AND c.component_id = 1
         JOIN stored_object o ON o.content_hash = c.content_hash
         WHERE r.asset_id = ?1
         ORDER BY r.revision_number",
    )?;
    let rows = stmt.query_map([asset_id], |x| {
        Ok((
            x.get::<_, String>(0)?,
            x.get::<_, i64>(1)?,
            x.get::<_, i64>(2)?,
            x.get::<_, String>(3)?,
            x.get::<_, Option<String>>(4)?,
            x.get::<_, Option<String>>(5)?,
            x.get::<_, String>(6)?,
            x.get::<_, i64>(7)?,
            x.get::<_, String>(8)?,
            x.get::<_, String>(9)?,
        ))
    })?;
    let mut out = Vec::new();
    for row in rows {
        let (id, n, orig, prov, at, src, hash, size, role, name) = row?;
        let captured = match (at, src) {
            (Some(t), Some(s)) => Some((t, TimeSource::parse(&s).ok_or(Error::NotACatalog)?)),
            _ => None,
        };
        out.push(RevisionRecord {
            revision_id: id,
            revision_number: n as u32,
            is_original: orig == 1,
            provenance: crate::Provenance::parse(&prov).ok_or(Error::NotACatalog)?,
            captured,
            content_hash: ContentHash::parse(&hash)?,
            size: size as u64,
            role: crate::Role::parse(&role).ok_or(Error::NotACatalog)?,
            original_name: name,
        });
    }
    Ok(out)
}

pub(crate) fn list_stored_objects(conn: &Connection) -> Result<Vec<ContentHash>> {
    let mut stmt = conn.prepare("SELECT content_hash FROM stored_object ORDER BY content_hash")?;
    let rows = stmt.query_map([], |r| r.get::<_, String>(0))?;
    let mut out = Vec::new();
    for row in rows {
        out.push(ContentHash::parse(&row?)?);
    }
    Ok(out)
}

const CHAIN: [ReplicaState; 5] = [
    ReplicaState::Missing,
    ReplicaState::Pending,
    ReplicaState::Transferring,
    ReplicaState::Verifying,
    ReplicaState::Healthy,
];

impl CatalogWriter {
    /// The commit gate for one imported file (decision H6). Stores the objects, the asset with its
    /// tier, the Original revision and component, the source record, the metadata, the Replica and
    /// the audit event in ONE transaction. A failure at any step leaves nothing behind.
    ///
    /// The caller has already stored and verified the bytes, so the Replica goes from MISSING to
    /// HEALTHY here with the verification time of this transaction (INV-013).
    pub fn commit_import(&mut self, c: &ImportCommit) -> Result<Committed> {
        if c.original.components.len() != 1 {
            return Err(Error::Invalid("exactly one component per imported file"));
        }
        if c.replica_location.is_empty() {
            return Err(Error::Invalid("replica location is empty"));
        }
        let comp = &c.original.components[0];
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let committed = insert_original(&tx, &c.original)?;

        record_parts(
            &tx,
            &committed.revision_id,
            comp,
            Some(&c.source),
            &c.metadata,
            &c.replica_location,
        )?;
        let m = &c.metadata;
        let detail = format!(
            "{{\"run\":{},\"path\":{},\"hash\":{},\"size\":{},\"role\":{},\"tier\":{},\"metadata\":{}}}",
            json_string(&c.run_id),
            json_string(&c.source.path),
            json_string(comp.content_hash.as_str()),
            comp.size,
            json_string(comp.role.as_str()),
            json_string(c.original.tier.as_str()),
            json_string(m.status.as_str())
        );
        audit::append(&tx, "import.asset-committed", &committed.asset_id, &detail)?;
        tx.commit()?;
        Ok(committed)
    }

    /// Adds revision N+1 to an existing asset (decisions V1 to V5 of `revisions-v1.md`): the
    /// Stored_Object, the revision with its one component, the source record, the metadata, the
    /// Replica and the audit event, in ONE transaction. Nothing earlier is changed.
    pub fn commit_revision(&mut self, r: &NewRevision) -> Result<RevisionCommitted> {
        if r.replica_location.is_empty() {
            return Err(Error::Invalid("replica location is empty"));
        }
        let comp = &r.component;
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let (revision_id, number) = insert_revision(&tx, &r.asset_id, comp, r.captured.as_ref())?;
        record_parts(
            &tx,
            &revision_id,
            comp,
            Some(&r.source),
            &r.metadata,
            &r.replica_location,
        )?;
        let detail = format!(
            "{{\"run\":{},\"revision\":{},\"path\":{},\"hash\":{},\"size\":{},\"metadata\":{}}}",
            json_string(&r.run_id),
            number,
            json_string(&r.source.path),
            json_string(comp.content_hash.as_str()),
            comp.size,
            json_string(r.metadata.status.as_str())
        );
        audit::append(&tx, "revision.committed", &r.asset_id, &detail)?;
        tx.commit()?;
        Ok(RevisionCommitted {
            asset_id: r.asset_id.clone(),
            revision_id,
            revision_number: number as u32,
        })
    }
    /// Replaces the extracted metadata of a revision (for example after a better extractor ran).
    /// The Original, its hash and its records are not touched.
    pub fn update_metadata(&mut self, revision_id: &str, m: &NewMetadata) -> Result<()> {
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let n = tx.execute(
            "UPDATE revision_metadata SET status=?2, reason=?3, extractor=?4,
                duration_ms=?5, width=?6, height=?7,
                extracted_at=strftime('%Y-%m-%dT%H:%M:%fZ','now')
             WHERE revision_id=?1",
            params![
                revision_id,
                m.status.as_str(),
                m.reason,
                m.extractor,
                m.duration_ms.map(|x| x as i64),
                m.width.map(|x| x as i64),
                m.height.map(|x| x as i64)
            ],
        )?;
        if n == 0 {
            return Err(Error::NotFound);
        }
        audit::append(
            &tx,
            "metadata.updated",
            revision_id,
            &format!("{{\"status\":{}}}", json_string(m.status.as_str())),
        )?;
        tx.commit()?;
        Ok(())
    }

    /// Appends one event to the audit log in its own transaction. There is no way to change or
    /// remove an event.
    pub fn append_audit(&mut self, kind: &str, subject: &str, detail: &str) -> Result<u64> {
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let seq = audit::append(&tx, kind, subject, detail)?;
        tx.commit()?;
        Ok(seq)
    }
}

/// Checks that the asset is Active and the bytes differ from its current revision, then inserts
/// revision N+1 with its one component, inside the caller's transaction.
pub(crate) fn insert_revision(
    tx: &rusqlite::Transaction,
    asset_id: &str,
    comp: &NewComponent,
    captured: Option<&(String, TimeSource)>,
) -> Result<(String, i64)> {
    let state: Option<String> = tx
        .query_row(
            "SELECT lifecycle_state FROM media_asset WHERE asset_id = ?1",
            [asset_id],
            |x| x.get(0),
        )
        .optional()?;
    match state.as_deref() {
        None => return Err(Error::NotFound),
        Some("Active") => {}
        Some(_) => {
            return Err(Error::Invalid(
                "revisions can only be added to an Active asset",
            ));
        }
    }
    let (head, head_hash): (i64, String) = tx.query_row(
        "SELECT r.revision_number, c.content_hash
             FROM media_revision r
             JOIN media_component c ON c.revision_id = r.revision_id AND c.component_id = 1
             WHERE r.asset_id = ?1
             ORDER BY r.revision_number DESC LIMIT 1",
        [asset_id],
        |x| Ok((x.get(0)?, x.get(1)?)),
    )?;
    if head_hash == comp.content_hash.as_str() {
        return Err(Error::Invalid(
            "the file has the same bytes as the current revision",
        ));
    }
    crate::ensure_stored_object(tx, comp)?;
    let (at, src) = match captured {
        Some((t, s)) => (Some(t.as_str()), Some(s.as_str())),
        None => (None, None),
    };
    let number = head + 1;
    let revision_id: String = tx.query_row(
        "INSERT INTO media_revision(asset_id, revision_number, is_original,
                                        provenance_status, captured_at, captured_at_source)
             VALUES (?1, ?2, 0, 'edited-or-exported-source', ?3, ?4) RETURNING revision_id",
        params![asset_id, number, at, src],
        |x| x.get(0),
    )?;
    tx.execute(
        "INSERT INTO media_component(revision_id, component_id, role, content_hash, original_name)
             VALUES (?1, 1, ?2, ?3, ?4)",
        params![
            revision_id,
            comp.role.as_str(),
            comp.content_hash.as_str(),
            comp.original_name
        ],
    )?;
    Ok((revision_id, number))
}

/// Source record, metadata and Replica of one stored revision, inside the caller's transaction.
/// The bytes were stored and verified before the call, so the Replica goes to HEALTHY (INV-013);
/// a Replica already in another state (STALE, SUSPECT, CORRUPTED, REPAIRING) is left as it is.
pub(crate) fn record_parts(
    tx: &rusqlite::Transaction,
    revision_id: &str,
    comp: &NewComponent,
    source: Option<&NewSource>,
    metadata: &NewMetadata,
    replica_location: &str,
) -> Result<()> {
    // An ingest from a Device has no local source file; its origin is the ingest operation.
    if let Some(source) = source {
        tx.execute(
            "INSERT INTO media_source(revision_id, component_id, source_kind, source_path,
                                      source_key, content_hash, source_size, source_mtime_ns)
             VALUES (?1, 1, 'folder-import', ?2, ?3, ?4, ?5, ?6)",
            params![
                revision_id,
                source.path,
                source_key(&source.path),
                comp.content_hash.as_str(),
                source.size as i64,
                source.mtime_ns
            ],
        )?;
    }

    let m = metadata;
    tx.execute(
        "INSERT INTO revision_metadata(revision_id, status, reason, extractor,
                                           duration_ms, width, height)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        params![
            revision_id,
            m.status.as_str(),
            m.reason,
            m.extractor,
            m.duration_ms.map(|x| x as i64),
            m.width.map(|x| x as i64),
            m.height.map(|x| x as i64)
        ],
    )?;

    // Replica: one per (object, location). Walk it forward only along the allowed path.
    tx.execute(
        "INSERT OR IGNORE INTO replica(content_hash, location_ref, state)
             VALUES (?1, ?2, 'MISSING')",
        params![comp.content_hash.as_str(), replica_location],
    )?;
    let state: String = tx.query_row(
        "SELECT state FROM replica WHERE content_hash = ?1 AND location_ref = ?2",
        params![comp.content_hash.as_str(), replica_location],
        |r| r.get(0),
    )?;
    if let Some(i) = CHAIN.iter().position(|s| s.as_str() == state) {
        // Any other state (STALE, SUSPECT, CORRUPTED, REPAIRING) is left as it is.
        for next in &CHAIN[i + 1..] {
            let stamp: String =
                tx.query_row("SELECT strftime('%Y-%m-%dT%H:%M:%fZ', 'now')", [], |r| {
                    r.get(0)
                })?;
            tx.execute(
                    "UPDATE replica SET state = ?3,
                        last_verified_at = CASE WHEN ?3 = 'HEALTHY' THEN ?4 ELSE last_verified_at END
                     WHERE content_hash = ?1 AND location_ref = ?2",
                    params![
                        comp.content_hash.as_str(),
                        replica_location,
                        next.as_str(),
                        stamp
                    ],
                )?;
        }
    }

    Ok(())
}
