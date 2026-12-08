//! The standard chunked AEAD construction (S3), the same on every candidate.
//!
//! STREAM (Hoang, Reyhanitabar, Rogaway, Vizár, "Online Authenticated-Encryption and its
//! Nonce-Reuse Misuse-Resistance", 2015): the nonce of chunk `i` is a per-object random prefix,
//! the counter `i` (32 bits, big-endian) and one byte that is 1 for the last chunk and 0
//! otherwise. The object header is the associated data of every chunk. A truncated stream lacks
//! its last-flagged chunk; a removed, repeated or reordered chunk fails its counter; a modified
//! chunk fails its tag.

use crate::{Aead, Fail, Suite};

fn nonce(aead: Aead, prefix: &[u8], i: u32, last: bool) -> Vec<u8> {
    let mut n = prefix[..aead.nonce_len() - 5].to_vec();
    n.extend_from_slice(&i.to_be_bytes());
    n.push(last as u8);
    n
}

/// Encrypts `chunks` as one stream. `prefix` must be at least `nonce_len - 5` bytes.
pub fn seal(
    s: &dyn Suite,
    aead: Aead,
    key: &[u8; 32],
    prefix: &[u8],
    header: &[u8],
    chunks: &[&[u8]],
) -> Result<Vec<Vec<u8>>, Fail> {
    let n = chunks.len();
    chunks
        .iter()
        .enumerate()
        .map(|(i, c)| {
            s.seal(
                aead,
                key,
                &nonce(aead, prefix, i as u32, i + 1 == n),
                header,
                c,
            )
        })
        .collect()
}

/// Decrypts a stream. Fails unless every chunk opens in order and the last one carries the flag.
pub fn open(
    s: &dyn Suite,
    aead: Aead,
    key: &[u8; 32],
    prefix: &[u8],
    header: &[u8],
    chunks: &[Vec<u8>],
) -> Result<Vec<u8>, Fail> {
    let mut out = Vec::new();
    let n = chunks.len();
    if n == 0 {
        return Err(Fail::Failed);
    }
    for (i, c) in chunks.iter().enumerate() {
        let last = i + 1 == n;
        let pt = s.open(aead, key, &nonce(aead, prefix, i as u32, last), header, c)?;
        out.extend_from_slice(&pt);
    }
    Ok(out)
}

/// The five attacks of ADR-026 section 4 step 2. Returns (attack, refused) for each.
pub fn attacks(s: &dyn Suite, aead: Aead) -> Result<Vec<(&'static str, bool)>, Fail> {
    let key: [u8; 32] = crate::random();
    let prefix: [u8; 19] = crate::random();
    let header = b"pme-object-header-v1";
    let parts: Vec<Vec<u8>> = (0..4u8).map(|i| vec![i; 1000 + i as usize]).collect();
    let refs: Vec<&[u8]> = parts.iter().map(|p| p.as_slice()).collect();
    let ct = seal(s, aead, &key, &prefix, header, &refs)?;
    let whole: Vec<u8> = parts.concat();
    if open(s, aead, &key, &prefix, header, &ct)? != whole {
        return Err(Fail::Failed);
    }
    let refused = |c: Vec<Vec<u8>>| open(s, aead, &key, &prefix, header, &c).is_err();
    let mut truncated = ct.clone();
    truncated.pop();
    let mut removed = ct.clone();
    removed.remove(1);
    let mut reordered = ct.clone();
    reordered.swap(1, 2);
    let mut duplicated = ct.clone();
    duplicated.insert(2, ct[1].clone());
    let mut modified = ct.clone();
    modified[2][5] ^= 1;
    let mut other_header = ct.clone();
    other_header.truncate(4);
    Ok(vec![
        ("truncation", refused(truncated)),
        ("removal", refused(removed)),
        ("reordering", refused(reordered)),
        ("duplication", refused(duplicated)),
        ("modification", refused(modified)),
        (
            "other header",
            open(s, aead, &key, &prefix, b"another header", &other_header).is_err(),
        ),
    ])
}
