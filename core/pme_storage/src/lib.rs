//! Phase 01 local storage driver (task 25.G). Design decisions S1 to S14 are in
//! docs/12-roadmap/storage-driver-v1.md.
//!
//! * `OriginalStore`: content-addressed and write-once. There is no overwrite, append or remove
//!   operation (ADR-008). Nothing becomes visible at an object's address until its bytes were read
//!   back and verified.
//! * `DerivedStore`: a cache in a different directory tree, keyed by source hash, replaceable.
//!   It shares no address space with Originals.
//! * The driver never touches the Catalog.

mod derived;
mod original;

pub use derived::{DerivedStore, DerivedView};
pub use original::OriginalStore;
pub use pme_catalog::ContentHash;

use sha2::{Digest, Sha256};
use std::fs::File;
use std::io::{self, Read};
use std::path::{Path, PathBuf};

#[derive(Debug)]
pub enum Error {
    Io(io::Error),
    /// The bytes do not have the hash the caller expected. Nothing was published.
    HashMismatch {
        expected: String,
        actual: String,
    },
    /// The staged copy did not read back equal to what was written. Nothing was published.
    ReadBackMismatch,
    /// An object with this address exists but has a different size. It is left untouched.
    StoredObjectDamaged {
        hash: String,
        existing: u64,
        given: u64,
    },
    /// The volume cannot create hard links, which atomic non-overwriting publish needs (S4).
    UnsupportedVolume,
    /// Originals and derived roots are the same directory or nested in each other (S1).
    RootsNotDisjoint,
    InvalidKey(String),
    NotFound,
}

pub type Result<T> = std::result::Result<T, Error>;

impl From<io::Error> for Error {
    fn from(e: io::Error) -> Error {
        Error::Io(e)
    }
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::Io(e) => write!(f, "storage I/O error: {e}"),
            Error::HashMismatch { expected, actual } => {
                write!(f, "content hash {actual} is not the expected {expected}")
            }
            Error::ReadBackMismatch => write!(f, "staged copy did not read back identically"),
            Error::StoredObjectDamaged {
                hash,
                existing,
                given,
            } => write!(
                f,
                "stored object {hash} has size {existing}, new content has size {given}"
            ),
            Error::UnsupportedVolume => write!(f, "the volume does not support hard links"),
            Error::RootsNotDisjoint => write!(f, "originals and derived roots overlap"),
            Error::InvalidKey(k) => write!(f, "invalid derived key part: {k:?}"),
            Error::NotFound => write!(f, "not found"),
        }
    }
}

impl std::error::Error for Error {}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PutOutcome {
    Created,
    AlreadyPresent,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Put {
    pub hash: ContentHash,
    pub size: u64,
    pub outcome: PutOutcome,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VerifyResult {
    Match,
    /// The bytes at the address hash to something else: the object is damaged or tampered with.
    Mismatch {
        actual: ContentHash,
    },
    Missing,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Enumeration {
    /// Hashes present at a valid address.
    pub objects: Vec<ContentHash>,
    /// Entries inside the object tree that are not a valid object (relative paths). Never touched.
    pub foreign: Vec<PathBuf>,
}

/// Fixed facts about this adapter (ADR-024 `Describe`), for the posture display.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Capabilities {
    pub write_once: bool,
    pub server_side_verification: bool,
    pub authority_epoch_enforcement: bool,
    pub replicated: bool,
    pub encrypted_by_application: bool,
    /// The read-only attribute is set on every Original; the owner can clear it (defence in depth).
    pub read_only_attribute: bool,
}

/// The storage port for Originals, reduced to the operations Phase 01 uses (S6, S9).
/// There is intentionally no overwrite, append or remove.
pub trait OriginalObjects {
    /// Stores the bytes under their SHA-256. `expected`, when given, must equal the hash.
    fn put(&self, data: &mut dyn Read, expected: Option<&ContentHash>) -> Result<Put>;
    /// Opens a stored object read-only.
    fn open(&self, hash: &ContentHash) -> Result<File>;
    /// Re-reads the object and compares its hash to its address.
    fn verify(&self, hash: &ContentHash) -> Result<VerifyResult>;
    /// Size in bytes, or `None` when the object is absent.
    fn stat(&self, hash: &ContentHash) -> Result<Option<u64>>;
    fn enumerate(&self) -> Result<Enumeration>;
    fn describe(&self) -> Capabilities;
}

const BUF: usize = 1 << 20;

pub(crate) fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// Streaming SHA-256 of everything `r` yields. Returns (hash, size).
pub(crate) fn hash_reader(r: &mut dyn Read) -> io::Result<(String, u64)> {
    let mut h = Sha256::new();
    let mut buf = vec![0u8; BUF];
    let mut size = 0u64;
    loop {
        match r.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => {
                h.update(&buf[..n]);
                size += n as u64;
            }
            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(e),
        }
    }
    Ok((hex(&h.finalize()), size))
}

pub(crate) fn hash_file(path: &Path) -> io::Result<(String, u64)> {
    hash_reader(&mut File::open(path)?)
}

/// True when `a` and `b` are the same directory or one contains the other (after resolving).
pub(crate) fn overlaps(a: &Path, b: &Path) -> io::Result<bool> {
    let (a, b) = (a.canonicalize()?, b.canonicalize()?);
    Ok(a.starts_with(&b) || b.starts_with(&a))
}
