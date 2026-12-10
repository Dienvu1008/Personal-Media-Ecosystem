//! The Hub of increment 02.1 (proposal N1, N2, N5, N6, N8, N9).
//!
//! * `hub`: registry decisions on every connection and request, pairing, sessions, revocation.
//! * `server`: the TLS 1.3 server with pinned client keys (configuration in pme_link::tls).
//! * `admin`: the local administration interface used by the `pme_hub` command-line tool.
//! * `clock`: the time source for registry times and token expiry.
//!
//! The manifest, object and ingest endpoints exist only as authenticated stubs; their content comes
//! in 02.2.

pub mod admin;
pub mod backup;
pub mod clock;
pub mod hub;
mod ingest;
pub mod s3;
pub mod server;

pub use admin::{AdminRequest, AdminResponse};
pub use clock::{Clock, ManualClock, SystemClock};
pub use hub::{
    DEFAULT_CREDENTIAL_VALIDITY, DEFAULT_SESSION_TTL, DEFAULT_TOKEN_TTL, Hub, HubError, HubOptions,
    IssuedCode, Scope,
};
pub use server::Running;
