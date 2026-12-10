//! "Protect my library" (increment 02.3, proposal section 3.4; key-management 5.1 and 8.2).
//! Free of flutter_rust_bridge so it can be tested with `cargo test`.
//!
//! The flow: the loss disclosure is shown and accepted, a Recovery_Code is made and shown once,
//! the user types it again, and only then is KB made and sent to the Hub. KR stays in this
//! process between the two steps and is zeroed when the flow ends; it is never written to disk.
//! The confirmation of the disclosure is recorded in the Device folder.

use pme_keys::RecoverySecret;
use pme_link::LinkError;
use std::sync::{Mutex, OnceLock};

/// The disclosure of key-management 8.2, for what 02.3 encrypts (the Interim_Backup; Vault is
/// not part of 02.3). It keeps the three facts: the data affected, that nobody can recover it,
/// and that normal-form copies on the user's own devices stay readable.
pub const DISCLOSURE: &str = "The backup copies of your library will be encrypted with a key that only you hold. \
We cannot recover it for you and neither can anyone else. If you lose your Recovery_Code and the Hub \
is also lost, the encrypted backup copies are permanently unreadable. Photos and videos kept in normal \
form on your own devices and on the Hub are not affected. Keep your Recovery_Code in two separate safe \
places. In this version the Hub also holds the backup key so that it can write the backup.";

/// Version of the disclosure text, recorded with the confirmation.
pub const DISCLOSURE_VERSION: &str = "02.3-1";

const CONFIRMATION_FILE: &str = "protection-confirmed.json";

/// What the protection part of the Hub screen shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProtectionStatus {
    /// `no-target` (the Hub has no qualifying Interim_Backup), `ready` (a target qualifies and
    /// no backup key is set yet) or `enabled` (the backup key is set).
    pub state: String,
    pub key_id: Option<String>,
    pub message: Option<String>,
}

fn pending() -> &'static Mutex<Option<RecoverySecret>> {
    static P: OnceLock<Mutex<Option<RecoverySecret>>> = OnceLock::new();
    P.get_or_init(|| Mutex::new(None))
}

fn lock() -> std::sync::MutexGuard<'static, Option<RecoverySecret>> {
    pending().lock().unwrap_or_else(|p| p.into_inner())
}

fn text(e: LinkError) -> String {
    e.to_string()
}

pub fn status() -> Result<ProtectionStatus, String> {
    let d = crate::hub::dir();
    if d.paired().map_err(text)?.is_none() {
        return Err("pair with a Hub first".into());
    }
    let mut s = d.connect().map_err(text)?;
    let info = s.call(|c, t| c.backup_info(t)).map_err(text)?;
    Ok(if info.key_set {
        ProtectionStatus {
            state: "enabled".into(),
            key_id: info.key_id,
            message: None,
        }
    } else if info.qualified {
        ProtectionStatus {
            state: "ready".into(),
            key_id: None,
            message: None,
        }
    } else {
        ProtectionStatus {
            state: "no-target".into(),
            key_id: None,
            message: Some(if info.configured {
                "The Hub's backup target does not qualify yet. On the Hub, run \"pme_hub backup check\"."
                    .into()
            } else {
                "The Hub has no backup target yet. On the Hub, run \"pme_hub backup configure\"."
                    .into()
            }),
        }
    })
}

/// Step 2: after the disclosure was accepted, makes KR and returns the Recovery_Code to show
/// once. A second call replaces the first code.
pub fn start(disclosure_accepted: bool) -> Result<String, String> {
    if !disclosure_accepted {
        return Err("read and accept the explanation first".into());
    }
    let kr = RecoverySecret::generate();
    let code = kr.code();
    *lock() = Some(kr);
    Ok(code)
}

/// Step 3: the user typed the code again. When it matches, KB is made and sent to the Hub, the
/// confirmation is recorded and KR is dropped (zeroed). A wrong code keeps the flow open.
pub fn confirm(typed: &str) -> Result<ProtectionStatus, String> {
    let mut guard = lock();
    let kr = guard
        .as_ref()
        .ok_or("start again: no Recovery_Code is waiting for confirmation")?;
    let confirmed = RecoverySecret::check(typed, &kr.verifier()).map_err(|e| match e {
        pme_keys::KeyError::CodeMistyped | pme_keys::KeyError::CodeMalformed => {
            "that is not the code shown: a character is missing or mistyped".to_string()
        }
        _ => "that is not the code shown".to_string(),
    })?;
    let d = crate::hub::dir();
    let mut s = d.connect().map_err(text)?;
    let key_id = pme_link::protection::enable(&mut s, &confirmed).map_err(text)?;
    *guard = None;
    drop(confirmed);
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    let record = format!(
        "{{\"disclosure\":\"{DISCLOSURE_VERSION}\",\"confirmed_at\":{now},\"key_id\":\"{key_id}\"}}\n"
    );
    std::fs::write(crate::hub::device_dir().join(CONFIRMATION_FILE), record).map_err(|e| {
        format!("the backup key was set, but the confirmation was not recorded: {e}")
    })?;
    Ok(ProtectionStatus {
        state: "enabled".into(),
        key_id: Some(key_id),
        message: Some(
            "Protection is on. Items get \"Protected\" after the Hub's next verified backup and the next send."
                .into(),
        ),
    })
}

/// Ends the flow without enabling anything; the code that was shown is forgotten.
pub fn cancel() {
    *lock() = None;
}
