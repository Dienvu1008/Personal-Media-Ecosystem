//! Device registry of the Hub (schema 1.3, increment 02.1; device-identity.md sections 3.2, 4, 6).
//!
//! Every change and every refusal is one transaction that also appends an audit event, so the
//! registry and the audit log cannot disagree. Times are Unix seconds supplied by the caller (the
//! Hub's clock), so expiry is testable. This module holds no network code and no key material.

use crate::audit;
use crate::{CatalogWriter, Error, Result, json_string};
use rusqlite::{Connection, OptionalExtension, TransactionBehavior, params};

/// Wrong secrets against one token before it is voided (A-I02).
pub const MAX_FAILED_ATTEMPTS: i64 = 5;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeviceState {
    Enrolling,
    Active,
    Revoked,
    Rejected,
}

impl DeviceState {
    pub fn as_str(self) -> &'static str {
        match self {
            DeviceState::Enrolling => "Enrolling",
            DeviceState::Active => "Active",
            DeviceState::Revoked => "Revoked",
            DeviceState::Rejected => "Rejected",
        }
    }
    pub fn parse(s: &str) -> Option<DeviceState> {
        match s {
            "Enrolling" => Some(DeviceState::Enrolling),
            "Active" => Some(DeviceState::Active),
            "Revoked" => Some(DeviceState::Revoked),
            "Rejected" => Some(DeviceState::Rejected),
            _ => None,
        }
    }
}

/// Reasons a user states for a revocation (device-identity 3.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RevocationReason {
    Lost,
    Stolen,
    SuspectedCompromise,
    Retired,
}

impl RevocationReason {
    pub fn as_str(self) -> &'static str {
        match self {
            RevocationReason::Lost => "lost",
            RevocationReason::Stolen => "stolen",
            RevocationReason::SuspectedCompromise => "suspected-compromise",
            RevocationReason::Retired => "retired",
        }
    }
    pub fn parse(s: &str) -> Option<RevocationReason> {
        match s {
            "lost" => Some(RevocationReason::Lost),
            "stolen" => Some(RevocationReason::Stolen),
            "suspected-compromise" => Some(RevocationReason::SuspectedCompromise),
            "retired" => Some(RevocationReason::Retired),
            _ => None,
        }
    }
}

#[derive(Debug, Clone)]
pub struct NewPairingToken<'a> {
    /// 16 lowercase hex digits.
    pub token_id: &'a str,
    /// SHA-256 of the secret, 64 lowercase hex digits. The secret itself is never stored.
    pub secret_hash: &'a str,
    pub roles: &'a str,
    pub issued_by: &'a str,
    pub issued_at: i64,
    pub expires_at: i64,
}

/// A Device presenting a pairing token over the TLS channel (ceremony step 5).
#[derive(Debug, Clone)]
pub struct Presentation<'a> {
    pub token_id: &'a str,
    pub secret_hash: &'a str,
    /// Fingerprint of the certificate the Device presented in the handshake, 64 hex digits.
    pub fingerprint: &'a str,
    /// The SubjectPublicKeyInfo of that certificate.
    pub public_key: &'a [u8],
    pub display_name: &'a str,
    pub key_protection: &'a str,
    /// `desktop` or `phone`: selects the Maximum_Offline_Period.
    pub device_class: &'a str,
    /// Network source, for the audit entry only.
    pub peer: &'a str,
    pub now: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PairingRefusal {
    UnknownToken,
    /// A wrong secret. `voided` is true when this attempt voided the token.
    WrongSecret {
        voided: bool,
    },
    Expired,
    AlreadyUsed,
    Voided,
    /// The key is already in the registry, in any state. A revoked key never returns.
    KnownKey,
    /// The display name or key protection value is not acceptable.
    BadRequest,
}

impl PairingRefusal {
    pub fn as_str(self) -> &'static str {
        match self {
            PairingRefusal::UnknownToken => "unknown-token",
            PairingRefusal::WrongSecret { voided: false } => "wrong-secret",
            PairingRefusal::WrongSecret { voided: true } => "wrong-secret-token-voided",
            PairingRefusal::Expired => "expired",
            PairingRefusal::AlreadyUsed => "already-used",
            PairingRefusal::Voided => "voided",
            PairingRefusal::KnownKey => "known-key",
            PairingRefusal::BadRequest => "bad-request",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PresentResult {
    /// The token was consumed and an Enrolling entry created. It waits for confirmation.
    Enrolling {
        device_id: String,
    },
    Refused(PairingRefusal),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConfirmResult {
    Active(Box<DeviceRecord>),
    /// The token validity passed before confirmation; the entry is now Rejected.
    Expired,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeviceRecord {
    pub device_id: String,
    pub display_name: String,
    pub fingerprint: String,
    pub public_key: Vec<u8>,
    pub roles: String,
    pub key_protection: String,
    pub state: DeviceState,
    pub presented_at: i64,
    /// Expiry of the pairing token the entry came from: the deadline for confirmation.
    pub confirm_by: i64,
    pub paired_at: Option<i64>,
    pub paired_by: Option<String>,
    pub credential_expires_at: Option<i64>,
    pub last_session_at: Option<i64>,
    pub ended_at: Option<i64>,
    pub ended_by: Option<String>,
    pub end_reason: Option<String>,
    pub revocation_list_version: Option<u64>,
    pub device_class: String,
    /// Last change sequence the Device confirmed (schema 1.4).
    pub checkpoint_seq: u64,
    /// When the Device last completed a sync, by the Hub's clock.
    pub last_sync_at: Option<i64>,
    /// The Device must reconcile before it may submit anything (deletion-lifecycle 5).
    pub reconcile_required: bool,
}

const DEVICE_COLUMNS: &str = "d.device_id, d.display_name, d.fingerprint, d.public_key, d.roles,
    d.key_protection, d.state, d.presented_at, t.expires_at, d.paired_at, d.paired_by,
    d.credential_expires_at, d.last_session_at, d.ended_at, d.ended_by, d.end_reason,
    d.revocation_list_version, d.device_class, d.checkpoint_seq, d.last_sync_at,
    d.reconcile_required";

fn device_row(r: &rusqlite::Row) -> rusqlite::Result<(DeviceRecord, String)> {
    let state: String = r.get(6)?;
    Ok((
        DeviceRecord {
            device_id: r.get(0)?,
            display_name: r.get(1)?,
            fingerprint: r.get(2)?,
            public_key: r.get(3)?,
            roles: r.get(4)?,
            key_protection: r.get(5)?,
            state: DeviceState::Enrolling,
            presented_at: r.get(7)?,
            confirm_by: r.get(8)?,
            paired_at: r.get(9)?,
            paired_by: r.get(10)?,
            credential_expires_at: r.get(11)?,
            last_session_at: r.get(12)?,
            ended_at: r.get(13)?,
            ended_by: r.get(14)?,
            end_reason: r.get(15)?,
            revocation_list_version: r.get::<_, Option<i64>>(16)?.map(|v| v as u64),
            device_class: r.get(17)?,
            checkpoint_seq: r.get::<_, i64>(18)? as u64,
            last_sync_at: r.get(19)?,
            reconcile_required: r.get::<_, i64>(20)? == 1,
        },
        state,
    ))
}

fn finish(row: (DeviceRecord, String)) -> Result<DeviceRecord> {
    let (mut rec, state) = row;
    rec.state = DeviceState::parse(&state).ok_or(Error::NotACatalog)?;
    Ok(rec)
}

fn query_devices(conn: &Connection, filter: &str, arg: Option<&str>) -> Result<Vec<DeviceRecord>> {
    let sql = format!(
        "SELECT {DEVICE_COLUMNS} FROM device d JOIN pairing_token t ON t.token_id = d.token_id
         {filter} ORDER BY d.presented_at, d.device_id"
    );
    let mut stmt = conn.prepare(&sql)?;
    let rows = match arg {
        Some(a) => stmt.query_map([a], device_row)?.collect::<Vec<_>>(),
        None => stmt.query_map([], device_row)?.collect::<Vec<_>>(),
    };
    rows.into_iter().map(|r| finish(r?)).collect()
}

pub(crate) fn list_devices(conn: &Connection) -> Result<Vec<DeviceRecord>> {
    query_devices(conn, "", None)
}

pub(crate) fn device(conn: &Connection, device_id: &str) -> Result<Option<DeviceRecord>> {
    Ok(
        query_devices(conn, "WHERE d.device_id = ?1", Some(device_id))?
            .into_iter()
            .next(),
    )
}

pub(crate) fn device_by_fingerprint(
    conn: &Connection,
    fingerprint: &str,
) -> Result<Option<DeviceRecord>> {
    Ok(
        query_devices(conn, "WHERE d.fingerprint = ?1", Some(fingerprint))?
            .into_iter()
            .next(),
    )
}

pub(crate) fn revocation_list_version(conn: &Connection) -> Result<u64> {
    let v: i64 = conn.query_row(
        "SELECT version FROM revocation_list_version WHERE id = 1",
        [],
        |r| r.get(0),
    )?;
    Ok(v as u64)
}

/// Pairing tokens that can still be presented at `now`.
pub(crate) fn open_pairing_tokens(conn: &Connection, now: i64) -> Result<u64> {
    let n: i64 = conn.query_row(
        "SELECT COUNT(*) FROM pairing_token WHERE state = 'Open' AND expires_at > ?1",
        [now],
        |r| r.get(0),
    )?;
    Ok(n as u64)
}

fn is_hex(s: &str, len: usize) -> bool {
    s.len() == len
        && s.bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

fn reject_entry(
    conn: &Connection,
    rec: &DeviceRecord,
    actor: &str,
    reason: &str,
    now: i64,
) -> Result<()> {
    conn.execute(
        "UPDATE device SET state = 'Rejected', ended_at = ?2, ended_by = ?3, end_reason = ?4
         WHERE device_id = ?1",
        params![rec.device_id, now, actor, reason],
    )?;
    audit::append(
        conn,
        "device.rejected",
        &rec.device_id,
        &format!(
            "{{\"fingerprint\":{},\"actor\":{},\"reason\":{}}}",
            json_string(&rec.fingerprint),
            json_string(actor),
            json_string(reason)
        ),
    )?;
    Ok(())
}

impl CatalogWriter {
    /// Records a new one-time pairing token (ceremony step 1).
    pub fn issue_pairing_token(&mut self, t: &NewPairingToken) -> Result<()> {
        if !is_hex(t.token_id, 16) || !is_hex(t.secret_hash, 64) {
            return Err(Error::Invalid("pairing token id or digest is malformed"));
        }
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        tx.execute(
            "INSERT INTO pairing_token(token_id, secret_hash, roles, issued_by, issued_at, expires_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                t.token_id,
                t.secret_hash,
                t.roles,
                t.issued_by,
                t.issued_at,
                t.expires_at
            ],
        )?;
        audit::append(
            &tx,
            "pairing.token_issued",
            t.token_id,
            &format!(
                "{{\"roles\":{},\"actor\":{},\"expires_at\":{}}}",
                json_string(t.roles),
                json_string(t.issued_by),
                t.expires_at
            ),
        )?;
        tx.commit()?;
        Ok(())
    }

    /// Checks a presented token and, when it is valid, consumes it and creates an Enrolling entry
    /// for the presenting key (ceremony step 5). Every outcome is audited.
    pub fn present_pairing_token(&mut self, p: &Presentation) -> Result<PresentResult> {
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let token: Option<(String, String, i64, String, i64)> = tx
            .query_row(
                "SELECT secret_hash, roles, expires_at, state, failed_attempts
                 FROM pairing_token WHERE token_id = ?1",
                [p.token_id],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?)),
            )
            .optional()?;
        let refusal = match &token {
            None => Some(PairingRefusal::UnknownToken),
            Some((_, _, _, state, _)) if state == "Used" => Some(PairingRefusal::AlreadyUsed),
            Some((_, _, _, state, _)) if state == "Voided" => Some(PairingRefusal::Voided),
            Some((_, _, expires, _, _)) if p.now >= *expires => Some(PairingRefusal::Expired),
            Some((hash, _, _, _, failed)) if hash != p.secret_hash => {
                let failed = failed + 1;
                let voided = failed >= MAX_FAILED_ATTEMPTS;
                tx.execute(
                    "UPDATE pairing_token SET failed_attempts = ?2,
                         state = CASE WHEN ?3 THEN 'Voided' ELSE state END
                     WHERE token_id = ?1",
                    params![p.token_id, failed, voided],
                )?;
                Some(PairingRefusal::WrongSecret { voided })
            }
            Some(_) => {
                let name_ok = !p.display_name.trim().is_empty()
                    && p.display_name.chars().count() <= 100
                    && !p.display_name.chars().any(char::is_control);
                let known: bool = tx.query_row(
                    "SELECT EXISTS(SELECT 1 FROM device WHERE fingerprint = ?1)",
                    [p.fingerprint],
                    |r| r.get(0),
                )?;
                if known {
                    Some(PairingRefusal::KnownKey)
                } else if !name_ok
                    || !is_hex(p.fingerprint, 64)
                    || !matches!(p.key_protection, "platform-store" | "owner-only-file")
                    || !matches!(p.device_class, "desktop" | "phone")
                {
                    Some(PairingRefusal::BadRequest)
                } else {
                    None
                }
            }
        };
        if let Some(why) = refusal {
            audit::append(
                &tx,
                "pairing.refused",
                p.token_id,
                &format!(
                    "{{\"reason\":{},\"fingerprint\":{},\"peer\":{}}}",
                    json_string(why.as_str()),
                    json_string(p.fingerprint),
                    json_string(p.peer)
                ),
            )?;
            tx.commit()?;
            return Ok(PresentResult::Refused(why));
        }
        let roles = token.map(|t| t.1).unwrap_or_default();
        tx.execute(
            "UPDATE pairing_token SET state = 'Used' WHERE token_id = ?1",
            [p.token_id],
        )?;
        let device_id: String = tx.query_row(
            "INSERT INTO device(display_name, fingerprint, public_key, roles, key_protection,
                                token_id, state, presented_at, device_class)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, 'Enrolling', ?7, ?8) RETURNING device_id",
            params![
                p.display_name.trim(),
                p.fingerprint,
                p.public_key,
                roles,
                p.key_protection,
                p.token_id,
                p.now,
                p.device_class
            ],
            |r| r.get(0),
        )?;
        audit::append(
            &tx,
            "pairing.presented",
            &device_id,
            &format!(
                "{{\"token\":{},\"fingerprint\":{},\"name\":{},\"key_protection\":{},\"peer\":{}}}",
                json_string(p.token_id),
                json_string(p.fingerprint),
                json_string(p.display_name.trim()),
                json_string(p.key_protection),
                json_string(p.peer)
            ),
        )?;
        tx.commit()?;
        Ok(PresentResult::Enrolling { device_id })
    }

    /// The user confirmed that the fingerprints match (ceremony steps 8 and 9). The entry becomes
    /// Active with a credential valid for `credential_validity` seconds. Past the token's expiry
    /// the entry is Rejected instead.
    pub fn confirm_device(
        &mut self,
        device_id: &str,
        actor: &str,
        now: i64,
        credential_validity: i64,
    ) -> Result<ConfirmResult> {
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let rec = device(&tx, device_id)?.ok_or(Error::NotFound)?;
        if rec.state != DeviceState::Enrolling {
            return Err(Error::Invalid("only an Enrolling device can be confirmed"));
        }
        if now >= rec.confirm_by {
            reject_entry(&tx, &rec, actor, "not-confirmed-in-time", now)?;
            tx.commit()?;
            return Ok(ConfirmResult::Expired);
        }
        let expires = now + credential_validity;
        tx.execute(
            "UPDATE device SET state = 'Active', paired_at = ?2, paired_by = ?3,
                 credential_expires_at = ?4
             WHERE device_id = ?1",
            params![device_id, now, actor, expires],
        )?;
        audit::append(
            &tx,
            "device.enrolled",
            device_id,
            &format!(
                "{{\"fingerprint\":{},\"actor\":{},\"roles\":{},\"credential_expires_at\":{}}}",
                json_string(&rec.fingerprint),
                json_string(actor),
                json_string(&rec.roles),
                expires
            ),
        )?;
        let rec = device(&tx, device_id)?.ok_or(Error::NotFound)?;
        tx.commit()?;
        Ok(ConfirmResult::Active(Box::new(rec)))
    }

    /// The user declined the pairing, or it ended for another stated reason.
    pub fn reject_device(
        &mut self,
        device_id: &str,
        actor: &str,
        reason: &str,
        now: i64,
    ) -> Result<()> {
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let rec = device(&tx, device_id)?.ok_or(Error::NotFound)?;
        if rec.state != DeviceState::Enrolling {
            return Err(Error::Invalid("only an Enrolling device can be rejected"));
        }
        reject_entry(&tx, &rec, actor, reason, now)?;
        tx.commit()?;
        Ok(())
    }

    /// Rejects every Enrolling entry whose confirmation deadline has passed. Returns their ids.
    pub fn expire_enrollments(&mut self, actor: &str, now: i64) -> Result<Vec<String>> {
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let mut ended = Vec::new();
        for rec in list_devices(&tx)? {
            if rec.state == DeviceState::Enrolling && now >= rec.confirm_by {
                reject_entry(&tx, &rec, actor, "not-confirmed-in-time", now)?;
                ended.push(rec.device_id);
            }
        }
        tx.commit()?;
        Ok(ended)
    }

    /// `RevokeDeviceCommand`: the entry becomes Revoked for good and the revocation list version
    /// grows by one. Returns the new list version.
    pub fn revoke_device(
        &mut self,
        device_id: &str,
        actor: &str,
        reason: RevocationReason,
        now: i64,
    ) -> Result<u64> {
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let rec = device(&tx, device_id)?.ok_or(Error::NotFound)?;
        if !matches!(rec.state, DeviceState::Enrolling | DeviceState::Active) {
            return Err(Error::Invalid(
                "only an Enrolling or Active device can be revoked",
            ));
        }
        let version = revocation_list_version(&tx)? + 1;
        tx.execute(
            "UPDATE revocation_list_version SET version = ?1 WHERE id = 1",
            [version as i64],
        )?;
        tx.execute(
            "UPDATE device SET state = 'Revoked', ended_at = ?2, ended_by = ?3, end_reason = ?4,
                 revocation_list_version = ?5
             WHERE device_id = ?1",
            params![device_id, now, actor, reason.as_str(), version as i64],
        )?;
        audit::append(
            &tx,
            "device.revoked",
            device_id,
            &format!(
                "{{\"fingerprint\":{},\"actor\":{},\"reason\":{},\"list_version\":{}}}",
                json_string(&rec.fingerprint),
                json_string(actor),
                json_string(reason.as_str()),
                version
            ),
        )?;
        tx.commit()?;
        Ok(version)
    }

    /// A session started: the credential is renewed for `validity` seconds (A-I03,
    /// `RenewDeviceCredentialCommand`). Only an Active entry is renewed. Returns the new expiry.
    pub fn renew_credential(&mut self, device_id: &str, now: i64, validity: i64) -> Result<i64> {
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let rec = device(&tx, device_id)?.ok_or(Error::NotFound)?;
        if rec.state != DeviceState::Active {
            return Err(Error::Invalid("only an Active device is renewed"));
        }
        let expires = now + validity;
        tx.execute(
            "UPDATE device SET credential_expires_at = ?2, last_session_at = ?3
             WHERE device_id = ?1",
            params![device_id, expires, now],
        )?;
        audit::append(
            &tx,
            "device.credential_renewed",
            device_id,
            &format!("{{\"credential_expires_at\":{expires}}}"),
        )?;
        tx.commit()?;
        Ok(expires)
    }

    /// Audits a refused connection or request (device-identity section 5). `subject` is the
    /// presented fingerprint, or "none" when no certificate was presented.
    pub fn record_access_refusal(
        &mut self,
        subject: &str,
        peer: &str,
        request: &str,
        reason: &str,
    ) -> Result<u64> {
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let seq = audit::append(
            &tx,
            "access.refused",
            subject,
            &format!(
                "{{\"peer\":{},\"request\":{},\"reason\":{}}}",
                json_string(peer),
                json_string(request),
                json_string(reason)
            ),
        )?;
        tx.commit()?;
        Ok(seq)
    }
}
