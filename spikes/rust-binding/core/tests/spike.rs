use pme_spike_core::*;
use std::fs;
use std::path::PathBuf;
use std::time::{Duration, Instant};

fn tmp(name: &str) -> PathBuf {
    let p = std::env::temp_dir().join(format!("pme_rust_spike_{}_{}", name, std::process::id()));
    let _ = fs::remove_dir_all(&p);
    fs::create_dir_all(&p).unwrap();
    p
}

#[test]
fn s2_sha256_matches_known_vector() {
    let d = tmp("sha");
    let f = d.join("abc.bin");
    fs::write(&f, b"abc").unwrap();
    assert_eq!(
        sha256_file(&f).unwrap(),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
}

#[test]
fn s2_discovery_unicode_and_long_paths() {
    let d = tmp("disc");
    let mut deep = d.clone();
    for _ in 0..6 {
        deep = deep.join("d".repeat(40));
    }
    fs::create_dir_all(&deep).unwrap();
    fs::write(deep.join("deep.jpg"), b"x").unwrap();
    fs::write(d.join("tên-ảnh.jpg"), b"y").unwrap();
    fs::write(d.join("日本語.mp4"), b"z").unwrap();
    let found = discover(&d).unwrap();
    assert_eq!(found.len(), 3);
    assert!(
        deep.to_string_lossy().len() > 260,
        "path must exceed 260 chars"
    );
}

#[test]
fn s2_store_is_write_once_and_equal_bytes_share_one_object() {
    let d = tmp("store");
    let store = d.join("store");
    fs::create_dir_all(&store).unwrap();
    fs::write(d.join("a.jpg"), b"same-bytes").unwrap();
    fs::write(d.join("b.jpg"), b"same-bytes").unwrap();
    let (h1, r1) = store_put(&store, &d.join("a.jpg")).unwrap();
    let (h2, r2) = store_put(&store, &d.join("b.jpg")).unwrap();
    assert_eq!(h1, h2);
    assert_eq!(r1, Put::Created);
    assert_eq!(r2, Put::AlreadyPresent);
    let obj = store.join(&h1);
    assert!(
        fs::OpenOptions::new().write(true).open(&obj).is_err(),
        "write-open must be refused"
    );
    let leftovers = fs::read_dir(&store)
        .unwrap()
        .filter_map(|e| e.ok())
        .filter(|e| e.file_name().to_string_lossy().contains(".tmp"))
        .count();
    assert_eq!(leftovers, 0);
}

#[test]
fn s2_source_untouched_by_store_put() {
    let d = tmp("src");
    let store = d.join("store");
    fs::create_dir_all(&store).unwrap();
    let src = d.join("a.jpg");
    fs::write(&src, b"original").unwrap();
    let before = (
        fs::metadata(&src).unwrap().modified().unwrap(),
        sha256_file(&src).unwrap(),
    );
    store_put(&store, &src).unwrap();
    let after = (
        fs::metadata(&src).unwrap().modified().unwrap(),
        sha256_file(&src).unwrap(),
    );
    assert_eq!(before, after);
}

// The test deliberately clears the read-only flag to simulate an owner-level tamper on Windows.
#[allow(clippy::permissions_set_readonly_false)]
#[test]
fn s2_tamper_is_detected_by_rehash() {
    let d = tmp("tamper");
    let store = d.join("store");
    fs::create_dir_all(&store).unwrap();
    fs::write(d.join("a.jpg"), b"original").unwrap();
    let (h, _) = store_put(&store, &d.join("a.jpg")).unwrap();
    let obj = store.join(&h);
    // An owner-level actor clears the attribute and rewrites (the threat-model limit).
    let mut p = fs::metadata(&obj).unwrap().permissions();
    p.set_readonly(false);
    fs::set_permissions(&obj, p).unwrap();
    fs::write(&obj, b"tampered").unwrap();
    assert_ne!(
        sha256_file(&obj).unwrap(),
        h,
        "verification must detect the change"
    );
}

#[test]
fn s2_catalog_wal_single_writer_and_schema_version() {
    let d = tmp("cat");
    let db = d.join("catalog.db");
    let c1 = open_catalog(&db).unwrap();
    let v: String = c1
        .query_row("SELECT v FROM meta WHERE k='schema_version'", [], |r| {
            r.get(0)
        })
        .unwrap();
    assert_eq!(v, SCHEMA_VERSION);
    c1.execute_batch("BEGIN IMMEDIATE").unwrap();
    // A second connection that only opens (no schema writes) must still be refused a write lock.
    let c2 = rusqlite::Connection::open(&db).unwrap();
    c2.busy_timeout(std::time::Duration::from_millis(200))
        .unwrap();
    assert!(
        c2.execute_batch("BEGIN IMMEDIATE").is_err(),
        "second writer must be refused"
    );
    // Opening through open_catalog (which writes the schema row) is refused as well.
    assert!(
        open_catalog(&db).is_err(),
        "second writer via open_catalog must be refused"
    );
    c1.execute_batch("ROLLBACK").unwrap();
}

#[test]
fn s2_uncommitted_row_absent_after_drop_without_commit() {
    let d = tmp("tx");
    let db = d.join("catalog.db");
    {
        let c = open_catalog(&db).unwrap();
        c.execute_batch("BEGIN").unwrap();
        c.execute(
            "INSERT INTO asset(object_hash,tier) VALUES('h','Standard')",
            [],
        )
        .unwrap();
    }
    let c = open_catalog(&db).unwrap();
    let n: i64 = c
        .query_row("SELECT COUNT(*) FROM asset", [], |r| r.get(0))
        .unwrap();
    assert_eq!(n, 0);
}

#[cfg(windows)]
#[test]
fn s2_job_object_kills_child_on_close() {
    use std::process::Command;
    let job = job::Job::new(1, 256 * 1024 * 1024).unwrap();
    let mut child = job
        .spawn(Command::new("cmd").args(["/c", "ping -n 30 127.0.0.1 >nul"]))
        .unwrap();
    assert!(
        child.try_wait().unwrap().is_none(),
        "child should be running"
    );
    drop(job);
    let t0 = Instant::now();
    loop {
        if child.try_wait().unwrap().is_some() {
            break;
        }
        assert!(
            t0.elapsed() < Duration::from_secs(5),
            "child not killed after job close"
        );
        std::thread::sleep(Duration::from_millis(50));
    }
}

#[cfg(windows)]
#[test]
fn s2_job_object_blocks_grandchild_process() {
    use std::process::{Command, Stdio};
    let job = job::Job::new(1, 256 * 1024 * 1024).unwrap();
    let child = job
        .spawn(
            Command::new("cmd")
                .args(["/c", "cmd /c echo grandchild-ran"])
                .stdout(Stdio::piped())
                .stderr(Stdio::piped()),
        )
        .unwrap();
    let out = child.wait_with_output().unwrap();
    let text = String::from_utf8_lossy(&out.stdout).to_string();
    assert!(
        !text.contains("grandchild-ran"),
        "grandchild must not run; got: {text}"
    );
}

#[test]
#[ignore]
fn bench_hash_100mb() {
    let d = tmp("bench");
    let f = d.join("big.bin");
    fs::write(&f, vec![7u8; 100 * 1024 * 1024]).unwrap();
    let t0 = Instant::now();
    let h = sha256_file(&f).unwrap();
    let ms = t0.elapsed().as_millis().max(1);
    println!(
        "SPIKE rust release hash 100 MB: {ms} ms -> {} MB/s sha256={h}",
        100_000 / ms
    );
}

#[test]
#[ignore]
fn signal_catalog_10500() {
    // Early feasibility signal only. Not the 01-A4 benchmark: synthetic rows, no thumbnails, dev hardware.
    let d = tmp("sig");
    let c = open_catalog(&d.join("c.db")).unwrap();
    c.execute_batch("CREATE TABLE IF NOT EXISTS media(id INTEGER PRIMARY KEY, taken_at INTEGER NOT NULL, object_hash TEXT NOT NULL); CREATE INDEX IF NOT EXISTS media_taken ON media(taken_at DESC, id DESC);").unwrap();
    let t0 = Instant::now();
    c.execute_batch("BEGIN").unwrap();
    {
        let mut st = c
            .prepare("INSERT INTO media(taken_at, object_hash) VALUES(?1, ?2)")
            .unwrap();
        for i in 0..10_500i64 {
            st.execute((1_600_000_000 + i * 997 % 90_000_000, format!("{:064x}", i)))
                .unwrap();
        }
    }
    c.execute_batch("COMMIT").unwrap();
    println!(
        "SIGNAL insert 10500 rows in one transaction: {} ms",
        t0.elapsed().as_millis()
    );
    let mut times = Vec::new();
    let mut st = c.prepare("SELECT id, taken_at, object_hash FROM media WHERE taken_at < ?1 OR (taken_at = ?1 AND id < ?2) ORDER BY taken_at DESC, id DESC LIMIT 100").unwrap();
    let mut seed = 12345u64;
    for _ in 0..1000 {
        seed = seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let cursor = 1_600_000_000 + (seed >> 33) as i64 % 90_000_000;
        let t = Instant::now();
        let n = st
            .query_map((cursor, i64::MAX), |r| r.get::<_, i64>(0))
            .unwrap()
            .count();
        times.push(t.elapsed().as_micros());
        assert!(n <= 100);
    }
    times.sort();
    println!(
        "SIGNAL keyset page (100 rows) over 10500 rows, 1000 requests: p50 {} us, p95 {} us, max {} us",
        times[500], times[950], times[999]
    );
}
