//! The link between a Device and the Hub (increment 02.1).
//!
//! * `protocol`: the wire messages (provisional ADR-012 transport: HTTP/1.1 over TLS 1.3, JSON).
//! * `code`: the pairing code the user carries from the Hub to the Device.
//! * `tls`: pinned mutual TLS 1.3 configurations for both sides, and the one place where the
//!   crypto provider is chosen (ADR-026 note).
//! * `client` and `device`: the Device side, with blocking calls.
//! * `sync`: the Device sync engine over the open library (02.2).
//!
//! The Hub (pme_hub) uses `protocol`, `code` and `tls` from here, so both sides share one
//! definition of the wire and of the pinning rules.

pub mod client;
pub mod code;
pub mod device;
pub mod protection;
pub mod protocol;
pub mod sync;
pub mod tls;

pub use client::{Answer, HubClient, LinkError};
pub use code::{CodeError, PairingCode};
pub use device::{DeviceDir, HubPin, PairProgress, PendingPairing, Session};
