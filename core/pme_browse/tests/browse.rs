//! Browse read-model tests (task 25.I).

use pme_browse::*;
use pme_catalog::{
    CatalogWriter, ContentHash, ImportCommit, Listing, MetadataStatus, NewComponent, NewMetadata,
    NewOriginal, NewSource, ReplicaState, Role, Tier, TimeSource,
};
use pme_storage::{DerivedStore, OriginalStore};
use rusqlite::Connection;
use std::collections::{BTreeMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

static N: AtomicU64 = AtomicU64::new(0);

struct Lib(PathBuf);
impl Lib {
    fn new() -> Lib {
        let p = std::env::temp_dir().join(format!(
            "pme browse tên {}-{}",
            std::process::id(),
            N.fetch_add(1, Ordering::SeqCst)
        ));
        fs::create_dir_all(&p).unwrap();
        Lib(p)
    }
    fn writer(&self) -> CatalogWriter {
        CatalogWriter::open(&self.0.join(CATALOG_FILE)).unwrap()
    }
    fn open(&self) -> Library {
        Library::open(&self.0).unwrap()
    }
}
impl Drop for Lib {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn h(n: u64) -> ContentHash {
    ContentHash::parse(&format!("{n:064x}")).unwrap()
}

/// Commits one asset. `n` decides the content hash and the source path.
fn add(w: &mut CatalogWriter, n: u64, role: Role, captured: Option<(&str, TimeSource)>) -> String {
    let mut o = NewOriginal::new(
        Tier::Standard,
        vec![NewComponent {
            content_hash: h(n),
            size: 1000 + n,
            role,
            original_name: format!("file {n}.bin"),
        }],
    );
    o.captured = captured.map(|(t, s)| (t.to_string(), s));
    w.commit_import(&ImportCommit {
        original: o,
        source: NewSource {
            path: format!("D:\\src\\{n}.bin"),
            size: 1000 + n,
            mtime_ns: n as i64,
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
        run_id: "test".into(),
    })
    .unwrap()
    .asset_id
}

fn all(lib: &Library, listing: Listing, page: u32) -> Vec<Item> {
    let mut out = Vec::new();
    let mut cursor: Option<String> = None;
    for _ in 0..100_000 {
        let p = match listing {
            Listing::Timeline => lib.timeline(cursor.as_deref(), page).unwrap(),
            Listing::OtherFiles => lib.other_files(cursor.as_deref(), page).unwrap(),
        };
        assert!(p.items.len() <= page as usize);
        out.extend(p.items);
        match p.next {
            Some(c) => cursor = Some(c),
            None => return out,
        }
        assert!(out.len() <= 100_000, "paging does not end");
    }
    panic!("paging does not end")
}

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
}

/// Order and paging: every eligible item exactly once, newest first, ties by asset id, undated
/// last, for many page sizes.
#[test]
fn paging_returns_every_item_once_in_order() {
    let lib = Lib::new();
    let mut w = lib.writer();
    let mut rng = Rng(0x2545F4914F6CDD1D);
    let mut expected: Vec<(String, String)> = Vec::new();
    for n in 0..600u64 {
        // Few distinct times, so many ties; about one in ten undated.
        let t = match rng.next() % 10 {
            0 => None,
            k => Some(format!(
                "20{:02}-0{}-01T00:00:00Z",
                10 + rng.next() % 5,
                1 + k % 9
            )),
        };
        let role = [Role::Jpeg, Role::Still, Role::Raw, Role::Video][(rng.next() % 4) as usize];
        let id = add(
            &mut w,
            n,
            role,
            t.as_deref().map(|s| (s, TimeSource::FileTime)),
        );
        expected.push((t.unwrap_or_default(), id));
    }
    expected.sort_by(|a, b| b.cmp(a));
    let lib_r = lib.open();
    for page in [1u32, 2, 7, 50, 99, 500] {
        let got: Vec<(String, String)> = all(&lib_r, Listing::Timeline, page)
            .into_iter()
            .map(|i| (i.captured.map(|c| c.at).unwrap_or_default(), i.asset_id))
            .collect();
        assert_eq!(got.len(), 600, "page size {page}");
        assert_eq!(got, expected, "page size {page}");
    }
}

#[test]
fn pages_stay_consistent_while_an_import_adds_assets() {
    let lib = Lib::new();
    let mut w = lib.writer();
    for n in 0..100u64 {
        add(
            &mut w,
            n,
            Role::Jpeg,
            Some((
                &format!("2015-01-01T00:{:02}:00Z", n % 60),
                TimeSource::FileTime,
            )),
        );
    }
    let r = lib.open();
    let first = r.timeline(None, 30).unwrap();
    // The writer is still open: add newer assets (before the cursor) and older ones (after it).
    for n in 100..120u64 {
        add(
            &mut w,
            n,
            Role::Jpeg,
            Some(("2030-01-01T00:00:00Z", TimeSource::FileTime)),
        );
    }
    for n in 120..140u64 {
        add(
            &mut w,
            n,
            Role::Jpeg,
            Some(("2000-01-01T00:00:00Z", TimeSource::FileTime)),
        );
    }
    let mut seen: Vec<String> = first.items.iter().map(|i| i.asset_id.clone()).collect();
    let mut cursor = first.next;
    while let Some(c) = cursor {
        assert!(seen.len() <= 1_000, "paging does not end");
        let p = r.timeline(Some(&c), 30).unwrap();
        seen.extend(p.items.iter().map(|i| i.asset_id.clone()));
        cursor = p.next;
    }
    let unique: HashSet<&String> = seen.iter().collect();
    assert_eq!(unique.len(), seen.len(), "an item was returned twice");
    // All 100 original items and the 20 older ones; the 20 newer ones belong before page 1.
    assert_eq!(seen.len(), 120);
}

/// INV-005: Hidden, Vault and non-Active assets never appear in ordinary listings.
#[test]
fn hidden_vault_and_inactive_assets_are_never_listed() {
    let lib = Lib::new();
    let mut w = lib.writer();
    let mut visible = HashSet::new();
    let mut excluded = HashSet::new();
    for n in 0..40u64 {
        let role = if n % 5 == 0 {
            Role::Sidecar
        } else {
            Role::Jpeg
        };
        let id = add(
            &mut w,
            n,
            role,
            Some(("2020-01-01T00:00:00Z", TimeSource::FileTime)),
        );
        if n < 20 {
            visible.insert(id)
        } else {
            excluded.insert(id)
        };
    }
    drop(w);
    let raw = Connection::open(lib.0.join(CATALOG_FILE)).unwrap();
    for (i, id) in excluded.iter().enumerate() {
        let sql = match i % 5 {
            0 => "UPDATE media_asset SET privacy_class='Hidden' WHERE asset_id=?1",
            1 => "UPDATE media_asset SET privacy_class='Vault' WHERE asset_id=?1",
            2 => "UPDATE media_asset SET lifecycle_state='Trashed' WHERE asset_id=?1",
            3 => "UPDATE media_asset SET lifecycle_state='Quarantined' WHERE asset_id=?1",
            _ => "UPDATE media_asset SET lifecycle_state='Ingesting' WHERE asset_id=?1",
        };
        raw.execute(sql, [id]).unwrap();
    }
    let r = lib.open();
    let listed: HashSet<String> = all(&r, Listing::Timeline, 7)
        .into_iter()
        .chain(all(&r, Listing::OtherFiles, 7))
        .map(|i| i.asset_id)
        .collect();
    assert_eq!(listed, visible);
    assert!(listed.is_disjoint(&excluded));
    let p = r.posture().unwrap();
    assert_eq!((p.timeline_assets, p.other_files, p.not_shown), (16, 4, 20));
}

#[test]
fn sidecars_are_listed_separately_and_counted() {
    let lib = Lib::new();
    let mut w = lib.writer();
    add(
        &mut w,
        1,
        Role::Jpeg,
        Some(("2020-01-01T00:00:00Z", TimeSource::FileTime)),
    );
    add(
        &mut w,
        2,
        Role::Sidecar,
        Some(("2020-01-01T00:00:00Z", TimeSource::FileTime)),
    );
    add(&mut w, 3, Role::Video, None);
    let r = lib.open();
    let t = all(&r, Listing::Timeline, 10);
    assert_eq!(
        t.iter().map(|i| i.kind).collect::<Vec<_>>(),
        vec![Kind::Photo, Kind::Video]
    );
    let o = all(&r, Listing::OtherFiles, 10);
    assert_eq!(o.len(), 1);
    assert_eq!(o[0].kind, Kind::Sidecar);
}

#[test]
fn items_carry_labels_metadata_and_thumbnail_state() {
    let lib = Lib::new();
    let mut w = lib.writer();
    let video = add(
        &mut w,
        1,
        Role::Video,
        Some(("2021-01-01T00:00:00Z", TimeSource::Container)),
    );
    add(
        &mut w,
        2,
        Role::Raw,
        Some(("2019-05-05T10:00:00Z", TimeSource::FileTime)),
    );
    add(
        &mut w,
        3,
        Role::Jpeg,
        Some(("2018-01-01T00:00:00Z", TimeSource::FileTime)),
    );
    let rev = w.get_asset(&video).unwrap().unwrap().original_revision_id;
    w.update_metadata(
        &rev,
        &NewMetadata {
            status: MetadataStatus::Extracted,
            reason: None,
            extractor: "b1-mp4/0.1".into(),
            duration_ms: Some(4000),
            width: Some(640),
            height: Some(480),
        },
    )
    .unwrap();
    // A thumbnail exists for object 3 only.
    let store = OriginalStore::open(&lib.0.join("originals")).unwrap();
    DerivedStore::open(&lib.0.join(DERIVED_DIR), &store)
        .unwrap()
        .put(THUMB_KIND, &h(3), THUMB_VARIANT, b"thumb bytes")
        .unwrap();
    let r = lib.open();
    let items = all(&r, Listing::Timeline, 10);
    let v = &items[0];
    assert_eq!(v.kind, Kind::Video);
    assert_eq!(v.captured.as_ref().unwrap().label, TimeLabel::FromContainer);
    assert_eq!(v.captured.as_ref().unwrap().label.text(), "from container");
    assert_eq!(
        (v.duration_ms, v.width, v.height),
        (Some(4000), Some(640), Some(480))
    );
    assert_eq!(v.metadata, Some(MetadataStatus::Extracted));
    assert_eq!(v.thumbnail, Thumbnail::Placeholder);
    assert_eq!(items[1].kind, Kind::RawPhoto);
    assert_eq!(
        items[1].captured.as_ref().unwrap().label.text(),
        "from file time"
    );
    assert_eq!(items[1].file_name, "file 2.bin");
    assert_eq!(items[1].size, 1002);
    assert_eq!(items[2].thumbnail, Thumbnail::Ready);
    assert_eq!(r.thumbnail(h(3).as_str()).unwrap().unwrap(), b"thumb bytes");
    assert_eq!(r.thumbnail(h(2).as_str()).unwrap(), None);
    assert!(r.thumbnail("../../catalog.db").is_err());
}

fn snapshot(dir: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    let mut out = BTreeMap::new();
    for e in fs::read_dir(dir).unwrap().flatten() {
        let p = e.path();
        if p.is_dir() {
            out.extend(snapshot(&p));
        } else {
            out.insert(p.clone(), fs::read(&p).unwrap());
        }
    }
    out
}

/// Decision I6: browsing writes nothing to the library.
#[test]
fn browsing_writes_nothing() {
    let lib = Lib::new();
    {
        let mut w = lib.writer();
        for n in 0..50u64 {
            add(
                &mut w,
                n,
                Role::Jpeg,
                Some(("2020-01-01T00:00:00Z", TimeSource::FileTime)),
            );
        }
        w.append_audit("reconcile.report", "library", "{}").unwrap();
    }
    let sqlite_companions = |p: &Path| {
        let n = p.file_name().unwrap().to_string_lossy().to_string();
        n.ends_with("-wal") || n.ends_with("-shm")
    };
    let before: BTreeMap<_, _> = snapshot(&lib.0)
        .into_iter()
        .filter(|(p, _)| !sqlite_companions(p))
        .collect();
    let data_version = |c: &Connection| -> i64 {
        c.query_row("PRAGMA data_version", [], |r| r.get(0))
            .unwrap()
    };
    let watcher = Connection::open(lib.0.join(CATALOG_FILE)).unwrap();
    let v0 = data_version(&watcher);
    {
        let r = lib.open();
        all(&r, Listing::Timeline, 7);
        all(&r, Listing::OtherFiles, 7);
        r.posture().unwrap();
        r.thumbnail(h(1).as_str()).unwrap();
    }
    assert_eq!(
        data_version(&watcher),
        v0,
        "another connection changed the database"
    );
    let after: BTreeMap<_, _> = snapshot(&lib.0)
        .into_iter()
        .filter(|(p, _)| !sqlite_companions(p))
        .collect();
    assert_eq!(
        after.keys().collect::<Vec<_>>(),
        before.keys().collect::<Vec<_>>(),
        "files were created or removed"
    );
    assert_eq!(after, before, "a library file changed");
    assert!(
        !lib.0.join(DERIVED_DIR).exists(),
        "browsing created the derived cache"
    );
}

#[test]
fn posture_is_honest_about_protection() {
    let lib = Lib::new();
    let mut w = lib.writer();
    for n in 0..10u64 {
        add(
            &mut w,
            n,
            Role::Jpeg,
            Some(("2020-01-01T00:00:00Z", TimeSource::FileTime)),
        );
    }
    // Two assets share one object: 11 assets, 10 objects.
    let mut c = NewOriginal::new(
        Tier::Standard,
        vec![NewComponent {
            content_hash: h(0),
            size: 1000,
            role: Role::Jpeg,
            original_name: "copy.jpg".into(),
        }],
    );
    c.captured = None;
    w.commit_import(&ImportCommit {
        original: c,
        source: NewSource {
            path: "D:\\other\\copy.jpg".into(),
            size: 1000,
            mtime_ns: 1,
        },
        metadata: NewMetadata {
            status: MetadataStatus::Unsupported,
            reason: Some("x".into()),
            extractor: "file-time".into(),
            duration_ms: None,
            width: None,
            height: None,
        },
        replica_location: "local-primary".into(),
        run_id: "t".into(),
    })
    .unwrap();
    w.transition_replica(&h(5), "local-primary", ReplicaState::Suspect, None)
        .unwrap();
    let r = lib.open();
    let p = r.posture().unwrap();
    assert_eq!(
        p.statements,
        vec![
            Statement::OneCopyOnThisDevice,
            Statement::NotReplicated,
            Statement::NoBackup,
            Statement::NotEncryptedByApplication
        ]
    );
    for s in &p.statements {
        let t = s.text().to_lowercase();
        assert!(!t.contains("protected") && !t.contains("safe"), "{t}");
    }
    assert_eq!(
        (p.timeline_assets, p.stored_objects, p.stored_bytes),
        (11, 10, (0..10).map(|n| 1000 + n).sum())
    );
    assert_eq!(
        p.metadata,
        vec![
            (MetadataStatus::FileTimeOnly, 10),
            (MetadataStatus::Unsupported, 1)
        ]
    );
    assert_eq!(p.tiers.len(), 1);
    let t = &p.tiers[0];
    assert_eq!(
        (t.tier, t.assets, t.meeting_minimum, t.below_minimum),
        (Tier::Standard, 11, 0, 11)
    );
    assert_eq!(
        t.reasons,
        vec![BelowReason::NoBackupCopy, BelowReason::TooFewVerifiedCopies]
    );
    assert_eq!(
        p.without_verified_copy, 1,
        "the SUSPECT replica is not a verified copy"
    );
    assert!(p.oldest_verification.is_some() && p.oldest_verification <= p.newest_verification);
    assert_eq!(p.last_reconcile, None);
    assert!(p.audit_chain_ok);
    w.append_audit("reconcile.report", "library", "{\"orphan_objects\":0}")
        .unwrap();
    let p = r.posture().unwrap();
    assert_eq!(p.last_reconcile.unwrap().1, "{\"orphan_objects\":0}");
    assert_eq!(p.audit_events, 12);
}

#[test]
fn posture_reports_a_broken_audit_chain() {
    let lib = Lib::new();
    let mut w = lib.writer();
    add(&mut w, 1, Role::Jpeg, None);
    add(&mut w, 2, Role::Jpeg, None);
    drop(w);
    let raw = Connection::open(lib.0.join(CATALOG_FILE)).unwrap();
    raw.execute_batch(
        "DROP TRIGGER audit_event_no_update; UPDATE audit_event SET detail='{}' WHERE seq=1;",
    )
    .unwrap();
    assert!(!lib.open().posture().unwrap().audit_chain_ok);
}

#[test]
fn bad_cursors_and_page_sizes_are_errors() {
    let lib = Lib::new();
    let mut w = lib.writer();
    add(&mut w, 1, Role::Jpeg, None);
    let r = lib.open();
    for bad in [
        "",
        "x",
        "c1.",
        "c1.zz.id",
        "c1.6162.",
        "c1.616.id",
        "c1.6162.id;DROP",
        "c2.6162.id",
    ] {
        assert!(r.timeline(Some(bad), 10).is_err(), "{bad:?}");
    }
    assert!(r.timeline(None, 0).is_err());
    assert!(r.timeline(None, MAX_PAGE + 1).is_err());
    assert_eq!(r.timeline(None, MAX_PAGE).unwrap().items.len(), 1);
    let empty = Lib::new();
    drop(empty.writer());
    let e = empty.open();
    assert_eq!(
        e.timeline(None, 10).unwrap(),
        Page {
            items: vec![],
            next: None
        }
    );
    assert_eq!(e.posture().unwrap().tiers, vec![]);
}

#[test]
fn a_catalog_that_needs_upgrading_is_refused_and_a_missing_one_is_not_created() {
    let lib = Lib::new();
    assert!(Library::open(&lib.0).is_err());
    assert!(!lib.0.join(CATALOG_FILE).exists());
    // A 1.1 catalog (created by the previous software version) must be upgraded by the writer.
    let c = Connection::open(lib.0.join(CATALOG_FILE)).unwrap();
    c.execute_batch(include_str!(
        "../../pme_catalog/migrations/0001_schema_1_0.sql"
    ))
    .unwrap();
    c.execute_batch(include_str!(
        "../../pme_catalog/migrations/0002_schema_1_1.sql"
    ))
    .unwrap();
    c.execute("INSERT INTO meta(k,v) VALUES ('schema_version','1.1')", [])
        .unwrap();
    drop(c);
    assert!(matches!(
        Library::open(&lib.0),
        Err(Error::NeedsMigration { .. })
    ));
    drop(lib.writer());
    assert!(Library::open(&lib.0).is_ok());
}

#[test]
fn the_timeline_query_uses_the_timeline_index() {
    let lib = Lib::new();
    let mut w = lib.writer();
    for n in 0..50u64 {
        add(
            &mut w,
            n,
            Role::Jpeg,
            Some(("2020-01-01T00:00:00Z", TimeSource::FileTime)),
        );
    }
    let r = pme_catalog::CatalogReader::open(&lib.0.join(CATALOG_FILE)).unwrap();
    let plan = r.browse_query_plan(Listing::Timeline).unwrap().join(" | ");
    assert!(plan.contains("timeline_order"), "{plan}");
    assert!(
        !plan.contains("TEMP B-TREE"),
        "the order is not served by the index: {plan}"
    );
}

/// Signal only, not the 01-A4 result: RD-S size (10,500 assets), warm cache, this machine.
#[test]
#[ignore = "benchmark signal; run with --ignored --nocapture"]
fn bench_timeline_pages_at_rd_s_size() {
    let lib = Lib::new();
    let mut w = lib.writer();
    let started = Instant::now();
    for n in 0..10_500u64 {
        let day = n % 3650;
        let t = format!(
            "{:04}-{:02}-{:02}T00:00:00Z",
            2010 + day / 365,
            1 + (day % 365) / 31 % 12,
            1 + day % 28
        );
        let role = if n < 500 { Role::Video } else { Role::Jpeg };
        add(&mut w, n, role, Some((&t, TimeSource::FileTime)));
    }
    println!(
        "built 10,500 assets in {:.1} s",
        started.elapsed().as_secs_f64()
    );
    drop(w);
    let r = lib.open();
    let mut cursors = vec![None];
    let mut c = None;
    loop {
        let p = r.timeline(c.as_deref(), 100).unwrap();
        match p.next {
            Some(n) => {
                cursors.push(Some(n.clone()));
                c = Some(n);
            }
            None => break,
        }
    }
    for _ in 0..200 {
        r.timeline(None, 100).unwrap();
    }
    let mut times = Vec::new();
    for i in 0..1000 {
        let cur = &cursors[i % cursors.len()];
        let t = Instant::now();
        r.timeline(cur.as_deref(), 100).unwrap();
        times.push(t.elapsed());
    }
    times.sort();
    let p = |q: f64| times[((times.len() as f64 * q) as usize).min(times.len() - 1)];
    let mut post = Vec::new();
    for _ in 0..50 {
        let t = Instant::now();
        r.posture().unwrap();
        post.push(t.elapsed());
    }
    post.sort();
    println!(
        "timeline page of 100: p50 {:?} p95 {:?} max {:?} over {} pages; posture p50 {:?} max {:?}",
        p(0.5),
        p(0.95),
        p(1.0),
        cursors.len(),
        post[25],
        post[49]
    );
    assert!(p(0.95) < Duration::from_secs(1));
}

/// 26.B (V7): the timeline shows the current revision's file, the Original's capture time and
/// order, and the revision count; every revision stays reachable; hidden assets stay hidden.
#[test]
fn the_timeline_shows_the_current_revision() {
    let lib = Lib::new();
    let mut w = lib.writer();
    let older = add(
        &mut w,
        1,
        Role::Jpeg,
        Some(("2019-01-01T00:00:00Z", TimeSource::FileTime)),
    );
    let newer = add(
        &mut w,
        2,
        Role::Jpeg,
        Some(("2020-01-01T00:00:00Z", TimeSource::FileTime)),
    );
    let rev = |asset: &str, n: u64| pme_catalog::NewRevision {
        asset_id: asset.to_string(),
        component: NewComponent {
            content_hash: h(n),
            size: 5000 + n,
            role: Role::Jpeg,
            original_name: format!("edit {n}.jpg"),
        },
        captured: Some(("2030-01-01T00:00:00Z".into(), TimeSource::Container)),
        source: NewSource {
            path: format!("D:\\edits\\{n}.jpg"),
            size: 5000 + n,
            mtime_ns: 1,
        },
        metadata: NewMetadata {
            status: MetadataStatus::Extracted,
            reason: None,
            extractor: "b1-mp4/0.1".into(),
            duration_ms: Some(1),
            width: Some(2),
            height: Some(3),
        },
        replica_location: "local-primary".into(),
        run_id: "t".into(),
    };
    w.commit_revision(&rev(&older, 10)).unwrap();
    w.commit_revision(&rev(&older, 11)).unwrap();
    let r = lib.open();
    let items = all(&r, Listing::Timeline, 10);
    assert_eq!(
        items.iter().map(|i| i.asset_id.clone()).collect::<Vec<_>>(),
        vec![newer.clone(), older.clone()],
        "order is the Original's capture time"
    );
    let o = &items[1];
    assert_eq!(
        (o.revisions, o.file_name.as_str(), o.size),
        (3, "edit 11.jpg", 5011)
    );
    assert_eq!(o.content_hash, h(11).as_str());
    assert_eq!(o.captured.as_ref().unwrap().at, "2019-01-01T00:00:00Z");
    assert_eq!(
        (o.metadata, o.width),
        (Some(MetadataStatus::Extracted), Some(2))
    );
    assert_eq!(items[0].revisions, 1);
    let revs = r.revisions(&older).unwrap();
    assert_eq!(
        revs.iter().map(|x| x.revision_number).collect::<Vec<_>>(),
        vec![1, 2, 3]
    );
    assert_eq!(revs[0].content_hash, h(1));
    assert!(r.revisions("no-such-asset").is_err());
    drop(w);
    Connection::open(lib.0.join(CATALOG_FILE))
        .unwrap()
        .execute(
            "UPDATE media_asset SET privacy_class='Hidden' WHERE asset_id=?1",
            [&older],
        )
        .unwrap();
    assert!(
        r.revisions(&older).is_err(),
        "revisions of a Hidden asset leaked"
    );
    assert_eq!(all(&r, Listing::Timeline, 10).len(), 1);
}
