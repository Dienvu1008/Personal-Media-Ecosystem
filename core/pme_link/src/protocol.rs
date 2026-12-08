//! Wire messages between a Device and the Hub (provisional ADR-012 transport, Reviewer decision
//! Q4): HTTP/1.1 over mutually authenticated TLS 1.3, JSON bodies, every message with a protocol
//! version. A peer that sends another version is refused (no downgrade, node-trust 8.1 item 4).

use serde::{Deserialize, Serialize};

pub const PROTOCOL_VERSION: u32 = 1;

/// Largest request or response body either side reads, in bytes. Control messages are small;
/// bulk bytes arrive in 02.2 with their own rules.
pub const MAX_BODY: usize = 64 * 1024;

pub mod path {
    pub const PAIR: &str = "/v1/pair";
    pub const PAIR_STATUS: &str = "/v1/pair/status";
    pub const SESSION: &str = "/v1/session";
    pub const MANIFEST: &str = "/v1/manifest";
    /// Followed by `/<content hash>`.
    pub const OBJECTS: &str = "/v1/objects";
    pub const INGEST: &str = "/v1/ingest";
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
