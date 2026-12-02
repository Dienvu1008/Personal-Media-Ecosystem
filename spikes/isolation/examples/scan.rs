//! Read-only B1 scan over a real folder. Usage: scan <root> <out.csv>
//! The CSV holds private paths and must NOT be committed. Only aggregate results go in the docs.
use pme_isolation::mp4::{self, Mp4Error};
use std::collections::BTreeMap;
use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::time::{Instant, SystemTime};

fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(rd) = fs::read_dir(dir) else { return };
    for e in rd.flatten() {
        let p = e.path();
        match e.file_type() {
            Ok(t) if t.is_dir() => walk(&p, out),
            Ok(t) if t.is_file() => {
                let ext = p
                    .extension()
                    .map(|x| x.to_string_lossy().to_lowercase())
                    .unwrap_or_default();
                if matches!(ext.as_str(), "mp4" | "mov" | "m4v" | "3gp") {
                    out.push(p);
                }
            }
            _ => {}
        }
    }
}

fn brand(p: &Path) -> String {
    let mut b = [0u8; 12];
    match fs::File::open(p).and_then(|mut f| f.read_exact(&mut b)) {
        Ok(()) if &b[4..8] == b"ftyp" => String::from_utf8_lossy(&b[8..12]).trim().to_string(),
        Ok(()) => format!(
            "no-ftyp({})",
            String::from_utf8_lossy(&b[4..8]).escape_debug()
        ),
        Err(_) => "unreadable".into(),
    }
}

fn stamp(p: &Path) -> (u64, Option<SystemTime>) {
    fs::metadata(p)
        .map(|m| (m.len(), m.modified().ok()))
        .unwrap_or((0, None))
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let mut files = Vec::new();
    walk(Path::new(&a[1]), &mut files);
    files.sort();
    let mut csv = fs::File::create(&a[2]).unwrap();
    writeln!(
        csv,
        "path,ext,brand,size,result,duration_ms,w,h,creation_unix,ms"
    )
    .unwrap();
    let (mut ok, mut changed) = (0u32, 0u32);
    let mut results: BTreeMap<String, u32> = BTreeMap::new();
    let mut by_ext: BTreeMap<String, (u32, u32)> = BTreeMap::new();
    let mut times = Vec::new();
    let (mut no_ctime, mut no_dims, mut zero_dur) = (0, 0, 0);
    for p in &files {
        let before = stamp(p);
        let t = Instant::now();
        let r = mp4::read_file(p);
        let ms = t.elapsed().as_secs_f64() * 1000.0;
        times.push(ms);
        if stamp(p) != before {
            changed += 1;
        }
        let ext = p.extension().unwrap().to_string_lossy().to_lowercase();
        let e = by_ext.entry(ext.clone()).or_default();
        e.0 += 1;
        let (label, d, w, h, c) = match &r {
            Ok(i) => {
                ok += 1;
                e.1 += 1;
                no_ctime += i.creation_unix.is_none() as u32;
                no_dims += (i.width == 0) as u32;
                zero_dur += i.duration_ms.is_none() as u32;
                (
                    "ok".to_string(),
                    i.duration_ms.unwrap_or(0),
                    i.width,
                    i.height,
                    i.creation_unix.unwrap_or(0),
                )
            }
            Err(Mp4Error::Malformed(m)) => (format!("malformed: {m}"), 0, 0, 0, 0),
            Err(other) => (format!("{other:?}"), 0, 0, 0, 0),
        };
        *results.entry(label.clone()).or_default() += 1;
        writeln!(
            csv,
            "\"{}\",{ext},{},{},{label},{d},{w},{h},{c},{ms:.2}",
            p.display(),
            brand(p),
            before.0
        )
        .unwrap();
    }
    times.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let pct = |q: f64| {
        times
            .get(((times.len() as f64 * q) as usize).min(times.len().saturating_sub(1)))
            .copied()
            .unwrap_or(0.0)
    };
    println!("files scanned: {}", files.len());
    println!("parsed ok: {ok}; source size/mtime changed during scan: {changed}");
    println!("by extension (total, ok): {by_ext:?}");
    println!("results: {results:?}");
    println!(
        "ok but creation time unknown: {no_ctime}; no dimensions: {no_dims}; duration unknown: {zero_dur}"
    );
    println!(
        "read time ms: p50 {:.2} p95 {:.2} max {:.2}",
        pct(0.5),
        pct(0.95),
        pct(1.0)
    );
}
