//! PMEOBJ1: one encrypted object (phase-02-3-proposal.md K1-6).
//!
//! ```text
//! header  = "PMEOBJ1" || alg (1 byte, 1 = STREAM on XChaCha20-Poly1305, 1 MiB chunks)
//!           || key id (16 bytes) || nonce prefix (19 random bytes)            43 bytes
//! chunk i = XChaCha20-Poly1305(key, prefix || i as u32 big-endian || last flag, aad = header)
//! ```
//!
//! Every plaintext chunk is 1 MiB except the last, which may be shorter or empty; the last chunk
//! carries flag 1. A truncated, extended, reordered, repeated or changed object fails to open
//! (spike S3). The reader knows which chunk is last from the end of the data, so a stream cut at a
//! chunk boundary ends on a chunk sealed with flag 0 and is refused.

use crate::{Key, KeyError, unhex};
use chacha20poly1305::XChaCha20Poly1305;
use chacha20poly1305::aead::{Aead, KeyInit, Payload};
use std::io::{Read, Write};

pub const MAGIC: &[u8; 7] = b"PMEOBJ1";
pub const ALG_XCHACHA20_STREAM_1M: u8 = 1;
pub const HEADER_LEN: usize = 7 + 1 + 16 + 19;
pub const CHUNK: usize = 1 << 20;
const TAG: usize = 16;

#[derive(Debug)]
pub enum ObjectError {
    Io(std::io::Error),
    /// Not a PMEOBJ1 object, another key, or a chunk failed authentication.
    Invalid(&'static str),
}

impl std::fmt::Display for ObjectError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ObjectError::Io(e) => write!(f, "{e}"),
            ObjectError::Invalid(w) => write!(f, "encrypted object refused: {w}"),
        }
    }
}

impl std::error::Error for ObjectError {}

impl From<std::io::Error> for ObjectError {
    fn from(e: std::io::Error) -> ObjectError {
        ObjectError::Io(e)
    }
}

impl From<KeyError> for ObjectError {
    fn from(_: KeyError) -> ObjectError {
        ObjectError::Invalid("authentication failed")
    }
}

/// Size of the encrypted object for `plain` bytes of plaintext.
pub fn encrypted_len(plain: u64) -> u64 {
    let chunks = plain.div_ceil(CHUNK as u64).max(1);
    HEADER_LEN as u64 + plain + chunks * TAG as u64
}

fn read_full(r: &mut impl Read, buf: &mut [u8]) -> std::io::Result<usize> {
    let mut n = 0;
    while n < buf.len() {
        match r.read(&mut buf[n..]) {
            Ok(0) => break,
            Ok(k) => n += k,
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {}
            Err(e) => return Err(e),
        }
    }
    Ok(n)
}

fn nonce(prefix: &[u8], i: u32, last: bool) -> [u8; 24] {
    let mut n = [0u8; 24];
    n[..19].copy_from_slice(prefix);
    n[19..23].copy_from_slice(&i.to_be_bytes());
    n[23] = last as u8;
    n
}

fn cipher(key: &Key) -> XChaCha20Poly1305 {
    XChaCha20Poly1305::new_from_slice(key.expose()).expect("32-byte key")
}

/// Encrypts everything `input` yields into `output`. Returns the bytes of plaintext read.
pub fn encrypt(
    key: &Key,
    input: &mut impl Read,
    output: &mut impl Write,
) -> Result<u64, ObjectError> {
    let prefix: [u8; 19] = crate::random();
    let mut header = Vec::with_capacity(HEADER_LEN);
    header.extend_from_slice(MAGIC);
    header.push(ALG_XCHACHA20_STREAM_1M);
    header.extend_from_slice(&unhex(&key.id()).expect("key id is hex"));
    header.extend_from_slice(&prefix);
    output.write_all(&header)?;
    let c = cipher(key);
    let mut cur = vec![0u8; CHUNK];
    let mut next = vec![0u8; CHUNK];
    let mut n = read_full(input, &mut cur)?;
    let (mut i, mut total) = (0u32, 0u64);
    loop {
        // Read ahead: the chunk is last when nothing follows it.
        let m = if n == CHUNK {
            read_full(input, &mut next)?
        } else {
            0
        };
        let last = m == 0;
        let ct = c
            .encrypt(
                &nonce(&prefix, i, last).into(),
                Payload {
                    msg: &cur[..n],
                    aad: &header,
                },
            )
            .map_err(|_| ObjectError::Invalid("encryption failed"))?;
        output.write_all(&ct)?;
        total += n as u64;
        if last {
            break;
        }
        i = i
            .checked_add(1)
            .ok_or(ObjectError::Invalid("object too large"))?;
        std::mem::swap(&mut cur, &mut next);
        n = m;
    }
    output.flush()?;
    Ok(total)
}

/// The key id written in an object header, as 32 hex digits.
pub fn key_id_of(header: &[u8]) -> Option<String> {
    (header.len() >= HEADER_LEN && &header[..7] == MAGIC).then(|| crate::hex(&header[8..24]))
}

/// Decrypts an object into `output`. Nothing is guaranteed about `output` when it fails: the
/// caller writes to a staging place and discards it on error. Returns the plaintext length.
pub fn decrypt(
    key: &Key,
    input: &mut impl Read,
    output: &mut impl Write,
) -> Result<u64, ObjectError> {
    let mut header = [0u8; HEADER_LEN];
    if read_full(input, &mut header)? != HEADER_LEN || &header[..7] != MAGIC {
        return Err(ObjectError::Invalid("not a PMEOBJ1 object"));
    }
    if header[7] != ALG_XCHACHA20_STREAM_1M {
        return Err(ObjectError::Invalid("unknown algorithm"));
    }
    if crate::hex(&header[8..24]) != key.id() {
        return Err(ObjectError::Invalid("encrypted under another key"));
    }
    let prefix = &header[24..];
    let c = cipher(key);
    let full = CHUNK + TAG;
    let mut cur = vec![0u8; full];
    let mut next = vec![0u8; full];
    let mut n = read_full(input, &mut cur)?;
    let (mut i, mut total) = (0u32, 0u64);
    loop {
        if n < TAG {
            return Err(ObjectError::Invalid("truncated"));
        }
        let m = if n == full {
            read_full(input, &mut next)?
        } else {
            0
        };
        let last = m == 0;
        let pt = c
            .decrypt(
                &nonce(prefix, i, last).into(),
                Payload {
                    msg: &cur[..n],
                    aad: &header,
                },
            )
            .map_err(|_| ObjectError::Invalid("a chunk failed authentication"))?;
        output.write_all(&pt)?;
        total += pt.len() as u64;
        if last {
            break;
        }
        i = i
            .checked_add(1)
            .ok_or(ObjectError::Invalid("object too large"))?;
        std::mem::swap(&mut cur, &mut next);
        n = m;
    }
    output.flush()?;
    Ok(total)
}
