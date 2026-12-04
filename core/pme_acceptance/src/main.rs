//! Phase 01 acceptance harness (task 25.J). Usage:
//!
//! `phase01_acceptance <worker.exe> <new library folder> <selection.txt> <report.txt>`
//!
//! `phase01_acceptance --checks <existing library> <selection.txt> <report.txt>` repeats only the
//! read-only checks (01-A4 browse and 01-A5) on a library built by an earlier full run.
//!
//! `selection.txt` holds one absolute source path per line. Sources are only read. The report holds
//! aggregates only: no path, no file name. Method: docs/12-roadmap/acceptance-phase-01.md.

#[cfg(windows)]
fn main() {
    if let Err(e) = run() {
        eprintln!("acceptance harness failed: {e}");
        std::process::exit(2);
    }
}

#[cfg(not(windows))]
fn main() {}

#[cfg(windows)]
fn run() -> Result<(), Box<dyn std::error::Error>> {
    use pme_browse::Library;
    use pme_catalog::{ContentHash, MetadataStatus, Role};
    use pme_import::{FileOutcome, ImportOptions, Importer};
    use pme_storage::{OriginalObjects, VerifyResult};
    use sha2::{Digest, Sha256};
    use std::collections::{BTreeMap, HashMap};
    use std::fs::{self, File, OpenOptions};
    use std::io::{Read, Write};
    use std::path::{Path, PathBuf};
    use std::time::{Duration, Instant, SystemTime};

    let a: Vec<String> = std::env::args().collect();
    if a.len() == 5 && a[1] == "--checks" {
        return checks(Path::new(&a[2]), Path::new(&a[3]), Path::new(&a[4]));
    }
    if a.len() != 5 {
        return Err(
            "usage: phase01_acceptance <worker.exe> <new library> <selection.txt> <report.txt>"
                .into(),
        );
    }
    let (worker, library, selection, report_path) = (
        PathBuf::from(&a[1]),
        PathBuf::from(&a[2]),
        PathBuf::from(&a[3]),
        PathBuf::from(&a[4]),
    );
    if library.exists() {
        return Err("the library folder must not exist yet".into());
    }
    let started_all = Instant::now();
    let mut report = String::new();
    let mut line = |s: String| {
        eprintln!("[{:>7.1} s] {s}", started_all.elapsed().as_secs_f64());
        report.push_str(&s);
        report.push('\n');
    };

    let text = fs::read_to_string(&selection)?;
    let files: Vec<PathBuf> = text
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(PathBuf::from)
        .collect();
    line(format!("selection: {} files", files.len()));

    // ---- before: size and modified time only, so no source is read (and cached) before import --
    let stat = |p: &Path| -> Option<(u64, SystemTime)> {
        fs::metadata(p)
            .ok()
            .map(|m| (m.len(), m.modified().unwrap_or(SystemTime::UNIX_EPOCH)))
    };
    let before: Vec<Option<(u64, SystemTime)>> = files.iter().map(|p| stat(p)).collect();
    let selected_bytes: u64 = before.iter().flatten().map(|x| x.0).sum();
    line(format!(
        "selection bytes: {selected_bytes} ({:.2} GB)",
        selected_bytes as f64 / 1e9
    ));

    // ---- import --------------------------------------------------------------------------------
    let mut imp = Importer::open(&library, &worker, ImportOptions::default())?;
    line(format!("sandbox problem: {:?}", imp.sandbox_problem()));
    let label = PathBuf::from("phase-01-acceptance-selection");
    let mut per_file: Vec<(PathBuf, FileOutcome, Duration)> = Vec::new();
    let t_import = Instant::now();
    for (i, chunk) in files.chunks(500).enumerate() {
        let r = imp.import_files(&label, chunk)?;
        for f in r.files {
            per_file.push((f.path, f.outcome, f.elapsed));
        }
        if !r.skipped_entries.is_empty() {
            line(format!(
                "chunk {i}: {} skipped entries",
                r.skipped_entries.len()
            ));
        }
        eprintln!("  imported {} of {}", per_file.len(), files.len());
    }
    let import_time = t_import.elapsed();
    let size_of: HashMap<&PathBuf, u64> = files
        .iter()
        .zip(&before)
        .filter_map(|(p, b)| b.map(|b| (p, b.0)))
        .collect();
    let mut by: BTreeMap<String, u64> = BTreeMap::new();
    let mut reasons: BTreeMap<String, u64> = BTreeMap::new();
    let mut photo_ms = Vec::new();
    let mut photo_big_ms = Vec::new();
    let mut band_ms = Vec::new();
    let mut other_video_ms = Vec::new();
    let mut stored_bytes = 0u64;
    for (p, o, e) in &per_file {
        let ext = p
            .extension()
            .map(|x| x.to_string_lossy().to_lowercase())
            .unwrap_or_default();
        let label = match o {
            FileOutcome::Imported {
                metadata,
                reason,
                size,
                ..
            } => {
                stored_bytes += size;
                if let Some(r) = reason {
                    *reasons.entry(r.chars().take(50).collect()).or_default() += 1;
                }
                format!("imported/{}", metadata.as_str())
            }
            FileOutcome::AlreadyImported { .. } => "already-imported".into(),
            FileOutcome::SkippedNotMedia => "skipped-not-media".into(),
            FileOutcome::Failed { reason } => {
                *reasons
                    .entry(reason.chars().take(50).collect())
                    .or_default() += 1;
                "failed".into()
            }
        };
        *by.entry(format!(".{ext} {label}")).or_default() += 1;
        if !matches!(o, FileOutcome::Imported { .. }) {
            continue;
        }
        let size = size_of.get(p).copied().unwrap_or(0);
        let ms = e.as_secs_f64() * 1000.0;
        let photo = matches!(
            ext.as_str(),
            "jpg" | "jpeg" | "png" | "gif" | "bmp" | "webp" | "heic" | "heif" | "tif" | "tiff"
        );
        if photo {
            photo_ms.push(ms);
            if size >= 4_000_000 {
                photo_big_ms.push(ms);
            }
        } else if (300 << 20..=500 << 20).contains(&size) {
            band_ms.push(ms);
        } else {
            other_video_ms.push(ms);
        }
    }
    let p95 = |v: &mut Vec<f64>| -> (usize, f64, f64, f64) {
        if v.is_empty() {
            return (0, 0.0, 0.0, 0.0);
        }
        v.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let rank = ((0.95 * v.len() as f64).ceil() as usize).max(1);
        (v.len(), v[v.len() / 2], v[rank - 1], v[v.len() - 1])
    };
    line(format!(
        "import: {} files in {:.1} s, {:.2} GB stored, {:.1} MB/s",
        per_file.len(),
        import_time.as_secs_f64(),
        stored_bytes as f64 / 1e9,
        stored_bytes as f64 / 1e6 / import_time.as_secs_f64()
    ));
    for (k, n) in &by {
        line(format!("  {k}: {n}"));
    }
    line(format!("  reasons: {reasons:?}"));
    for (name, v) in [
        ("ingest photo (all)", &mut photo_ms),
        ("ingest photo (>= 4 MB)", &mut photo_big_ms),
        ("ingest video 300-500 MB", &mut band_ms),
        ("ingest other video", &mut other_video_ms),
    ] {
        let (n, p50, p95v, max) = p95(v);
        line(format!(
            "{name}: n={n} p50={p50:.0} ms p95={p95v:.0} ms max={max:.0} ms"
        ));
    }

    // ---- re-import and reconcile ---------------------------------------------------------------
    let t = Instant::now();
    let mut again = (0u64, 0u64);
    for chunk in files.chunks(500) {
        let r = imp.import_files(&label, chunk)?;
        again.0 += r.counts.imported;
        again.1 += r.counts.already_imported;
    }
    line(format!(
        "re-import: imported {} already {} in {:.1} s",
        again.0,
        again.1,
        t.elapsed().as_secs_f64()
    ));
    let rec = imp.reconcile()?;
    line(format!(
        "reconcile: orphans {} missing {} foreign {} staging {}",
        rec.orphan_objects.len(),
        rec.missing_objects.len(),
        rec.foreign_entries.len(),
        rec.staging_leftovers
    ));

    // ---- 01-A2 and 01-A3 from the Catalog ------------------------------------------------------
    let c = imp.catalog();
    let assets = c.count_assets()?;
    let objects = c.list_stored_objects()?;
    let imported = per_file
        .iter()
        .filter(|x| matches!(x.1, FileOutcome::Imported { .. }))
        .count() as u64;
    let db = Connection::open_with_flags(
        library.join("catalog.db"),
        rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
    )?;
    use rusqlite::Connection;
    let q = |sql: &str| -> rusqlite::Result<i64> { db.query_row(sql, [], |r| r.get(0)) };
    let shared = q(
        "SELECT COUNT(*) FROM (SELECT content_hash FROM media_component GROUP BY content_hash HAVING COUNT(*) > 1)",
    )?;
    let assets_on_shared = q(
        "SELECT COUNT(*) FROM media_component WHERE content_hash IN (SELECT content_hash FROM media_component GROUP BY content_hash HAVING COUNT(*) > 1)",
    )?;
    line(format!(
        "01-A2: files imported {imported}, assets {assets}, stored objects {}, objects shared by more than one asset {shared}, assets on shared objects {assets_on_shared}",
        objects.len()
    ));
    let no_tier = q(
        "SELECT COUNT(*) FROM media_asset WHERE protection_tier IS NULL OR protection_tier NOT IN ('Standard','Important','Critical')",
    )?;
    let no_original = q(
        "SELECT COUNT(*) FROM media_asset a WHERE NOT EXISTS (SELECT 1 FROM media_revision r WHERE r.asset_id = a.asset_id AND r.is_original = 1)",
    )?;
    line(format!(
        "01-A3: committed assets without a tier {no_tier}; assets without an Original {no_original}; integrity violations {}",
        c.verify_integrity()?.len()
    ));
    let (audit, audit_problems) = c.verify_audit_chain()?;
    line(format!(
        "audit: {} events, chain problems {}",
        audit.events,
        audit_problems.len()
    ));

    // ---- 01-A1: write attempts and verification of every Original ------------------------------
    let objects_dir = library.join("originals").join("sha256");
    let mut refused = 0u64;
    let mut opened = 0u64;
    for h in &objects {
        let s = h.as_str();
        let p = objects_dir.join(&s[0..2]).join(&s[2..4]).join(s);
        match OpenOptions::new().write(true).open(&p) {
            Ok(_) => opened += 1,
            Err(_) => refused += 1,
        }
    }
    let t = Instant::now();
    let mut mismatched = 0u64;
    let mut missing = 0u64;
    for h in &objects {
        match imp.store().verify(h)? {
            VerifyResult::Match => {}
            VerifyResult::Mismatch { .. } => mismatched += 1,
            VerifyResult::Missing => missing += 1,
        }
    }
    line(format!(
        "01-A1: open-for-write refused {refused} of {} Originals (opened {opened}); after indexing, {} Originals verified in {:.1} s: mismatched {mismatched}, missing {missing}",
        objects.len(),
        objects.len(),
        t.elapsed().as_secs_f64()
    ));

    // ---- 01-A4 browse --------------------------------------------------------------------------
    let browse = Library::open(&library)?;
    let mut cursors: Vec<Option<String>> = vec![None];
    let mut cur: Option<String> = None;
    let mut listed = 0usize;
    loop {
        let p = browse.timeline(cur.as_deref(), 100)?;
        listed += p.items.len();
        match p.next {
            Some(n) => {
                cursors.push(Some(n.clone()));
                cur = Some(n);
            }
            None => break,
        }
        if cursors.len() > 1_000_000 {
            return Err("paging does not end".into());
        }
    }
    let others = browse.other_files(None, 500)?.items.len();
    let mut seed = 0x9E37_79B9_7F4A_7C15u64;
    let mut rnd = || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed
    };
    for _ in 0..200 {
        let i = (rnd() % cursors.len() as u64) as usize;
        browse.timeline(cursors[i].as_deref(), 100)?;
    }
    let mut ms = Vec::new();
    for _ in 0..1000 {
        let i = (rnd() % cursors.len() as u64) as usize;
        let t = Instant::now();
        browse.timeline(cursors[i].as_deref(), 100)?;
        ms.push(t.elapsed().as_secs_f64() * 1000.0);
    }
    let (n, p50, p95v, max) = p95(&mut ms);
    line(format!(
        "01-A4 browse: {listed} timeline items in {} pages, {others} other files; page of 100, warm, n={n} p50={p50:.2} ms p95={p95v:.2} ms max={max:.2} ms",
        cursors.len()
    ));
    let t = Instant::now();
    let posture = browse.posture()?;
    line(format!(
        "posture in {:.0} ms: timeline {} other {} not shown {} objects {} bytes {} below minimum {} statements {}",
        t.elapsed().as_secs_f64() * 1000.0,
        posture.timeline_assets,
        posture.other_files,
        posture.not_shown,
        posture.stored_objects,
        posture.stored_bytes,
        posture.tiers.iter().map(|x| x.below_minimum).sum::<u64>(),
        posture.statements.len()
    ));
    let mut meta: BTreeMap<String, u64> = BTreeMap::new();
    for (s, n) in &posture.metadata {
        meta.insert(s.as_str().to_string(), *n);
    }
    line(format!("metadata statuses: {meta:?}"));
    let _ = (MetadataStatus::Extracted, Role::Jpeg);

    // ---- 01-A5: every selected source, re-hashed and compared with the stored hash -------------
    let t = Instant::now();
    let (mut equal, mut changed, mut unreadable, mut not_imported) = (0u64, 0u64, 0u64, 0u64);
    let mut buf = vec![0u8; 1 << 20];
    for (p, b) in files.iter().zip(&before) {
        let now = stat(p);
        let stored = per_file
            .iter()
            .find(|x| &x.0 == p)
            .and_then(|x| match &x.1 {
                FileOutcome::Imported { hash, .. } => Some(hash.clone()),
                _ => None,
            });
        let Some(stored) = stored else {
            not_imported += 1;
            continue;
        };
        let mut f = match File::open(p) {
            Ok(f) => f,
            Err(_) => {
                unreadable += 1;
                continue;
            }
        };
        let mut h = Sha256::new();
        loop {
            let n = f.read(&mut buf)?;
            if n == 0 {
                break;
            }
            h.update(&buf[..n]);
        }
        let hex: String = h.finalize().iter().map(|x| format!("{x:02x}")).collect();
        if ContentHash::parse(&hex)? == stored && now == *b {
            equal += 1;
        } else {
            changed += 1;
        }
    }
    line(format!(
        "01-A5: sources byte-identical and unchanged in size and modified time {equal}; changed {changed}; unreadable {unreadable}; not imported {not_imported}; hashed in {:.1} s",
        t.elapsed().as_secs_f64()
    ));
    line(format!(
        "total elapsed {:.1} s",
        started_all.elapsed().as_secs_f64()
    ));
    let mut out = File::create(&report_path)?;
    out.write_all(report.as_bytes())?;
    Ok(())
}

/// Read-only checks on an existing library: 01-A4 browse and 01-A5. For 01-A5 the "before" values
/// are the size and modified time the importer recorded in `media_source` when it read each file,
/// and the hash it computed while reading; a source whose size or time changed is not found by the
/// lookup and is counted as changed.
#[cfg(windows)]
fn checks(
    library: &std::path::Path,
    selection: &std::path::Path,
    report_path: &std::path::Path,
) -> Result<(), Box<dyn std::error::Error>> {
    use pme_browse::Library;
    use pme_catalog::{CatalogReader, ContentHash};
    use sha2::{Digest, Sha256};
    use std::fs::{self, File};
    use std::io::{Read, Write};
    use std::path::PathBuf;
    use std::time::Instant;

    let started_all = Instant::now();
    let mut report = String::new();
    let mut line = |s: String| {
        eprintln!("[{:>7.1} s] {s}", started_all.elapsed().as_secs_f64());
        report.push_str(&s);
        report.push('\n');
    };
    let files: Vec<PathBuf> = fs::read_to_string(selection)?
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(PathBuf::from)
        .collect();
    line(format!("checks mode: {} selected files", files.len()));

    // ---- 01-A4 browse (same method as the full run) ---------------------------------------------
    let browse = Library::open(library)?;
    let mut cursors: Vec<Option<String>> = vec![None];
    let mut cur: Option<String> = None;
    let mut listed = 0usize;
    loop {
        let p = browse.timeline(cur.as_deref(), 100)?;
        listed += p.items.len();
        match p.next {
            Some(n) => {
                cursors.push(Some(n.clone()));
                cur = Some(n);
            }
            None => break,
        }
        if cursors.len() > 1_000_000 {
            return Err("paging does not end".into());
        }
    }
    let others = browse.other_files(None, 500)?.items.len();
    let mut seed = 0x9E37_79B9_7F4A_7C15u64;
    let mut rnd = || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed
    };
    for _ in 0..200 {
        let i = (rnd() % cursors.len() as u64) as usize;
        browse.timeline(cursors[i].as_deref(), 100)?;
    }
    let mut ms = Vec::new();
    for _ in 0..1000 {
        let i = (rnd() % cursors.len() as u64) as usize;
        let t = Instant::now();
        browse.timeline(cursors[i].as_deref(), 100)?;
        ms.push(t.elapsed().as_secs_f64() * 1000.0);
    }
    ms.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let rank = (0.95 * ms.len() as f64).ceil() as usize;
    line(format!(
        "01-A4 browse: {listed} timeline items in {} pages, {others} other files; page of 100, warm, n={} p50={:.2} ms p95={:.2} ms max={:.2} ms",
        cursors.len(),
        ms.len(),
        ms[ms.len() / 2],
        ms[rank - 1],
        ms[ms.len() - 1]
    ));
    let mut post = Vec::new();
    let mut posture = browse.posture()?;
    for _ in 0..20 {
        let t = Instant::now();
        posture = browse.posture()?;
        post.push(t.elapsed().as_secs_f64() * 1000.0);
    }
    post.sort_by(|a, b| a.partial_cmp(b).unwrap());
    line(format!(
        "posture: p50 {:.0} ms max {:.0} ms; timeline {} other {} not shown {} objects {} bytes {} below minimum {} of {} statements {} audit events {} chain ok {}",
        post[10],
        post[19],
        posture.timeline_assets,
        posture.other_files,
        posture.not_shown,
        posture.stored_objects,
        posture.stored_bytes,
        posture.tiers.iter().map(|x| x.below_minimum).sum::<u64>(),
        posture.tiers.iter().map(|x| x.assets).sum::<u64>(),
        posture.statements.len(),
        posture.audit_events,
        posture.audit_chain_ok
    ));
    let meta: Vec<String> = posture
        .metadata
        .iter()
        .map(|(s, n)| format!("{}={n}", s.as_str()))
        .collect();
    line(format!("metadata statuses: {}", meta.join(" ")));

    // ---- 01-A5 ------------------------------------------------------------------------------------
    let catalog = CatalogReader::open(&library.join("catalog.db"))?;
    let t = Instant::now();
    let (mut equal, mut changed, mut unreadable) = (0u64, 0u64, 0u64);
    let mut buf = vec![0u8; 1 << 20];
    for p in &files {
        let text = p.display().to_string();
        let Ok(m) = fs::metadata(p) else {
            unreadable += 1;
            continue;
        };
        let mtime = pme_import::discover::mtime_ns(&m)?;
        let Some(found) = catalog.find_unchanged_source(&text, m.len(), mtime)? else {
            changed += 1;
            continue;
        };
        let Some(asset) = catalog.get_asset(&found.asset_id)? else {
            changed += 1;
            continue;
        };
        let stored: &ContentHash = &asset.components[0].0;
        let Ok(mut f) = File::open(p) else {
            unreadable += 1;
            continue;
        };
        let mut h = Sha256::new();
        loop {
            let n = f.read(&mut buf)?;
            if n == 0 {
                break;
            }
            h.update(&buf[..n]);
        }
        let hex: String = h.finalize().iter().map(|x| format!("{x:02x}")).collect();
        if &ContentHash::parse(&hex)? == stored {
            equal += 1;
        } else {
            changed += 1;
        }
    }
    line(format!(
        "01-A5: sources byte-identical with unchanged size and modified time {equal}; changed {changed}; unreadable {unreadable}; hashed in {:.1} s",
        t.elapsed().as_secs_f64()
    ));
    line(format!(
        "total elapsed {:.1} s",
        started_all.elapsed().as_secs_f64()
    ));
    File::create(report_path)?.write_all(report.as_bytes())?;
    Ok(())
}
