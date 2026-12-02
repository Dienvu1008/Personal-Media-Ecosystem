use pme_spike_core as core;
use std::path::Path;

pub struct ImportSummary {
    pub files: u32,
    pub objects_created: u32,
    pub objects_already_present: u32,
    pub assets: u32,
    pub schema_version: String,
}

/// Trivial synchronous call, used to measure binding call latency.
#[flutter_rust_bridge::frb(sync)]
pub fn ping(n: u32) -> u32 {
    n.wrapping_add(1)
}

/// Streaming SHA-256 of a file (read-only open).
pub fn hash_file(path: String) -> Result<String, String> {
    core::sha256_file(Path::new(&path)).map_err(|e| e.to_string())
}

/// Spike import: discover, hash, write-once store, and insert one asset row per file with a tier,
/// all inside one catalog transaction. Sources are only read.
pub fn import_spike(src: String, store: String, catalog: String) -> Result<ImportSummary, String> {
    let e = |x: &dyn std::fmt::Display| x.to_string();
    std::fs::create_dir_all(&store).map_err(|x| e(&x))?;
    let mut conn = core::open_catalog(Path::new(&catalog)).map_err(|x| e(&x))?;
    let files = core::discover(Path::new(&src)).map_err(|x| e(&x))?;
    let tx = conn.transaction().map_err(|x| e(&x))?;
    let (mut created, mut present) = (0u32, 0u32);
    for f in &files {
        let (hash, put) = core::store_put(Path::new(&store), f).map_err(|x| e(&x))?;
        match put {
            core::Put::Created => created += 1,
            core::Put::AlreadyPresent => present += 1,
        }
        tx.execute("INSERT INTO asset(object_hash,tier) VALUES(?1,'Standard')", [&hash]).map_err(|x| e(&x))?;
    }
    tx.commit().map_err(|x| e(&x))?;
    let assets: u32 = conn.query_row("SELECT COUNT(*) FROM asset", [], |r| r.get(0)).map_err(|x| e(&x))?;
    Ok(ImportSummary {
        files: files.len() as u32,
        objects_created: created,
        objects_already_present: present,
        assets,
        schema_version: core::SCHEMA_VERSION.to_string(),
    })
}

#[flutter_rust_bridge::frb(init)]
pub fn init_app() {
    flutter_rust_bridge::setup_default_user_utils();
}