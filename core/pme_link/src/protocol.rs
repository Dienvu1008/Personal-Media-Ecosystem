//! Wire messages between a Device and the Hub (provisional ADR-012 transport, Reviewer decision
//! Q4): HTTP/1.1 over mutually authenticated TLS 1.3, JSON bodies, every message with a protocol
//! version. A peer that sends another version is refused (no downgrade, node-trust 8.1 item 4).

use serde::{Deserialize, Serialize};

pub const PROTOCOL_VERSION: u32 = 1;

/// Largest control message body either side reads, in bytes.
pub const MAX_BODY: usize = 64 * 1024;

/// Largest ingest offer body (A-SY04): the chunk list of a file of about 60 GiB.
pub const MAX_OFFER_BODY: usize = 1024 * 1024;

/// Chunk size of an ingest transfer (A-SY01). The Hub accepts chunks of at most this size.
pub const CHUNK_SIZE: u64 = 4 * 1024 * 1024;

/// Largest manifest answer the Device reads.
pub const MAX_MANIFEST_BODY: usize = 4 * 1024 * 1024;

pub mod path {
    pub const PAIR: &str = "/v1/pair";
    pub const PAIR_STATUS: &str = "/v1/pair/status";
    pub const SESSION: &str = "/v1/session";
    pub const MANIFEST: &str = "/v1/manifest";
    /// Followed by `/<content hash>`.
    pub const OBJECTS: &str = "/v1/objects";
    /// `POST` offers; `GET /v1/ingest/<op>` reports; `PUT /v1/ingest/<op>/chunks/<n>` sends.
    pub const INGEST: &str = "/v1/ingest";
    pub const TOMBSTONES: &str = "/v1/tombstones";
    pub const CHECKPOINT: &str = "/v1/checkpoint";
    /// `GET`: the Hub's backup state and seal key (02.3).
    pub const BACKUP: &str = "/v1/backup";
    /// `POST`: KB, sealed to the Hub and wrapped under the recovery KEK.
    pub const BACKUP_KEY: &str = "/v1/backup/key";
    /// `GET ?after=<seq>`: Protection_Receipts of revisions this Device sent.
    pub const RECEIPTS: &str = "/v1/receipts";
}

/// Refusal reason codes. Only `revoked` says anything about the registry entry
/// (device-identity 6.5); the others describe the request.
pub mod reason {
    pub const REVOKED: &str = "revoked";
    pub const REFUSED: &str = "refused";
    pub const TOKEN_REFUSED: &str = "pairing-token-refused";
    pub const TOKEN_EXPIRED: &str = "access-token-expired";
    pub const NO_TOKEN: &str = "access-token-required";
    pub const PROTOCOL: &str = "protocol-version";
    pub const BAD_REQUEST: &str = "bad-request";
    pub const RATE_LIMITED: &str = "rate-limited";
    pub const SCOPE: &str = "out-of-scope";
    /// The Device is past its Maximum_Offline_Period and must reconcile first (INV-030).
    pub const RECONCILE_FIRST: &str = "reconcile-first";
    /// The named Hub asset was deleted (it has a Tombstone).
    pub const TOMBSTONED: &str = "tombstoned";
    /// The named Hub asset is in the trash; try again later.
    pub const ASSET_TRASHED: &str = "asset-trashed";
    /// The operation identifier is known with another Device or other content.
    pub const OPERATION_CONFLICT: &str = "operation-conflict";
    /// A chunk does not match its declared checksum. It was not kept.
    pub const CHUNK_CHECKSUM: &str = "chunk-checksum";
    pub const NOT_FOUND: &str = "not-found";
    /// No qualifying Interim_Backup or no backup key: valuable media are not ingested (02-A11).
    pub const NO_PROTECTION_PATH: &str = "no-protection-path";
    pub const BACKUP_KEY_SET: &str = "backup-key-already-set";
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PairRequest {
    pub protocol: u32,
    /// 16 hex digits.
    pub token_id: String,
    /// 32 hex digits. Sent once, inside the pinned TLS channel.
    pub secret: String,
    pub name: String,
    /// `platform-store` or `owner-only-file`.
    pub key_protection: String,
    /// `desktop` or `phone`; selects the Maximum_Offline_Period. Added in 02.2.
    #[serde(default = "desktop")]
    pub device_class: String,
}

fn desktop() -> String {
    "desktop".into()
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum PairState {
    Enrolling,
    Active,
    Rejected,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PairResponse {
    pub protocol: u32,
    pub device_id: String,
    pub state: PairState,
    /// Unix seconds by which the user must confirm at the Hub.
    pub confirm_by: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct StatusRequest {
    pub protocol: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PairStatus {
    pub protocol: u32,
    pub device_id: String,
    pub state: PairState,
    /// Present when `state` is Active: the credential and the first access token (step 10).
    pub session: Option<SessionGrant>,
}

#[derive(Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SessionGrant {
    pub protocol: u32,
    pub device_id: String,
    pub session_id: String,
    /// 64 hex digits; valid only on a connection made with the same key.
    pub access_token: String,
    pub expires_at: i64,
    pub credential_expires_at: i64,
    pub revocation_list_version: u64,
    /// The last change sequence this Device confirmed at the Hub (02.2).
    #[serde(default)]
    pub checkpoint: u64,
    /// The Device is past its Maximum_Offline_Period: it must fetch Tombstones and the manifest and
    /// confirm a checkpoint before it may send anything (02.2).
    #[serde(default)]
    pub reconcile_required: bool,
}

impl std::fmt::Debug for SessionGrant {
    // The access token is never printed.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SessionGrant")
            .field("device_id", &self.device_id)
            .field("session_id", &self.session_id)
            .field("expires_at", &self.expires_at)
            .finish_non_exhaustive()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Refusal {
    pub protocol: u32,
    pub reason: String,
}

/// The answer of an endpoint whose content arrives in 02.2. It is only returned after the
/// session and scope checks pass.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct NotYet {
    pub protocol: u32,
    pub status: String,
    pub increment: String,
}

// ---- 02.2: ingest, manifest, Tombstones, checkpoint -----------------------------------------

/// `IngestOffer` (device-sync section 4, step 1).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct IngestOffer {
    pub protocol: u32,
    /// 32 hex digits, made once by the Device and reused on every retry.
    pub op_id: String,
    /// The Hub asset a later revision belongs to; absent for an Original.
    pub hub_asset_id: Option<String>,
    pub content_hash: String,
    pub size: u64,
    pub chunk_size: u64,
    /// SHA-256 of every chunk, in order.
    pub chunk_hashes: Vec<String>,
    pub original_name: String,
    pub source_mtime_ns: i64,
    /// `Normal` or `Hidden`. Vault is never sent before K1.
    pub privacy: String,
}

/// The Ingest_Receipt (device-sync 4.1). Transport evidence only: never protection.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct IngestReceipt {
    pub receipt_id: String,
    pub op_id: String,
    pub content_hash: String,
    pub staged_at: i64,
    /// Always "transport acknowledgement only; not protection".
    pub meaning: String,
}

pub const RECEIPT_MEANING: &str = "transport acknowledgement only; not protection";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct IngestStatus {
    pub protocol: u32,
    pub op_id: String,
    /// `Receiving`, `Staged`, `Committed` or `Rejected`.
    pub state: String,
    /// Chunks the Hub does not hold yet.
    pub missing: Vec<u32>,
    pub receipt: Option<IngestReceipt>,
    pub hub_asset_id: Option<String>,
    pub hub_revision_id: Option<String>,
    pub reject_reason: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ManifestEntry {
    pub seq: u64,
    pub hub_asset_id: String,
    /// `ingested`, `revision-added`, `trashed`, `restored`, `tombstoned` or `privacy-changed`.
    pub change: String,
    pub at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Manifest {
    pub protocol: u32,
    pub entries: Vec<ManifestEntry>,
    /// The sequence to confirm when `entries` is complete (`more` is false).
    pub head: u64,
    pub more: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Tombstone {
    pub hub_asset_id: String,
    pub hub_revision_id: String,
    pub authority_epoch: i64,
    pub deletion_time: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Tombstones {
    pub protocol: u32,
    pub tombstones: Vec<Tombstone>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CheckpointRequest {
    pub protocol: u32,
    pub seq: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CheckpointAnswer {
    pub protocol: u32,
    pub checkpoint: u64,
    pub reconcile_required: bool,
}

// ---- 02.3: Interim_Backup key and Protection_Receipts -----------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct BackupInfo {
    pub protocol: u32,
    pub configured: bool,
    /// The last check found Object Lock, versioning, COMPLIANCE retention and a refused delete.
    pub qualified: bool,
    pub key_set: bool,
    pub key_id: Option<String>,
    /// The Hub's X25519 seal key, 64 hex digits; KB is sealed to it.
    pub seal_public: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SetBackupKey {
    pub protocol: u32,
    pub key_id: String,
    /// The Recovery_Code verifier (it cannot be turned back into the code).
    pub verifier: String,
    /// KB wrapped under the recovery KEK, hex.
    pub kb_under_recovery: String,
    /// KB sealed to `BackupInfo::seal_public`, hex.
    pub kb_sealed: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ReceiptEntry {
    pub seq: u64,
    pub hub_revision_id: String,
    /// The receipt, exactly the bytes that were signed.
    pub receipt: String,
    /// Ed25519 over `receipt` with the Hub's identity key, hex.
    pub signature: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Receipts {
    pub protocol: u32,
    /// The Hub's Ed25519 public key, hex; its SPKI hashes to the pinned fingerprint.
    pub hub_public_key: String,
    pub receipts: Vec<ReceiptEntry>,
}

/// A Protection_Receipt (device-sync 6.1; R26.9).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ProtectionReceipt {
    pub format: String,
    pub receipt_id: String,
    pub receipt_revision: u32,
    pub hub_asset_id: String,
    pub hub_revision_id: String,
    pub content_hash: String,
    pub size: u64,
    pub tier: String,
    pub copies: Vec<ReceiptCopy>,
    pub issued_at: i64,
    pub statement: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ReceiptCopy {
    /// `hub-primary` or `interim-backup`.
    pub kind: String,
    pub destination: String,
    pub verified_at: String,
}

pub const RECEIPT_FORMAT: &str = "pme-protection-receipt-v1";
pub const RECEIPT_STATEMENT: &str = "Standard minimum met: a verified Hub copy and a verified interim backup copy on another host and disk. The interim copy is restore tested, not a validated backup.";
