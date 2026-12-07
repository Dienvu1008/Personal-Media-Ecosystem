//! Phase 01 browse read models (task 25.I). Design decisions I1 to I12 are in
//! docs/12-roadmap/browse-read-models-v1.md.
//!
//! Everything here reads. `Library` holds a read-only Catalog connection and a read-only view of
//! the derived cache. It has no write operation, and opening it creates no file or directory of its
//! own (SQLite may create its `-wal` and `-shm` companion files to read a WAL database).

use pme_catalog::{
    BrowseRow, CatalogReader, Cursor, Listing, MetadataStatus, Role, Tier, TimeSource,
    minimum_replicas,
};
use pme_storage::{DerivedView, OriginalStore};
use std::path::Path;

pub use pme_catalog::MAX_PAGE;

/// Library layout shared with the importer.
pub const CATALOG_FILE: &str = "catalog.db";
pub const DERIVED_DIR: &str = "derived";
/// Derived-cache key of a grid thumbnail.
pub const THUMB_KIND: &str = "thumb";
pub const THUMB_VARIANT: &str = "256";

/// Phase 01 has no backup subsystem (phase-01-design.md section 2).
pub const BACKUP_AVAILABLE: bool = false;

pub type Error = pme_catalog::Error;
pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Photo,
    RawPhoto,
    Video,
    Sidecar,
}

impl Kind {
    fn from_role(r: Role) -> Kind {
        match r {
            Role::Still | Role::Jpeg => Kind::Photo,
            Role::Raw => Kind::RawPhoto,
            Role::Video | Role::Motion => Kind::Video,
            Role::Sidecar => Kind::Sidecar,
        }
    }
}

/// Where a capture time came from. The UI shows this label next to the time (decision I5).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimeLabel {
    FromContainer,
    FromExif,
    FromFileTime,
}

impl TimeLabel {
    pub fn text(self) -> &'static str {
        match self {
            TimeLabel::FromContainer => "from container",
            TimeLabel::FromExif => "from EXIF",
            TimeLabel::FromFileTime => "from file time",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CaptureTime {
    /// RFC 3339 text, UTC.
    pub at: String,
    pub label: TimeLabel,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Thumbnail {
    /// The derived cache holds a thumbnail for this content hash.
    Ready,
    /// Nothing generated (decision I7). The UI shows a generic image for the kind.
    Placeholder,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Item {
    pub asset_id: String,
    /// Number of revisions, the Original included. File name, size, hash and metadata below
    /// belong to the current (highest) revision; the capture time is the Original's.
    pub revisions: u32,
    pub kind: Kind,
    /// Display only; never identity.
    pub file_name: String,
    pub size: u64,
    pub content_hash: String,
    pub captured: Option<CaptureTime>,
    pub duration_ms: Option<u64>,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub metadata: Option<MetadataStatus>,
    pub thumbnail: Thumbnail,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Page {
    pub items: Vec<Item>,
    /// Pass back to get the next page. `None` on the last page.
    pub next: Option<String>,
}

/// A fixed sentence of the posture display, derived from verified facts only (decision I8).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Statement {
    OneCopyOnThisDevice,
    NotReplicated,
    NoBackup,
    NotEncryptedByApplication,
}

impl Statement {
    pub fn text(self) -> &'static str {
        match self {
            Statement::OneCopyOnThisDevice => "Each Original is stored once, on this Device.",
            Statement::NotReplicated => "No copy exists on another Device or disk.",
            Statement::NoBackup => "No backup exists. If this disk fails, the library is lost.",
            Statement::NotEncryptedByApplication => {
                "The library is not encrypted by this application."
            }
        }
    }
}

/// Why assets are below their tier minimum.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BelowReason {
    /// Every tier needs one independent backup copy (tier table row 3).
    NoBackupCopy,
    /// Fewer HEALTHY Replicas than the tier minimum (tier table row 1).
    TooFewVerifiedCopies,
}

impl BelowReason {
    pub fn text(self) -> &'static str {
        match self {
            BelowReason::NoBackupCopy => "no independent backup copy",
            BelowReason::TooFewVerifiedCopies => "fewer verified copies than the tier minimum",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TierStatus {
    pub tier: Tier,
    pub assets: u64,
    /// Assets that meet every minimum of their tier. Zero while no backup exists.
    pub meeting_minimum: u64,
    pub below_minimum: u64,
    pub reasons: Vec<BelowReason>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Posture {
    pub statements: Vec<Statement>,
    pub timeline_assets: u64,
    pub other_files: u64,
    /// Hidden, Vault and non-Active assets, counted but not shown.
    pub not_shown: u64,
    pub stored_objects: u64,
    pub stored_bytes: u64,
    pub metadata: Vec<(MetadataStatus, u64)>,
    pub tiers: Vec<TierStatus>,
    pub without_verified_copy: u64,
    pub oldest_verification: Option<String>,
    pub newest_verification: Option<String>,
    /// (time, detail) of the latest reconcile run, if any.
    pub last_reconcile: Option<(String, String)>,
    pub audit_events: u64,
    /// False when the audit hash chain does not verify.
    pub audit_chain_ok: bool,
}

/// Read-only access to one library.
pub struct Library {
    catalog: CatalogReader,
    derived: DerivedView,
}

impl Library {
    /// Opens the library at `dir` for reading. The Catalog must already exist and be at the current
    /// schema version (the importer upgrades it).
    pub fn open(dir: &Path) -> Result<Library> {
        Ok(Library {
            catalog: CatalogReader::open(&dir.join(CATALOG_FILE))?,
            derived: DerivedView::new(&dir.join(DERIVED_DIR)),
        })
    }

    /// Photos and videos, newest first.
    pub fn timeline(&self, cursor: Option<&str>, limit: u32) -> Result<Page> {
        self.page(Listing::Timeline, cursor, limit)
    }

    /// Sidecars and other files that are not timeline items.
    pub fn other_files(&self, cursor: Option<&str>, limit: u32) -> Result<Page> {
        self.page(Listing::OtherFiles, cursor, limit)
    }

    fn page(&self, listing: Listing, cursor: Option<&str>, limit: u32) -> Result<Page> {
        let after = cursor.map(Cursor::decode).transpose()?;
        let p = self.catalog.browse_page(listing, after.as_ref(), limit)?;
        let items = p
            .rows
            .into_iter()
            .map(|r| self.item(r))
            .collect::<Result<Vec<_>>>()?;
        Ok(Page {
            items,
            next: p.next.map(|c| c.encode()),
        })
    }

    fn item(&self, r: BrowseRow) -> Result<Item> {
        let ready = self
            .derived
            .contains(THUMB_KIND, &r.content_hash, THUMB_VARIANT)
            .unwrap_or(false);
        Ok(Item {
            asset_id: r.asset_id,
            revisions: r.revisions,
            kind: Kind::from_role(r.role),
            file_name: r.original_name,
            size: r.size,
            content_hash: r.content_hash.as_str().to_string(),
            captured: r.captured.map(|(at, src)| CaptureTime {
                at,
                label: match src {
                    TimeSource::Container => TimeLabel::FromContainer,
                    TimeSource::Exif => TimeLabel::FromExif,
                    TimeSource::FileTime => TimeLabel::FromFileTime,
                },
            }),
            duration_ms: r.duration_ms,
            width: r.width,
            height: r.height,
            metadata: r.metadata_status,
            thumbnail: if ready {
                Thumbnail::Ready
            } else {
                Thumbnail::Placeholder
            },
        })
    }

    /// Every revision of an asset, the Original first. Only for assets an ordinary listing shows
    /// (Normal and Active, INV-005); for any other asset the answer is `NotFound`.
    pub fn revisions(&self, asset_id: &str) -> Result<Vec<pme_catalog::RevisionRecord>> {
        match self.catalog.get_asset(asset_id)? {
            Some(a)
                if a.privacy == pme_catalog::Privacy::Normal
                    && a.lifecycle == pme_catalog::Lifecycle::Active =>
            {
                self.catalog.list_revisions(asset_id)
            }
            _ => Err(Error::NotFound),
        }
    }

    /// Thumbnail bytes from the derived cache, when present.
    pub fn thumbnail(&self, content_hash: &str) -> Result<Option<Vec<u8>>> {
        let h = pme_catalog::ContentHash::parse(content_hash)?;
        Ok(self
            .derived
            .get(THUMB_KIND, &h, THUMB_VARIANT)
            .ok()
            .flatten())
    }

    /// The posture display, recomputed from its sources on every call (decisions I8 to I10).
    pub fn posture(&self) -> Result<Posture> {
        let f = self.catalog.library_facts()?;
        let caps = OriginalStore::CAPABILITIES;
        let mut statements = Vec::new();
        if !caps.replicated {
            statements.push(Statement::OneCopyOnThisDevice);
            statements.push(Statement::NotReplicated);
        }
        if !BACKUP_AVAILABLE {
            statements.push(Statement::NoBackup);
        }
        if !caps.encrypted_by_application {
            statements.push(Statement::NotEncryptedByApplication);
        }
        let tiers = f
            .tiers
            .iter()
            .map(|&(tier, assets, enough_copies)| {
                let mut reasons = Vec::new();
                if !BACKUP_AVAILABLE {
                    reasons.push(BelowReason::NoBackupCopy);
                }
                if enough_copies < assets {
                    reasons.push(BelowReason::TooFewVerifiedCopies);
                }
                let meeting = if BACKUP_AVAILABLE { enough_copies } else { 0 };
                debug_assert!(minimum_replicas(tier) >= 1);
                TierStatus {
                    tier,
                    assets,
                    meeting_minimum: meeting,
                    below_minimum: assets - meeting,
                    reasons,
                }
            })
            .collect();
        let (summary, problems) = self.catalog.verify_audit_chain()?;
        Ok(Posture {
            statements,
            timeline_assets: f.timeline_assets,
            other_files: f.other_files,
            not_shown: f.not_shown,
            stored_objects: f.stored_objects,
            stored_bytes: f.stored_bytes,
            metadata: f.metadata,
            tiers,
            without_verified_copy: f.without_verified_copy,
            oldest_verification: f.oldest_verification,
            newest_verification: f.newest_verification,
            last_reconcile: f.last_reconcile,
            audit_events: summary.events,
            audit_chain_ok: problems.is_empty(),
        })
    }
}
