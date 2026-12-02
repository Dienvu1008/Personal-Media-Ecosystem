//! Read-only smoke import on real folders. Usage: smoke <worker.exe> <library> <folder>...
//! Prints aggregate figures only (no paths), so the output can be recorded in the docs.
#[cfg(windows)]
fn main() {
    use pme_catalog::MetadataStatus;
    use pme_import::{FileOutcome, ImportOptions, Importer};
    use pme_storage::{OriginalObjects, VerifyResult};
    use std::collections::BTreeMap;
    use std::path::{Path, PathBuf};
    use std::time::{Instant, SystemTime};

    let a: Vec<String> = std::env::args().collect();
    let (worker, library) = (PathBuf::from(&a[1]), PathBuf::from(&a[2]));
    let folders: Vec<PathBuf> = a[3..].iter().map(PathBuf::from).collect();

    fn stamp(dir: &Path, out: &mut BTreeMap<PathBuf, (u64, SystemTime)>) {
        for e in std::fs::read_dir(dir).unwrap().flatten() {
            let p = e.path();
            let t = e.file_type().unwrap();
            if t.is_dir() {
                stamp(&p, out);
            } else if t.is_file() {
                let m = e.metadata().unwrap();
                out.insert(p, (m.len(), m.modified().unwrap()));
            }
        }
    }
    let mut before = BTreeMap::new();
    for f in &folders {
        stamp(f, &mut before);
    }

    let mut imp = Importer::open(&library, &worker, ImportOptions::default()).unwrap();
    println!("sandbox problem: {:?}", imp.sandbox_problem());
    let mut by_ext: BTreeMap<String, BTreeMap<String, u32>> = BTreeMap::new();
    let mut reasons: BTreeMap<String, u32> = BTreeMap::new();
    let (mut bytes, mut files) = (0u64, 0u64);
    let started = Instant::now();
    for f in &folders {
        let r = imp.import_folder(f).unwrap();
        for fr in &r.files {
            files += 1;
            let ext = fr
                .path
                .extension()
                .map(|e| e.to_string_lossy().to_lowercase())
                .unwrap_or_default();
            let label = match &fr.outcome {
                FileOutcome::Imported {
                    metadata,
                    size,
                    reason,
                    ..
                } => {
                    bytes += size;
                    if let Some(why) = reason {
                        // Keep only the text before any path-like detail.
                        *reasons.entry(why.chars().take(60).collect()).or_default() += 1;
                    }
                    format!("imported/{}", metadata.as_str())
                }
                FileOutcome::AlreadyImported { .. } => "already-imported".into(),
                FileOutcome::SkippedNotMedia => "skipped-not-media".into(),
                FileOutcome::Failed { reason } => {
                    *reasons
                        .entry(reason.chars().take(60).collect())
                        .or_default() += 1;
                    "failed".into()
                }
            };
            *by_ext.entry(ext).or_default().entry(label).or_default() += 1;
        }
    }
    let first = started.elapsed();
    println!(
        "first run: {files} files, {:.1} MB stored, {:.1} s",
        bytes as f64 / 1e6,
        first.as_secs_f64()
    );
    for (ext, m) in &by_ext {
        println!("  .{ext}: {m:?}");
    }
    println!("reasons: {reasons:?}");

    let started = Instant::now();
    let mut again = (0u64, 0u64);
    for f in &folders {
        let r = imp.import_folder(f).unwrap();
        again.0 += r.counts.imported;
        again.1 += r.counts.already_imported;
    }
    println!(
        "second run: imported {} already {} in {:.2} s",
        again.0,
        again.1,
        started.elapsed().as_secs_f64()
    );

    let c = imp.catalog();
    let objects = c.list_stored_objects().unwrap();
    let bad = objects
        .iter()
        .filter(|h| imp.store().verify(h).unwrap() != VerifyResult::Match)
        .count();
    println!(
        "assets {} objects {} objects failing verify {} integrity violations {} audit problems {}",
        c.count_assets().unwrap(),
        objects.len(),
        bad,
        c.verify_integrity().unwrap().len(),
        c.verify_audit_chain().unwrap().1.len()
    );
    let rec = imp.reconcile().unwrap();
    println!(
        "reconcile: orphans {} missing {} foreign {} staging {}",
        rec.orphan_objects.len(),
        rec.missing_objects.len(),
        rec.foreign_entries.len(),
        rec.staging_leftovers
    );
    let _ = MetadataStatus::Extracted;

    let mut after = BTreeMap::new();
    for f in &folders {
        stamp(f, &mut after);
    }
    let changed = before
        .iter()
        .filter(|(p, v)| after.get(*p) != Some(v))
        .count();
    println!(
        "source files before {} after {} changed (size or modified time) {}",
        before.len(),
        after.len(),
        changed
    );
}

#[cfg(not(windows))]
fn main() {}
