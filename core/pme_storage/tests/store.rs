//! Storage driver tests (task 25.G). Test IDs refer to phase-01-design.md section 6.

use pme_storage::*;
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::fs::{self, OpenOptions};
use std::io::{self, BufRead, BufReader, Cursor, Read};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, SystemTime};

static N: AtomicU32 = AtomicU32::new(0);

/// Scratch directory with spaces and non-ASCII characters in its name.
struct Dir(PathBuf);
impl Dir {
    fn new() -> Dir {
        let p = std::env::temp_dir().join(format!(
            "pme storage tên-ảnh {}-{}",
            std::process::id(),
            N.fetch_add(1, Ordering::SeqCst)
        ));
        fs::create_dir_all(&p).unwrap();
        Dir(p)
    }
    fn originals(&self) -> PathBuf {
        self.0.join("originals")
    }
    fn derived(&self) -> PathBuf {
        self.0.join("derived")
    }
    fn store(&self) -> OriginalStore {
        OriginalStore::open(&self.originals()).unwrap()
    }
}
impl Drop for Dir {
    fn drop(&mut self) {
        // Stored Originals are read-only; clear the flag so the scratch tree can be removed.
        clear_readonly(&self.0);
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[allow(clippy::permissions_set_readonly_false)] // test cleanup and deliberate tampering only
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

fn object_path(store_root: &Path, hash: &str) -> PathBuf {
    store_root
        .join("sha256")
        .join(&hash[0..2])
        .join(&hash[2..4])
        .join(hash)
}

fn put(s: &OriginalStore, bytes: &[u8]) -> Put {
    s.put(&mut Cursor::new(bytes.to_vec()), None).unwrap()
}

fn staging_empty(s: &OriginalStore) -> bool {
    s.list_staging().unwrap().is_empty()
}

/// Snapshot of every file under `root`: relative path -> (size, modified time, content hash).
fn snapshot(root: &Path) -> BTreeMap<PathBuf, (u64, SystemTime, String)> {
    fn walk(base: &Path, dir: &Path, out: &mut BTreeMap<PathBuf, (u64, SystemTime, String)>) {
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
    let mut out = BTreeMap::new();
    walk(root, root, &mut out);
    out
}

#[test]
fn known_vector_layout_and_read_back() {
    let d = Dir::new();
    let s = d.store();
    let r = put(&s, b"abc");
    let expected = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
    assert_eq!(r.hash.as_str(), expected);
    assert_eq!((r.size, r.outcome), (3, PutOutcome::Created));
    let p = object_path(&d.originals(), expected);
    assert_eq!(fs::read(&p).unwrap(), b"abc");
    assert!(fs::metadata(&p).unwrap().permissions().readonly());
    assert_eq!(s.stat(&r.hash).unwrap(), Some(3));
    assert_eq!(s.verify(&r.hash).unwrap(), VerifyResult::Match);
    let mut got = Vec::new();
    s.open(&r.hash).unwrap().read_to_end(&mut got).unwrap();
    assert_eq!(got, b"abc");
    assert_eq!(s.enumerate().unwrap().objects, vec![r.hash.clone()]);
    assert!(staging_empty(&s));
    // The empty file is a valid object.
    let e = put(&s, b"");
    assert_eq!(
        e.hash.as_str(),
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );
    assert_eq!(s.verify(&e.hash).unwrap(), VerifyResult::Match);
}

/// Contract any `OriginalObjects` adapter must satisfy.
fn contract<S: OriginalObjects>(s: &S) {
    let a = data(1, 100_000);
    let first = s.put(&mut Cursor::new(a.clone()), None).unwrap();
    assert_eq!(first.outcome, PutOutcome::Created);
    assert_eq!(first.hash.as_str(), sha(&a));
    let again = s
        .put(&mut Cursor::new(a.clone()), Some(&first.hash))
        .unwrap();
    assert_eq!(again.outcome, PutOutcome::AlreadyPresent);
    let wrong = ContentHash::parse(&sha(b"other")).unwrap();
    assert!(matches!(
        s.put(&mut Cursor::new(a.clone()), Some(&wrong)),
        Err(Error::HashMismatch { .. })
    ));
    let mut back = Vec::new();
    s.open(&first.hash).unwrap().read_to_end(&mut back).unwrap();
    assert_eq!(back, a);
    assert_eq!(s.stat(&first.hash).unwrap(), Some(a.len() as u64));
    assert_eq!(s.stat(&wrong).unwrap(), None);
    assert_eq!(s.verify(&first.hash).unwrap(), VerifyResult::Match);
    assert_eq!(s.verify(&wrong).unwrap(), VerifyResult::Missing);
    assert!(matches!(s.open(&wrong), Err(Error::NotFound)));
    let b = s.put(&mut Cursor::new(data(2, 10)), None).unwrap();
    let list = s.enumerate().unwrap().objects;
    assert_eq!(list.len(), 2);
    assert!(
        list.windows(2).all(|w| w[0].as_str() < w[1].as_str()),
        "sorted"
    );
    assert!(list.contains(&first.hash) && list.contains(&b.hash));
    let c = s.describe();
    assert!(
        c.write_once
            && !c.authority_epoch_enforcement
            && !c.replicated
            && !c.encrypted_by_application
    );
}

#[test]
fn original_store_satisfies_the_port_contract() {
    let d = Dir::new();
    contract(&d.store());
}

/// A second Put of the same content never touches the stored file (write-once).
#[test]
fn second_put_does_not_touch_the_stored_object() {
    let d = Dir::new();
    let s = d.store();
    let bytes = data(3, 300_000);
    let first = put(&s, &bytes);
    let before = snapshot(&d.originals());
    std::thread::sleep(Duration::from_millis(30));
    let second = put(&s, &bytes);
    assert_eq!(second.outcome, PutOutcome::AlreadyPresent);
    assert_eq!(
        snapshot(&d.originals()),
        before,
        "an existing object changed"
    );
    assert_eq!(first.hash, second.hash);
    assert!(staging_empty(&s));
}

/// T-OR3: no write path to an Original, and tampering is detected.
#[test]
fn originals_cannot_be_written_and_tampering_is_detected() {
    let d = Dir::new();
    let s = d.store();
    let r = put(&s, &data(4, 50_000));
    let p = object_path(&d.originals(), r.hash.as_str());
    // Direct write-open and overwrite are refused while the attribute is set.
    assert!(OpenOptions::new().write(true).open(&p).is_err());
    assert!(fs::write(&p, b"overwrite").is_err());
    assert!(OpenOptions::new().append(true).open(&p).is_err());
    assert_eq!(s.verify(&r.hash).unwrap(), VerifyResult::Match);
    // The owner can clear the flag and change the bytes. The driver does not prevent that, but
    // Verify detects every kind of change.
    clear_readonly(&d.originals());
    let original = fs::read(&p).unwrap();
    let mut flipped = original.clone();
    flipped[25_000] ^= 1;
    fs::write(&p, &flipped).unwrap();
    assert!(matches!(
        s.verify(&r.hash).unwrap(),
        VerifyResult::Mismatch { .. }
    ));
    fs::write(&p, &original[..original.len() - 1]).unwrap();
    assert!(matches!(
        s.verify(&r.hash).unwrap(),
        VerifyResult::Mismatch { .. }
    ));
    fs::write(&p, [&original[..], b"x"].concat()).unwrap();
    assert!(matches!(
        s.verify(&r.hash).unwrap(),
        VerifyResult::Mismatch { .. }
    ));
    fs::write(&p, &original).unwrap();
    assert_eq!(s.verify(&r.hash).unwrap(), VerifyResult::Match);
    fs::remove_file(&p).unwrap();
    assert_eq!(s.verify(&r.hash).unwrap(), VerifyResult::Missing);
}

/// A damaged object is never overwritten by a later Put (S5).
#[test]
fn damaged_existing_object_is_reported_not_healed() {
    let d = Dir::new();
    let s = d.store();
    let bytes = data(5, 10_000);
    let r = put(&s, &bytes);
    let p = object_path(&d.originals(), r.hash.as_str());
    clear_readonly(&d.originals());
    fs::write(&p, &bytes[..5_000]).unwrap();
    let err = s.put(&mut Cursor::new(bytes.clone()), None).err().unwrap();
    assert!(
        matches!(
            err,
            Error::StoredObjectDamaged {
                existing: 5_000,
                given: 10_000,
                ..
            }
        ),
        "{err}"
    );
    assert_eq!(
        fs::read(&p).unwrap(),
        &bytes[..5_000],
        "damaged object was overwritten or removed"
    );
    assert!(staging_empty(&s));
}

#[test]
fn wrong_expected_hash_publishes_nothing() {
    let d = Dir::new();
    let s = d.store();
    let bytes = data(6, 70_000);
    let wrong = ContentHash::parse(&sha(b"not these bytes")).unwrap();
    let err = s
        .put(&mut Cursor::new(bytes.clone()), Some(&wrong))
        .err()
        .unwrap();
    assert!(matches!(err, Error::HashMismatch { .. }));
    assert!(s.enumerate().unwrap().objects.is_empty());
    assert!(s.enumerate().unwrap().foreign.is_empty());
    assert!(staging_empty(&s));
    // The right hash then works.
    let right = ContentHash::parse(&sha(&bytes)).unwrap();
    assert_eq!(
        s.put(&mut Cursor::new(bytes), Some(&right))
            .unwrap()
            .outcome,
        PutOutcome::Created
    );
}

struct FailsAfter {
    inner: Cursor<Vec<u8>>,
    left: usize,
}
impl Read for FailsAfter {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        if self.left == 0 {
            return Err(io::Error::other("injected read failure"));
        }
        let n = buf.len().min(self.left);
        let got = self.inner.read(&mut buf[..n])?;
        self.left -= got;
        Ok(got)
    }
}

/// T-OR2 (storage part): a failing input leaves nothing visible and no staging junk.
#[test]
fn failing_input_publishes_nothing_and_cleans_up() {
    let d = Dir::new();
    let s = d.store();
    let bytes = data(7, 3_000_000);
    for cut in [0usize, 1, 4096, 1_500_000, 2_999_999] {
        let mut r = FailsAfter {
            inner: Cursor::new(bytes.clone()),
            left: cut,
        };
        let err = s.put(&mut r, None).err().unwrap();
        assert!(matches!(err, Error::Io(_)), "cut {cut}: {err}");
        assert!(s.enumerate().unwrap().objects.is_empty(), "cut {cut}");
        assert!(staging_empty(&s), "cut {cut}: staging file left behind");
    }
    assert_eq!(put(&s, &bytes).outcome, PutOutcome::Created);
}

#[test]
fn concurrent_puts_of_the_same_content_create_one_object() {
    let d = Dir::new();
    let s = d.store();
    let bytes = data(8, 4_000_000);
    let outcomes: Vec<PutOutcome> = std::thread::scope(|sc| {
        let hs: Vec<_> = (0..8)
            .map(|_| {
                sc.spawn(|| {
                    s.put(&mut Cursor::new(bytes.clone()), None)
                        .unwrap()
                        .outcome
                })
            })
            .collect();
        hs.into_iter().map(|h| h.join().unwrap()).collect()
    });
    assert_eq!(
        outcomes
            .iter()
            .filter(|o| **o == PutOutcome::Created)
            .count(),
        1,
        "{outcomes:?}"
    );
    assert_eq!(
        outcomes
            .iter()
            .filter(|o| **o == PutOutcome::AlreadyPresent)
            .count(),
        7
    );
    let list = s.enumerate().unwrap();
    assert_eq!(list.objects.len(), 1);
    assert!(list.foreign.is_empty());
    assert_eq!(s.verify(&list.objects[0]).unwrap(), VerifyResult::Match);
    assert!(staging_empty(&s));
}

#[test]
fn concurrent_puts_of_distinct_content_all_verify() {
    let d = Dir::new();
    let s = d.store();
    std::thread::scope(|sc| {
        for i in 0..8u64 {
            let s = &s;
            sc.spawn(move || {
                for j in 0..10u64 {
                    s.put(
                        &mut Cursor::new(data(100 + i * 10 + j, 20_000 + j as usize)),
                        None,
                    )
                    .unwrap();
                }
            });
        }
    });
    let list = s.enumerate().unwrap();
    assert_eq!(list.objects.len(), 80);
    for h in &list.objects {
        assert_eq!(s.verify(h).unwrap(), VerifyResult::Match);
    }
    assert!(staging_empty(&s));
}

#[test]
fn enumerate_reports_foreign_entries_and_leaves_them_alone() {
    let d = Dir::new();
    let s = d.store();
    let good = put(&s, b"good");
    let root = d.originals().join("sha256");
    fs::create_dir_all(root.join("zz")).unwrap();
    fs::write(root.join("zz").join("readme.txt"), b"x").unwrap();
    fs::write(root.join("stray.txt"), b"x").unwrap();
    let h = good.hash.as_str();
    fs::create_dir_all(root.join(&h[0..2]).join("cd")).unwrap();
    fs::write(root.join(&h[0..2]).join("cd").join("not-a-hash"), b"x").unwrap();
    // A valid-looking hash stored under the wrong directory.
    let other = sha(b"elsewhere");
    let wrong_dir = root.join("00").join("00");
    fs::create_dir_all(&wrong_dir).unwrap();
    fs::write(wrong_dir.join(&other), b"elsewhere").unwrap();
    let before = snapshot(&d.originals());
    let list = s.enumerate().unwrap();
    assert_eq!(list.objects, vec![good.hash.clone()]);
    assert_eq!(list.foreign.len(), 4, "{:?}", list.foreign);
    assert_eq!(
        snapshot(&d.originals()),
        before,
        "enumerate changed the tree"
    );
}

/// INV-001: the source is only read.
#[test]
fn put_file_never_modifies_its_source() {
    let d = Dir::new();
    let s = d.store();
    let src_dir = d.0.join("nguồn ảnh");
    fs::create_dir_all(&src_dir).unwrap();
    let src = src_dir.join("ảnh 1.jpg");
    fs::write(&src, data(9, 123_456)).unwrap();
    let mut perm = fs::metadata(&src).unwrap().permissions();
    perm.set_readonly(true); // a read-only source must still be importable
    fs::set_permissions(&src, perm).unwrap();
    let before = snapshot(&src_dir);
    let r = s.put_file(&src, None).unwrap();
    assert_eq!(r.outcome, PutOutcome::Created);
    assert_eq!(snapshot(&src_dir), before, "source changed");
    assert!(
        fs::metadata(&src).unwrap().permissions().readonly(),
        "source attribute changed"
    );
    assert_eq!(r.hash.as_str(), sha(&fs::read(&src).unwrap()));
    assert!(s.put_file(&src_dir.join("missing.jpg"), None).is_err());
}

#[test]
fn deep_paths_over_260_characters_work() {
    let d = Dir::new();
    let mut deep = d.0.clone();
    while deep.as_os_str().len() < 300 {
        deep = deep.join("một thư mục khá dài để vượt quá giới hạn 260");
    }
    let s = OriginalStore::open(&deep.join("originals")).unwrap();
    let r = put(&s, b"deep");
    assert_eq!(s.verify(&r.hash).unwrap(), VerifyResult::Match);
    assert_eq!(s.enumerate().unwrap().objects.len(), 1);
    clear_readonly(&d.0);
}

#[test]
fn sweep_staging_removes_only_staging_files() {
    let d = Dir::new();
    let s = d.store();
    let r = put(&s, b"keep me");
    let stray = d.originals().join("staging").join("leftover-from-a-crash");
    fs::write(&stray, b"partial").unwrap();
    let before = snapshot(&d.originals().join("sha256"));
    assert_eq!(s.list_staging().unwrap().len(), 1);
    assert_eq!(
        s.sweep_staging(Duration::from_secs(3600)).unwrap(),
        0,
        "too young to sweep"
    );
    assert!(stray.exists());
    assert_eq!(s.sweep_staging(Duration::ZERO).unwrap(), 1);
    assert!(!stray.exists());
    assert_eq!(snapshot(&d.originals().join("sha256")), before);
    assert_eq!(s.verify(&r.hash).unwrap(), VerifyResult::Match);
}

/// Child of `killed_put_leaves_no_partial_object`.
#[test]
#[ignore = "child of killed_put_leaves_no_partial_object; not a standalone test"]
fn child_put_that_blocks() {
    struct Blocks(usize);
    impl Read for Blocks {
        fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
            if self.0 == 0 {
                println!("READY");
                loop {
                    std::thread::sleep(Duration::from_secs(1));
                }
            }
            let n = buf.len().min(self.0).min(65_536);
            buf[..n].fill(0x5A);
            self.0 -= n;
            Ok(n)
        }
    }
    let root = std::env::var("PME_CHILD_STORE").expect("run through the parent test");
    let s = OriginalStore::open(Path::new(&root)).unwrap();
    let _ = s.put(&mut Blocks(2_000_000), None);
}

/// T-CR1 (storage part): a process killed in the middle of a Put leaves no object at any address.
#[test]
fn killed_put_leaves_no_partial_object() {
    let d = Dir::new();
    let s = d.store();
    let mut child = Command::new(std::env::current_exe().unwrap())
        .args([
            "child_put_that_blocks",
            "--exact",
            "--ignored",
            "--nocapture",
        ])
        .env("PME_CHILD_STORE", d.originals())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let mut out = BufReader::new(child.stdout.take().unwrap());
    let mut line = String::new();
    let mut ready = false;
    for _ in 0..200 {
        line.clear();
        if out.read_line(&mut line).unwrap() == 0 {
            break;
        }
        if line.trim() == "READY" {
            ready = true;
            break;
        }
    }
    assert!(ready, "child never reached the blocking point");
    child.kill().unwrap();
    child.wait().unwrap();
    let list = s.enumerate().unwrap();
    assert!(
        list.objects.is_empty() && list.foreign.is_empty(),
        "{list:?}"
    );
    let left = s.list_staging().unwrap();
    assert_eq!(
        left.len(),
        1,
        "expected exactly the interrupted staging file"
    );
    assert_eq!(
        fs::metadata(&left[0]).unwrap().len(),
        2_000_000,
        "partial bytes are in staging only"
    );
    // Recovery: the leftover is not an object. A fresh Put of the full content works, then sweep.
    let full = vec![0x5Au8; 2_000_000];
    assert_eq!(put(&s, &full).outcome, PutOutcome::Created);
    assert_eq!(s.sweep_staging(Duration::ZERO).unwrap(), 1);
    assert!(staging_empty(&s));
}

// ---- derived content ------------------------------------------------------------------------

#[test]
fn derived_and_original_roots_must_be_disjoint() {
    let d = Dir::new();
    let s = d.store();
    for bad in [
        d.originals(),
        d.originals().join("derived-inside"),
        d.originals().join("sha256"),
        d.0.clone(), // contains the originals root
    ] {
        assert!(
            matches!(DerivedStore::open(&bad, &s), Err(Error::RootsNotDisjoint)),
            "accepted overlapping root {}",
            bad.display()
        );
    }
    // The failed attempts must not have created anything inside the Originals tree.
    assert!(s.enumerate().unwrap().foreign.is_empty());
    assert!(DerivedStore::open(&d.derived(), &s).is_ok());
    // A sibling whose name merely starts with the same text is not nested.
    assert!(DerivedStore::open(&d.0.join("originals-cache"), &s).is_ok());
}

#[test]
fn derived_content_never_reaches_the_originals_tree() {
    let d = Dir::new();
    let s = d.store();
    let cache = DerivedStore::open(&d.derived(), &s).unwrap();
    let mut hashes = Vec::new();
    for i in 0..40u64 {
        hashes.push(put(&s, &data(200 + i, 5_000 + i as usize)).hash);
    }
    let before = snapshot(&d.originals());
    // Derived entries are keyed by the very hashes of the Originals.
    for h in &hashes {
        for (kind, variant) in [("thumb", "256"), ("thumb", "1024"), ("meta", "json")] {
            cache
                .put(kind, h, variant, format!("{kind}-{variant}").as_bytes())
                .unwrap();
        }
    }
    assert_eq!(
        snapshot(&d.originals()),
        before,
        "derived writes changed the Originals tree"
    );
    assert!(s.enumerate().unwrap().foreign.is_empty());
    for h in &hashes {
        assert_eq!(s.verify(h).unwrap(), VerifyResult::Match);
        assert_eq!(cache.get("thumb", h, "256").unwrap().unwrap(), b"thumb-256");
    }
    // Replace and evict are allowed for derived content and affect only it.
    cache.put("thumb", &hashes[0], "256", b"replaced").unwrap();
    assert_eq!(
        cache.get("thumb", &hashes[0], "256").unwrap().unwrap(),
        b"replaced"
    );
    assert!(cache.evict("thumb", &hashes[0], "256").unwrap());
    assert!(!cache.evict("thumb", &hashes[0], "256").unwrap());
    assert_eq!(cache.get("thumb", &hashes[0], "256").unwrap(), None);
    assert_eq!(snapshot(&d.originals()), before);
    // No file of the cache lives under the originals root, and the reverse.
    assert!(
        !snapshot(&d.derived())
            .keys()
            .any(|p| p.to_string_lossy().contains("sha256"))
    );
}

#[test]
fn derived_keys_cannot_escape_the_cache() {
    let d = Dir::new();
    let s = d.store();
    let cache = DerivedStore::open(&d.derived(), &s).unwrap();
    let h = ContentHash::parse(&sha(b"x")).unwrap();
    let long = "a".repeat(33);
    for bad in [
        "",
        "..",
        "../originals",
        "a/b",
        "a\\b",
        "A",
        "a.b",
        "a b",
        "tên",
        long.as_str(),
        "C:",
        "con:x",
    ] {
        assert!(
            matches!(cache.put(bad, &h, "v", b"x"), Err(Error::InvalidKey(_))),
            "kind {bad:?}"
        );
        assert!(
            matches!(cache.put("thumb", &h, bad, b"x"), Err(Error::InvalidKey(_))),
            "variant {bad:?}"
        );
        assert!(cache.get(bad, &h, "v").is_err());
        assert!(cache.evict("thumb", &h, bad).is_err());
    }
    assert!(snapshot(&d.0).is_empty() || snapshot(&d.derived()).is_empty());
}

#[test]
fn a_changed_original_never_reuses_a_stale_derived_entry() {
    let d = Dir::new();
    let s = d.store();
    let cache = DerivedStore::open(&d.derived(), &s).unwrap();
    let v1 = put(&s, b"version one").hash;
    let v2 = put(&s, b"version two").hash;
    cache.put("thumb", &v1, "256", b"thumb of one").unwrap();
    assert_eq!(cache.get("thumb", &v2, "256").unwrap(), None);
}
