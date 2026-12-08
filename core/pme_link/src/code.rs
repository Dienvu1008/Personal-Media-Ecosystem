//! The pairing code (ceremony step 2): what the user carries from the Hub to the Device.
//!
//! Layout before encoding: version byte 1, token id (8 bytes), secret (16 bytes), Hub fingerprint
//! (32 bytes), and the first 3 bytes of SHA-256 over those 57 bytes to catch typing mistakes. The
//! 60 bytes are written in RFC 4648 base32 (lowercase, no padding): 96 characters, shown in groups
//! of 4. The checksum is not a security control; the secret and the pinned fingerprint are.

use pme_identity::Fingerprint;
use sha2::{Digest, Sha256};

const VERSION: u8 = 1;
const ALPHABET: &[u8; 32] = b"abcdefghijklmnopqrstuvwxyz234567";
const PAYLOAD: usize = 1 + 8 + 16 + 32;
const CHECK: usize = 3;

#[derive(Clone, PartialEq, Eq)]
pub struct PairingCode {
    pub token_id: [u8; 8],
    pub secret: [u8; 16],
    pub hub: Fingerprint,
}

impl std::fmt::Debug for PairingCode {
    // The secret is never printed.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PairingCode")
            .field("token_id", &self.token_id_hex())
            .field("hub", &self.hub)
            .finish_non_exhaustive()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CodeError {
    /// Wrong length or a character outside the alphabet.
    Malformed,
    /// The checksum does not match: most likely a typing mistake.
    Mistyped,
    /// A code from a newer or unknown format.
    UnknownVersion,
}

impl std::fmt::Display for CodeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            CodeError::Malformed => "the pairing code is not complete or has a wrong character",
            CodeError::Mistyped => "the pairing code has a typing mistake",
            CodeError::UnknownVersion => "the pairing code is from an unknown version",
        })
    }
}

impl std::error::Error for CodeError {}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

impl PairingCode {
    pub fn token_id_hex(&self) -> String {
        hex(&self.token_id)
    }

    pub fn secret_hex(&self) -> String {
        hex(&self.secret)
    }

    /// SHA-256 of the secret bytes, the only form the Hub stores.
    pub fn secret_digest_hex(secret: &[u8]) -> String {
        hex(&Sha256::digest(secret))
    }

    fn bytes(&self) -> Vec<u8> {
        let mut v = Vec::with_capacity(PAYLOAD + CHECK);
        v.push(VERSION);
        v.extend_from_slice(&self.token_id);
        v.extend_from_slice(&self.secret);
        v.extend_from_slice(self.hub.as_bytes());
        let check = Sha256::digest(&v);
        v.extend_from_slice(&check[..CHECK]);
        v
    }

    /// 24 groups of 4 characters separated by `-`.
    pub fn encode(&self) -> String {
        let raw = base32(&self.bytes());
        raw.as_bytes()
            .chunks(4)
            .map(|c| std::str::from_utf8(c).unwrap_or(""))
            .collect::<Vec<_>>()
            .join("-")
    }

    /// Accepts the code with or without separators, spaces and case differences.
    pub fn decode(s: &str) -> Result<PairingCode, CodeError> {
        let clean: String = s
            .chars()
            .filter(|c| !matches!(c, '-' | ' ' | '\t' | '\n' | '\r'))
            .map(|c| c.to_ascii_lowercase())
            .collect();
        let bytes = unbase32(&clean).ok_or(CodeError::Malformed)?;
        if bytes.len() != PAYLOAD + CHECK {
            return Err(CodeError::Malformed);
        }
        let (payload, check) = bytes.split_at(PAYLOAD);
        if Sha256::digest(payload)[..CHECK] != *check {
            return Err(CodeError::Mistyped);
        }
        if payload[0] != VERSION {
            return Err(CodeError::UnknownVersion);
        }
        let mut token_id = [0u8; 8];
        token_id.copy_from_slice(&payload[1..9]);
        let mut secret = [0u8; 16];
        secret.copy_from_slice(&payload[9..25]);
        let mut fp = [0u8; 32];
        fp.copy_from_slice(&payload[25..57]);
        Ok(PairingCode {
            token_id,
            secret,
            hub: Fingerprint::from_bytes(fp),
        })
    }
}

fn base32(data: &[u8]) -> String {
    let mut out = String::with_capacity(data.len() * 8 / 5 + 1);
    let (mut acc, mut bits) = (0u32, 0u32);
    for &b in data {
        acc = (acc << 8) | b as u32;
        bits += 8;
        while bits >= 5 {
            bits -= 5;
            out.push(ALPHABET[((acc >> bits) & 31) as usize] as char);
        }
    }
    if bits > 0 {
        out.push(ALPHABET[((acc << (5 - bits)) & 31) as usize] as char);
    }
    out
}

fn unbase32(s: &str) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(s.len() * 5 / 8);
    let (mut acc, mut bits) = (0u32, 0u32);
    for c in s.bytes() {
        let v = ALPHABET.iter().position(|&a| a == c)? as u32;
        acc = ((acc << 5) | v) & 0xffff;
        bits += 5;
        if bits >= 8 {
            bits -= 8;
            out.push((acc >> bits) as u8);
        }
    }
    // Leftover bits must be zero padding of less than one character.
    if bits >= 5 || (acc & ((1 << bits) - 1)) != 0 {
        return None;
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base32_matches_rfc_4648_vectors() {
        assert_eq!(base32(b"foobar"), "mzxw6ytboi");
        assert_eq!(unbase32("mzxw6ytboi").unwrap(), b"foobar");
        assert_eq!(base32(b"f"), "my");
        assert!(
            unbase32("mz").is_none(),
            "non-zero padding bits are refused"
        );
    }
}
