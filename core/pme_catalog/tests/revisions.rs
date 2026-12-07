//! Revision creation in the Catalog (task 26.B, decisions V1 to V5 and V8).

use pme_catalog::*;
use rusqlite::Connection;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};

static N: AtomicU32 = AtomicU32::new(0);

struct Dir(PathBuf);
impl Dir {
    fn new() -> Dir {
        let p = std::env::temp_dir().join(format!(
            "pme rev {}-{}",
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

fn h(n: u64) -> ContentHash {
    ContentHash::parse(&format!("{n:064x}")).unwrap()
}

fn comp(n: u64, name: &str) -> NewComponent {
    NewComponent {
        content_hash: h(n),
        size: 1000 + n,
        role: Role::Jpeg,
        original_name: name.to_string(),
    }
}

fn meta() -> NewMetadata {
    NewMetadata {
        status: MetadataStatus::FileTimeOnly,
        reason: None,
        extractor: "file-time".into(),
        duration_ms: None,
        width: None,
        height: None,
    }
}

fn original(w: &mut CatalogWriter, n: u64) -> Committed {
    let mut o = NewOriginal::new(Tier::Standard, vec![comp(n, "IMG.jpg")]);
    o.captured = Some(("2020-01-01T00:00:00Z".into(), TimeSource::FileTime));
    w.commit_import(&ImportCommit {
        original: o,
        source: NewSource {
            path: format!("/photos/{n}.jpg"),
            size: 1000 + n,
            mtime_ns: 1,
        },
        metadata: meta(),
        replica_location: "local-primary".into(),
        run_id: "t".into(),
    })
    .unwrap()
}

fn revision(asset_id: &str, n: u64) -> NewRevision {
    NewRevision {
        asset_id: asset_id.to_string(),
        component: comp(n, &format!("IMG-edit-{n}.jpg")),
        captured: None,
        source: NewSource {
            path: format!("/edits/{n}.jpg"),
            size: 1000 + n,
            mtime_ns: 2,
        },
        metadata: meta(),
        replica_location: "local-primary".into(),
        run_id: "t".into(),
    }
}

fn raw(p: &Path) -> Connection {
    Connection::open(p).unwrap()
}

fn count(c: &Connection, t: &str) -> i64 {
    c.query_row(&format!("SELECT COUNT(*) FROM {t}"), [], |r| r.get(0))
        .unwrap()
}

#[test]
fn revisions_are_added_in_order_and_the_original_is_untouched() {
    let d = Dir::new();
    let mut w = CatalogWriter::open(&d.db()).unwrap();
    let o = original(&mut w, 1);
    let before = w.get_asset(&o.asset_id).unwrap().unwrap();
    let r2 = w.commit_revision(&revision(&o.asset_id, 2)).unwrap();
    let r3 = w.commit_revision(&revision(&o.asset_id, 3)).unwrap();
    assert_eq!((r2.revision_number, r3.revision_number), (2, 3));
    assert_eq!(
        w.get_asset(&o.asset_id).unwrap().unwrap(),
        before,
        "the Original changed"
    );
    let all = w.list_revisions(&o.asset_id).unwrap();
    assert_eq!(all.len(), 3);
    assert!(all[0].is_original && !all[1].is_original && !all[2].is_original);
    assert_eq!(all[0].revision_id, o.revision_id);
    assert_eq!(all[0].content_hash, h(1));
    assert_eq!(all[2].content_hash, h(3));
    assert_eq!(all[1].provenance, Provenance::EditedOrExportedSource);
    assert_eq!(all[0].captured.as_ref().unwrap().0, "2020-01-01T00:00:00Z");
    assert_eq!(all[2].captured, None);
    // Each revision has its object, source, metadata and a HEALTHY Replica; one audit event each.
    assert_eq!(
        w.replica_state(&h(3), "local-primary").unwrap(),
        Some(ReplicaState::Healthy)
    );
    assert!(w.get_metadata(&r3.revision_id).unwrap().is_some());
    assert!(
        w.find_source_by_hash("/edits/3.jpg", &h(3))
            .unwrap()
            .is_some()
    );
    let kinds: Vec<String> = w
        .list_audit(0, 50)
        .unwrap()
        .into_iter()
        .map(|e| e.kind)
        .collect();
    assert_eq!(
        kinds.iter().filter(|k| *k == "revision.committed").count(),
        2
    );
    assert_eq!(
        w.count_assets().unwrap(),
        1,
        "a revision is not a new asset"
    );
    assert!(w.verify_integrity().unwrap().is_empty());
    assert!(w.verify_audit_chain().unwrap().1.is_empty());
}

#[test]
fn invalid_revisions_are_refused_and_change_nothing() {
    let d = Dir::new();
    let mut w = CatalogWriter::open(&d.db()).unwrap();
    let o = original(&mut w, 1);
    let c = raw(&d.db());
    let tables = [
        "stored_object",
        "media_revision",
        "media_component",
        "media_source",
        "revision_metadata",
        "audit_event",
    ];
    let snap = |c: &Connection| tables.map(|t| count(c, t));
    let before = snap(&c);
    assert!(matches!(
        w.commit_revision(&revision("no-such-asset", 2)),
        Err(Error::NotFound)
    ));
    let same = revision(&o.asset_id, 1);
    assert!(
        matches!(w.commit_revision(&same), Err(Error::Invalid(_))),
        "same bytes as current"
    );
    let mut empty_loc = revision(&o.asset_id, 2);
    empty_loc.replica_location.clear();
    assert!(matches!(
        w.commit_revision(&empty_loc),
        Err(Error::Invalid(_))
    ));
    assert_eq!(snap(&c), before, "a refused revision left rows behind");
    // An inactive asset accepts no revision.
    c.execute("UPDATE media_asset SET lifecycle_state='Trashed'", [])
        .unwrap();
    assert!(matches!(
        w.commit_revision(&revision(&o.asset_id, 2)),
        Err(Error::Invalid(_))
    ));
    assert_eq!(snap(&c), before);
}

#[test]
fn going_back_to_an_older_version_is_a_new_revision() {
    let d = Dir::new();
    let mut w = CatalogWriter::open(&d.db()).unwrap();
    let o = original(&mut w, 1);
    w.commit_revision(&revision(&o.asset_id, 2)).unwrap();
    // The Original's bytes again, from another path: accepted as revision 3.
    let mut back = revision(&o.asset_id, 1);
    back.source.path = "/edits/back-to-original.jpg".into();
    let r = w.commit_revision(&back).unwrap();
    assert_eq!(r.revision_number, 3);
    assert_eq!(
        w.count_stored_objects().unwrap(),
        2,
        "equal bytes share one object"
    );
    // A size that contradicts the stored object is refused.
    let mut wrong = revision(&o.asset_id, 2);
    wrong.component.size = 7;
    wrong.source.path = "/edits/x.jpg".into();
    assert!(matches!(
        w.commit_revision(&wrong),
        Err(Error::SizeConflict { .. })
    ));
}

/// T-TX1 for revisions: a fault at the last step (the audit event) leaves nothing behind.
#[test]
fn a_fault_at_the_last_step_rolls_back_the_revision() {
    let d = Dir::new();
    let mut w = CatalogWriter::open(&d.db()).unwrap();
    let o = original(&mut w, 1);
    let c = raw(&d.db());
    let tables = [
        "stored_object",
        "media_revision",
        "media_component",
        "media_source",
        "revision_metadata",
        "replica",
        "audit_event",
    ];
    let before = tables.map(|t| count(&c, t));
    c.execute_batch(
        "CREATE TRIGGER inject BEFORE INSERT ON audit_event WHEN NEW.kind = 'revision.committed'
         BEGIN SELECT RAISE(ABORT, 'injected fault'); END;",
    )
    .unwrap();
    let Err(e) = w.commit_revision(&revision(&o.asset_id, 2)) else {
        panic!("must fail")
    };
    assert!(e.to_string().contains("injected fault"), "{e}");
    assert_eq!(tables.map(|t| count(&c, t)), before);
    c.execute_batch("DROP TRIGGER inject;").unwrap();
    assert_eq!(
        w.commit_revision(&revision(&o.asset_id, 2))
            .unwrap()
            .revision_number,
        2
    );
}

#[test]
fn revisions_cannot_be_changed_or_removed_through_sql() {
    let d = Dir::new();
    let mut w = CatalogWriter::open(&d.db()).unwrap();
    let o = original(&mut w, 1);
    let r = w.commit_revision(&revision(&o.asset_id, 2)).unwrap();
    let c = raw(&d.db());
    for sql in [
        format!(
            "DELETE FROM media_revision WHERE revision_id='{}'",
            r.revision_id
        ),
        format!(
            "UPDATE media_revision SET revision_number=9 WHERE revision_id='{}'",
            r.revision_id
        ),
        format!(
            "UPDATE media_component SET content_hash='{}' WHERE revision_id='{}'",
            h(9).as_str(),
            r.revision_id
        ),
        // A second revision 2, and a second Original.
        format!(
            "INSERT INTO media_revision(asset_id, revision_number, is_original, provenance_status) VALUES ('{}', 2, 0, 'unknown')",
            o.asset_id
        ),
        format!(
            "INSERT INTO media_revision(asset_id, revision_number, is_original, provenance_status) VALUES ('{}', 4, 1, 'unknown')",
            o.asset_id
        ),
    ] {
        assert!(c.execute(&sql, []).is_err(), "accepted: {sql}");
    }
    assert_eq!(w.list_revisions(&o.asset_id).unwrap().len(), 2);
}
