//! The Device's part of 02.3: making KB after the Recovery_Code is confirmed, sending it to the
//! Hub sealed to the Hub's key, and checking and keeping Protection_Receipts.
//!
//! KR and the Recovery_Code never leave this module's caller's Device. The Hub receives KB only
//! sealed to its X25519 key, inside the pinned TLS channel, and KB wrapped under the recovery KEK
//! (which only the Recovery_Code opens).

use crate::client::{HubClient, LinkError};
use crate::device::Session;
use crate::protocol::{
    BackupInfo, PROTOCOL_VERSION, ProtectionReceipt, RECEIPT_FORMAT, Receipts, SetBackupKey, path,
};
use pme_catalog::CatalogWriter;
use pme_identity::Fingerprint;
use pme_keys::{Key, RecoverySecret, hex, label, seal_to, unhex};

/// The Ed25519 SubjectPublicKeyInfo prefix: the fingerprint is SHA-256 over prefix || key.
const ED25519_SPKI_PREFIX: [u8; 12] = [
    0x30, 0x2a, 0x30, 0x05, 0x06, 0x03, 0x2b, 0x65, 0x70, 0x03, 0x21, 0x00,
];

impl HubClient {
    pub fn backup_info(&mut self, token: &str) -> Result<BackupInfo, LinkError> {
        self.request(hyper::Method::GET, path::BACKUP, Some(token), None)?
            .json()
    }

    pub fn set_backup_key(
        &mut self,
        token: &str,
        msg: &SetBackupKey,
    ) -> Result<serde_json::Value, LinkError> {
        let body = serde_json::to_string(msg).map_err(|e| LinkError::Protocol(e.to_string()))?;
        self.request(
            hyper::Method::POST,
            path::BACKUP_KEY,
            Some(token),
            Some(body),
        )?
        .json()
    }

    pub fn receipts(&mut self, token: &str, after: u64) -> Result<Receipts, LinkError> {
        let uri = format!("{}?after={after}", path::RECEIPTS);
        self.request(hyper::Method::GET, &uri, Some(token), None)?
            .json()
    }
}

/// Makes KB, wraps it under the recovery KEK, seals it to the Hub and sends both. Called only
/// after the user re-typed the Recovery_Code (`RecoverySecret::check` passed). Returns the key id.
pub fn enable(session: &mut Session<'_>, kr: &RecoverySecret) -> Result<String, LinkError> {
    let info = session.call(|c, t| c.backup_info(t))?;
    if info.key_set {
        return Err(LinkError::Protocol(
            "the Hub already has a backup key".into(),
        ));
    }
    let hub: [u8; 32] = unhex(&info.seal_public)
        .and_then(|b| b.try_into().ok())
        .ok_or_else(|| LinkError::Protocol("bad Hub seal key".into()))?;
    let kb = Key::generate();
    let msg = SetBackupKey {
        protocol: PROTOCOL_VERSION,
        key_id: kb.id(),
        verifier: kr.verifier(),
        kb_under_recovery: hex(&kr.kek().wrap(label::KB_UNDER_RECOVERY, &kb)),
        kb_sealed: hex(&seal_to(&hub, kb.expose()).map_err(|e| LinkError::Protocol(e.to_string()))?),
    };
    session.call(|c, t| c.set_backup_key(t, &msg))?;
    Ok(kb.id())
}

/// Checks one receipt: signed by the Hub key whose SPKI hashes to the pinned fingerprint.
pub fn verify_receipt(
    hub: &Fingerprint,
    public_key_hex: &str,
    receipt: &str,
    signature_hex: &str,
) -> Option<ProtectionReceipt> {
    let pk: [u8; 32] = unhex(public_key_hex)?.try_into().ok()?;
    let mut spki = ED25519_SPKI_PREFIX.to_vec();
    spki.extend_from_slice(&pk);
    if Fingerprint::of_spki(&spki) != *hub {
        return None;
    }
    let sig: [u8; 64] = unhex(signature_hex)?.try_into().ok()?;
    let vk = ed25519_dalek::VerifyingKey::from_bytes(&pk).ok()?;
    vk.verify_strict(
        receipt.as_bytes(),
        &ed25519_dalek::Signature::from_bytes(&sig),
    )
    .ok()?;
    let r: ProtectionReceipt = serde_json::from_str(receipt).ok()?;
    (r.format == RECEIPT_FORMAT).then_some(r)
}

/// Fetches new receipts, keeps those that verify and name a revision this Device sent.
/// Returns (kept, refused).
pub fn fetch_receipts(
    session: &mut Session<'_>,
    hub: &Fingerprint,
    catalog: &mut CatalogWriter,
) -> Result<(u64, u64), LinkError> {
    let err = |e: pme_catalog::Error| LinkError::Protocol(format!("local catalog: {e}"));
    let (mut kept, mut refused) = (0, 0);
    loop {
        let after = catalog.held_receipt_head().map_err(err)?;
        let r = session.call(|c, t| c.receipts(t, after))?;
        if r.receipts.is_empty() {
            return Ok((kept, refused));
        }
        for e in &r.receipts {
            match verify_receipt(hub, &r.hub_public_key, &e.receipt, &e.signature) {
                Some(p) if p.hub_revision_id == e.hub_revision_id => {
                    if catalog
                        .record_held_receipt(&e.hub_revision_id, e.seq, &e.receipt, &e.signature)
                        .map_err(err)?
                    {
                        kept += 1;
                    }
                }
                _ => {
                    refused += 1;
                    // Not kept; the sequence still advances so a bad entry is not fetched forever.
                    catalog
                        .append_audit(
                            "protection.receipt-refused",
                            &e.hub_revision_id,
                            &format!("{{\"seq\":{}}}", e.seq),
                        )
                        .map_err(err)?;
                    catalog
                        .record_held_receipt(&format!("refused:{}", e.seq), e.seq, "", "")
                        .map_err(err)?;
                }
            }
        }
    }
}
