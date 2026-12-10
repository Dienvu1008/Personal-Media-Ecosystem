//! Interim_Backup and Protection_Receipt records (schema 1.5, increment 02.3). The Catalog holds
//! wrapped keys and key ids only; key bytes and the target credential never enter it.

use crate::audit;
use crate::import::{NewMetadata, record_parts};
use crate::{
    CatalogWriter, ContentHash, Error, Lifecycle, NewComponent, Privacy, Provenance, Result, Tier,
    TimeSource, json_string,
};
use rusqlite::{Connection, OptionalExtension, TransactionBehavior, params};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BackupTarget {
    pub endpoint: String,
    pub region: String,
    pub bucket: String,
    pub configured_at: i64,
    pub checked_at: Option<i64>,
    pub qualified: bool,
    pub check_result: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BackupKeyRecord {
    pub key_id: String,
    pub kb_under_hub: Vec<u8>,
    pub kb_under_recovery: Vec<u8>,
    pub verifier: String,
    pub set_at: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BackupObject {
    pub content_hash: String,
    pub object_name: String,
    pub key_id: String,
    pub dek_under_kb: Vec<u8>,
    pub version_id: String,
    pub size: u64,
    pub run_id: String,
    pub verified_at: Option<i64>,
}

/// A revision that meets the Standard minimum and has no receipt yet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReceiptCandidate {
    pub asset_id: String,
    pub revision_id: String,
    pub content_hash: String,
    pub size: u64,
    pub tier: Tier,
    pub replica_location: String,
    pub replica_verified_at: String,
    pub backup_object: String,
    pub backup_verified_at: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReceiptRecord {
    pub seq: u64,
    pub revision_id: String,
    pub receipt: String,
    pub signature: String,
}

/// One revision to recreate from a backup.
#[derive(Debug, Clone)]
pub struct RestoredRevision {
    pub revision_id: String,
    pub number: u32,
    pub provenance: Provenance,
    pub captured: Option<(String, TimeSource)>,
    pub component: NewComponent,
    pub metadata: NewMetadata,
}

/// An asset to recreate from a backup, with its original identifiers.
#[derive(Debug, Clone)]
pub struct RestoredAsset {
    pub asset_id: String,
    pub lifecycle: Lifecycle,
    pub privacy: Privacy,
    pub tier: Tier,
    /// Revision 1 (the Original) first.
    pub revisions: Vec<RestoredRevision>,
}

pub(crate) fn backup_target(conn: &Connection) -> Result<Option<BackupTarget>> {
    Ok(conn
        .query_row(
            "SELECT endpoint, region, bucket, configured_at, checked_at, qualified, check_result
             FROM backup_target WHERE id = 1",
            [],
            |r| {
                Ok(BackupTarget {
                    endpoint: r.get(0)?,
                    region: r.get(1)?,
                    bucket: r.get(2)?,
                    configured_at: r.get(3)?,
                    checked_at: r.get(4)?,
                    qualified: r.get::<_, i64>(5)? == 1,
                    check_result: r.get(6)?,
                })
            },
        )
        .optional()?)
}

pub(crate) fn backup_key(conn: &Connection) -> Result<Option<BackupKeyRecord>> {
    Ok(conn
        .query_row(
            "SELECT key_id, kb_under_hub, kb_under_recovery, verifier, set_at FROM backup_key
             WHERE id = 1",
            [],
            |r| {
                Ok(BackupKeyRecord {
                    key_id: r.get(0)?,
                    kb_under_hub: r.get(1)?,
                    kb_under_recovery: r.get(2)?,
                    verifier: r.get(3)?,
                    set_at: r.get(4)?,
                })
            },
        )
        .optional()?)
}

pub(crate) fn backup_objects(conn: &Connection) -> Result<Vec<BackupObject>> {
    let mut stmt = conn.prepare(
        "SELECT content_hash, object_name, key_id, dek_under_kb, version_id, size, run_id,
                verified_at FROM backup_object ORDER BY written_at, content_hash",
    )?;
    let rows = stmt.query_map([], |r| {
        Ok(BackupObject {
            content_hash: r.get(0)?,
            object_name: r.get(1)?,
            key_id: r.get(2)?,
            dek_under_kb: r.get(3)?,
            version_id: r.get(4)?,
            size: r.get::<_, i64>(5)? as u64,
            run_id: r.get(6)?,
            verified_at: r.get(7)?,
        })
    })?;
    Ok(rows.collect::<std::result::Result<Vec<_>, _>>()?)
}

/// Stored objects with a HEALTHY Replica at `location` and no Interim_Backup copy yet.
pub(crate) fn objects_to_back_up(
    conn: &Connection,
    location: &str,
) -> Result<Vec<(ContentHash, u64)>> {
    let mut stmt = conn.prepare(
        "SELECT o.content_hash, o.size FROM stored_object o
         JOIN replica r ON r.content_hash = o.content_hash AND r.location_ref = ?1
         WHERE r.state = 'HEALTHY'
           AND NOT EXISTS (SELECT 1 FROM backup_object b WHERE b.content_hash = o.content_hash)
         ORDER BY o.created_at, o.content_hash",
    )?;
    let rows = stmt.query_map([location], |r| {
        Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?))
    })?;
    let mut out = Vec::new();
    for row in rows {
        let (h, s) = row?;
        out.push((ContentHash::parse(&h)?, s as u64));
    }
    Ok(out)
}

pub(crate) fn receipt_candidates(
    conn: &Connection,
    location: &str,
) -> Result<Vec<ReceiptCandidate>> {
    let mut stmt = conn.prepare(
        "SELECT a.asset_id, v.revision_id, c.content_hash, o.size, a.protection_tier,
                r.location_ref, r.last_verified_at, b.object_name, b.verified_at
         FROM ingest_operation i
         JOIN media_revision v ON v.revision_id = i.revision_id
         JOIN media_asset a ON a.asset_id = v.asset_id
         JOIN media_component c ON c.revision_id = v.revision_id AND c.component_id = 1
         JOIN stored_object o ON o.content_hash = c.content_hash
         JOIN replica r ON r.content_hash = c.content_hash AND r.location_ref = ?1
         JOIN backup_object b ON b.content_hash = c.content_hash
         WHERE i.state = 'Committed' AND a.lifecycle_state = 'Active'
           AND a.protection_tier = 'Standard' AND r.state = 'HEALTHY'
           AND r.last_verified_at IS NOT NULL AND b.verified_at IS NOT NULL
           AND NOT EXISTS (SELECT 1 FROM protection_receipt p WHERE p.revision_id = v.revision_id)
           AND NOT EXISTS (SELECT 1 FROM media_component c2
                           WHERE c2.revision_id = v.revision_id AND NOT EXISTS
                             (SELECT 1 FROM backup_object b2 WHERE b2.content_hash = c2.content_hash
                                AND b2.verified_at IS NOT NULL))
         ORDER BY i.offered_at, v.revision_id",
    )?;
    let rows = stmt.query_map([location], |r| {
        Ok((
            ReceiptCandidate {
                asset_id: r.get(0)?,
                revision_id: r.get(1)?,
                content_hash: r.get(2)?,
                size: r.get::<_, i64>(3)? as u64,
                tier: Tier::Standard,
                replica_location: r.get(5)?,
                replica_verified_at: r.get(6)?,
                backup_object: r.get(7)?,
                backup_verified_at: r.get(8)?,
            },
            r.get::<_, String>(4)?,
        ))
    })?;
    let mut out = Vec::new();
    for row in rows {
        let (mut c, tier) = row?;
        c.tier = Tier::parse(&tier).ok_or(Error::NotACatalog)?;
        out.push(c);
    }
    Ok(out)
}

/// Receipts of revisions that `device_id` sent, after `after`.
pub(crate) fn receipts_for_device(
    conn: &Connection,
    device_id: &str,
    after: u64,
) -> Result<Vec<ReceiptRecord>> {
    let mut stmt = conn.prepare(
        "SELECT p.seq, p.revision_id, p.receipt, p.signature FROM protection_receipt p
         JOIN ingest_operation i ON i.revision_id = p.revision_id
         WHERE i.device_id = ?1 AND p.seq > ?2 ORDER BY p.seq LIMIT 1000",
    )?;
    let rows = stmt.query_map(params![device_id, after as i64], |r| {
        Ok(ReceiptRecord {
            seq: r.get::<_, i64>(0)? as u64,
            revision_id: r.get(1)?,
            receipt: r.get(2)?,
            signature: r.get(3)?,
        })
    })?;
    Ok(rows.collect::<std::result::Result<Vec<_>, _>>()?)
}

pub(crate) fn count_receipts(conn: &Connection) -> Result<u64> {
    let n: i64 = conn.query_row("SELECT COUNT(*) FROM protection_receipt", [], |r| r.get(0))?;
    Ok(n as u64)
}

pub(crate) fn all_asset_ids(conn: &Connection) -> Result<Vec<String>> {
    let mut stmt =
        conn.prepare("SELECT asset_id FROM media_asset ORDER BY created_at, asset_id")?;
    let rows = stmt.query_map([], |r| r.get::<_, String>(0))?;
    Ok(rows.collect::<std::result::Result<Vec<_>, _>>()?)
}

pub(crate) fn held_receipt_head(conn: &Connection) -> Result<u64> {
    let n: i64 = conn.query_row(
        "SELECT ifnull(max(hub_seq), 0) FROM held_receipt",
        [],
        |r| r.get(0),
    )?;
    Ok(n as u64)
}

pub(crate) fn held_receipt(
    conn: &Connection,
    hub_revision_id: &str,
) -> Result<Option<(String, String)>> {
    Ok(conn
        .query_row(
            "SELECT receipt, signature FROM held_receipt WHERE hub_revision_id = ?1",
            [hub_revision_id],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .optional()?)
}

impl CatalogWriter {
    /// Records the target (replacing an earlier one); it is not qualified until a check passes.
    pub fn set_backup_target(
        &mut self,
        endpoint: &str,
        region: &str,
        bucket: &str,
        actor: &str,
        now: i64,
    ) -> Result<()> {
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        tx.execute(
            "INSERT INTO backup_target(id, endpoint, region, bucket, configured_at, configured_by)
             VALUES (1, ?1, ?2, ?3, ?4, ?5)
             ON CONFLICT(id) DO UPDATE SET endpoint = excluded.endpoint, region = excluded.region,
                 bucket = excluded.bucket, configured_at = excluded.configured_at,
                 configured_by = excluded.configured_by, checked_at = NULL, qualified = 0,
                 check_result = NULL",
            params![endpoint, region, bucket, now, actor],
        )?;
        audit::append(
            &tx,
            "backup.target-configured",
            bucket,
            &format!(
                "{{\"endpoint\":{},\"actor\":{}}}",
                json_string(endpoint),
                json_string(actor)
            ),
        )?;
        tx.commit()?;
        Ok(())
    }

    pub fn record_backup_check(&mut self, qualified: bool, result: &str, now: i64) -> Result<()> {
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let n = tx.execute(
            "UPDATE backup_target SET checked_at = ?1, qualified = ?2, check_result = ?3 WHERE id = 1",
            params![now, qualified as i64, result],
        )?;
        if n == 0 {
            return Err(Error::Invalid("no backup target is configured"));
        }
        audit::append(
            &tx,
            "backup.target-checked",
            "interim-backup",
            &format!(
                "{{\"qualified\":{qualified},\"result\":{}}}",
                json_string(result)
            ),
        )?;
        tx.commit()?;
        Ok(())
    }

    /// Records KB, wrapped under the Hub key and under the recovery KEK. Set once.
    pub fn set_backup_key(
        &mut self,
        key_id: &str,
        kb_under_hub: &[u8],
        kb_under_recovery: &[u8],
        verifier: &str,
        actor: &str,
        now: i64,
    ) -> Result<()> {
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        if backup_key(&tx)?.is_some() {
            return Err(Error::Invalid("the backup key is already set"));
        }
        tx.execute(
            "INSERT INTO backup_key(id, key_id, kb_under_hub, kb_under_recovery, verifier, set_at, set_by)
             VALUES (1, ?1, ?2, ?3, ?4, ?5, ?6)",
            params![key_id, kb_under_hub, kb_under_recovery, verifier, now, actor],
        )?;
        audit::append(
            &tx,
            "backup.key-set",
            key_id,
            &format!("{{\"actor\":{}}}", json_string(actor)),
        )?;
        tx.commit()?;
        Ok(())
    }

    pub fn start_backup_run(&mut self, run_id: &str, now: i64) -> Result<()> {
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        tx.execute(
            "INSERT INTO backup_run(run_id, started_at, state) VALUES (?1, ?2, 'running')",
            params![run_id, now],
        )?;
        audit::append(&tx, "backup.run-started", run_id, "{}")?;
        tx.commit()?;
        Ok(())
    }

    pub fn finish_backup_run(
        &mut self,
        run_id: &str,
        ok: bool,
        written: u64,
        detail: &str,
        now: i64,
    ) -> Result<()> {
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        tx.execute(
            "UPDATE backup_run SET finished_at = ?2, state = ?3, objects_written = ?4, detail = ?5
             WHERE run_id = ?1",
            params![
                run_id,
                now,
                if ok { "completed" } else { "failed" },
                written as i64,
                detail
            ],
        )?;
        audit::append(
            &tx,
            "backup.run-finished",
            run_id,
            &format!(
                "{{\"ok\":{ok},\"objects_written\":{written},\"detail\":{}}}",
                json_string(detail)
            ),
        )?;
        tx.commit()?;
        Ok(())
    }

    /// One object written, read back, decrypted and checked against its content hash.
    #[allow(clippy::too_many_arguments)]
    pub fn record_backup_object(
        &mut self,
        content_hash: &str,
        object_name: &str,
        key_id: &str,
        dek_under_kb: &[u8],
        version_id: &str,
        size: u64,
        run_id: &str,
        now: i64,
    ) -> Result<()> {
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        tx.execute(
            "INSERT INTO backup_object(content_hash, object_name, key_id, dek_under_kb, version_id,
                 size, run_id, written_at, verified_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?8)",
            params![
                content_hash,
                object_name,
                key_id,
                dek_under_kb,
                version_id,
                size as i64,
                run_id,
                now
            ],
        )?;
        audit::append(
            &tx,
            "backup.object-verified",
            content_hash,
            &format!(
                "{{\"object\":{},\"run\":{}}}",
                json_string(object_name),
                json_string(run_id)
            ),
        )?;
        tx.commit()?;
        Ok(())
    }

    /// A periodic re-read: records the new verification time, or that the copy failed.
    pub fn record_backup_verification(
        &mut self,
        content_hash: &str,
        ok: bool,
        now: i64,
    ) -> Result<()> {
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        if ok {
            tx.execute(
                "UPDATE backup_object SET verified_at = ?2 WHERE content_hash = ?1",
                params![content_hash, now],
            )?;
        } else {
            tx.execute(
                "UPDATE backup_object SET verified_at = NULL WHERE content_hash = ?1",
                [content_hash],
            )?;
        }
        audit::append(
            &tx,
            if ok {
                "backup.object-reverified"
            } else {
                "backup.object-failed"
            },
            content_hash,
            "{}",
        )?;
        tx.commit()?;
        Ok(())
    }

    pub fn insert_receipt(
        &mut self,
        revision_id: &str,
        receipt: &str,
        signature: &str,
        now: i64,
    ) -> Result<u64> {
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let seq: i64 = tx.query_row(
            "INSERT INTO protection_receipt(revision_id, receipt, signature, issued_at)
             VALUES (?1, ?2, ?3, ?4) RETURNING seq",
            params![revision_id, receipt, signature, now],
            |r| r.get(0),
        )?;
        audit::append(
            &tx,
            "protection.receipt-issued",
            revision_id,
            &format!("{{\"seq\":{seq}}}"),
        )?;
        tx.commit()?;
        Ok(seq as u64)
    }

    /// Device role: a receipt that passed its signature check.
    pub fn record_held_receipt(
        &mut self,
        hub_revision_id: &str,
        hub_seq: u64,
        receipt: &str,
        signature: &str,
    ) -> Result<bool> {
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let n = tx.execute(
            "INSERT OR IGNORE INTO held_receipt(hub_revision_id, hub_seq, receipt, signature)
             VALUES (?1, ?2, ?3, ?4)",
            params![hub_revision_id, hub_seq as i64, receipt, signature],
        )?;
        if n == 1 {
            audit::append(
                &tx,
                "protection.receipt-held",
                hub_revision_id,
                &format!("{{\"seq\":{hub_seq}}}"),
            )?;
        }
        tx.commit()?;
        Ok(n == 1)
    }

    /// Restore: recreates one asset with its identifiers, revisions, components, metadata and a
    /// HEALTHY Replica at `location` (the bytes were checked before the call), in one transaction.
    pub fn commit_restored_asset(
        &mut self,
        a: &RestoredAsset,
        location: &str,
        run: &str,
    ) -> Result<()> {
        if a.revisions.is_empty() || a.revisions[0].number != 1 {
            return Err(Error::Invalid("a restored asset starts with its Original"));
        }
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        tx.execute(
            "INSERT INTO media_asset(asset_id, lifecycle_state, privacy_class, protection_tier)
             VALUES (?1, ?2, ?3, ?4)",
            params![
                a.asset_id,
                a.lifecycle.as_str(),
                a.privacy.as_str(),
                a.tier.as_str()
            ],
        )?;
        for r in &a.revisions {
            crate::ensure_stored_object(&tx, &r.component)?;
            let (at, src) = match &r.captured {
                Some((t, s)) => (Some(t.as_str()), Some(s.as_str())),
                None => (None, None),
            };
            tx.execute(
                "INSERT INTO media_revision(revision_id, asset_id, revision_number, is_original,
                     provenance_status, captured_at, captured_at_source)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                params![
                    r.revision_id,
                    a.asset_id,
                    r.number,
                    (r.number == 1) as i64,
                    r.provenance.as_str(),
                    at,
                    src
                ],
            )?;
            tx.execute(
                "INSERT INTO media_component(revision_id, component_id, role, content_hash, original_name)
                 VALUES (?1, 1, ?2, ?3, ?4)",
                params![
                    r.revision_id,
                    r.component.role.as_str(),
                    r.component.content_hash.as_str(),
                    r.component.original_name
                ],
            )?;
            record_parts(
                &tx,
                &r.revision_id,
                &r.component,
                None,
                &r.metadata,
                location,
            )?;
        }
        audit::append(
            &tx,
            "restore.asset-committed",
            &a.asset_id,
            &format!(
                "{{\"revisions\":{},\"run\":{}}}",
                a.revisions.len(),
                json_string(run)
            ),
        )?;
        tx.commit()?;
        Ok(())
    }
}
