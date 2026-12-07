#![cfg(any(windows, target_os = "linux"))]
//! Import pipeline tests (task 25.H). Test IDs refer to phase-01-design.md section 6.

use pme_catalog::{CatalogReader, ContentHash, MetadataStatus, ReplicaState, Role, Tier};
use pme_import::{FileOutcome, ImportOptions, ImportReport, Importer};
use pme_storage::{OriginalObjects, VerifyResult};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::fs;
use std::io::{BufRead, BufReader};
#[cfg(windows)]
use std::os::windows::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, SystemTime};

static N: AtomicU32 = AtomicU32::new(0);
const WORKER: &str = env!("CARGO_BIN_EXE_pme_worker");

/// A scratch area with a library, a source folder and non-ASCII, spaced names.
struct Area {
    root: PathBuf,
}
impl Area {
    fn new() -> Area {
        let root = std::env::temp_dir().join(format!(
            "pme import tên {}-{}",
            std::process::id(),
            N.fetch_add(1, Ordering::SeqCst)
        ));
        fs::create_dir_all(root.join("nguồn ảnh")).unwrap();
        Area { root }
    }
    fn lib(&self) -> PathBuf {
        self.root.join("library")
    }
    fn src(&self) -> PathBuf {
        self.root.join("nguồn ảnh")
    }
    fn importer(&self) -> Importer {
        self.importer_with(ImportOptions::default())
    }
    fn importer_with(&self, o: ImportOptions) -> Importer {
        Importer::open(&self.lib(), Path::new(WORKER), o).unwrap()
    }
}
impl Drop for Area {
    fn drop(&mut self) {
        clear_readonly(&self.root);
        let _ = fs::remove_dir_all(&self.root);
    }
}

#[allow(clippy::permissions_set_readonly_false)] // test cleanup only
fn clear_readonly(p: &Path) {
    if let Ok(rd) = fs::read_dir(p) {
        for e in rd.flatten() {
            let path = e.path();
            if path.is_dir() {
                clear_readonly(&path);
            } else if let Ok(m) = fs::metadata(&path) {
                let mut perm = m.permissions();
                perm.set_readonly(false);
                let _ = fs::set_permissions(&path, perm);
            }
        }
    }
}

fn sha(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

fn data(seed: u64, len: usize) -> Vec<u8> {
    let mut s = seed.wrapping_mul(0x9E3779B97F4A7C15) | 1;
    (0..len)
        .map(|_| {
            s ^= s << 13;
            s ^= s >> 7;
            s ^= s << 17;
            s as u8
        })
        .collect()
}

fn jpeg(seed: u64) -> Vec<u8> {
    let mut v = vec![0xFF, 0xD8, 0xFF, 0xE0];
    v.extend(data(seed, 5_000));
    v
}

fn bx(typ: &[u8; 4], body: &[u8]) -> Vec<u8> {
    let mut v = ((body.len() + 8) as u32).to_be_bytes().to_vec();
    v.extend_from_slice(typ);
    v.extend_from_slice(body);
    v
}

/// A small valid MP4: 4 s, 640x480, created 2021-01-01T00:00:00Z.
fn mp4() -> Vec<u8> {
    let mut mvhd = vec![0u8; 100];
    let created = (1_609_459_200u64 + 2_082_844_800) as u32;
    mvhd[4..8].copy_from_slice(&created.to_be_bytes());
    mvhd[12..16].copy_from_slice(&1000u32.to_be_bytes());
    mvhd[16..20].copy_from_slice(&4000u32.to_be_bytes());
    let mut tkhd = vec![0u8; 84];
    tkhd[76..80].copy_from_slice(&(640u32 << 16).to_be_bytes());
    tkhd[80..84].copy_from_slice(&(480u32 << 16).to_be_bytes());
    let moov = bx(
        b"moov",
        &[bx(b"mvhd", &mvhd), bx(b"trak", &bx(b"tkhd", &tkhd))].concat(),
    );
    [
        bx(b"ftyp", b"isom\0\0\0\0isom"),
        bx(b"mdat", &[0u8; 4096]),
        moov,
    ]
    .concat()
}

fn write(p: &Path, bytes: &[u8]) {
    fs::create_dir_all(p.parent().unwrap()).unwrap();
    fs::write(p, bytes).unwrap();
}

type Snap = BTreeMap<PathBuf, (u64, SystemTime, String)>;

fn snapshot(root: &Path) -> Snap {
    fn walk(base: &Path, dir: &Path, out: &mut Snap) {
        for e in fs::read_dir(dir).unwrap().flatten() {
            let p = e.path();
            if p.is_dir() {
                walk(base, &p, out);
            } else {
                let m = fs::metadata(&p).unwrap();
                out.insert(
                    p.strip_prefix(base).unwrap().to_path_buf(),
                    (m.len(), m.modified().unwrap(), sha(&fs::read(&p).unwrap())),
                );
            }
        }
    }
    let mut out = Snap::new();
    walk(root, root, &mut out);
    out
}

fn outcome<'a>(r: &'a ImportReport, name: &str) -> &'a FileOutcome {
    &r.files
        .iter()
        .find(|f| {
            f.path
                .file_name()
                .unwrap()
                .to_string_lossy()
                .eq_ignore_ascii_case(name)
        })
        .unwrap_or_else(|| panic!("{name} not in report"))
        .outcome
}

fn metadata_of(r: &ImportReport, name: &str) -> (MetadataStatus, Option<String>) {
    match outcome(r, name) {
        FileOutcome::Imported {
            metadata, reason, ..
        } => (*metadata, reason.clone()),
        other => panic!("{name}: {other:?}"),
    }
}

fn assert_healthy_library(imp: &Importer) {
    let c = imp.catalog();
    assert!(
        c.verify_integrity().unwrap().is_empty(),
        "{:?}",
        c.verify_integrity()
    );
    let (_, problems) = c.verify_audit_chain().unwrap();
    assert!(problems.is_empty(), "{problems:?}");
    for h in c.list_stored_objects().unwrap() {
        assert_eq!(imp.store().verify(&h).unwrap(), VerifyResult::Match);
        assert_eq!(
            c.replica_state(&h, "local-primary").unwrap(),
            Some(ReplicaState::Healthy)
        );
    }
}

#[test]
fn imports_photos_videos_and_sidecars_and_skips_the_rest() {
    let a = Area::new();
    let s = a.src();
    write(&s.join("a.jpg"), &jpeg(1));
    write(&s.join("sub").join("d.JPG"), &jpeg(2));
    write(
        &s.join("c.png"),
        &[
            &[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A][..],
            &data(3, 100),
        ]
        .concat(),
    );
    write(&s.join("b.CR2"), &[&b"II*\0"[..], &data(4, 100)].concat());
    write(&s.join("v.mp4"), &mp4());
    write(
        &s.join("clip.mkv"),
        &[&[0x1A, 0x45, 0xDF, 0xA3][..], &data(5, 100)].concat(),
    );
    write(&s.join("a.xmp"), b"<x:xmpmeta/>");
    write(&s.join("notes.txt"), b"not media");
    write(&s.join("tool.exe"), b"MZ not media");
    let mut imp = a.importer();
    assert_eq!(imp.sandbox_problem(), None);
    let r = imp.import_folder(&s).unwrap();
    let c = &r.counts;
    assert_eq!(
        (
            c.imported,
            c.skipped_not_media,
            c.failed,
            c.already_imported
        ),
        (7, 2, 0, 0),
        "{r:#?}"
    );
    assert_eq!(c.extracted, 1);

    // Metadata: the MP4 is read in the sandbox, everything else is file time only.
    assert_eq!(metadata_of(&r, "v.mp4").0, MetadataStatus::Extracted);
    for n in ["a.jpg", "d.jpg", "c.png", "b.cr2", "clip.mkv", "a.xmp"] {
        assert_eq!(metadata_of(&r, n).0, MetadataStatus::FileTimeOnly, "{n}");
    }
    let FileOutcome::Imported { asset_id, .. } = outcome(&r, "v.mp4") else {
        panic!()
    };
    let asset = imp.catalog().get_asset(asset_id).unwrap().unwrap();
    assert_eq!(asset.tier, Tier::Standard);
    assert_eq!(asset.components[0].1, Role::Video);
    assert_eq!(asset.captured.as_ref().unwrap().0, "2021-01-01T00:00:00Z");
    assert_eq!(
        asset.captured.as_ref().unwrap().1,
        pme_catalog::TimeSource::Container
    );
    let m = imp
        .catalog()
        .get_metadata(&asset.original_revision_id)
        .unwrap()
        .unwrap();
    assert_eq!(
        (m.duration_ms, m.width, m.height),
        (Some(4000), Some(640), Some(480))
    );
    assert_eq!(m.extractor, "b1-mp4/0.1");

    // Roles, tier and capture-time labels for the rest.
    let roles = |n: &str| {
        let FileOutcome::Imported { asset_id, .. } = outcome(&r, n) else {
            panic!("{n}")
        };
        let a = imp.catalog().get_asset(asset_id).unwrap().unwrap();
        (a.components[0].1, a.tier, a.captured.unwrap().1)
    };
    use pme_catalog::TimeSource::FileTime;
    assert_eq!(roles("a.jpg"), (Role::Jpeg, Tier::Standard, FileTime));
    assert_eq!(roles("b.cr2"), (Role::Raw, Tier::Standard, FileTime));
    assert_eq!(roles("c.png"), (Role::Still, Tier::Standard, FileTime));
    assert_eq!(roles("a.xmp"), (Role::Sidecar, Tier::Standard, FileTime));
    assert_eq!(roles("clip.mkv"), (Role::Video, Tier::Standard, FileTime));

    // Every stored object equals the independently hashed source (preserved byte for byte).
    for f in &r.files {
        if let FileOutcome::Imported { hash, .. } = &f.outcome {
            assert_eq!(
                hash.as_str(),
                sha(&fs::read(&f.path).unwrap()),
                "{}",
                f.path.display()
            );
        }
    }
    assert_healthy_library(&imp);
    let kinds: Vec<String> = imp
        .catalog()
        .list_audit(0, 100)
        .unwrap()
        .into_iter()
        .map(|e| e.kind)
        .collect();
    assert_eq!(kinds.first().unwrap(), "import.started");
    assert_eq!(kinds.last().unwrap(), "import.finished");
    assert_eq!(
        kinds
            .iter()
            .filter(|k| *k == "import.asset-committed")
            .count(),
        7
    );
}

/// T-OR1 / INV-001: import never modifies sources.
#[test]
fn import_never_modifies_the_sources() {
    let a = Area::new();
    let s = a.src();
    for i in 0..12u64 {
        write(
            &s.join(format!("d{}", i % 3)).join(format!("IMG {i}.jpg")),
            &jpeg(i),
        );
    }
    write(&s.join("v.mp4"), &mp4());
    write(&s.join("bad.jpg"), b"not a jpeg");
    write(&s.join("t.txt"), b"text");
    let ro = s.join("readonly.jpg");
    write(&ro, &jpeg(99));
    let mut p = fs::metadata(&ro).unwrap().permissions();
    p.set_readonly(true);
    fs::set_permissions(&ro, p).unwrap();
    let before = snapshot(&s);
    let mut imp = a.importer();
    let r = imp.import_folder(&s).unwrap();
    assert_eq!(r.counts.failed, 0, "{r:#?}");
    assert_eq!(snapshot(&s), before, "a source changed");
    assert!(fs::metadata(&ro).unwrap().permissions().readonly());
    // A second run and a deep check change nothing either.
    imp.import_folder(&s).unwrap();
    assert_eq!(snapshot(&s), before);
    clear_readonly(&s);
}

/// T-ID1 / INV-012: equal bytes under different names are different assets.
#[test]
fn equal_bytes_are_separate_assets_sharing_one_object() {
    let a = Area::new();
    let s = a.src();
    let same = jpeg(7);
    for n in ["one.jpg", "two.jpg", "x/three.jpg", "x/y/four.jpeg"] {
        write(&s.join(n), &same);
    }
    write(&s.join("other.jpg"), &jpeg(8));
    let mut imp = a.importer();
    let r = imp.import_folder(&s).unwrap();
    assert_eq!(r.counts.imported, 5);
    assert_eq!(imp.catalog().count_assets().unwrap(), 5);
    assert_eq!(imp.catalog().count_stored_objects().unwrap(), 2);
    let mut ids: Vec<_> = r
        .files
        .iter()
        .filter_map(|f| match &f.outcome {
            FileOutcome::Imported { asset_id, .. } => Some(asset_id.clone()),
            _ => None,
        })
        .collect();
    ids.sort();
    ids.dedup();
    assert_eq!(ids.len(), 5);
    assert_healthy_library(&imp);
}

/// T-RR1 and T-ID2: re-import is idempotent, across restarts, and a changed file is a new object.
#[test]
fn reimport_is_idempotent_and_a_changed_file_is_new() {
    let a = Area::new();
    let s = a.src();
    for i in 0..6u64 {
        write(&s.join(format!("p{i}.jpg")), &jpeg(i));
    }
    write(&s.join("v.mp4"), &mp4());
    let first_assets;
    {
        let mut imp = a.importer();
        let r1 = imp.import_folder(&s).unwrap();
        assert_eq!(r1.counts.imported, 7);
        first_assets = imp.catalog().count_assets().unwrap();
        let events = imp.catalog().list_audit(0, 1000).unwrap().len();
        let r2 = imp.import_folder(&s).unwrap();
        assert_eq!(
            (r2.counts.imported, r2.counts.already_imported),
            (0, 7),
            "{r2:#?}"
        );
        assert_eq!(imp.catalog().count_assets().unwrap(), first_assets);
        // Only the run's own started and finished events were added.
        assert_eq!(imp.catalog().list_audit(0, 1000).unwrap().len(), events + 2);
    }
    // Restart: same ids, no duplicates.
    let mut imp = a.importer();
    let r3 = imp.import_folder(&s).unwrap();
    assert_eq!((r3.counts.imported, r3.counts.already_imported), (0, 7));
    assert_eq!(imp.catalog().count_assets().unwrap(), first_assets);

    // Deep check hashes everything and still finds nothing new.
    drop(imp);
    let mut deep = a.importer_with(ImportOptions {
        deep_check: true,
        ..Default::default()
    });
    let r4 = deep.import_folder(&s).unwrap();
    assert_eq!(
        (r4.counts.imported, r4.counts.already_imported),
        (0, 7),
        "{r4:#?}"
    );

    // Touching the time of an unchanged file does not create an asset.
    let f = fs::OpenOptions::new()
        .write(true)
        .open(s.join("p0.jpg"))
        .unwrap();
    f.set_modified(SystemTime::now() + Duration::from_secs(5))
        .unwrap();
    drop(f);
    let r5 = deep.import_folder(&s).unwrap();
    assert_eq!(
        (r5.counts.imported, r5.counts.already_imported),
        (0, 7),
        "{r5:#?}"
    );

    // Changing the bytes at the same path adds a new asset and keeps the old one.
    let old_hash = sha(&fs::read(s.join("p1.jpg")).unwrap());
    write(&s.join("p1.jpg"), &jpeg(1000));
    let r6 = deep.import_folder(&s).unwrap();
    assert_eq!(
        (r6.counts.imported, r6.counts.already_imported),
        (1, 6),
        "{r6:#?}"
    );
    assert_eq!(deep.catalog().count_assets().unwrap(), first_assets + 1);
    assert!(
        deep.catalog()
            .list_stored_objects()
            .unwrap()
            .contains(&ContentHash::parse(&old_hash).unwrap()),
        "the old Original was lost"
    );
    assert_healthy_library(&deep);
}

#[cfg(windows)]
#[test]
fn the_same_folder_spelled_with_other_case_is_the_same_source() {
    let a = Area::new();
    write(&a.src().join("Pic.jpg"), &jpeg(1));
    let mut imp = a.importer();
    assert_eq!(imp.import_folder(&a.src()).unwrap().counts.imported, 1);
    let other_case = PathBuf::from(a.src().to_string_lossy().to_uppercase());
    let r = imp.import_folder(&other_case).unwrap();
    assert_eq!(
        (r.counts.imported, r.counts.already_imported),
        (0, 1),
        "{r:#?}"
    );
}

/// T-ID3: sidecars are preserved as their own unattached assets, never merged or dropped.
#[test]
fn sidecars_stay_unattached_and_are_preserved() {
    let a = Area::new();
    let s = a.src();
    write(&s.join("IMG_1.jpg"), &jpeg(1));
    write(&s.join("IMG_1.xmp"), b"<x:xmpmeta>one</x:xmpmeta>");
    write(
        &s.join("IMG_2.xmp"),
        b"<x:xmpmeta>no image for this</x:xmpmeta>",
    );
    write(&s.join("IMG_1.aae"), b"<plist/>");
    let mut imp = a.importer();
    let r = imp.import_folder(&s).unwrap();
    assert_eq!(r.counts.imported, 4);
    assert_eq!(
        imp.catalog().count_assets().unwrap(),
        4,
        "a sidecar was merged into an asset"
    );
    for n in ["IMG_1.xmp", "IMG_2.xmp", "IMG_1.aae"] {
        let FileOutcome::Imported { asset_id, hash, .. } = outcome(&r, n) else {
            panic!()
        };
        let a = imp.catalog().get_asset(asset_id).unwrap().unwrap();
        assert_eq!(
            (a.components.len(), a.components[0].1),
            (1, Role::Sidecar),
            "{n}"
        );
        assert_eq!(imp.store().verify(hash).unwrap(), VerifyResult::Match);
    }
}

/// File type validation: a mismatching or unreadable file is still preserved, never dropped.
#[test]
fn unsupported_and_unparseable_files_are_still_preserved() {
    let a = Area::new();
    let s = a.src();
    let fake_jpg = b"this is text pretending to be a photo".to_vec();
    write(&s.join("fake.jpg"), &fake_jpg);
    write(&s.join("empty.jpg"), b"");
    write(
        &s.join("fake.mp4"),
        b"MZ this is not a video at all, padding padding padding",
    );
    // Looks like MP4 (ftyp) but the moov box claims 4 GB.
    let mut hostile = bx(b"ftyp", b"isom\0\0\0\0isom");
    hostile.extend_from_slice(&0xFFFF_FFF0u32.to_be_bytes());
    hostile.extend_from_slice(b"moov");
    hostile.extend_from_slice(&[0u8; 64]);
    write(&s.join("hostile.mp4"), &hostile);
    // Looks like MP4 but has no moov at all.
    write(
        &s.join("nomoov.mov"),
        &[bx(b"ftyp", b"qt  \0\0\0\0qt  "), bx(b"mdat", &[0u8; 128])].concat(),
    );
    write(&s.join("good.mp4"), &mp4());
    let mut imp = a.importer();
    let r = imp.import_folder(&s).unwrap();
    assert_eq!((r.counts.imported, r.counts.failed), (6, 0), "{r:#?}");

    let (st, why) = metadata_of(&r, "fake.jpg");
    assert_eq!(st, MetadataStatus::Unsupported);
    assert!(why.unwrap().contains(".jpg"));
    assert_eq!(metadata_of(&r, "empty.jpg").0, MetadataStatus::Unsupported);
    assert_eq!(metadata_of(&r, "fake.mp4").0, MetadataStatus::Unsupported);
    assert_eq!(
        metadata_of(&r, "hostile.mp4").0,
        MetadataStatus::Unparseable
    );
    assert_eq!(metadata_of(&r, "nomoov.mov").0, MetadataStatus::Unparseable);
    assert_eq!(
        metadata_of(&r, "good.mp4").0,
        MetadataStatus::Extracted,
        "one bad file must not affect another"
    );
    assert_eq!(
        (
            r.counts.unsupported,
            r.counts.unparseable,
            r.counts.extracted
        ),
        (3, 2, 1)
    );

    // IS-7: the bytes of every one of them are in the store, identical to the source.
    for f in &r.files {
        let FileOutcome::Imported { hash, size, .. } = &f.outcome else {
            panic!()
        };
        assert_eq!(hash.as_str(), sha(&fs::read(&f.path).unwrap()));
        assert_eq!(*size, fs::metadata(&f.path).unwrap().len());
        assert_eq!(imp.store().verify(hash).unwrap(), VerifyResult::Match);
    }
    assert_healthy_library(&imp);
}

#[test]
fn without_a_working_sandbox_nothing_is_parsed_but_everything_is_preserved() {
    // 1. The worker executable does not exist.
    let a = Area::new();
    write(&a.src().join("v.mp4"), &mp4());
    write(&a.src().join("p.jpg"), &jpeg(1));
    let mut imp = Importer::open(
        &a.lib(),
        &a.root.join("no-such-worker.exe"),
        ImportOptions::default(),
    )
    .unwrap();
    assert!(imp.sandbox_problem().is_some());
    let r = imp.import_folder(&a.src()).unwrap();
    assert_eq!((r.counts.imported, r.counts.failed), (2, 0));
    let (st, why) = metadata_of(&r, "v.mp4");
    assert_eq!(st, MetadataStatus::Unparseable);
    assert!(why.unwrap().contains("sandbox unavailable"));
    assert_healthy_library(&imp);

    // 2. Parsing switched off by the caller.
    let b = Area::new();
    write(&b.src().join("v.mp4"), &mp4());
    let mut imp = b.importer_with(ImportOptions {
        parse_metadata: false,
        ..Default::default()
    });
    let r = imp.import_folder(&b.src()).unwrap();
    assert_eq!(metadata_of(&r, "v.mp4").0, MetadataStatus::FileTimeOnly);
}

#[test]
fn a_worker_that_fails_is_recorded_and_the_file_is_kept() {
    // Stand-in for a broken worker: this test executable. It ignores the worker protocol (it
    // prints a test-harness summary or fails), so its output must be rejected.
    let broken = std::env::current_exe().unwrap();
    let a = Area::new();
    write(&a.src().join("v.mp4"), &mp4());
    write(&a.src().join("p.jpg"), &jpeg(3));
    let mut imp = Importer::open(&a.lib(), &broken, ImportOptions::default()).unwrap();
    let r = imp.import_folder(&a.src()).unwrap();
    assert_eq!((r.counts.imported, r.counts.failed), (2, 0), "{r:#?}");
    let (st, why) = metadata_of(&r, "v.mp4");
    assert_eq!(st, MetadataStatus::Unparseable);
    let why = why.unwrap();
    assert!(why.contains("worker"), "{why}");
    assert_eq!(metadata_of(&r, "p.jpg").0, MetadataStatus::FileTimeOnly);
    assert_healthy_library(&imp);
}
/// On Linux, names that differ only in case are different files and both are imported.
#[cfg(target_os = "linux")]
#[test]
fn names_differing_in_case_are_different_files_on_linux() {
    let a = Area::new();
    write(&a.src().join("Pic.jpg"), &jpeg(1));
    write(&a.src().join("PIC.jpg"), &jpeg(2));
    let mut imp = a.importer();
    let r = imp.import_folder(&a.src()).unwrap();
    assert_eq!(r.counts.imported, 2, "{r:#?}");
    let again = imp.import_folder(&a.src()).unwrap();
    assert_eq!(
        (again.counts.imported, again.counts.already_imported),
        (0, 2)
    );
}

/// Keeps a file unreadable for the importer until dropped: locked by another handle on Windows,
/// mode 000 on Linux.
struct Unreadable {
    #[cfg(windows)]
    _lock: fs::File,
    #[cfg(target_os = "linux")]
    path: PathBuf,
}

impl Unreadable {
    fn new(path: &Path) -> Option<Unreadable> {
        #[cfg(windows)]
        {
            Some(Unreadable {
                _lock: fs::OpenOptions::new()
                    .read(true)
                    .share_mode(0)
                    .open(path)
                    .unwrap(),
            })
        }
        #[cfg(target_os = "linux")]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(path, fs::Permissions::from_mode(0o000)).unwrap();
            if fs::File::open(path).is_ok() {
                // Running as root: mode 000 does not stop reading.
                fs::set_permissions(path, fs::Permissions::from_mode(0o644)).unwrap();
                return None;
            }
            Some(Unreadable {
                path: path.to_path_buf(),
            })
        }
    }
}

#[cfg(target_os = "linux")]
impl Drop for Unreadable {
    fn drop(&mut self) {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(&self.path, fs::Permissions::from_mode(0o644));
    }
}

/// T-OR2 / H9: a locked file fails alone; the run goes on; a later run converges.
#[test]
fn one_unreadable_file_does_not_stop_the_run() {
    let a = Area::new();
    let s = a.src();
    for i in 0..4u64 {
        write(&s.join(format!("ok{i}.jpg")), &jpeg(i));
    }
    write(&s.join("locked.jpg"), &jpeg(50));
    let Some(lock) = Unreadable::new(&s.join("locked.jpg")) else {
        eprintln!("cannot make a file unreadable here (root); skipping");
        return;
    };
    let mut imp = a.importer();
    let r = imp.import_folder(&s).unwrap();
    assert_eq!((r.counts.imported, r.counts.failed), (4, 1), "{r:#?}");
    let FileOutcome::Failed { reason } = outcome(&r, "locked.jpg") else {
        panic!()
    };
    assert!(reason.contains("could not store"), "{reason}");
    assert!(
        imp.catalog()
            .list_audit(0, 100)
            .unwrap()
            .iter()
            .any(|e| e.kind == "import.file-failed")
    );
    assert_healthy_library(&imp);
    drop(lock);
    let r2 = imp.import_folder(&s).unwrap();
    assert_eq!(
        (
            r2.counts.imported,
            r2.counts.already_imported,
            r2.counts.failed
        ),
        (1, 4, 0),
        "{r2:#?}"
    );
    assert_eq!(imp.catalog().count_assets().unwrap(), 5);
    assert_healthy_library(&imp);
}

#[test]
fn links_and_junctions_are_not_followed() {
    let a = Area::new();
    let outside = a.root.join("outside");
    write(&outside.join("secret.jpg"), &jpeg(1));
    write(&a.src().join("inside.jpg"), &jpeg(2));
    let link = a.src().join("link-to-outside");
    #[cfg(windows)]
    let ok = Command::new("cmd")
        .args(["/c", "mklink", "/J"])
        .arg(&link)
        .arg(&outside)
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false);
    #[cfg(target_os = "linux")]
    let ok = std::os::unix::fs::symlink(&outside, &link).is_ok();
    if !ok {
        eprintln!("junction could not be created here; skipping the link assertion");
        return;
    }
    let mut imp = a.importer();
    let r = imp.import_folder(&a.src()).unwrap();
    assert_eq!(r.counts.imported, 1, "{r:#?}");
    assert!(
        r.skipped_entries
            .iter()
            .any(|(p, _)| p.ends_with("link-to-outside")),
        "{:?}",
        r.skipped_entries
    );
    assert!(outside.join("secret.jpg").exists());
    #[cfg(windows)]
    let _ = Command::new("cmd")
        .args(["/c", "rmdir"])
        .arg(&link)
        .output();
}

/// T-CR1 / H10: an object stored before a crash is reported, kept, and adopted by the next run.
#[test]
fn orphans_and_missing_objects_are_reported_and_never_deleted() {
    let a = Area::new();
    let s = a.src();
    write(&s.join("a.jpg"), &jpeg(1));
    write(&s.join("b.jpg"), &jpeg(2));
    let mut imp = a.importer();
    imp.import_folder(&s).unwrap();
    let clean = imp.reconcile().unwrap();
    assert!(
        clean.orphan_objects.is_empty()
            && clean.missing_objects.is_empty()
            && clean.foreign_entries.is_empty()
    );

    // As if the process died after the Put and before the commit.
    let crashed = jpeg(3);
    write(&s.join("c.jpg"), &crashed);
    let put = imp.store().put_file(&s.join("c.jpg"), None).unwrap();
    // As if an object file had been lost.
    let FileOutcome::Imported { hash: lost, .. } = outcome(
        &imp.import_folder(&s).unwrap_or_else(|_| unreachable!()),
        "c.jpg",
    )
    .clone() else {
        panic!("c.jpg should be imported by the second run (it adopts the stored object)")
    };
    assert_eq!(lost, put.hash, "the next run must adopt the orphan");
    assert!(imp.reconcile().unwrap().orphan_objects.is_empty());

    // Now a true orphan that no source refers to, and a missing object.
    let orphan = imp
        .store()
        .put_file(
            &{
                write(&a.root.join("loose.bin"), &data(9, 777));
                a.root.join("loose.bin")
            },
            None,
        )
        .unwrap();
    let victim = jpeg(1);
    let victim_hash = ContentHash::parse(&sha(&victim)).unwrap();
    let h = victim_hash.as_str();
    let victim_path = a
        .lib()
        .join("originals")
        .join("sha256")
        .join(&h[0..2])
        .join(&h[2..4])
        .join(h);
    clear_readonly(&a.lib().join("originals"));
    fs::remove_file(&victim_path).unwrap();
    let before = snapshot(&a.lib().join("originals").join("sha256"));
    let rec = imp.reconcile().unwrap();
    assert_eq!(rec.orphan_objects, vec![orphan.hash.clone()]);
    assert_eq!(rec.missing_objects, vec![victim_hash.clone()]);
    assert_eq!(
        snapshot(&a.lib().join("originals").join("sha256")),
        before,
        "reconcile changed the store"
    );
    let kinds: Vec<String> = imp
        .catalog()
        .list_audit(0, 1000)
        .unwrap()
        .into_iter()
        .map(|e| e.kind)
        .collect();
    assert!(
        kinds.contains(&"orphan-detected".to_string())
            && kinds.contains(&"object-missing".to_string())
    );
    assert!(imp.catalog().verify_audit_chain().unwrap().1.is_empty());
}

/// Child of `a_killed_import_leaves_a_consistent_library`.
#[test]
#[ignore = "child of a_killed_import_leaves_a_consistent_library; not a standalone test"]
fn child_import_forever() {
    let lib = PathBuf::from(std::env::var("PME_CHILD_LIB").expect("run through the parent test"));
    let src = PathBuf::from(std::env::var("PME_CHILD_SRC").unwrap());
    let mut imp = Importer::open(&lib, Path::new(WORKER), ImportOptions::default()).unwrap();
    println!("READY");
    let _ = imp.import_folder(&src);
}

/// T-CR1..T-CR4: kill the importer in the middle of a run; the library stays consistent and a
/// second run converges to exactly one asset per file.
#[test]
fn a_killed_import_leaves_a_consistent_library() {
    let a = Area::new();
    let s = a.src();
    let total = 1200u64;
    for i in 0..total {
        write(
            &s.join(format!("d{}", i % 20)).join(format!("f{i}.jpg")),
            &jpeg(i),
        );
    }
    let mut child = Command::new(std::env::current_exe().unwrap())
        .args([
            "child_import_forever",
            "--exact",
            "--ignored",
            "--nocapture",
        ])
        .env("PME_CHILD_LIB", a.lib())
        .env("PME_CHILD_SRC", &s)
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let mut out = BufReader::new(child.stdout.take().unwrap());
    let mut line = String::new();
    loop {
        line.clear();
        assert!(
            out.read_line(&mut line).unwrap() > 0,
            "child ended before it was ready"
        );
        if line.trim() == "READY" {
            break;
        }
    }
    // Wait until some files are committed, then kill the process without warning.
    let db = a.lib().join("catalog.db");
    let started = std::time::Instant::now();
    let mut seen = 0;
    while seen < 25 {
        assert!(
            started.elapsed() < Duration::from_secs(120),
            "child made no progress"
        );
        std::thread::sleep(Duration::from_millis(5));
        if let Ok(r) = CatalogReader::open(&db) {
            seen = r.count_assets().unwrap_or(0);
        }
    }
    child.kill().unwrap();
    child.wait().unwrap();

    // The library opens (the lock died with the process) and is consistent.
    let mut imp = a.importer();
    let killed_at = imp.catalog().count_assets().unwrap();
    assert!(killed_at >= 25, "{killed_at}");
    assert!(
        killed_at < total,
        "the child finished before it was killed; the test proved nothing"
    );
    assert!(imp.catalog().verify_integrity().unwrap().is_empty());
    assert!(imp.catalog().verify_audit_chain().unwrap().1.is_empty());
    let rec = imp.reconcile().unwrap();
    assert!(rec.missing_objects.is_empty(), "{rec:?}");
    assert!(rec.foreign_entries.is_empty(), "{rec:?}");
    assert!(
        rec.orphan_objects.len() <= 1,
        "at most the one in-flight file: {rec:?}"
    );

    // Re-running converges: one asset per file, nothing duplicated, nothing lost.
    let r = imp.import_folder(&s).unwrap();
    assert_eq!(r.counts.failed, 0, "{:?}", r.counts);
    assert_eq!(r.counts.imported + r.counts.already_imported, total);
    assert_eq!(imp.catalog().count_assets().unwrap(), total);
    assert!(imp.reconcile().unwrap().orphan_objects.is_empty());
    assert_healthy_library(&imp);
    // Staging leftovers from the killed Put are reported, never mistaken for objects.
    assert!(imp.store().list_staging().unwrap().len() <= 1);
}

#[test]
fn a_missing_folder_is_an_error_and_a_second_writer_is_refused() {
    let a = Area::new();
    let mut imp = a.importer();
    assert!(imp.import_folder(&a.root.join("does-not-exist")).is_err());
    assert!(
        Importer::open(&a.lib(), Path::new(WORKER), ImportOptions::default()).is_err(),
        "single writer"
    );
    let file = a.root.join("plain.txt");
    write(&file, b"x");
    assert!(imp.import_folder(&file).is_err(), "a file is not a folder");
}

#[test]
fn a_file_selection_imports_exactly_those_files() {
    let a = Area::new();
    let s = a.src();
    write(&s.join("keep1.jpg"), &jpeg(1));
    write(&s.join("sub").join("keep2.mp4"), &mp4());
    write(&s.join("not-selected.jpg"), &jpeg(2));
    let mut imp = a.importer();
    let picked = vec![
        s.join("keep1.jpg"),
        s.join("sub").join("keep2.mp4"),
        s.join("missing.jpg"),
        s.join("sub"),
    ];
    let before = snapshot(&s);
    let r = imp.import_files(&s, &picked).unwrap();
    assert_eq!(r.counts.imported, 2, "{r:#?}");
    assert_eq!(
        r.skipped_entries.len(),
        2,
        "a missing file and a folder are skipped entries"
    );
    assert_eq!(imp.catalog().count_assets().unwrap(), 2);
    assert_eq!(metadata_of(&r, "keep2.mp4").0, MetadataStatus::Extracted);
    assert!(r.files.iter().all(|f| f.elapsed > Duration::ZERO));
    assert_eq!(snapshot(&s), before);
    // The same selection again imports nothing; the folder import then adds only the rest.
    assert_eq!(
        imp.import_files(&s, &picked)
            .unwrap()
            .counts
            .already_imported,
        2
    );
    let rest = imp.import_folder(&s).unwrap();
    assert_eq!(
        (rest.counts.imported, rest.counts.already_imported),
        (1, 2),
        "{rest:#?}"
    );
}

fn own_profile(tag: &str) -> ImportOptions {
    ImportOptions {
        sandbox_profile: format!("pme.test.{tag}.{}", std::process::id()),
        ..Default::default()
    }
}

/// 25.K.1: uninstall removes the sandbox folder and the AppContainer profile, and nothing else.
#[test]
fn removing_the_sandbox_leaves_the_library_intact() {
    let a = Area::new();
    write(&a.src().join("v.mp4"), &mp4());
    write(&a.src().join("p.jpg"), &jpeg(1));
    let opts = own_profile("uninstall");
    let profile = opts.sandbox_profile.clone();
    {
        let mut imp = a.importer_with(opts.clone());
        let r = imp.import_folder(&a.src()).unwrap();
        assert_eq!(metadata_of(&r, "v.mp4").0, MetadataStatus::Extracted);
    }
    assert_eq!(
        pme_sandbox::profile_exists(&profile).unwrap(),
        cfg!(windows)
    );
    assert!(
        a.lib()
            .join("sandbox")
            .join("tool")
            .join(pme_import::uninstall::WORKER_FILE)
            .exists()
    );
    let keep = |s: &Snap| -> Snap {
        s.iter()
            .filter(|(p, _)| !p.starts_with("sandbox"))
            .map(|(p, v)| (p.clone(), v.clone()))
            .collect()
    };
    let lib_before = keep(&snapshot(&a.lib()));
    let src_before = snapshot(&a.src());

    let r = pme_import::remove_sandbox(&[a.lib()], &profile).unwrap();
    assert_eq!(r.folders_removed, vec![a.lib()]);
    assert_eq!(
        r.profile_removed,
        cfg!(windows),
        "nothing to remove on Linux"
    );
    assert!(!a.lib().join("sandbox").exists());
    assert!(!pme_sandbox::profile_exists(&profile).unwrap());
    assert_eq!(keep(&snapshot(&a.lib())), lib_before, "the library changed");
    assert_eq!(snapshot(&a.src()), src_before, "a source changed");

    // Harmless a second time.
    let again = pme_import::remove_sandbox(&[a.lib()], &profile).unwrap();
    assert!(again.folders_removed.is_empty() && !again.profile_removed);
    assert_eq!(again.folders_absent, vec![a.lib()]);

    // The library still opens; the sandbox is installed again on demand. Clean up afterwards.
    {
        let imp = a.importer_with(opts);
        assert_eq!(imp.sandbox_problem(), None);
        assert_eq!(imp.catalog().count_assets().unwrap(), 2);
    }
    pme_import::remove_sandbox(&[a.lib()], &profile).unwrap();
}

#[test]
fn removal_refuses_a_sandbox_folder_with_unknown_files() {
    let a = Area::new();
    let opts = own_profile("refuse");
    let profile = opts.sandbox_profile.clone();
    drop(a.importer_with(opts));
    let stray = a.lib().join("sandbox").join("tool").join("user-notes.txt");
    fs::write(&stray, b"not ours").unwrap();
    let err = pme_import::remove_sandbox(&[a.lib()], &profile).unwrap_err();
    assert!(
        matches!(err, pme_import::RemovalError::UnexpectedContent(_)),
        "{err}"
    );
    assert!(
        stray.exists()
            && a.lib()
                .join("sandbox")
                .join("tool")
                .join(pme_import::uninstall::WORKER_FILE)
                .exists()
    );
    assert!(
        pme_sandbox::profile_exists(&profile).unwrap() == cfg!(windows),
        "the profile must stay when nothing was removed"
    );
    fs::remove_file(&stray).unwrap();
    assert!(
        pme_import::remove_sandbox(&[a.lib()], &profile)
            .unwrap()
            .profile_removed
            == cfg!(windows)
    );
}

/// 26.B: an edited file becomes revision 2; the Original, its object and the sources are untouched;
/// a later folder import of the edited file creates no asset.
#[test]
fn an_edited_file_becomes_the_next_revision() {
    let a = Area::new();
    let s = a.src();
    write(&s.join("clip.mp4"), &mp4());
    let mut imp = a.importer();
    let r = imp.import_folder(&s).unwrap();
    let FileOutcome::Imported {
        asset_id,
        hash: original_hash,
        ..
    } = outcome(&r, "clip.mp4").clone()
    else {
        panic!()
    };
    let edits = a.root.join("edits");
    let mut edited = mp4();
    edited.extend_from_slice(&bx(b"free", b"edited"));
    write(&edits.join("clip-edit.mp4"), &edited);
    let before_src = snapshot(&s);
    let before_edit = snapshot(&edits);
    let added = imp
        .add_revision(&asset_id, &edits.join("clip-edit.mp4"))
        .unwrap();
    assert_eq!(added.revision.revision_number, 2);
    assert_eq!(
        added.metadata,
        MetadataStatus::Extracted,
        "metadata of the revision comes from the sandbox"
    );
    assert_eq!(added.hash.as_str(), sha(&edited));
    assert_eq!(snapshot(&s), before_src);
    assert_eq!(snapshot(&edits), before_edit, "the edited source changed");
    assert_eq!(
        imp.store().verify(&original_hash).unwrap(),
        VerifyResult::Match
    );
    assert_eq!(
        imp.store().verify(&added.hash).unwrap(),
        VerifyResult::Match
    );
    let revs = imp.catalog().list_revisions(&asset_id).unwrap();
    assert_eq!(revs.len(), 2);
    assert_eq!(
        (revs[0].content_hash.clone(), revs[1].content_hash.clone()),
        (original_hash.clone(), added.hash.clone())
    );
    // The asset keeps the Original's capture time; the container time of the edit is recorded too.
    let asset = imp.catalog().get_asset(&asset_id).unwrap().unwrap();
    assert_eq!(asset.captured.unwrap().0, "2021-01-01T00:00:00Z");
    // The same edited file again is refused; importing the folder of edits creates no asset.
    assert!(
        imp.add_revision(&asset_id, &edits.join("clip-edit.mp4"))
            .is_err()
    );
    let again = imp.import_folder(&edits).unwrap();
    assert_eq!(
        (again.counts.imported, again.counts.already_imported),
        (0, 1),
        "{again:#?}"
    );
    assert_eq!(imp.catalog().count_assets().unwrap(), 1);
    // Bytes equal to the current revision, and non-media files, are refused.
    write(&edits.join("copy-of-edit.mp4"), &edited);
    assert!(
        imp.add_revision(&asset_id, &edits.join("copy-of-edit.mp4"))
            .is_err()
    );
    write(&edits.join("notes.txt"), b"text");
    assert!(
        imp.add_revision(&asset_id, &edits.join("notes.txt"))
            .is_err()
    );
    assert!(
        imp.add_revision("no-such-asset", &s.join("clip.mp4"))
            .is_err()
    );
    assert_eq!(imp.catalog().list_revisions(&asset_id).unwrap().len(), 2);
    assert_healthy_library(&imp);
}

/// U5: progress is reported once before the first file and once after each file.
#[test]
fn progress_is_reported_after_each_file() {
    use std::sync::{Arc, Mutex};
    let a = Area::new();
    for i in 0..5u64 {
        write(&a.src().join(format!("p{i}.jpg")), &jpeg(i));
    }
    write(&a.src().join("notes.txt"), b"x");
    let seen = Arc::new(Mutex::new(Vec::new()));
    let sink = seen.clone();
    let mut imp = a.importer();
    imp.set_progress(Some(Box::new(move |p| {
        sink.lock().unwrap().push(p.clone())
    })));
    let r = imp.import_folder(&a.src()).unwrap();
    let seen = seen.lock().unwrap();
    assert_eq!(seen.len(), 7, "start plus six files");
    assert_eq!((seen[0].total, seen[0].done), (6, 0));
    assert!(seen.windows(2).all(|w| w[1].done == w[0].done + 1));
    assert_eq!(seen.last().unwrap().counts, r.counts);
    assert_eq!(seen.last().unwrap().counts.imported, 5);
}
