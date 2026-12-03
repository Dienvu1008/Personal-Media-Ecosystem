use crate::{ContentHash, Error, OriginalStore, Result, overlaps};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

static SEQ: AtomicU64 = AtomicU64::new(0);

/// Cache for derived content (thumbnails, previews, extracted metadata). It lives in a different
/// directory tree from Originals, is keyed by (kind, source hash, variant), and may be replaced or
/// evicted at any time. It holds no Original and cannot address one (S1, S12).
pub struct DerivedStore {
    root: PathBuf,
}

fn valid_part(s: &str) -> Result<()> {
    let ok = !s.is_empty()
        && s.len() <= 32
        && s.bytes()
            .all(|b| matches!(b, b'a'..=b'z' | b'0'..=b'9' | b'_'));
    if ok {
        Ok(())
    } else {
        Err(Error::InvalidKey(s.chars().take(40).collect()))
    }
}

impl DerivedStore {
    /// Opens or creates the cache at `root`. Refuses a root that is the same as, inside or around
    /// the Originals store root.
    pub fn open(root: &Path, originals: &OriginalStore) -> Result<DerivedStore> {
        fs::create_dir_all(root)?;
        if overlaps(root, originals.root())? {
            return Err(Error::RootsNotDisjoint);
        }
        Ok(DerivedStore {
            root: root.to_path_buf(),
        })
    }

    fn path_of(&self, kind: &str, source: &ContentHash, variant: &str) -> Result<PathBuf> {
        entry_path(&self.root, kind, source, variant)
    }

    /// Stores or atomically replaces one derived entry.
    pub fn put(&self, kind: &str, source: &ContentHash, variant: &str, bytes: &[u8]) -> Result<()> {
        let target = self.path_of(kind, source, variant)?;
        fs::create_dir_all(target.parent().expect("derived path has a parent"))?;
        let tmp = target.with_extension(format!("tmp{}", SEQ.fetch_add(1, Ordering::SeqCst)));
        fs::write(&tmp, bytes)?;
        match fs::rename(&tmp, &target) {
            Ok(()) => Ok(()),
            Err(e) => {
                let _ = fs::remove_file(&tmp);
                Err(e.into())
            }
        }
    }

    pub fn get(&self, kind: &str, source: &ContentHash, variant: &str) -> Result<Option<Vec<u8>>> {
        match fs::read(self.path_of(kind, source, variant)?) {
            Ok(b) => Ok(Some(b)),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(e.into()),
        }
    }

    /// Removes one cache entry. Returns whether it existed. Derived content can always be rebuilt
    /// from the Original, so this is cache eviction and not data loss.
    pub fn evict(&self, kind: &str, source: &ContentHash, variant: &str) -> Result<bool> {
        match fs::remove_file(self.path_of(kind, source, variant)?) {
            Ok(()) => Ok(true),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(false),
            Err(e) => Err(e.into()),
        }
    }
}

fn entry_path(root: &Path, kind: &str, source: &ContentHash, variant: &str) -> Result<PathBuf> {
    valid_part(kind)?;
    valid_part(variant)?;
    let h = source.as_str();
    Ok(root
        .join(kind)
        .join(&h[0..2])
        .join(format!("{h}-{variant}")))
}

/// Read-only view of a derived cache for read models (decision I6). Constructing it creates no
/// directory and no file, and it has no write or evict operation. A missing cache is empty.
pub struct DerivedView {
    root: PathBuf,
}

impl DerivedView {
    pub fn new(root: &Path) -> DerivedView {
        DerivedView {
            root: root.to_path_buf(),
        }
    }

    pub fn contains(&self, kind: &str, source: &ContentHash, variant: &str) -> Result<bool> {
        match fs::metadata(entry_path(&self.root, kind, source, variant)?) {
            Ok(m) => Ok(m.is_file()),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(false),
            Err(e) => Err(e.into()),
        }
    }

    pub fn get(&self, kind: &str, source: &ContentHash, variant: &str) -> Result<Option<Vec<u8>>> {
        match fs::read(entry_path(&self.root, kind, source, variant)?) {
            Ok(b) => Ok(Some(b)),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(e.into()),
        }
    }
}
