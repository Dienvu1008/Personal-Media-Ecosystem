//! Schema 1.1 tests (task 25.H): migration, commit gate, audit chain, sources and metadata.

use pme_catalog::*;
use rusqlite::Connection;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};

static N: AtomicU32 = AtomicU32::new(0);

struct Dir(PathBuf);
impl Dir {
    fn new() -> Dir {
        let p = std::env::temp_dir().join(format!(
            "pme import tên {}-{}",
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

fn raw(path: &Path) -> Connection {
    let c = Connection::open(path).unwrap();
    c.pragma_update(None, "foreign_keys", true).unwrap();
    c
}

fn count(c: &Connection, table: &str) -> i64 {
    c.query_row(&format!("SELECT COUNT(*) FROM {table}"), [], |r| r.get(0))
        .unwrap()
}

fn commit(n: u64, path: &str) -> ImportCommit {
    ImportCommit {
        original: NewOriginal::new(
            Tier::Standard,
            vec![NewComponent {
                content_hash: h(n),
                size: 1000 + n,
                role: Role::Jpeg,
                original_name: path.rsplit(['\\', '/']).next().unwrap().to_string(),
            }],
        ),
        source: NewSource {
            path: path.to_string(),
            size: 1000 + n,
            mtime_ns: 1_700_000_000_000_000_000 + n as i64,
        },
        metadata: NewMetadata {
            status: MetadataStatus::FileTimeOnly,
            reason: None,
            extractor: "file-time".into(),
            duration_ms: None,
            width: None,
            height: None,
        },
        replica_location: "local-primary".into(),
        run_id: "run-1".into(),
    }
}

const TABLES_1_1: [&str; 3] = ["media_source", "audit_event", "revision_metadata"];

fn has_table(c: &Connection, name: &str) -> bool {
    c.query_row(
        "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type='table' AND name=?1)",
        [name],
        |r| r.get(0),
    )
    .unwrap()
}

/// A catalog created by software that only knew schema 1.0.
fn make_1_0(path: &Path) {
    let c = Connection::open(path).unwrap();
    c.pragma_update(None, "journal_mode", "WAL").unwrap();
    c.execute_batch(include_str!("../migrations/0001_schema_1_0.sql"))
        .unwrap();
    c.execute("INSERT INTO meta(k,v) VALUES ('schema_version','1.0')", [])
        .unwrap();
    c.execute_batch(
        "INSERT INTO stored_object(content_hash,size) VALUES (printf('%064x',7), 107);
         INSERT INTO media_asset(asset_id,lifecycle_state,protection_tier) VALUES ('old-asset','Active','Standard');
         INSERT INTO media_revision(revision_id,asset_id,revision_number,is_original,provenance_status)
             VALUES ('old-rev','old-asset',1,1,'unknown');
         INSERT INTO media_component(revision_id,component_id,role,content_hash,original_name)
             VALUES ('old-rev',1,'jpeg',printf('%064x',7),'old.jpg');",
    )
    .unwrap();
}

#[test]
fn a_1_0_catalog_is_upgraded_in_place_without_losing_data() {
    let d = Dir::new();
    make_1_0(&d.db());
    // A reader cannot migrate and says so.
    assert!(matches!(
        CatalogReader::open(&d.db()),
        Err(Error::NeedsMigration { .. })
    ));
    let w = CatalogWriter::open(&d.db()).unwrap();
    assert_eq!(w.schema_version().unwrap(), SCHEMA_VERSION);
    let old = w
        .get_asset("old-asset")
        .unwrap()
        .expect("old asset survives");
    assert_eq!(old.components[0].2, "old.jpg");
    assert_eq!(w.count_assets().unwrap(), 1);
    drop(w);
    let r = raw(&d.db());
    for t in TABLES_1_1 {
        assert!(has_table(&r, t), "{t} missing after upgrade");
    }
    let v: String = r
        .query_row("SELECT v FROM meta WHERE k='schema_version'", [], |x| {
            x.get(0)
        })
        .unwrap();
    assert_eq!(v, SCHEMA_VERSION.to_string());
    drop(r);
    // A reader now works, and reopening the writer changes nothing.
    assert!(CatalogReader::open(&d.db()).is_ok());
    assert!(CatalogWriter::open(&d.db()).is_ok());
}

#[test]
fn a_failed_upgrade_leaves_the_1_0_catalog_untouched() {
    let d = Dir::new();
    make_1_0(&d.db());
    // A table the 1.1 migration wants to create already exists, so the upgrade must fail.
    raw(&d.db())
        .execute_batch("CREATE TABLE audit_event(x TEXT);")
        .unwrap();
    assert!(CatalogWriter::open(&d.db()).is_err());
    let r = raw(&d.db());
    let v: String = r
        .query_row("SELECT v FROM meta WHERE k='schema_version'", [], |x| {
            x.get(0)
        })
        .unwrap();
    assert_eq!(v, "1.0", "version changed by a failed upgrade");
    assert!(
        !has_table(&r, "media_source"),
        "partial migration left a table behind"
    );
    assert!(!has_table(&r, "revision_metadata"));
    assert_eq!(count(&r, "media_asset"), 1);
}

#[test]
fn commit_import_writes_everything_in_one_transaction() {
    let d = Dir::new();
    let mut w = CatalogWriter::open(&d.db()).unwrap();
    let mut c = commit(1, "D:\\Photos\\Trip\\IMG_0001.JPG");
    c.original.captured = Some(("2021-06-01T10:00:00Z".into(), TimeSource::FileTime));
    c.metadata = NewMetadata {
        status: MetadataStatus::Extracted,
        reason: None,
        extractor: "b1-mp4/0.1".into(),
        duration_ms: Some(5000),
        width: Some(1920),
        height: Some(1080),
    };
    let done = w.commit_import(&c).unwrap();

    let a = w.get_asset(&done.asset_id).unwrap().unwrap();
    assert_eq!(a.tier, Tier::Standard);
    assert_eq!(a.components.len(), 1);
    let m = w.get_metadata(&done.revision_id).unwrap().unwrap();
    assert_eq!(
        (m.status, m.duration_ms, m.width),
        (MetadataStatus::Extracted, Some(5000), Some(1920))
    );
    assert_eq!(
        w.replica_state(&h(1), "local-primary").unwrap(),
        Some(ReplicaState::Healthy)
    );
    let r = raw(&d.db());
    let verified: Option<String> = r
        .query_row("SELECT last_verified_at FROM replica", [], |x| x.get(0))
        .unwrap();
    assert!(verified.is_some(), "HEALTHY without a verification time");
    for t in [
        "stored_object",
        "media_asset",
        "media_revision",
        "media_component",
        "media_source",
        "revision_metadata",
        "replica",
        "audit_event",
    ] {
        assert_eq!(count(&r, t), 1, "{t}");
    }
    let events = w.list_audit(0, 10).unwrap();
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].kind, "import.asset-committed");
    assert_eq!(events[0].subject, done.asset_id);
    assert!(
        events[0].detail.contains("IMG_0001.JPG"),
        "{}",
        events[0].detail
    );
    // Both re-import shortcuts find it. On Windows the path comparison ignores case; elsewhere a
    // path in another case is another file.
    let other_case = w
        .find_unchanged_source(
            "d:\\photos\\trip\\img_0001.jpg",
            1001,
            1_700_000_000_000_000_001,
        )
        .unwrap();
    if cfg!(windows) {
        assert_eq!(other_case.unwrap().asset_id, done.asset_id);
    } else {
        assert!(other_case.is_none());
    }
    let same = w
        .find_unchanged_source(
            "D:\\Photos\\Trip\\IMG_0001.JPG",
            1001,
            1_700_000_000_000_000_001,
        )
        .unwrap();
    assert_eq!(same.unwrap().asset_id, done.asset_id);
    assert!(
        w.find_unchanged_source("D:\\Photos\\Trip\\IMG_0001.JPG", 1001, 5)
            .unwrap()
            .is_none()
    );
    assert!(
        w.find_source_by_hash("D:\\Photos\\Trip\\IMG_0001.JPG", &h(1))
            .unwrap()
            .is_some()
    );
    assert!(
        w.find_source_by_hash("D:\\Photos\\Trip\\IMG_0001.JPG", &h(2))
            .unwrap()
            .is_none()
    );
    assert!(w.verify_integrity().unwrap().is_empty());
    let (summary, problems) = w.verify_audit_chain().unwrap();
    assert!(problems.is_empty() && summary.events == 1);
}

/// T-TX1 / T-CR3: a fault at the last step (the audit event) leaves nothing in any table.
#[test]
fn a_fault_at_the_last_step_rolls_back_every_table() {
    let d = Dir::new();
    let mut w = CatalogWriter::open(&d.db()).unwrap();
    let r = raw(&d.db());
    r.execute_batch(
        "CREATE TRIGGER inject_fault BEFORE INSERT ON audit_event
         WHEN NEW.kind = 'import.asset-committed'
         BEGIN SELECT RAISE(ABORT, 'injected fault'); END;",
    )
    .unwrap();
    let Err(err) = w.commit_import(&commit(1, "D:\\a.jpg")) else {
        panic!("must fail")
    };
    assert!(err.to_string().contains("injected fault"), "{err}");
    for t in [
        "stored_object",
        "media_asset",
        "media_revision",
        "media_component",
        "media_source",
        "revision_metadata",
        "replica",
        "audit_event",
    ] {
        assert_eq!(count(&r, t), 0, "{t} kept rows after a failed commit");
    }
    r.execute_batch("DROP TRIGGER inject_fault;").unwrap();
    w.commit_import(&commit(1, "D:\\a.jpg")).unwrap();
    assert_eq!(count(&r, "media_asset"), 1);
}

/// INV-012: equal bytes at two paths are two assets sharing one object and one Replica.
#[test]
fn equal_bytes_at_different_paths_make_two_assets_and_one_replica() {
    let d = Dir::new();
    let mut w = CatalogWriter::open(&d.db()).unwrap();
    let a = w.commit_import(&commit(5, "D:\\one\\a.jpg")).unwrap();
    let r = raw(&d.db());
    let first_time: String = r
        .query_row("SELECT last_verified_at FROM replica", [], |x| x.get(0))
        .unwrap();
    std::thread::sleep(std::time::Duration::from_millis(20));
    let b = w.commit_import(&commit(5, "D:\\two\\b.jpg")).unwrap();
    assert_ne!(a.asset_id, b.asset_id);
    assert_eq!(count(&r, "media_asset"), 2);
    assert_eq!(count(&r, "stored_object"), 1);
    assert_eq!(count(&r, "replica"), 1);
    let again: String = r
        .query_row("SELECT last_verified_at FROM replica", [], |x| x.get(0))
        .unwrap();
    assert_eq!(
        first_time, again,
        "an existing HEALTHY replica must not be re-stamped"
    );
    // The same path and hash twice is refused by the schema (backstop for idempotent import).
    assert!(w.commit_import(&commit(5, "D:\\one\\a.jpg")).is_err());
    if cfg!(windows) {
        assert!(w.commit_import(&commit(5, "D:\\ONE\\A.JPG")).is_err());
    }
    assert_eq!(
        count(&r, "media_asset"),
        2,
        "a refused commit left an asset behind"
    );
    assert_eq!(count(&r, "audit_event"), 2);
}

#[test]
fn replicas_in_trouble_are_not_masked_by_a_later_import() {
    let d = Dir::new();
    let mut w = CatalogWriter::open(&d.db()).unwrap();
    w.commit_import(&commit(6, "D:\\a.jpg")).unwrap();
    w.transition_replica(&h(6), "local-primary", ReplicaState::Suspect, None)
        .unwrap();
    w.commit_import(&commit(6, "D:\\b.jpg")).unwrap();
    assert_eq!(
        w.replica_state(&h(6), "local-primary").unwrap(),
        Some(ReplicaState::Suspect),
        "an import must not turn a SUSPECT replica healthy"
    );
}

#[test]
fn commit_import_rejects_what_phase_01_does_not_support() {
    let d = Dir::new();
    let mut w = CatalogWriter::open(&d.db()).unwrap();
    let mut two = commit(1, "D:\\a.jpg");
    two.original
        .components
        .push(two.original.components[0].clone());
    assert!(matches!(w.commit_import(&two), Err(Error::Invalid(_))));
    let mut none = commit(1, "D:\\a.jpg");
    none.replica_location.clear();
    assert!(matches!(w.commit_import(&none), Err(Error::Invalid(_))));
    assert_eq!(w.count_assets().unwrap(), 0);
}

/// T-AU1: the audit log has no edit or delete path, and out-of-band edits are detected.
#[test]
fn audit_log_is_append_only_and_tampering_is_detected() {
    let d = Dir::new();
    let mut w = CatalogWriter::open(&d.db()).unwrap();
    assert_eq!(w.verify_audit_chain().unwrap().0.events, 0);
    for i in 0..6 {
        w.append_audit(
            "test.event",
            &format!("subject-{i}"),
            &format!("{{\"i\":{i}}}"),
        )
        .unwrap();
    }
    let (s, p) = w.verify_audit_chain().unwrap();
    assert!(p.is_empty() && s.events == 6, "{p:?}");
    let head = s.head_hash;

    // Through SQL, update and delete are refused while the triggers exist.
    let r = raw(&d.db());
    assert!(
        r.execute("UPDATE audit_event SET detail='x' WHERE seq=3", [])
            .is_err()
    );
    assert!(
        r.execute("DELETE FROM audit_event WHERE seq=3", [])
            .is_err()
    );
    assert!(r.execute("DELETE FROM audit_event", []).is_err());
    assert_eq!(w.verify_audit_chain().unwrap().0.head_hash, head);

    // An attacker who drops the triggers is caught by the chain.
    r.execute_batch("DROP TRIGGER audit_event_no_update; DROP TRIGGER audit_event_no_delete;")
        .unwrap();
    r.execute("UPDATE audit_event SET detail='{\"i\":99}' WHERE seq=3", [])
        .unwrap();
    let (_, p) = w.verify_audit_chain().unwrap();
    assert!(p.contains(&AuditProblem::BadHash { seq: 3 }), "{p:?}");

    r.execute("UPDATE audit_event SET detail='{\"i\":2}' WHERE seq=3", [])
        .unwrap();
    assert!(
        w.verify_audit_chain().unwrap().1.is_empty(),
        "restoring the text restores the chain"
    );

    r.execute("DELETE FROM audit_event WHERE seq=4", [])
        .unwrap();
    let (_, p) = w.verify_audit_chain().unwrap();
    assert!(
        p.iter().any(|x| matches!(
            x,
            AuditProblem::SequenceGap {
                expected: 4,
                found: 5
            }
        )),
        "{p:?}"
    );
    assert!(p.contains(&AuditProblem::BrokenLink { seq: 5 }), "{p:?}");
}

#[test]
fn audit_details_are_escaped_as_json() {
    assert_eq!(json_string("a\"b\\c\nd\u{1}"), "\"a\\\"b\\\\c\\nd\\u0001\"");
    assert_eq!(json_string("tên ảnh"), "\"tên ảnh\"");
}

#[test]
fn sources_are_append_only_and_metadata_can_be_refreshed_but_not_deleted() {
    let d = Dir::new();
    let mut w = CatalogWriter::open(&d.db()).unwrap();
    let done = w.commit_import(&commit(1, "D:\\a.jpg")).unwrap();
    let r = raw(&d.db());
    assert!(
        r.execute("UPDATE media_source SET source_path='D:\\elsewhere'", [])
            .is_err()
    );
    assert!(r.execute("DELETE FROM media_source", []).is_err());
    assert!(r.execute("DELETE FROM revision_metadata", []).is_err());
    assert!(r.execute("INSERT INTO media_source(revision_id,component_id,source_kind,source_path,source_key,content_hash,source_size,source_mtime_ns) VALUES (?1,1,'cloud','x','x',printf('%064x',1),1,1)", [&done.revision_id]).is_err(), "unknown source kind accepted");
    w.update_metadata(
        &done.revision_id,
        &NewMetadata {
            status: MetadataStatus::Extracted,
            reason: None,
            extractor: "b1-mp4/0.2".into(),
            duration_ms: Some(1),
            width: Some(2),
            height: Some(3),
        },
    )
    .unwrap();
    let m = w.get_metadata(&done.revision_id).unwrap().unwrap();
    assert_eq!(
        (m.extractor.as_str(), m.duration_ms),
        ("b1-mp4/0.2", Some(1))
    );
    assert!(matches!(
        w.update_metadata("nope", &commit(1, "x").metadata),
        Err(Error::NotFound)
    ));
    // The Original and its component are untouched by a metadata refresh.
    assert_eq!(
        w.get_asset(&done.asset_id).unwrap().unwrap().components[0].0,
        h(1)
    );
    assert_eq!(
        w.list_audit(0, 10)
            .unwrap()
            .iter()
            .filter(|e| e.kind == "metadata.updated")
            .count(),
        1
    );
}

#[test]
fn stored_objects_can_be_listed_for_reconciliation() {
    let d = Dir::new();
    let mut w = CatalogWriter::open(&d.db()).unwrap();
    for n in [3u64, 1, 2] {
        w.commit_import(&commit(n, &format!("D:\\{n}.jpg")))
            .unwrap();
    }
    assert_eq!(w.list_stored_objects().unwrap(), vec![h(1), h(2), h(3)]);
}
