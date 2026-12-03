use crate::{
    Capabilities, ContentHash, Enumeration, Error, OriginalObjects, Put, PutOutcome, Result,
    VerifyResult, hash_file, hash_reader, hex,
};
use sha2::{Digest, Sha256};
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

static SEQ: AtomicU64 = AtomicU64::new(0);

/// Content-addressed, write-once store of Originals on one local volume.
///
/// Layout under `root`: `sha256/<h[0..2]>/<h[2..4]>/<hash>` for objects and `staging/` for files
/// that are still being written. Only fully verified bytes are ever linked into `sha256/`.
pub struct OriginalStore {
    root: PathBuf,
    objects: PathBuf,
    staging: PathBuf,
}

impl OriginalStore {
    /// Fixed facts about this adapter, also readable without opening a store (read models).
    pub const CAPABILITIES: Capabilities = Capabilities {
        write_once: true,
        server_side_verification: false,
        authority_epoch_enforcement: false,
        replicated: false,
        encrypted_by_application: false,
        read_only_attribute: true,
    };

    /// Opens or creates the store. Refuses a volume without hard-link support (S4).
    pub fn open(root: &Path) -> Result<OriginalStore> {
        let objects = root.join("sha256");
        let staging = root.join("staging");
        fs::create_dir_all(&objects)?;
        fs::create_dir_all(&staging)?;
        let store = OriginalStore {
            root: root.to_path_buf(),
            objects,
            staging,
        };
        store.probe_hard_links()?;
        Ok(store)
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    fn probe_hard_links(&self) -> Result<()> {
        let a = self.staging.join(unique_name("probe"));
        let b = self.staging.join(unique_name("probe-link"));
        fs::write(&a, b"probe")?;
        let linked = fs::hard_link(&a, &b);
        let _ = fs::remove_file(&b);
        let _ = fs::remove_file(&a);
        linked.map_err(|_| Error::UnsupportedVolume)
    }

    fn path_of(&self, h: &ContentHash) -> PathBuf {
        let s = h.as_str();
        self.objects.join(&s[0..2]).join(&s[2..4]).join(s)
    }

    /// Reads `source` read-only and stores it. The source is never opened for writing.
    pub fn put_file(&self, source: &Path, expected: Option<&ContentHash>) -> Result<Put> {
        let mut f = File::open(source)?;
        self.put(&mut f, expected)
    }

    fn put_inner(
        &self,
        stage: &Path,
        data: &mut dyn Read,
        expected: Option<&ContentHash>,
    ) -> Result<Put> {
        // 1. Copy to staging while hashing.
        let mut f = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(stage)?;
        let mut hasher = Sha256::new();
        let mut buf = vec![0u8; crate::BUF];
        let mut size = 0u64;
        loop {
            match data.read(&mut buf) {
                Ok(0) => break,
                Ok(n) => {
                    hasher.update(&buf[..n]);
                    f.write_all(&buf[..n])?;
                    size += n as u64;
                }
                Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
                Err(e) => return Err(e.into()),
            }
        }
        f.sync_all()?;
        drop(f);
        let streamed = hex(&hasher.finalize());
        if let Some(e) = expected
            && e.as_str() != streamed
        {
            return Err(Error::HashMismatch {
                expected: e.as_str().to_string(),
                actual: streamed,
            });
        }
        // 2. Read the staged file back from disk and compare.
        let (back, back_size) = hash_file(stage)?;
        if back != streamed || back_size != size {
            return Err(Error::ReadBackMismatch);
        }
        // 3. Publish. hard_link fails when the address exists, so it can never overwrite.
        let hash = ContentHash::parse(&streamed).map_err(|_| Error::ReadBackMismatch)?;
        let target = self.path_of(&hash);
        fs::create_dir_all(target.parent().expect("object path has a parent"))?;
        match fs::hard_link(stage, &target) {
            Ok(()) => {
                // Remove the staging name first: the read-only attribute is shared by both names.
                fs::remove_file(stage)?;
                let mut perm = fs::metadata(&target)?.permissions();
                perm.set_readonly(true);
                fs::set_permissions(&target, perm)?;
                Ok(Put {
                    hash,
                    size,
                    outcome: PutOutcome::Created,
                })
            }
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {
                let existing = fs::metadata(&target)?.len();
                if existing != size {
                    return Err(Error::StoredObjectDamaged {
                        hash: streamed,
                        existing,
                        given: size,
                    });
                }
                Ok(Put {
                    hash,
                    size,
                    outcome: PutOutcome::AlreadyPresent,
                })
            }
            Err(e) => Err(e.into()),
        }
    }

    /// Staging files left by a crash. They are not objects.
    pub fn list_staging(&self) -> Result<Vec<PathBuf>> {
        let mut out = Vec::new();
        for e in fs::read_dir(&self.staging)? {
            out.push(e?.path());
        }
        Ok(out)
    }

    /// Deletes staging files not modified for `older_than`. Touches nothing under `sha256/` (S11).
    pub fn sweep_staging(&self, older_than: Duration) -> Result<usize> {
        let now = SystemTime::now();
        let mut n = 0;
        for p in self.list_staging()? {
            let m = fs::metadata(&p)?;
            let age = now.duration_since(m.modified()?).unwrap_or_default();
            if m.is_file() && age >= older_than {
                fs::remove_file(&p)?;
                n += 1;
            }
        }
        Ok(n)
    }
}

fn unique_name(prefix: &str) -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    format!(
        "{prefix}-{}-{}-{nanos}",
        std::process::id(),
        SEQ.fetch_add(1, Ordering::SeqCst)
    )
}

impl OriginalObjects for OriginalStore {
    fn put(&self, data: &mut dyn Read, expected: Option<&ContentHash>) -> Result<Put> {
        let stage = self.staging.join(unique_name("put"));
        let result = self.put_inner(&stage, data, expected);
        // The staging file is the driver's own temporary; remove it on every path.
        match fs::remove_file(&stage) {
            Ok(()) => {}
            Err(e) if e.kind() == io::ErrorKind::NotFound => {}
            Err(e) if result.is_ok() => return Err(e.into()),
            Err(_) => {}
        }
        result
    }

    fn open(&self, hash: &ContentHash) -> Result<File> {
        match OpenOptions::new().read(true).open(self.path_of(hash)) {
            Ok(f) => Ok(f),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Err(Error::NotFound),
            Err(e) => Err(e.into()),
        }
    }

    fn verify(&self, hash: &ContentHash) -> Result<VerifyResult> {
        match File::open(self.path_of(hash)) {
            Ok(mut f) => {
                let (actual, _) = hash_reader(&mut f)?;
                if actual == hash.as_str() {
                    Ok(VerifyResult::Match)
                } else {
                    Ok(VerifyResult::Mismatch {
                        actual: ContentHash::parse(&actual).map_err(|_| Error::ReadBackMismatch)?,
                    })
                }
            }
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(VerifyResult::Missing),
            Err(e) => Err(e.into()),
        }
    }

    fn stat(&self, hash: &ContentHash) -> Result<Option<u64>> {
        match fs::metadata(self.path_of(hash)) {
            Ok(m) => Ok(Some(m.len())),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(e.into()),
        }
    }

    fn enumerate(&self) -> Result<Enumeration> {
        let mut objects = Vec::new();
        let mut foreign = Vec::new();
        let rel = |p: &Path| p.strip_prefix(&self.objects).unwrap_or(p).to_path_buf();
        for d1 in fs::read_dir(&self.objects)? {
            let d1 = d1?;
            let n1 = d1.file_name().to_string_lossy().to_string();
            if !d1.file_type()?.is_dir() || n1.len() != 2 {
                foreign.push(rel(&d1.path()));
                continue;
            }
            for d2 in fs::read_dir(d1.path())? {
                let d2 = d2?;
                let n2 = d2.file_name().to_string_lossy().to_string();
                if !d2.file_type()?.is_dir() || n2.len() != 2 {
                    foreign.push(rel(&d2.path()));
                    continue;
                }
                for f in fs::read_dir(d2.path())? {
                    let f = f?;
                    let name = f.file_name().to_string_lossy().to_string();
                    match ContentHash::parse(&name) {
                        Ok(h)
                            if f.file_type()?.is_file()
                                && name.starts_with(&format!("{n1}{n2}")) =>
                        {
                            objects.push(h)
                        }
                        _ => foreign.push(rel(&f.path())),
                    }
                }
            }
        }
        objects.sort_by(|a, b| a.as_str().cmp(b.as_str()));
        foreign.sort();
        Ok(Enumeration { objects, foreign })
    }

    fn describe(&self) -> Capabilities {
        OriginalStore::CAPABILITIES
    }
}
