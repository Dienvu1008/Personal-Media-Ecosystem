//! The Device's own pairing state, kept in one folder:
//!
//! * `identity.key`: KI, generated for this pairing (device-identity 4.1 step 3) and stored with
//!   the platform protection of pme_identity.
//! * `pairing.json`: a pairing waiting for confirmation at the Hub.
//! * `hub.json`: the paired Hub: address, pinned fingerprint and the Device id the Hub assigned.
//!
//! A new pairing always generates a new key, so a key that was ever Revoked or Rejected is never
//! offered again (principle 6).

use crate::client::{HubClient, LinkError};
use crate::code::PairingCode;
use crate::protocol::{NotYet, PROTOCOL_VERSION, PairRequest, PairState, SessionGrant};
use pme_identity::{Fingerprint, Identity, platform_protection};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

const KEY: &str = "identity.key";
const PENDING: &str = "pairing.json";
const HUB: &str = "hub.json";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
struct Record {
    address: String,
    hub_fingerprint: String,
    device_id: String,
    confirm_by: i64,
}

/// What the Device knows about its Hub after pairing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HubPin {
    pub address: String,
    pub hub: Fingerprint,
    pub device_id: String,
}

/// A pairing that waits for the user's confirmation at the Hub.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingPairing {
    pub address: String,
    pub hub: Fingerprint,
    /// The fingerprint the user compares with the one the Hub shows (steps 6 to 8).
    pub device: Fingerprint,
    pub device_id: String,
    pub confirm_by: i64,
}

#[derive(Debug)]
pub enum PairProgress {
    Waiting(PendingPairing),
    Paired(HubPin, SessionGrant),
    /// The Hub rejected the pairing or it was not confirmed in time. Local state was removed.
    Rejected,
}

/// The Device class sent at pairing (selects the Maximum_Offline_Period at the Hub).
pub fn device_class() -> &'static str {
    if cfg!(any(target_os = "android", target_os = "ios")) {
        "phone"
    } else {
        "desktop"
    }
}

pub struct DeviceDir {
    dir: PathBuf,
}

fn write_json<T: Serialize>(path: &Path, value: &T) -> Result<(), LinkError> {
    let tmp = path.with_extension("json.tmp");
    let text = serde_json::to_vec_pretty(value).map_err(|e| LinkError::Protocol(e.to_string()))?;
    {
        use std::io::Write;
        let mut f = std::fs::File::create(&tmp)?;
        f.write_all(&text)?;
        f.sync_all()?;
    }
    std::fs::rename(&tmp, path)?;
    Ok(())
}

fn read_record(path: &Path) -> Result<Option<Record>, LinkError> {
    match std::fs::read(path) {
        Ok(b) => serde_json::from_slice(&b)
            .map(Some)
            .map_err(|e| LinkError::Protocol(format!("{}: {e}", path.display()))),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e.into()),
    }
}

fn remove(path: &Path) -> Result<(), LinkError> {
    match std::fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(e.into()),
    }
}

fn fingerprint_of(r: &Record) -> Result<Fingerprint, LinkError> {
    Fingerprint::parse_hex(&r.hub_fingerprint)
        .ok_or_else(|| LinkError::Protocol("bad Hub fingerprint in local state".into()))
}

impl DeviceDir {
    pub fn new(dir: &Path) -> DeviceDir {
        DeviceDir {
            dir: dir.to_path_buf(),
        }
    }

    fn path(&self, name: &str) -> PathBuf {
        self.dir.join(name)
    }

    fn identity(&self) -> Result<Identity, LinkError> {
        match pme_identity::load(&self.path(KEY))? {
            Some((id, _)) => Ok(id),
            None => Err(LinkError::NotPaired),
        }
    }

    /// The paired Hub, if any.
    pub fn paired(&self) -> Result<Option<HubPin>, LinkError> {
        let Some(r) = read_record(&self.path(HUB))? else {
            return Ok(None);
        };
        Ok(Some(HubPin {
            hub: fingerprint_of(&r)?,
            address: r.address,
            device_id: r.device_id,
        }))
    }

    /// The pairing waiting for confirmation, if any.
    pub fn pending(&self) -> Result<Option<PendingPairing>, LinkError> {
        let Some(r) = read_record(&self.path(PENDING))? else {
            return Ok(None);
        };
        Ok(Some(PendingPairing {
            hub: fingerprint_of(&r)?,
            device: self.identity()?.fingerprint(),
            address: r.address,
            device_id: r.device_id,
            confirm_by: r.confirm_by,
        }))
    }

    /// Steps 2 to 5: decodes the code, makes a new key, connects to `address` with the Hub's
    /// fingerprint pinned, and presents the token. The key is stored only once the Hub accepted
    /// the token.
    pub fn begin_pairing(
        &self,
        address: &str,
        code: &str,
        name: &str,
    ) -> Result<PendingPairing, LinkError> {
        if self.paired()?.is_some() {
            return Err(LinkError::AlreadyPaired);
        }
        let code = PairingCode::decode(code)?;
        std::fs::create_dir_all(&self.dir)?;
        let identity = Identity::generate()?;
        let protection = platform_protection();
        let mut client = HubClient::new(address, &identity, code.hub)?;
        let answer = client.pair(&PairRequest {
            protocol: PROTOCOL_VERSION,
            token_id: code.token_id_hex(),
            secret: code.secret_hex(),
            name: name.to_string(),
            key_protection: protection.as_str().to_string(),
            device_class: device_class().to_string(),
        })?;
        if answer.state != PairState::Enrolling {
            return Err(LinkError::Protocol("pairing did not start".into()));
        }
        // An abandoned earlier attempt (no hub.json) is replaced.
        self.cancel_pairing()?;
        pme_identity::save_new(&self.path(KEY), &identity)?;
        let record = Record {
            address: address.to_string(),
            hub_fingerprint: code.hub.to_hex(),
            device_id: answer.device_id.clone(),
            confirm_by: answer.confirm_by,
        };
        write_json(&self.path(PENDING), &record)?;
        Ok(PendingPairing {
            address: record.address,
            hub: code.hub,
            device: identity.fingerprint(),
            device_id: answer.device_id,
            confirm_by: answer.confirm_by,
        })
    }

    /// Asks the Hub whether the user confirmed. On Active the Hub pin is written and the first
    /// session is returned (step 10).
    pub fn poll_pairing(&self) -> Result<PairProgress, LinkError> {
        let pending = self.pending()?.ok_or(LinkError::NoPairingInProgress)?;
        let identity = self.identity()?;
        let mut client = HubClient::new(&pending.address, &identity, pending.hub)?;
        let status = match client.pair_status() {
            Err(LinkError::Revoked) => {
                self.cancel_pairing()?;
                return Ok(PairProgress::Rejected);
            }
            other => other?,
        };
        match (status.state, status.session) {
            (PairState::Enrolling, _) => Ok(PairProgress::Waiting(pending)),
            (PairState::Active, Some(grant)) => {
                let record = Record {
                    address: pending.address.clone(),
                    hub_fingerprint: pending.hub.to_hex(),
                    device_id: status.device_id.clone(),
                    confirm_by: pending.confirm_by,
                };
                write_json(&self.path(HUB), &record)?;
                remove(&self.path(PENDING))?;
                Ok(PairProgress::Paired(
                    HubPin {
                        address: pending.address,
                        hub: pending.hub,
                        device_id: status.device_id,
                    },
                    grant,
                ))
            }
            (PairState::Active, None) => Err(LinkError::Protocol("no session in answer".into())),
            (PairState::Rejected, _) => {
                self.cancel_pairing()?;
                Ok(PairProgress::Rejected)
            }
        }
    }

    /// Removes an unfinished pairing and its key. A paired state is not touched.
    pub fn cancel_pairing(&self) -> Result<(), LinkError> {
        if self.paired()?.is_some() {
            return Ok(());
        }
        remove(&self.path(PENDING))?;
        remove(&self.path(KEY))
    }

    /// Removes the Hub pin and the key: what a legitimate Device does when the Hub says it is
    /// revoked (device-identity 6.5). Not a security control. Media on the Device are not touched.
    pub fn forget(&self) -> Result<(), LinkError> {
        remove(&self.path(HUB))?;
        remove(&self.path(PENDING))?;
        remove(&self.path(KEY))
    }

    /// The Device's own fingerprint, when it has a key.
    pub fn own_fingerprint(&self) -> Result<Option<Fingerprint>, LinkError> {
        Ok(pme_identity::load(&self.path(KEY))?.map(|(id, _)| id.fingerprint()))
    }

    /// Connects to the paired Hub and starts a session.
    pub fn connect(&self) -> Result<Session<'_>, LinkError> {
        let pin = self.paired()?.ok_or(LinkError::NotPaired)?;
        let identity = self.identity()?;
        let mut client = HubClient::new(&pin.address, &identity, pin.hub)?;
        let grant = self.revoked_check(client.start_session())?;
        Ok(Session {
            dir: self,
            client,
            grant,
        })
    }

    fn revoked_check<T>(&self, r: Result<T, LinkError>) -> Result<T, LinkError> {
        if let Err(LinkError::Revoked) = &r {
            self.forget()?;
        }
        r
    }
}

/// An authenticated session with the paired Hub.
pub struct Session<'a> {
    dir: &'a DeviceDir,
    client: HubClient,
    grant: SessionGrant,
}

impl Session<'_> {
    pub fn grant(&self) -> &SessionGrant {
        &self.grant
    }

    pub fn object(&mut self, hash: &str) -> Result<NotYet, LinkError> {
        let r = self.client.object(&self.grant.access_token, hash);
        self.dir.revoked_check(r)
    }

    /// Runs `f` with the client and the access token; a `revoked` answer removes the local
    /// credentials as for every other call.
    pub fn call<T>(
        &mut self,
        f: impl FnOnce(&mut HubClient, &str) -> Result<T, LinkError>,
    ) -> Result<T, LinkError> {
        let token = self.grant.access_token.clone();
        let r = f(&mut self.client, &token);
        self.dir.revoked_check(r)
    }

    /// Starts a new session on the same connection, for example after the token expired.
    pub fn renew(&mut self) -> Result<(), LinkError> {
        let r = self.client.start_session();
        self.grant = self.dir.revoked_check(r)?;
        Ok(())
    }
}
