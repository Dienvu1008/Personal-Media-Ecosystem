//! The Device side of pairing for the app (increment 02.1, proposal N9). Free of
//! flutter_rust_bridge so it can be tested with `cargo test`.
//!
//! The Device's pairing state (its key and the Hub pin) belongs to this installation, not to a
//! library, so it lives in a per-user application folder:
//! Windows `%LOCALAPPDATA%\PersonalMedia\device`, elsewhere `$XDG_DATA_HOME/personal-media/device`
//! or `~/.local/share/personal-media/device`. `PME_DEVICE_DIR` overrides it (tests).

use pme_link::{DeviceDir, LinkError, PairProgress, PendingPairing};
use std::path::PathBuf;

/// What the Hub screen shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HubStatus {
    /// `unpaired`, `pending` or `paired`.
    pub state: String,
    pub hub_address: Option<String>,
    /// The Hub fingerprint as people compare it (8 groups of 4 hex digits).
    pub hub_fingerprint: Option<String>,
    /// This Device's fingerprint, the one to compare with what the Hub shows.
    pub device_fingerprint: Option<String>,
    pub device_id: Option<String>,
    /// Unix seconds by which the pairing must be confirmed at the Hub.
    pub confirm_by: Option<i64>,
    /// A one-time note for the user, for example why a pairing ended.
    pub message: Option<String>,
}

fn unpaired(message: Option<String>) -> HubStatus {
    HubStatus {
        state: "unpaired".into(),
        hub_address: None,
        hub_fingerprint: None,
        device_fingerprint: None,
        device_id: None,
        confirm_by: None,
        message,
    }
}

fn pending(p: &PendingPairing) -> HubStatus {
    HubStatus {
        state: "pending".into(),
        hub_address: Some(p.address.clone()),
        hub_fingerprint: Some(p.hub.grouped()),
        device_fingerprint: Some(p.device.grouped()),
        device_id: Some(p.device_id.clone()),
        confirm_by: Some(p.confirm_by),
        message: None,
    }
}

pub fn device_dir() -> PathBuf {
    if let Some(d) = std::env::var_os("PME_DEVICE_DIR") {
        return PathBuf::from(d);
    }
    #[cfg(windows)]
    let base = std::env::var_os("LOCALAPPDATA")
        .map(|d| PathBuf::from(d).join("PersonalMedia"))
        .unwrap_or_else(|| PathBuf::from("PersonalMedia"));
    #[cfg(not(windows))]
    let base = std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")))
        .unwrap_or_else(|| PathBuf::from("."))
        .join("personal-media");
    base.join("device")
}

pub(crate) fn dir() -> DeviceDir {
    DeviceDir::new(&device_dir())
}

fn text(e: LinkError) -> String {
    e.to_string()
}

/// A name the Hub shows next to the fingerprint. It carries no trust.
pub fn default_device_name() -> String {
    std::env::var("COMPUTERNAME")
        .or_else(|_| std::env::var("HOSTNAME"))
        .ok()
        .filter(|s| !s.trim().is_empty())
        .or_else(|| {
            std::fs::read_to_string("/etc/hostname")
                .ok()
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
        })
        .unwrap_or_else(|| "This computer".into())
}

pub fn status() -> Result<HubStatus, String> {
    let d = dir();
    if let Some(pin) = d.paired().map_err(text)? {
        return Ok(HubStatus {
            state: "paired".into(),
            hub_address: Some(pin.address),
            hub_fingerprint: Some(pin.hub.grouped()),
            device_fingerprint: d.own_fingerprint().map_err(text)?.map(|f| f.grouped()),
            device_id: Some(pin.device_id),
            confirm_by: None,
            message: None,
        });
    }
    match d.pending() {
        Ok(Some(p)) => Ok(pending(&p)),
        Ok(None) => Ok(unpaired(None)),
        // A pairing file without its key: an interrupted attempt. Start over.
        Err(_) => {
            d.cancel_pairing().map_err(text)?;
            Ok(unpaired(None))
        }
    }
}

/// Ceremony steps 2 to 5. Returns the pending state with both fingerprints to compare.
pub fn begin_pairing(address: &str, code: &str, name: &str) -> Result<HubStatus, String> {
    let address = address.trim();
    if address.is_empty() || !address.contains(':') {
        return Err("enter the Hub address as host:port, for example 192.168.1.20:7443".into());
    }
    let p = dir()
        .begin_pairing(address, code, name.trim())
        .map_err(text)?;
    Ok(pending(&p))
}

/// Asks the Hub whether the user confirmed.
pub fn poll_pairing() -> Result<HubStatus, String> {
    match dir().poll_pairing().map_err(text)? {
        PairProgress::Waiting(p) => Ok(pending(&p)),
        PairProgress::Paired(..) => status(),
        PairProgress::Rejected => Ok(unpaired(Some(
            "The Hub did not confirm this pairing in time, or it was declined. Start again with a new code."
                .into(),
        ))),
    }
}

pub fn cancel_pairing() -> Result<(), String> {
    dir().cancel_pairing().map_err(text)
}

/// Connects to the paired Hub and starts a session. A revoked Device is told so and its
/// credentials are removed (device-identity 6.5).
pub fn check_connection() -> Result<HubStatus, String> {
    let d = dir();
    match d.connect() {
        Ok(s) => {
            let mut st = status()?;
            let now = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_secs() as i64)
                .unwrap_or(0);
            let minutes = ((s.grant().expires_at - now) / 60).max(0);
            st.message = Some(format!(
                "Connected. The session is valid for about {minutes} minutes."
            ));
            Ok(st)
        }
        Err(LinkError::Revoked) => Ok(unpaired(Some(
            "This device was revoked at the Hub. Its pairing and key were removed from this device."
                .into(),
        ))),
        Err(e) => Err(text(e)),
    }
}
