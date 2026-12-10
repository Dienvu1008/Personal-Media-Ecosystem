//! K1 for increment 02.3 (phase-02-3-proposal.md K1-1 to K1-7; key-management.md sections 4, 5).
//!
//! * `RecoverySecret` (KR): 32 random bytes, shown once as a `Recovery_Code`. Only a verifier is
//!   ever stored; the code and KR never leave the Device that made them.
//! * `Key`: a 256-bit key (recovery KEK, KB, a data key, the Hub key-wrapping key). Zeroed on drop,
//!   never printed.
//! * `wrap` and `unwrap`: XChaCha20-Poly1305 with a random 24-byte nonce and a label as associated
//!   data, so a wrapped key cannot be presented as another kind of key.
//! * `seal_to` and `open_sealed`: X25519 with an ephemeral key, HKDF and XChaCha20-Poly1305, for
//!   sending KB to the Hub.
//! * `object`: the PMEOBJ1 format, the Ecosystem's STREAM construction on XChaCha20-Poly1305 with
//!   1 MiB chunks (ADR-026 QS2, Q4 of 02.3).
//!
//! No algorithm here is new; only the composition of standard ones (R15.10).

pub mod object;

use chacha20poly1305::XChaCha20Poly1305;
use chacha20poly1305::aead::{Aead, KeyInit, Payload};
use hkdf::Hkdf;
use sha2::{Digest, Sha256};
use zeroize::{Zeroize, ZeroizeOnDrop};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyError {
    /// A wrapped key, sealed box or object failed authentication, or has the wrong shape.
    Invalid,
    /// The Recovery_Code is incomplete or has a character outside the alphabet.
    CodeMalformed,
    /// The Recovery_Code checksum does not match: a typing mistake.
    CodeMistyped,
    /// The entered code does not match the verifier.
    CodeWrong,
}

impl std::fmt::Display for KeyError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            KeyError::Invalid => "the encrypted data could not be opened",
            KeyError::CodeMalformed => "the Recovery_Code is not complete or has a wrong character",
            KeyError::CodeMistyped => "the Recovery_Code has a typing mistake",
            KeyError::CodeWrong => "this is not the Recovery_Code of this library",
        })
    }
}

impl std::error::Error for KeyError {}

pub fn random<const N: usize>() -> [u8; N] {
    let mut b = [0u8; N];
    // Without the operating system random source no key may be made.
    getrandom::fill(&mut b).expect("operating system random source");
    b
}

pub fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

pub fn unhex(s: &str) -> Option<Vec<u8>> {
    if !s.len().is_multiple_of(2) {
        return None;
    }
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(s.get(i..i + 2)?, 16).ok())
        .collect()
}

/// A 256-bit secret key. Zeroed when dropped; `Debug` shows only the key id.
#[derive(Clone, Zeroize, ZeroizeOnDrop)]
pub struct Key([u8; 32]);

impl std::fmt::Debug for Key {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Key(id {})", self.id())
    }
}

fn hkdf32(ikm: &[u8], label: &str) -> [u8; 32] {
    let mut out = [0u8; 32];
    Hkdf::<Sha256>::new(None, ikm)
        .expand(label.as_bytes(), &mut out)
        .expect("32 bytes is a valid HKDF-SHA256 length");
    out
}

impl Key {
    pub fn generate() -> Key {
        Key(random())
    }

    pub fn from_bytes(b: [u8; 32]) -> Key {
        Key(b)
    }

    /// The raw bytes, for wrapping and for the AEAD only.
    pub fn expose(&self) -> &[u8; 32] {
        &self.0
    }

    /// A public identifier: the first 16 bytes of HKDF(key, `pme-key-id-v1`), 32 hex digits. It
    /// names the key in records and object headers and reveals nothing about it.
    pub fn id(&self) -> String {
        hex(&hkdf32(&self.0, "pme-key-id-v1")[..16])
    }

    /// A key derived from this one for one labelled purpose.
    pub fn derive(&self, label: &str) -> Key {
        Key(hkdf32(&self.0, label))
    }

    fn cipher(&self) -> XChaCha20Poly1305 {
        XChaCha20Poly1305::new_from_slice(&self.0).expect("32-byte key")
    }

    /// XChaCha20-Poly1305 with a random nonce: nonce (24) || ciphertext || tag.
    pub fn seal(&self, label: &[u8], plaintext: &[u8]) -> Vec<u8> {
        let nonce: [u8; 24] = random();
        let ct = self
            .cipher()
            .encrypt(
                &nonce.into(),
                Payload {
                    msg: plaintext,
                    aad: label,
                },
            )
            .expect("encryption of an in-memory buffer");
        let mut out = nonce.to_vec();
        out.extend_from_slice(&ct);
        out
    }

    pub fn open(&self, label: &[u8], sealed: &[u8]) -> Result<Vec<u8>, KeyError> {
        if sealed.len() < 24 + 16 {
            return Err(KeyError::Invalid);
        }
        let (nonce, ct) = sealed.split_at(24);
        let nonce: [u8; 24] = nonce.try_into().map_err(|_| KeyError::Invalid)?;
        self.cipher()
            .decrypt(
                &nonce.into(),
                Payload {
                    msg: ct,
                    aad: label,
                },
            )
            .map_err(|_| KeyError::Invalid)
    }

    /// Wraps `key` under this key, bound to `label`.
    pub fn wrap(&self, label: &str, key: &Key) -> Vec<u8> {
        self.seal(label.as_bytes(), &key.0)
    }

    pub fn unwrap(&self, label: &str, wrapped: &[u8]) -> Result<Key, KeyError> {
        let mut pt = self.open(label.as_bytes(), wrapped)?;
        let k: [u8; 32] = pt.as_slice().try_into().map_err(|_| KeyError::Invalid)?;
        pt.zeroize();
        Ok(Key(k))
    }
}

/// Wrapping labels. One per kind of wrapped key, so a wrapped DEK cannot be opened as KB.
pub mod label {
    pub const KB_UNDER_RECOVERY: &str = "pme-wrap-kb-recovery-v1";
    pub const KB_UNDER_HUB: &str = "pme-wrap-kb-hub-v1";
    pub const DEK: &str = "pme-wrap-dek-v1";
    pub const RECOVERY_KEK: &str = "pme-recovery-kek-v1";
    pub const VERIFIER: &str = "pme-recovery-verifier-v1";
    pub const HUB_KWK: &str = "pme-hub-kwk-v1";
    pub const OBJECT_NAME: &str = "pme-object-name-v1";
    pub const SEAL: &str = "pme-seal-v1";
}

// ---- Recovery_Code -------------------------------------------------------------------------

const ALPHABET: &[u8; 32] = b"abcdefghijklmnopqrstuvwxyz234567";

fn base32(data: &[u8]) -> String {
    let mut out = String::new();
    let (mut acc, mut bits) = (0u32, 0u32);
    for &b in data {
        acc = (acc << 8) | b as u32;
        bits += 8;
        while bits >= 5 {
            bits -= 5;
            out.push(ALPHABET[((acc >> bits) & 31) as usize] as char);
        }
        acc &= (1 << bits) - 1;
    }
    if bits > 0 {
        out.push(ALPHABET[((acc << (5 - bits)) & 31) as usize] as char);
    }
    out
}

fn unbase32(s: &str) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    let (mut acc, mut bits) = (0u32, 0u32);
    for c in s.bytes() {
        let v = ALPHABET.iter().position(|&a| a == c)? as u32;
        acc = (acc << 5) | v;
        bits += 5;
        if bits >= 8 {
            bits -= 8;
            out.push((acc >> bits) as u8);
            acc &= (1 << bits) - 1;
        }
    }
    if bits >= 5 || acc != 0 {
        return None;
    }
    Some(out)
}

/// KR, the recovery secret. Zeroed on drop and never printed.
#[derive(Zeroize, ZeroizeOnDrop)]
pub struct RecoverySecret([u8; 32]);

impl std::fmt::Debug for RecoverySecret {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("RecoverySecret(..)")
    }
}

impl RecoverySecret {
    pub fn generate() -> RecoverySecret {
        RecoverySecret(random())
    }

    /// The Recovery_Code: 32 bytes and a 4-byte SHA-256 checksum in base32, 58 characters in
    /// groups of 4 separated by `-`.
    pub fn code(&self) -> String {
        let mut b = self.0.to_vec();
        b.extend_from_slice(&Sha256::digest(self.0)[..4]);
        let s = base32(&b);
        b.zeroize();
        s.as_bytes()
            .chunks(4)
            .map(|c| String::from_utf8_lossy(c).into_owned())
            .collect::<Vec<_>>()
            .join("-")
    }

    /// Reads a Recovery_Code, ignoring separators, spaces and case.
    pub fn from_code(code: &str) -> Result<RecoverySecret, KeyError> {
        let clean: String = code
            .chars()
            .filter(|c| !matches!(c, '-' | ' ' | '\t' | '\r' | '\n'))
            .map(|c| c.to_ascii_lowercase())
            .collect();
        let mut b = unbase32(&clean).ok_or(KeyError::CodeMalformed)?;
        if b.len() != 36 {
            b.zeroize();
            return Err(KeyError::CodeMalformed);
        }
        let ok = Sha256::digest(&b[..32])[..4] == b[32..];
        let mut k = [0u8; 32];
        k.copy_from_slice(&b[..32]);
        b.zeroize();
        if !ok {
            k.zeroize();
            return Err(KeyError::CodeMistyped);
        }
        Ok(RecoverySecret(k))
    }

    /// The recovery KEK, HKDF(KR, label). It wraps KB (key-management 4.1).
    pub fn kek(&self) -> Key {
        Key(hkdf32(&self.0, label::RECOVERY_KEK))
    }

    /// A value that confirms an entered code and cannot be used to derive KR or the KEK (A-K06).
    pub fn verifier(&self) -> String {
        hex(&hkdf32(&self.0, label::VERIFIER))
    }

    /// Checks an entered code against a stored verifier.
    pub fn check(code: &str, verifier: &str) -> Result<RecoverySecret, KeyError> {
        let s = RecoverySecret::from_code(code)?;
        if s.verifier() != verifier {
            return Err(KeyError::CodeWrong);
        }
        Ok(s)
    }
}

// ---- sealing to a static X25519 key --------------------------------------------------------

/// A static X25519 key pair (the Hub's key for receiving KB).
#[derive(Clone, Zeroize, ZeroizeOnDrop)]
pub struct SealKey([u8; 32]);

impl std::fmt::Debug for SealKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "SealKey(public {})", hex(&self.public()))
    }
}

impl SealKey {
    pub fn from_secret(secret: [u8; 32]) -> SealKey {
        SealKey(secret)
    }

    pub fn generate() -> SealKey {
        SealKey(random())
    }

    pub fn secret_bytes(&self) -> &[u8; 32] {
        &self.0
    }

    pub fn public(&self) -> [u8; 32] {
        x25519_dalek::PublicKey::from(&x25519_dalek::StaticSecret::from(self.0)).to_bytes()
    }

    /// The Hub's key-wrapping key for KB at rest, derived from the same secret.
    pub fn wrapping_key(&self) -> Key {
        Key(hkdf32(&self.0, label::HUB_KWK))
    }

    /// Opens a box made by `seal_to` for this key's public half.
    pub fn open_sealed(&self, sealed: &[u8]) -> Result<Vec<u8>, KeyError> {
        if sealed.len() < 32 {
            return Err(KeyError::Invalid);
        }
        let (eph, rest) = sealed.split_at(32);
        let eph: [u8; 32] = eph.try_into().map_err(|_| KeyError::Invalid)?;
        let shared = x25519_dalek::StaticSecret::from(self.0)
            .diffie_hellman(&x25519_dalek::PublicKey::from(eph));
        if !shared.was_contributory() {
            return Err(KeyError::Invalid);
        }
        let k = seal_key(shared.as_bytes(), &eph, &self.public());
        k.open(label::SEAL.as_bytes(), rest)
    }
}

fn seal_key(shared: &[u8; 32], eph: &[u8; 32], recipient: &[u8; 32]) -> Key {
    let mut ikm = shared.to_vec();
    ikm.extend_from_slice(eph);
    ikm.extend_from_slice(recipient);
    let k = Key(hkdf32(&ikm, label::SEAL));
    ikm.zeroize();
    k
}

/// Seals `plaintext` to `recipient`: ephemeral public (32) || nonce || ciphertext || tag.
pub fn seal_to(recipient: &[u8; 32], plaintext: &[u8]) -> Result<Vec<u8>, KeyError> {
    let eph = x25519_dalek::StaticSecret::from(random::<32>());
    let eph_pub = x25519_dalek::PublicKey::from(&eph).to_bytes();
    let shared = eph.diffie_hellman(&x25519_dalek::PublicKey::from(*recipient));
    if !shared.was_contributory() {
        return Err(KeyError::Invalid);
    }
    let k = seal_key(shared.as_bytes(), &eph_pub, recipient);
    let mut out = eph_pub.to_vec();
    out.extend_from_slice(&k.seal(label::SEAL.as_bytes(), plaintext));
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base32_round_trip() {
        for n in 0..40 {
            let v: Vec<u8> = (0..n).map(|i| (i * 37 + 5) as u8).collect();
            assert_eq!(unbase32(&base32(&v)).unwrap(), v);
        }
        assert_eq!(base32(b"foobar"), "mzxw6ytboi");
    }
}
