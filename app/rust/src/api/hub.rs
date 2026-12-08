//! Pairing with a Hub (increment 02.1, proposal N9). Thin wrappers over `crate::hub`.

pub use crate::hub::HubStatus;

pub fn hub_status() -> Result<HubStatus, String> {
    crate::hub::status()
}

#[flutter_rust_bridge::frb(sync)]
pub fn default_device_name() -> String {
    crate::hub::default_device_name()
}

/// Connects to `address` with the Hub fingerprint from `code` pinned and presents the token.
pub fn begin_pairing(address: String, code: String, name: String) -> Result<HubStatus, String> {
    crate::hub::begin_pairing(&address, &code, &name)
}

pub fn poll_pairing() -> Result<HubStatus, String> {
    crate::hub::poll_pairing()
}

pub fn cancel_pairing() -> Result<(), String> {
    crate::hub::cancel_pairing()
}

pub fn check_hub_connection() -> Result<HubStatus, String> {
    crate::hub::check_connection()
}
