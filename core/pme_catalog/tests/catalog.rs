//! Catalog core tests (task 25.F). Test IDs refer to phase-01-design.md section 6.

use pme_catalog::*;
use rusqlite::Connection;
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};

static N: AtomicU32 = AtomicU32::new(0);

/// A scratch directory with spaces and non-ASCII characters in its name (Windows paths).
struct Dir(PathBuf);
impl Dir {
    fn new() -> Dir {
        let p = std::env::temp_dir().join(format!(
            "pme catalog tÃªn-áº£nh {}-{}",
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

fn comp(n: u64, size: u64, name: &str) -> NewComponent {
    NewComponent {
        content_hash: h(n),
        size,
        role: Role::Still,
        original_name: name.to_string(),
    }
}

fn one(n: u64, name: &str) -> NewOriginal {
    NewOriginal::new(Tier::Standard, vec![comp(n, 100 + n, name)])
}

fn raw(path: &Path) -> Connection {
    let c = Connection::open(path).unwrap();
    c.pragma_update(None, "foreign_keys", true).unwrap();
    c
}

fn rows(c: &Connection, table: &str) -> i64 {
    c.query_row(&format!("SELECT COUNT(*) FROM {table}"), [], |r| r.get(0))
        .unwrap()
}

#[test]
fn schema_version_is_defined_once_and_stored() {
    assert_eq!(SCHEMA_VERSION.to_string(), "1.1");
    let d = Dir::new();
    let w = CatalogWriter::open(&d.db()).unwrap();
    assert_eq!(w.schema_version().unwrap(), SCHEMA_VERSION);
    let stored: String = raw(&d.db())
        .query_row("SELECT v FROM meta WHERE k='schema_version'", [], |r| {
            r.get(0)
        })
        .unwrap();
    assert_eq!(stored, SCHEMA_VERSION.to_string());
    drop(w);
    // Reopening an existing catalog works and keeps the version.
    let w = CatalogWriter::open(&d.db()).unwrap();
    assert_eq!(w.schema_version().unwrap(), SCHEMA_VERSION);
}

#[test]
fn foreign_and_newer_files_are_refused_and_left_untouched() {
    let d = Dir::new();
    // A database that is not a catalog.
    let other = d.0.join("other.db");
    {
        let c = Connection::open(&other).unwrap();
        c.execute_batch("CREATE TABLE notes(x TEXT); INSERT INTO notes VALUES('keep me');")
            .unwrap();
    }
    let before = std::fs::read(&other).unwrap();
    assert!(matches!(
        CatalogWriter::open(&other),
        Err(Error::NotACatalog)
    ));
    assert!(matches!(
        CatalogReader::open(&other),
        Err(Error::NotACatalog)
    ));
    assert_eq!(
        std::fs::read(&other).unwrap(),
        before,
        "foreign database was modified"
    );

    // A file that is not a database at all.
    let junk = d.0.join("junk.db");
    std::fs::write(
        &junk,
        b"this is plain text, not sqlite, and must stay as it is",
    )
    .unwrap();
    let before = std::fs::read(&junk).unwrap();
    assert!(matches!(
        CatalogWriter::open(&junk),
        Err(Error::NotACatalog)
    ));
    assert_eq!(std::fs::read(&junk).unwrap(), before);

    // A catalog from a newer MAJOR or MINOR version.
    for newer in ["2.0", "1.2", "garbage"] {
        let p = d.0.join(format!("v{newer}.db"));
        drop(CatalogWriter::open(&p).unwrap());
        raw(&p)
            .execute("UPDATE meta SET v=?1 WHERE k='schema_version'", [newer])
            .unwrap();
        let Err(err) = CatalogWriter::open(&p) else {
            panic!("must refuse {newer}")
        };
        assert!(
            matches!(err, Error::UnsupportedSchema { .. }),
            "{newer}: {err}"
        );
        assert!(matches!(
            CatalogReader::open(&p),
            Err(Error::UnsupportedSchema { .. })
        ));
    }
}

/// T-ID1 (INV-012): equal checksums alone never merge assets.
#[test]
fn equal_hashes_give_one_object_and_separate_assets() {
    let d = Dir::new();
    let mut w = CatalogWriter::open(&d.db()).unwrap();
    let mut seed = 0x2545F4914F6CDD1Du64;
    let mut next = || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed
    };
    let mut ids = HashSet::new();
    let mut hashes = HashSet::new();
    let mut files = 0u64;
    for round in 0..40u64 {
        let copies = 1 + next() % 6; // N-tuples of identical bytes
        let hash_no = round % 9 + 1; // many rounds reuse the same bytes
        for _ in 0..copies {
            let name = format!("IMG_{:08x}.jpg", next() as u32);
            let c = w.commit_original(&one(hash_no, &name)).unwrap();
            assert!(ids.insert(c.asset_id), "asset id reused");
            hashes.insert(hash_no);
            files += 1;
        }
    }
    assert_eq!(w.count_assets().unwrap(), files);
    assert_eq!(w.count_stored_objects().unwrap(), hashes.len() as u64);
    assert!(w.verify_integrity().unwrap().is_empty());
}

/// T-ID2: identity is stable across restart.
#[test]
fn identity_survives_restart() {
    let d = Dir::new();
    let mut committed = Vec::new();
    {
        let mut w = CatalogWriter::open(&d.db()).unwrap();
        for i in 0..20u64 {
            let mut o = one(i % 5, &format!("f{i}.jpg"));
            o.tier = Tier::ALL[(i % 3) as usize];
            o.captured = Some(("2021-01-01T00:00:00Z".into(), TimeSource::Container));
            let c = w.commit_original(&o).unwrap();
            let rec = w.get_asset(&c.asset_id).unwrap().unwrap();
            committed.push((c, rec));
        }
    }
    let r = CatalogReader::open(&d.db()).unwrap();
    assert_eq!(r.count_assets().unwrap(), 20);
    for (c, before) in &committed {
        let after = r.get_asset(&c.asset_id).unwrap().unwrap();
        assert_eq!(&after, before);
        assert_eq!(after.original_revision_id, c.revision_id);
    }
}

/// T-TX1 (INV-016): a failure part-way through leaves no rows, including no asset without a tier.
#[test]
fn failed_commit_leaves_nothing_behind() {
    let d = Dir::new();
    let mut w = CatalogWriter::open(&d.db()).unwrap();
    let r = raw(&d.db());

    // Rejected before any write.
    let bad = NewOriginal::new(Tier::Important, vec![comp(1, 10, "a"), comp(1, 11, "b")]);
    assert!(matches!(
        w.commit_original(&bad),
        Err(Error::SizeConflict { .. })
    ));
    assert!(matches!(
        w.commit_original(&NewOriginal::new(Tier::Standard, vec![])),
        Err(Error::EmptyComponents)
    ));

    // Fault injected inside the transaction, after the object, asset and revision rows exist.
    r.execute_batch(
        "CREATE TRIGGER inject_fault BEFORE INSERT ON media_component WHEN NEW.original_name='boom'
         BEGIN SELECT RAISE(ABORT, 'injected fault'); END;",
    )
    .unwrap();
    let faulty = NewOriginal::new(
        Tier::Critical,
        vec![comp(2, 20, "fine"), comp(3, 30, "boom")],
    );
    let Err(err) = w.commit_original(&faulty) else {
        panic!("must fail")
    };
    assert!(err.to_string().contains("injected fault"), "{err}");
    for t in [
        "stored_object",
        "media_asset",
        "media_revision",
        "media_component",
    ] {
        assert_eq!(rows(&r, t), 0, "{t} kept rows after a failed commit");
    }
    assert_eq!(
        r.query_row(
            "SELECT COUNT(*) FROM media_asset WHERE protection_tier IS NULL",
            [],
            |x| x.get::<_, i64>(0)
        )
        .unwrap(),
        0
    );
    // The writer is still usable and the next commit works.
    r.execute_batch("DROP TRIGGER inject_fault;").unwrap();
    w.commit_original(&faulty).unwrap();
    assert_eq!(w.count_assets().unwrap(), 1);
    assert!(w.verify_integrity().unwrap().is_empty());
}

#[test]
fn every_vocabulary_value_round_trips_and_unknown_values_are_rejected() {
    let d = Dir::new();
    let mut w = CatalogWriter::open(&d.db()).unwrap();
    let mut n = 0;
    for &tier in Tier::ALL {
        for &privacy in Privacy::ALL {
            for &lifecycle in Lifecycle::ALL {
                for &provenance in Provenance::ALL {
                    n += 1;
                    let role = Role::ALL[n % Role::ALL.len()];
                    let src = TimeSource::ALL[n % TimeSource::ALL.len()];
                    let mut o = one(n as u64, "x.bin");
                    o.components[0].role = role;
                    o.tier = tier;
                    o.privacy = privacy;
                    o.lifecycle = lifecycle;
                    o.provenance = provenance;
                    o.captured = Some(("2020-05-05T10:00:00Z".into(), src));
                    let c = w.commit_original(&o).unwrap();
                    let a = w.get_asset(&c.asset_id).unwrap().unwrap();
                    assert_eq!(
                        (a.tier, a.privacy, a.lifecycle, a.provenance),
                        (tier, privacy, lifecycle, provenance)
                    );
                    assert_eq!(a.components[0].1, role);
                    assert_eq!(a.captured.unwrap().1, src);
                }
            }
        }
    }
    let r = raw(&d.db());
    for sql in [
        "INSERT INTO media_asset(lifecycle_state, protection_tier) VALUES ('Active', 'Gold')",
        "INSERT INTO media_asset(lifecycle_state, protection_tier) VALUES ('Active', NULL)",
        "INSERT INTO media_asset(lifecycle_state, protection_tier) VALUES ('Gone', 'Standard')",
        "INSERT INTO media_asset(lifecycle_state, privacy_class, protection_tier) VALUES ('Active', 'Secret', 'Standard')",
        "INSERT INTO stored_object(content_hash, size) VALUES ('ABC', 1)",
        "INSERT INTO stored_object(content_hash, size) VALUES (upper(printf('%064x', 99)), 1)",
        "INSERT INTO stored_object(content_hash, size) VALUES (printf('%064x', 99), -1)",
    ] {
        assert!(r.execute(sql, []).is_err(), "accepted invalid row: {sql}");
    }
    // The vocabulary strings the database accepts are exactly the Rust enums' strings.
    let check = |sql: &str, all: Vec<&str>| {
        let ddl: String = r
            .query_row("SELECT sql FROM sqlite_master WHERE name=?1", [sql], |x| {
                x.get(0)
            })
            .unwrap();
        for v in &all {
            assert!(ddl.contains(&format!("'{v}'")), "{sql} schema lacks {v}");
        }
    };
    check(
        "media_asset",
        Tier::ALL.iter().map(|x| x.as_str()).collect(),
    );
    check(
        "media_asset",
        Privacy::ALL.iter().map(|x| x.as_str()).collect(),
    );
    check(
        "media_asset",
        Lifecycle::ALL.iter().map(|x| x.as_str()).collect(),
    );
    check(
        "media_revision",
        Provenance::ALL.iter().map(|x| x.as_str()).collect(),
    );
    check(
        "media_revision",
        TimeSource::ALL.iter().map(|x| x.as_str()).collect(),
    );
    check(
        "media_component",
        Role::ALL.iter().map(|x| x.as_str()).collect(),
    );
    check(
        "replica",
        ReplicaState::ALL.iter().map(|x| x.as_str()).collect(),
    );
}

#[test]
fn a_standalone_video_is_committed_with_the_video_role() {
    let d = Dir::new();
    let mut w = CatalogWriter::open(&d.db()).unwrap();
    let mut o = one(5, "MOV_0001.mp4");
    o.components[0].role = Role::Video;
    let c = w.commit_original(&o).unwrap();
    assert_eq!(
        w.get_asset(&c.asset_id).unwrap().unwrap().components[0].1,
        Role::Video
    );
    assert_eq!(Role::parse("video"), Some(Role::Video));
    assert_eq!(Role::parse("movie"), None);
    let r = raw(&d.db());
    let bad = format!(
        "UPDATE media_component SET role = 'movie' WHERE revision_id = '{}'",
        c.revision_id
    );
    assert!(r.execute(&bad, []).is_err());
    let ins = "INSERT INTO media_component(revision_id, component_id, role, content_hash, original_name) VALUES (?1, 9, 'movie', ?2, 'x')";
    assert!(
        r.execute(ins, [&c.revision_id, h(5).as_str()]).is_err(),
        "unknown role accepted"
    );
}

/// INV-001 / ADR-008 defence in depth: no SQL path changes or removes an Original's records.
#[test]
fn originals_cannot_be_changed_or_removed() {
    let d = Dir::new();
    let mut w = CatalogWriter::open(&d.db()).unwrap();
    let c = w.commit_original(&one(7, "orig.jpg")).unwrap();
    let before = w.get_asset(&c.asset_id).unwrap().unwrap();
    let r = raw(&d.db());
    let hash = h(7);
    for sql in [
        format!(
            "UPDATE stored_object SET size = 1 WHERE content_hash='{}'",
            hash.as_str()
        ),
        "DELETE FROM stored_object".to_string(),
        "UPDATE media_revision SET provenance_status='camera-original'".to_string(),
        "UPDATE media_revision SET is_original=0".to_string(),
        "DELETE FROM media_revision".to_string(),
        "UPDATE media_component SET original_name='other.jpg'".to_string(),
        format!(
            "UPDATE media_component SET content_hash='{}'",
            h(8).as_str()
        ),
        "DELETE FROM media_component".to_string(),
        "UPDATE media_asset SET asset_id='forged'".to_string(),
        "DELETE FROM media_asset".to_string(),
        // a second Original for the same asset, or an Original that is not revision 1
        format!(
            "INSERT INTO media_revision(asset_id, revision_number, is_original, provenance_status) VALUES ('{}', 2, 1, 'unknown')",
            c.asset_id
        ),
        format!(
            "INSERT INTO media_revision(asset_id, revision_number, is_original, provenance_status) VALUES ('{}', 1, 0, 'unknown')",
            c.asset_id
        ),
        // capture time without its source
        format!(
            "INSERT INTO media_revision(asset_id, revision_number, is_original, provenance_status, captured_at) VALUES ('{}', 2, 0, 'unknown', '2020-01-01')",
            c.asset_id
        ),
    ] {
        assert!(
            r.execute(&sql, []).is_err(),
            "SQL changed an Original: {sql}"
        );
    }
    assert_eq!(w.get_asset(&c.asset_id).unwrap().unwrap(), before);
    // Mutable asset metadata may change (tier, privacy, lifecycle), the Original may not.
    r.execute("UPDATE media_asset SET privacy_class='Hidden'", [])
        .unwrap();
    assert_eq!(
        w.get_asset(&c.asset_id).unwrap().unwrap().privacy,
        Privacy::Hidden
    );
}

fn unique_time() -> String {
    format!(
        "2026-12-02T00:00:{:02}.{:03}Z",
        N.fetch_add(1, Ordering::SeqCst) % 60,
        N.load(Ordering::SeqCst) % 1000
    )
}

fn path_to(target: ReplicaState) -> Vec<ReplicaState> {
    // Breadth-first search over the transition table from MISSING.
    let mut queue = vec![vec![ReplicaState::Missing]];
    let mut seen = HashSet::from([ReplicaState::Missing as u8]);
    while !queue.is_empty() {
        let p = queue.remove(0);
        let last = *p.last().unwrap();
        if last == target {
            return p;
        }
        for &(a, b) in REPLICA_TRANSITIONS {
            if a == last && seen.insert(b as u8) {
                let mut q = p.clone();
                q.push(b);
                queue.push(q);
            }
        }
    }
    panic!("unreachable state {target:?}");
}

/// Replica state machine: every (from, to) pair, enforced both by the Rust API and by the database.
#[test]
fn replica_state_machine_is_exhaustive_and_enforced_by_the_database() {
    let d = Dir::new();
    let mut w = CatalogWriter::open(&d.db()).unwrap();
    w.commit_original(&one(1, "a.jpg")).unwrap();
    let hash = h(1);
    let r = raw(&d.db());

    // The database table equals the Rust table.
    let mut db_pairs: Vec<(String, String)> = r
        .prepare("SELECT from_state, to_state FROM replica_transition")
        .unwrap()
        .query_map([], |x| Ok((x.get(0)?, x.get(1)?)))
        .unwrap()
        .map(|x| x.unwrap())
        .collect();
    let mut rust_pairs: Vec<(String, String)> = REPLICA_TRANSITIONS
        .iter()
        .map(|(a, b)| (a.as_str().to_string(), b.as_str().to_string()))
        .collect();
    db_pairs.sort();
    rust_pairs.sort();
    assert_eq!(db_pairs, rust_pairs);

    let (mut allowed, mut refused) = (0, 0);
    for &from in ReplicaState::ALL {
        for &to in ReplicaState::ALL {
            if from == to {
                continue;
            }
            let loc = format!("loc-{}-{}", from.as_str(), to.as_str());
            w.ensure_replica(&hash, &loc).unwrap();
            for &step in path_to(from).iter().skip(1) {
                w.transition_replica(&hash, &loc, step, Some(&unique_time()))
                    .unwrap();
            }
            assert_eq!(w.replica_state(&hash, &loc).unwrap(), Some(from));
            let expected = REPLICA_TRANSITIONS.contains(&(from, to));
            // Through raw SQL, bypassing the Rust API entirely.
            let res = r.execute(
                "UPDATE replica SET state=?3, last_verified_at=?4 WHERE content_hash=?1 AND location_ref=?2",
                rusqlite::params![hash.as_str(), loc, to.as_str(), unique_time()],
            );
            assert_eq!(res.is_ok(), expected, "{from:?} -> {to:?} database verdict");
            if expected {
                allowed += 1;
                assert_eq!(w.replica_state(&hash, &loc).unwrap(), Some(to));
            } else {
                refused += 1;
                assert_eq!(
                    w.replica_state(&hash, &loc).unwrap(),
                    Some(from),
                    "state moved"
                );
                let e = w
                    .transition_replica(&hash, &loc, to, Some(&unique_time()))
                    .err()
                    .unwrap();
                assert!(matches!(e, Error::InvalidTransition { .. }));
            }
        }
    }
    assert_eq!(
        (allowed, refused),
        (REPLICA_TRANSITIONS.len(), 72 - REPLICA_TRANSITIONS.len())
    );

    // Retried placement finds the existing Replica and does not reset it.
    w.ensure_replica(&hash, "retry").unwrap();
    w.transition_replica(&hash, "retry", ReplicaState::Pending, None)
        .unwrap();
    w.ensure_replica(&hash, "retry").unwrap();
    assert_eq!(
        w.replica_state(&hash, "retry").unwrap(),
        Some(ReplicaState::Pending)
    );
    let n: i64 = r
        .query_row(
            "SELECT COUNT(*) FROM replica WHERE location_ref='retry'",
            [],
            |x| x.get(0),
        )
        .unwrap();
    assert_eq!(n, 1);
}

/// INV-013: a Replica is not HEALTHY before verification.
#[test]
fn healthy_requires_a_fresh_verification_time() {
    let d = Dir::new();
    let mut w = CatalogWriter::open(&d.db()).unwrap();
    w.commit_original(&one(1, "a.jpg")).unwrap();
    let hash = h(1);
    let r = raw(&d.db());
    w.ensure_replica(&hash, "local").unwrap();
    for s in [
        ReplicaState::Pending,
        ReplicaState::Transferring,
        ReplicaState::Verifying,
    ] {
        w.transition_replica(&hash, "local", s, None).unwrap();
    }
    assert!(matches!(
        w.transition_replica(&hash, "local", ReplicaState::Healthy, None),
        Err(Error::VerificationRequired)
    ));
    assert!(
        r.execute(
            "UPDATE replica SET state='HEALTHY' WHERE location_ref='local'",
            []
        )
        .is_err()
    );
    w.transition_replica(
        &hash,
        "local",
        ReplicaState::Healthy,
        Some("2026-12-02T01:00:00Z"),
    )
    .unwrap();
    // A false-positive SUSPECT returning to HEALTHY needs a NEW verification, not the old time.
    w.transition_replica(&hash, "local", ReplicaState::Suspect, None)
        .unwrap();
    assert!(
        r.execute(
            "UPDATE replica SET state='HEALTHY' WHERE location_ref='local'",
            []
        )
        .is_err()
    );
    w.transition_replica(
        &hash,
        "local",
        ReplicaState::Healthy,
        Some("2026-12-02T02:00:00Z"),
    )
    .unwrap();
    // Starting state and identity.
    assert!(
        r.execute(
            "INSERT INTO replica(content_hash, location_ref, state) VALUES (?1, 'x', 'HEALTHY')",
            [hash.as_str()]
        )
        .is_err()
    );
    assert!(
        r.execute("UPDATE replica SET location_ref='moved'", [])
            .is_err()
    );
    // A Replica of an object that is not in the Catalog is refused.
    assert!(w.ensure_replica(&h(404), "local").is_err());
}

/// T-SW, same process.
#[test]
fn second_writer_in_the_same_process_is_refused() {
    let d = Dir::new();
    let w = CatalogWriter::open(&d.db()).unwrap();
    assert!(matches!(
        CatalogWriter::open(&d.db()),
        Err(Error::AlreadyOpen)
    ));
    drop(w);
    assert!(CatalogWriter::open(&d.db()).is_ok());
}

#[test]
#[ignore = "child of second_writer_in_another_process_is_refused; not a standalone test"]
fn child_try_open_writer() {
    let p = std::env::var("PME_CHILD_CATALOG").expect("run through the parent test");
    let got = CatalogWriter::open(Path::new(&p));
    assert!(
        matches!(got, Err(Error::AlreadyOpen)),
        "child could open a second writer"
    );
}

/// T-SW across processes, with a positive control.
#[test]
fn second_writer_in_another_process_is_refused() {
    let d = Dir::new();
    let child = |path: &Path| {
        Command::new(std::env::current_exe().unwrap())
            .args([
                "child_try_open_writer",
                "--exact",
                "--ignored",
                "--nocapture",
            ])
            .env("PME_CHILD_CATALOG", path)
            .output()
            .unwrap()
    };
    let w = CatalogWriter::open(&d.db()).unwrap();
    let out = child(&d.db());
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success(), "child failed: {text}");
    assert!(text.contains("1 passed"), "child test did not run: {text}");
    // Control: with the lock released the same child must FAIL its assertion.
    drop(w);
    let out = child(&d.db());
    assert!(
        !out.status.success(),
        "control: child should have opened a writer"
    );
}

/// Readers work while the writer is open and see committed data; a missing file is not created.
#[test]
fn readers_coexist_with_the_writer_and_never_create_a_catalog() {
    let d = Dir::new();
    let mut w = CatalogWriter::open(&d.db()).unwrap();
    let r = CatalogReader::open(&d.db()).unwrap();
    assert_eq!(r.count_assets().unwrap(), 0);
    let c = w.commit_original(&one(1, "a.jpg")).unwrap();
    assert_eq!(r.count_assets().unwrap(), 1);
    assert!(r.get_asset(&c.asset_id).unwrap().is_some());
    let missing = d.0.join("absent.db");
    assert!(CatalogReader::open(&missing).is_err());
    assert!(!missing.exists());
}

#[test]
fn integrity_check_reports_damage_and_nothing_on_a_healthy_catalog() {
    let d = Dir::new();
    let mut w = CatalogWriter::open(&d.db()).unwrap();
    w.commit_original(&one(1, "a.jpg")).unwrap();
    assert!(w.verify_integrity().unwrap().is_empty());
    let r = raw(&d.db());
    r.execute("INSERT INTO media_asset(asset_id, lifecycle_state, protection_tier) VALUES ('orphan','Active','Standard')", [])
        .unwrap();
    r.execute("INSERT INTO media_asset(asset_id, lifecycle_state, protection_tier) VALUES ('norev','Active','Standard')", [])
        .unwrap();
    r.execute("INSERT INTO media_revision(revision_id, asset_id, revision_number, is_original, provenance_status) VALUES ('rev-nocomp','norev',1,1,'unknown')", [])
        .unwrap();
    let v = w.verify_integrity().unwrap();
    assert!(
        v.contains(&Violation::AssetWithoutOriginal("orphan".into())),
        "{v:?}"
    );
    assert!(
        v.contains(&Violation::RevisionWithoutComponent("rev-nocomp".into())),
        "{v:?}"
    );
    assert_eq!(v.len(), 2, "{v:?}");
}

#[test]
fn content_hash_validation() {
    assert!(ContentHash::parse(&"a".repeat(64)).is_ok());
    for bad in [
        "",
        "abc",
        &"A".repeat(64),
        &"g".repeat(64),
        &"a".repeat(65),
        "../etc/passwd",
    ] {
        assert!(ContentHash::parse(bad).is_err(), "{bad}");
    }
}
