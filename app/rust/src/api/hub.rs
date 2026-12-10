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

// ---- "Protect my library" (02.3). Thin wrappers over `crate::protect`. ----------------------

pub use crate::protect::ProtectionStatus;

/// The loss disclosure shown before protection is turned on (key-management 8.2).
#[flutter_rust_bridge::frb(sync)]
pub fn protection_disclosure() -> String {
    crate::protect::DISCLOSURE.to_string()
}

pub fn protection_status() -> Result<ProtectionStatus, String> {
    crate::protect::status()
}

/// Returns the Recovery_Code to show once, after the disclosure was accepted.
pub fn start_protection(disclosure_accepted: bool) -> Result<String, String> {
    crate::protect::start(disclosure_accepted)
}

/// The code typed again; when it matches, the backup key is made and sent to the Hub.
pub fn confirm_protection(typed: String) -> Result<ProtectionStatus, String> {
    crate::protect::confirm(&typed)
}

#[flutter_rust_bridge::frb(sync)]
pub fn cancel_protection() {
    crate::protect::cancel()
}
