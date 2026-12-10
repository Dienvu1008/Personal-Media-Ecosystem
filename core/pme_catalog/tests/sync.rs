//! Sync and Ingest_Receipt in the Catalog, schema 1.4 (increment 02.2).

use pme_catalog::*;
use rusqlite::Connection;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};

static N: AtomicU32 = AtomicU32::new(0);

struct Dir(PathBuf);
impl Dir {
    fn new() -> Dir {
        let p = std::env::temp_dir().join(format!(
            "pme sync {}-{}",
            std::process::id(),
            N.fetch_add(1, Ordering::SeqCst)
        ));
        std::fs::create_dir_all(&p).unwrap();
        Dir(p)
    }
    fn db(&self) -> PathBuf {
        self.0.join("catalog.db")
    }
}
impl Drop for Dir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

const T0: i64 = 1_800_000_000;

fn hex(n: u64, len: usize) -> String {
    format!("{n:0len$x}")
}

/// An Active Device in the registry.
fn device(w: &mut CatalogWriter, n: u64) -> String {
    let token = hex(n, 16);
    w.issue_pairing_token(&NewPairingToken {
        token_id: &token,
        secret_hash: &hex(n, 64),
        roles: "device",
        issued_by: "test",
        issued_at: T0,
        expires_at: T0 + 900,
    })
    .unwrap();
    let PresentResult::Enrolling { device_id } = w
        .present_pairing_token(&Presentation {
            token_id: &token,
            secret_hash: &hex(n, 64),
            fingerprint: &hex(0xf000 + n, 64),
            public_key: &[1],
            display_name: "Laptop",
            key_protection: "platform-store",
            device_class: "desktop",
            peer: "test",
            now: T0,
        })
        .unwrap()
    else {
        panic!()
    };
    w.confirm_device(&device_id, "test", T0 + 1, 30 * 86400)
        .unwrap();
    device_id
}

fn chunks(n: usize) -> Vec<String> {
    (0..n).map(|i| hex(0xc000 + i as u64, 64)).collect()
}

fn offer<'a>(
    op: &'a str,
    dev: &'a str,
    target: Option<&'a str>,
    hash: &'a str,
    hashes: &'a [String],
) -> NewIngestOffer<'a> {
    NewIngestOffer {
        op_id: op,
        device_id: dev,
        target_asset: target,
        content_hash: hash,
        size: hashes.len() as u64 * 10 - 3,
        chunk_size: 10,
        chunk_hashes: hashes,
        original_name: "IMG_1.jpg",
        source_mtime_ns: 1_600_000_000_000_000_000,
        privacy: Privacy::Normal,
        now: T0 + 10,
    }
}

fn commit(w: &mut CatalogWriter, op: &str, hash: &str, size: u64) -> RevisionCommitted {
    w.commit_ingest(&IngestCommit {
        op_id: op,
        component: NewComponent {
            content_hash: ContentHash::parse(hash).unwrap(),
            size,
            role: Role::Jpeg,
            original_name: "IMG_1.jpg".into(),
        },
        captured: None,
        metadata: NewMetadata {
            status: MetadataStatus::FileTimeOnly,
            reason: None,
            extractor: "test".into(),
            duration_ms: None,
            width: None,
            height: None,
        },
        tier: Tier::Standard,
        replica_location: "hub-primary",
        now: T0 + 20,
    })
    .unwrap()
}

/// Offer, all chunks, stage, commit. Returns the outcome.
fn ingest(
    w: &mut CatalogWriter,
    dev: &str,
    op: &str,
    target: Option<&str>,
    hash: &str,
) -> RevisionCommitted {
    let hs = chunks(3);
    let o = offer(op, dev, target, hash, &hs);
    let size = o.size;
    assert!(matches!(
        w.record_ingest_offer(&o).unwrap(),
        OfferOutcome::New(_)
    ));
    for i in 0..3 {
        w.mark_chunk_received(op, i).unwrap();
    }
    w.stage_ingest(op, &format!("r-{op}"), T0 + 15).unwrap();
    commit(w, op, hash, size)
}

fn count(db: &PathBuf, table: &str) -> i64 {
    Connection::open(db)
        .unwrap()
        .query_row(&format!("SELECT COUNT(*) FROM {table}"), [], |r| r.get(0))
        .unwrap()
}

/// 02-A2 at the Catalog level: a repeated operation returns its recorded outcome.
#[test]
fn a_repeated_operation_returns_its_outcome_and_creates_nothing() {
    let d = Dir::new();
    let mut w = CatalogWriter::open(&d.db()).unwrap();
    assert_eq!(w.schema_version().unwrap().to_string(), "1.5");
    let dev = device(&mut w, 1);
    let op = hex(1, 32);
    let hash = hex(0xaa, 64);
    let first = ingest(&mut w, &dev, &op, None, &hash);
    assert_eq!(first.revision_number, 1);

    let hs = chunks(3);
    match w
        .record_ingest_offer(&offer(&op, &dev, None, &hash, &hs))
        .unwrap()
    {
        OfferOutcome::Existing(rec) => {
            assert_eq!(rec.state, IngestState::Committed);
            assert_eq!(rec.asset_id.as_deref(), Some(first.asset_id.as_str()));
            assert_eq!(rec.revision_id.as_deref(), Some(first.revision_id.as_str()));
            assert_eq!(rec.receipt_id.as_deref(), Some(format!("r-{op}").as_str()));
        }
        other => panic!("{other:?}"),
    }
    assert!(w.mark_chunk_received(&op, 0).is_err());
    let second = w
        .commit_ingest(&IngestCommit {
            op_id: &op,
            component: NewComponent {
                content_hash: ContentHash::parse(&hash).unwrap(),
                size: 27,
                role: Role::Jpeg,
                original_name: "x".into(),
            },
            captured: None,
            metadata: NewMetadata {
                status: MetadataStatus::FileTimeOnly,
                reason: None,
                extractor: "t".into(),
                duration_ms: None,
                width: None,
                height: None,
            },
            tier: Tier::Standard,
            replica_location: "hub-primary",
            now: T0,
        })
        .unwrap_err();
    assert!(
        second.to_string().contains("only a Staged operation"),
        "refused by the commit gate itself: {second}"
    );
    // Another Device, or other bytes, under the same identifier: a conflict, nothing applied.
    let other = device(&mut w, 2);
    assert_eq!(
        w.record_ingest_offer(&offer(&op, &other, None, &hash, &hs))
            .unwrap(),
        OfferOutcome::Conflict
    );
    assert_eq!(
        w.record_ingest_offer(&offer(&op, &dev, None, &hex(0xbb, 64), &hs))
            .unwrap(),
        OfferOutcome::Conflict
    );
    drop(w);
    assert_eq!(count(&d.db(), "media_asset"), 1);
    assert_eq!(count(&d.db(), "media_revision"), 1);
    assert_eq!(count(&d.db(), "replica"), 1);
    assert_eq!(
        count(&d.db(), "media_source"),
        0,
        "no folder source for an ingest"
    );
}

/// 02-A3 at the Catalog level: an incomplete operation cannot be staged or committed.
#[test]
fn an_incomplete_operation_is_never_staged_or_committed() {
    let d = Dir::new();
    let mut w = CatalogWriter::open(&d.db()).unwrap();
    let dev = device(&mut w, 1);
    let op = hex(2, 32);
    let hs = chunks(3);
    w.record_ingest_offer(&offer(&op, &dev, None, &hex(0xaa, 64), &hs))
        .unwrap();
    w.mark_chunk_received(&op, 0).unwrap();
    let rec = w.mark_chunk_received(&op, 1).unwrap();
    assert_eq!(rec.missing(), vec![2]);
    assert!(w.stage_ingest(&op, "r", T0).is_err());
    assert!(w.mark_chunk_received(&op, 3).is_err(), "no such chunk");
    // A whole-content mismatch drops every chunk.
    w.mark_chunk_received(&op, 2).unwrap();
    w.reset_ingest_chunks(&op, &hex(0xee, 64)).unwrap();
    let rec = w.ingest_operation(&op).unwrap().unwrap();
    assert_eq!(rec.missing(), vec![0, 1, 2]);
    assert_eq!(rec.state, IngestState::Receiving);
    w.reject_ingest(&op, "test").unwrap();
    assert!(w.mark_chunk_received(&op, 0).is_err());
    drop(w);
    assert_eq!(count(&d.db(), "media_asset"), 0);
    assert_eq!(count(&d.db(), "media_revision"), 0);
    assert_eq!(count(&d.db(), "replica"), 0);
}

#[test]
fn offers_are_validated() {
    let d = Dir::new();
    let mut w = CatalogWriter::open(&d.db()).unwrap();
    let dev = device(&mut w, 1);
    let hs = chunks(3);
    let h1 = hex(1, 64);
    let mut o = offer("x", &dev, None, &h1, &hs);
    assert!(w.record_ingest_offer(&o).is_err(), "malformed op id");
    let op = hex(3, 32);
    o.op_id = &op;
    o.size = 31;
    assert!(w.record_ingest_offer(&o).is_err(), "4 chunks for 31 bytes");
    o.size = 27;
    o.privacy = Privacy::Vault;
    let e = w.record_ingest_offer(&o).unwrap_err();
    assert!(
        e.to_string().contains("before K1"),
        "Vault refused before K1: {e}"
    );
}

#[test]
fn revisions_attach_to_their_hub_asset_and_not_to_a_deleted_one() {
    let d = Dir::new();
    let mut w = CatalogWriter::open(&d.db()).unwrap();
    let dev = device(&mut w, 1);
    let first = ingest(&mut w, &dev, &hex(1, 32), None, &hex(0xa1, 64));
    let second = ingest(
        &mut w,
        &dev,
        &hex(2, 32),
        Some(&first.asset_id),
        &hex(0xa2, 64),
    );
    assert_eq!(second.asset_id, first.asset_id);
    assert_eq!(second.revision_number, 2);

    assert_eq!(
        w.tombstone_asset(&first.asset_id, "local-admin", "cmd-1", T0 + 30)
            .unwrap(),
        2
    );
    assert!(w.is_tombstoned(&first.asset_id).unwrap());
    let hs = chunks(3);
    let op = hex(3, 32);
    w.record_ingest_offer(&offer(
        &op,
        &dev,
        Some(&first.asset_id),
        &hex(0xa3, 64),
        &hs,
    ))
    .unwrap();
    for i in 0..3 {
        w.mark_chunk_received(&op, i).unwrap();
    }
    w.stage_ingest(&op, "r3", T0).unwrap();
    let err = w
        .commit_ingest(&IngestCommit {
            op_id: &op,
            component: NewComponent {
                content_hash: ContentHash::parse(&hex(0xa3, 64)).unwrap(),
                size: 27,
                role: Role::Jpeg,
                original_name: "x".into(),
            },
            captured: None,
            metadata: NewMetadata {
                status: MetadataStatus::FileTimeOnly,
                reason: None,
                extractor: "t".into(),
                duration_ms: None,
                width: None,
                height: None,
            },
            tier: Tier::Standard,
            replica_location: "hub-primary",
            now: T0,
        })
        .unwrap_err();
    assert!(err.to_string().contains("tombstoned"), "{err}");
    assert_eq!(w.list_revisions(&first.asset_id).unwrap().len(), 2);
}

#[test]
fn trash_restore_and_tombstones() {
    let d = Dir::new();
    let mut w = CatalogWriter::open(&d.db()).unwrap();
    let dev = device(&mut w, 1);
    let a = ingest(&mut w, &dev, &hex(1, 32), None, &hex(0xa1, 64)).asset_id;
    w.trash_asset(&a, "admin", T0 + 1).unwrap();
    assert!(w.trash_asset(&a, "admin", T0 + 1).is_err());
    w.restore_asset(&a, "admin", T0 + 2).unwrap();
    assert_eq!(w.tombstone_asset(&a, "admin", "c", T0 + 3).unwrap(), 1);
    assert!(
        w.restore_asset(&a, "admin", T0 + 4).is_err(),
        "no restore after a Tombstone"
    );
    assert!(w.tombstone_asset(&a, "admin", "c2", T0 + 4).is_err());
    let t = w.tombstones().unwrap();
    assert_eq!(t.len(), 1);
    assert_eq!(t[0].authority_epoch, AUTHORITY_EPOCH);
    let kinds: Vec<String> = w
        .changes_after(0, 100)
        .unwrap()
        .into_iter()
        .map(|c| c.kind)
        .collect();
    assert_eq!(
        kinds,
        ["ingested", "trashed", "restored", "trashed", "tombstoned"]
    );
    let rec = w.get_asset(&a).unwrap().unwrap();
    assert_eq!(rec.lifecycle, Lifecycle::Trashed);
}

/// 02-A8 at the Catalog level: Hidden and Vault assets are left out of the change log read by
/// the manifest and out of the asset listing.
#[test]
fn hidden_and_vault_assets_are_absent_from_manifest_changes_and_listings() {
    let d = Dir::new();
    let mut w = CatalogWriter::open(&d.db()).unwrap();
    let dev = device(&mut w, 1);
    let normal = ingest(&mut w, &dev, &hex(1, 32), None, &hex(0xa1, 64)).asset_id;
    let hs = chunks(3);
    let op = hex(2, 32);
    let h2 = hex(0xa2, 64);
    let mut o = offer(&op, &dev, None, &h2, &hs);
    o.privacy = Privacy::Hidden;
    w.record_ingest_offer(&o).unwrap();
    for i in 0..3 {
        w.mark_chunk_received(&op, i).unwrap();
    }
    w.stage_ingest(&op, "r2", T0).unwrap();
    let hidden = commit(&mut w, &op, &hex(0xa2, 64), 27).asset_id;
    assert_eq!(
        w.get_asset(&hidden).unwrap().unwrap().privacy,
        Privacy::Hidden
    );
    let vault = ingest(&mut w, &dev, &hex(3, 32), None, &hex(0xa3, 64)).asset_id;
    w.set_privacy(&vault, Privacy::Vault, "admin", T0 + 5)
        .unwrap();

    let ids: Vec<String> = w
        .changes_after(0, 100)
        .unwrap()
        .into_iter()
        .map(|c| c.asset_id)
        .collect();
    assert!(ids.iter().all(|i| *i == normal), "{ids:?}");
    let (list, left_out) = w.list_assets().unwrap();
    assert_eq!(list.len(), 1);
    assert_eq!(list[0].asset_id, normal);
    assert_eq!(left_out, 2);
    // Back to Normal: visible again, with a change entry.
    w.set_privacy(&hidden, Privacy::Normal, "admin", T0 + 6)
        .unwrap();
    assert!(
        w.changes_after(0, 100)
            .unwrap()
            .iter()
            .any(|c| c.asset_id == hidden && c.kind == "privacy-changed")
    );
}

#[test]
fn checkpoints_offline_periods_and_reconciliation() {
    let d = Dir::new();
    let mut w = CatalogWriter::open(&d.db()).unwrap();
    let dev = device(&mut w, 1);
    assert_eq!(w.offline_period("desktop").unwrap(), 90 * 86400);
    assert_eq!(w.offline_period("phone").unwrap(), 30 * 86400);
    ingest(&mut w, &dev, &hex(1, 32), None, &hex(0xa1, 64));
    assert_eq!(w.head_change().unwrap(), 1);
    assert!(
        w.confirm_checkpoint(&dev, 2, false, T0).is_err(),
        "beyond the log"
    );
    w.confirm_checkpoint(&dev, 1, false, T0 + 50).unwrap();
    let rec = w.device(&dev).unwrap().unwrap();
    assert_eq!((rec.checkpoint_seq, rec.last_sync_at), (1, Some(T0 + 50)));
    w.confirm_checkpoint(&dev, 0, false, T0 + 60).unwrap();
    assert_eq!(
        w.device(&dev).unwrap().unwrap().checkpoint_seq,
        1,
        "never backward"
    );
    w.require_reconcile(&dev, 100 * 86400).unwrap();
    assert!(w.device(&dev).unwrap().unwrap().reconcile_required);
    w.confirm_checkpoint(&dev, 1, false, T0 + 70).unwrap();
    assert!(w.device(&dev).unwrap().unwrap().reconcile_required);
    w.confirm_checkpoint(&dev, 1, true, T0 + 80).unwrap();
    assert!(!w.device(&dev).unwrap().unwrap().reconcile_required);

    w.set_offline_period("phone", 7 * 86400, "local-admin")
        .unwrap();
    assert_eq!(w.offline_period("phone").unwrap(), 7 * 86400);
    assert!(w.set_offline_period("phone", 0, "x").is_err());
    assert!(w.set_offline_period("toaster", 1, "x").is_err());
    let kinds: Vec<String> = w
        .list_audit(0, 1000)
        .unwrap()
        .into_iter()
        .map(|a| a.kind)
        .collect();
    assert!(kinds.contains(&"config.offline-period".to_string()));
    assert!(kinds.contains(&"device.reconcile-required".to_string()));
}

// ---- Device role ------------------------------------------------------------------------------

fn local_asset(w: &mut CatalogWriter, n: u64, revisions: u64) -> String {
    let c = w
        .commit_original(&NewOriginal::new(
            Tier::Standard,
            vec![NewComponent {
                content_hash: ContentHash::parse(&hex(0x100 * n, 64)).unwrap(),
                size: 10,
                role: Role::Jpeg,
                original_name: format!("IMG_{n}.jpg"),
            }],
        ))
        .unwrap();
    for r in 1..revisions {
        w.commit_revision(&NewRevision {
            asset_id: c.asset_id.clone(),
            component: NewComponent {
                content_hash: ContentHash::parse(&hex(0x100 * n + r, 64)).unwrap(),
                size: 11,
                role: Role::Jpeg,
                original_name: format!("IMG_{n}_edit.jpg"),
            },
            captured: None,
            source: NewSource {
                path: format!("/edits/{n}-{r}.jpg"),
                size: 11,
                mtime_ns: 5,
            },
            metadata: NewMetadata {
                status: MetadataStatus::FileTimeOnly,
                reason: None,
                extractor: "t".into(),
                duration_ms: None,
                width: None,
                height: None,
            },
            replica_location: "local-primary".into(),
            run_id: "r".into(),
        })
        .unwrap();
    }
    c.asset_id
}

#[test]
fn device_offers_queue_once_in_order_and_skip_vault() {
    let d = Dir::new();
    let mut w = CatalogWriter::open(&d.db()).unwrap();
    let a = local_asset(&mut w, 1, 2);
    let b = local_asset(&mut w, 2, 1);
    let v = local_asset(&mut w, 3, 1);
    w.set_privacy(&v, Privacy::Vault, "user", T0).unwrap();
    let h = local_asset(&mut w, 4, 1);
    w.set_privacy(&h, Privacy::Hidden, "user", T0).unwrap();
    assert_eq!(w.queue_sync_offers().unwrap(), 4);
    assert_eq!(w.queue_sync_offers().unwrap(), 0, "queued once");
    let p = w.pending_sync_offers().unwrap();
    let order: Vec<(String, u32)> = p
        .iter()
        .map(|o| (o.asset_id.clone(), o.revision_number))
        .collect();
    assert_eq!(
        order,
        vec![
            (a.clone(), 1),
            (a.clone(), 2),
            (b.clone(), 1),
            (h.clone(), 1)
        ]
    );
    assert_eq!(p[3].privacy, Privacy::Hidden);
    let ops: std::collections::HashSet<_> = p.iter().map(|o| o.op_id.clone()).collect();
    assert_eq!(ops.len(), 4, "one stable identifier per revision");
    // The identifier does not change between reads (retries reuse it).
    assert_eq!(w.pending_sync_offers().unwrap()[0].op_id, p[0].op_id);

    // Originals first: once a's Original is committed, its revision knows the Hub asset.
    w.record_sync_staged(&p[0].revision_id, "{\"receipt\":1}")
        .unwrap();
    w.record_sync_committed(&p[0].revision_id, "hubA", "hubA1", "{}")
        .unwrap();
    let p2 = w.pending_sync_offers().unwrap();
    assert_eq!(p2[0].revision_number, 2);
    assert_eq!(p2[0].hub_asset_id.as_deref(), Some("hubA"));
    let s = w.asset_sync_state(&a).unwrap();
    assert_eq!((s.revisions, s.committed, s.pending), (2, 1, 1));
    assert_eq!(s.hub_state.as_deref(), Some("active"));
    // A Vault asset is never offered, even if it was queued before it became Vault.
    w.set_privacy(&b, Privacy::Vault, "user", T0).unwrap();
    assert!(
        w.pending_sync_offers()
            .unwrap()
            .iter()
            .all(|o| o.asset_id != b)
    );
}

#[test]
fn a_tombstone_at_the_hub_becomes_a_conflict_the_user_resolves() {
    let d = Dir::new();
    let mut w = CatalogWriter::open(&d.db()).unwrap();
    let a = local_asset(&mut w, 1, 2);
    w.queue_sync_offers().unwrap();
    let p = w.pending_sync_offers().unwrap();
    w.record_sync_committed(&p[0].revision_id, "hubA", "hubA1", "{}")
        .unwrap();
    let old_ops: Vec<String> = w
        .pending_sync_offers()
        .unwrap()
        .into_iter()
        .map(|o| o.op_id)
        .collect();
    assert!(!w.apply_hub_change("unknown", "tombstoned", 3).unwrap());
    assert!(w.apply_hub_change("hubA", "tombstoned", 4).unwrap());
    assert!(w.pending_sync_offers().unwrap().is_empty());
    let c = w.sync_conflicts().unwrap();
    assert_eq!(c.len(), 1);
    assert_eq!(c[0].asset_id, a);
    assert_eq!(c[0].note, "deleted at the Hub");
    assert!(w.apply_hub_change("hubA", "restored", 5).unwrap());
    assert_eq!(
        w.asset_sync_state(&a).unwrap().hub_state.as_deref(),
        Some("tombstoned"),
        "a Tombstone is final"
    );

    assert_eq!(
        w.resolve_sync_conflict(&a, ConflictChoice::SendAsNew)
            .unwrap(),
        2
    );
    let p = w.pending_sync_offers().unwrap();
    assert_eq!(p.len(), 2, "Original and revision are sent again");
    assert!(
        p.iter()
            .all(|o| o.hub_asset_id.is_none() && !old_ops.contains(&o.op_id))
    );

    w.apply_hub_change("hubA", "tombstoned", 6).unwrap();
    let b = local_asset(&mut w, 2, 1);
    w.queue_sync_offers().unwrap();
    let pb = w.pending_sync_offers().unwrap();
    let rb = pb.iter().find(|o| o.asset_id == b).unwrap();
    w.record_sync_conflict(&rb.revision_id, "deleted at the Hub")
        .unwrap();
    assert_eq!(
        w.resolve_sync_conflict(&b, ConflictChoice::KeepLocal)
            .unwrap(),
        1
    );
    assert!(
        w.pending_sync_offers()
            .unwrap()
            .iter()
            .all(|o| o.asset_id != b)
    );
    assert_eq!(w.asset_sync_state(&b).unwrap().local_only, 1);
    assert!(
        w.resolve_sync_conflict(&b, ConflictChoice::KeepLocal)
            .is_err()
    );
}

#[test]
fn the_schema_enforces_the_sync_rules() {
    let d = Dir::new();
    let mut w = CatalogWriter::open(&d.db()).unwrap();
    let dev = device(&mut w, 1);
    let a = ingest(&mut w, &dev, &hex(1, 32), None, &hex(0xa1, 64)).asset_id;
    w.tombstone_asset(&a, "admin", "c", T0).unwrap();
    let hs = chunks(3);
    w.record_ingest_offer(&offer(&hex(2, 32), &dev, None, &hex(0xa2, 64), &hs))
        .unwrap();
    let l = local_asset(&mut w, 9, 1);
    w.queue_sync_offers().unwrap();
    let rev = w.pending_sync_offers().unwrap()[0].revision_id.clone();
    w.record_sync_committed(&rev, "hubZ", "hubZ1", "{}")
        .unwrap();
    let _ = l;
    drop(w);
    let raw = Connection::open(d.db()).unwrap();
    let op1 = hex(1, 32);
    let op2 = hex(2, 32);
    for sql in [
        format!("UPDATE ingest_operation SET state='Receiving' WHERE op_id='{op1}'"),
        format!("UPDATE ingest_operation SET content_hash='{}' WHERE op_id='{op2}'", hex(5, 64)),
        format!("UPDATE ingest_operation SET state='Committed' WHERE op_id='{op2}'"),
        format!("DELETE FROM ingest_operation WHERE op_id='{op2}'"),
        format!("UPDATE ingest_operation SET receipt_id='x' WHERE op_id='{op1}'"),
        "UPDATE tombstone SET actor='x'".to_string(),
        "DELETE FROM tombstone".to_string(),
        "DELETE FROM sync_change".to_string(),
        "UPDATE sync_change SET kind='trashed'".to_string(),
        "UPDATE device SET checkpoint_seq=-1".to_string(),
        "UPDATE device SET device_class='phone'".to_string(),
        "DELETE FROM offline_period".to_string(),
        format!("UPDATE sync_offer SET state='queued' WHERE revision_id='{rev}'"),
        "DELETE FROM sync_offer".to_string(),
        "INSERT INTO ingest_operation(op_id, device_id, content_hash, size, chunk_size, chunk_hashes, received, original_name, source_mtime_ns, privacy_class, state, offered_at) VALUES ('00000000000000000000000000000009', 'x', '0000000000000000000000000000000000000000000000000000000000000009', 1, 1, '', x'', 'n', 0, 'Vault', 'Receiving', 0)".to_string(),
    ] {
        assert!(raw.execute(&sql, []).is_err(), "must be refused: {sql}");
    }
}

#[test]
fn a_1_3_catalog_is_upgraded_to_1_4_and_keeps_its_devices() {
    let d = Dir::new();
    let mut w = CatalogWriter::open(&d.db()).unwrap();
    let dev = device(&mut w, 1);
    drop(w);
    let raw = Connection::open(d.db()).unwrap();
    raw.execute_batch(
        "DROP TABLE held_receipt; DROP TABLE protection_receipt; DROP TABLE backup_run; DROP TABLE backup_object; DROP TABLE backup_key; DROP TABLE backup_target;
         DROP TABLE hub_asset; DROP TABLE sync_offer; DROP TABLE sync_change; DROP TABLE tombstone;
         DROP TABLE ingest_operation; DROP TABLE offline_period;
         DROP TRIGGER device_class_fixed; DROP TRIGGER device_checkpoint_forward;
         ALTER TABLE device DROP COLUMN reconcile_required;
         ALTER TABLE device DROP COLUMN last_sync_at;
         ALTER TABLE device DROP COLUMN checkpoint_seq;
         ALTER TABLE device DROP COLUMN device_class;
         UPDATE meta SET v='1.3' WHERE k='schema_version';",
    )
    .unwrap();
    drop(raw);
    let w = CatalogWriter::open(&d.db()).unwrap();
    assert_eq!(w.schema_version().unwrap().to_string(), "1.5");
    let rec = w.device(&dev).unwrap().unwrap();
    assert_eq!(rec.device_class, "desktop");
    assert_eq!(rec.checkpoint_seq, 0);
    assert_eq!(rec.state, DeviceState::Active);
}
