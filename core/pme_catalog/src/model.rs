//! Typed vocabulary of the Catalog. Each value maps to one string stored in the database; the
//! strings, not these Rust types, are the contract (see docs/12-roadmap/catalog-schema-v1.md).

use crate::error::Error;

macro_rules! text_enum {
    ($(#[$m:meta])* $name:ident { $($variant:ident => $text:literal),+ $(,)? }) => {
        $(#[$m])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub enum $name { $($variant),+ }
        impl $name {
            pub const ALL: &'static [$name] = &[$($name::$variant),+];
            pub fn as_str(self) -> &'static str {
                match self { $($name::$variant => $text),+ }
            }
            pub fn parse(s: &str) -> Option<$name> {
                match s { $($text => Some($name::$variant),)+ _ => None }
            }
        }
    };
}

text_enum!(
    /// Protection_Tier. Every committed asset has one (INV-016).
    Tier { Standard => "Standard", Important => "Important", Critical => "Critical" }
);
text_enum!(
    /// Privacy_Class, independent of the tier.
    Privacy { Normal => "Normal", Hidden => "Hidden", Vault => "Vault" }
);
text_enum!(
    /// Media_Asset lifecycle state.
    Lifecycle {
        Ingesting => "Ingesting",
        Active => "Active",
        Trashed => "Trashed",
        Quarantined => "Quarantined",
        Purged => "Purged",
    }
);
text_enum!(
    /// Provenance_Status. `CameraOriginal` is assigned only when evidence establishes it.
    Provenance {
        CameraOriginal => "camera-original",
        EditedOrExportedSource => "edited-or-exported-source",
        Unknown => "unknown",
    }
);
text_enum!(
    /// Role of a member file inside a revision.
    Role {
        Still => "still",
        Motion => "motion",
        Sidecar => "sidecar",
        Raw => "raw",
        Jpeg => "jpeg",
        Video => "video",
    }
);
text_enum!(
    /// Where a capture time came from, so the UI can label it honestly.
    TimeSource { Container => "container", Exif => "exif", FileTime => "file-time" }
);
text_enum!(
    /// Replica state machine (replication-integrity-health.md section 3).
    ReplicaState {
        Missing => "MISSING",
        Pending => "PENDING",
        Transferring => "TRANSFERRING",
        Verifying => "VERIFYING",
        Healthy => "HEALTHY",
        Stale => "STALE",
        Suspect => "SUSPECT",
        Corrupted => "CORRUPTED",
        Repairing => "REPAIRING",
    }
);

/// Allowed Replica transitions. The database holds the same table and enforces it with triggers;
/// a test keeps both in step.
pub const REPLICA_TRANSITIONS: &[(ReplicaState, ReplicaState)] = &[
    (ReplicaState::Missing, ReplicaState::Pending),
    (ReplicaState::Pending, ReplicaState::Transferring),
    (ReplicaState::Transferring, ReplicaState::Verifying),
    (ReplicaState::Verifying, ReplicaState::Healthy),
    (ReplicaState::Verifying, ReplicaState::Missing),
    (ReplicaState::Healthy, ReplicaState::Stale),
    (ReplicaState::Healthy, ReplicaState::Suspect),
    (ReplicaState::Suspect, ReplicaState::Corrupted),
    (ReplicaState::Suspect, ReplicaState::Healthy),
    (ReplicaState::Corrupted, ReplicaState::Repairing),
    (ReplicaState::Repairing, ReplicaState::Healthy),
    (ReplicaState::Stale, ReplicaState::Transferring),
];

/// SHA-256 as 64 lowercase hexadecimal characters.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ContentHash(String);

impl ContentHash {
    pub fn parse(s: &str) -> Result<ContentHash, Error> {
        if s.len() == 64 && s.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')) {
            Ok(ContentHash(s.to_string()))
        } else {
            Err(Error::InvalidHash(s.chars().take(80).collect()))
        }
    }
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Catalog schema version, `MAJOR.MINOR` (offline-versioning-migration.md section 4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SchemaVersion {
    pub major: u32,
    pub minor: u32,
}

impl SchemaVersion {
    pub fn parse(s: &str) -> Option<SchemaVersion> {
        let (a, b) = s.split_once('.')?;
        Some(SchemaVersion {
            major: a.parse().ok()?,
            minor: b.parse().ok()?,
        })
    }
}

impl std::fmt::Display for SchemaVersion {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}.{}", self.major, self.minor)
    }
}

/// One member file of the Original being committed.
#[derive(Debug, Clone)]
pub struct NewComponent {
    pub content_hash: ContentHash,
    pub size: u64,
    pub role: Role,
    /// Display name only. Never used as identity.
    pub original_name: String,
}

/// Everything the importer commits for one new asset, in one transaction.
/// `tier` is not optional: an asset cannot be committed without a Protection_Tier (INV-016).
#[derive(Debug, Clone)]
pub struct NewOriginal {
    pub tier: Tier,
    pub privacy: Privacy,
    pub lifecycle: Lifecycle,
    pub provenance: Provenance,
    /// Capture time (RFC 3339 text) and where it came from.
    pub captured: Option<(String, TimeSource)>,
    pub components: Vec<NewComponent>,
}

impl NewOriginal {
    /// Defaults: Normal privacy, Active, provenance unknown, no capture time.
    pub fn new(tier: Tier, components: Vec<NewComponent>) -> NewOriginal {
        NewOriginal {
            tier,
            privacy: Privacy::Normal,
            lifecycle: Lifecycle::Active,
            provenance: Provenance::Unknown,
            captured: None,
            components,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Committed {
    pub asset_id: String,
    pub revision_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssetRecord {
    pub asset_id: String,
    pub lifecycle: Lifecycle,
    pub privacy: Privacy,
    pub tier: Tier,
    pub original_revision_id: String,
    pub provenance: Provenance,
    pub captured: Option<(String, TimeSource)>,
    /// (content_hash, role, original_name) in component order.
    pub components: Vec<(ContentHash, Role, String)>,
}

/// A finding of `verify_integrity`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Violation {
    AssetWithoutOriginal(String),
    AssetWithoutTier(String),
    RevisionWithoutComponent(String),
    DanglingReference(String),
}
