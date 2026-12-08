//! ADR-026 step 2: one interface, three candidates, the same tests and measurements.
//!
//! * `Suite`: AEAD (AES-256-GCM, ChaCha20-Poly1305, XChaCha20-Poly1305), HKDF-SHA256, Ed25519,
//!   X25519, Argon2id. A candidate that lacks a function says so (`Fail::Unsupported`).
//! * `stream`: the standard chunked construction (STREAM: nonce = prefix, chunk counter,
//!   last-chunk flag) on any 12-byte-nonce AEAD of a suite (S3).
//! * `kat`: known-answer tests from RFC 8439, the GCM specification, RFC 5869, RFC 8032,
//!   RFC 7748 and RFC 9106 (S2).
//! * `timing`: a Welch t-test over fixed and random inputs (S7).
//!
//! The spike is never used for user data.

pub mod kat;
pub mod stream;
pub mod timing;

#[cfg(feature = "awslc")]
pub mod awslc;
#[cfg(feature = "rustcrypto")]
pub mod rustcrypto;
#[cfg(feature = "sodium")]
pub mod sodium;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fail {
    /// The candidate does not offer this function (or this parameter).
    Unsupported(&'static str),
    /// Authentication or input check failed.
    Failed,
}

pub type R = Result<Vec<u8>, Fail>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Aead {
    Aes256Gcm,
    ChaCha20Poly1305,
    XChaCha20Poly1305,
}

impl Aead {
    pub const ALL: [Aead; 3] = [
        Aead::Aes256Gcm,
        Aead::ChaCha20Poly1305,
        Aead::XChaCha20Poly1305,
    ];
    pub fn nonce_len(self) -> usize {
        match self {
            Aead::XChaCha20Poly1305 => 24,
            _ => 12,
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Aead::Aes256Gcm => "AES-256-GCM",
            Aead::ChaCha20Poly1305 => "ChaCha20-Poly1305",
            Aead::XChaCha20Poly1305 => "XChaCha20-Poly1305",
        }
    }
}

/// Argon2id parameters. `parallelism` above 1 is not offered by every candidate.
#[derive(Debug, Clone, Copy)]
pub struct Argon2Params<'a> {
    pub memory_kib: u32,
    pub passes: u32,
    pub parallelism: u32,
    pub out_len: usize,
    pub secret: Option<&'a [u8]>,
    pub ad: Option<&'a [u8]>,
}

pub trait Suite: Sync {
    fn name(&self) -> &'static str;
    fn seal(&self, aead: Aead, key: &[u8; 32], nonce: &[u8], aad: &[u8], pt: &[u8]) -> R;
    fn open(&self, aead: Aead, key: &[u8; 32], nonce: &[u8], aad: &[u8], ct: &[u8]) -> R;
    fn hkdf_sha256(&self, salt: &[u8], ikm: &[u8], info: &[u8], len: usize) -> R;
    fn ed25519_public(&self, seed: &[u8; 32]) -> [u8; 32];
    fn ed25519_sign(&self, seed: &[u8; 32], msg: &[u8]) -> [u8; 64];
    fn ed25519_verify(&self, public: &[u8; 32], msg: &[u8], sig: &[u8; 64]) -> bool;
    fn x25519(&self, scalar: &[u8; 32], u: &[u8; 32]) -> [u8; 32];
    fn argon2id(&self, password: &[u8], salt: &[u8], p: &Argon2Params) -> R;
}

/// Every suite compiled in.
#[allow(clippy::vec_init_then_push)] // the pushes depend on features
pub fn suites() -> Vec<&'static dyn Suite> {
    let mut v: Vec<&'static dyn Suite> = Vec::new();
    #[cfg(feature = "rustcrypto")]
    v.push(&rustcrypto::RustCrypto);
    #[cfg(feature = "sodium")]
    v.push(sodium::Sodium::get());
    #[cfg(feature = "awslc")]
    v.push(&awslc::AwsLc);
    v
}

pub fn random<const N: usize>() -> [u8; N] {
    let mut b = [0u8; N];
    getrandom::fill(&mut b).expect("operating system random source");
    b
}

pub fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

pub fn unhex(s: &str) -> Vec<u8> {
    let s: String = s.split_whitespace().collect();
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).expect("hex"))
        .collect()
}

#[cfg(feature = "argon2-rc")]
/// Argon2id with RustCrypto `argon2`, shared by K-A and K-C (the companion of gate G-3).
pub fn rustcrypto_argon2(password: &[u8], salt: &[u8], p: &Argon2Params) -> R {
    use argon2::{Algorithm, Argon2, AssociatedData, ParamsBuilder, Version};
    let mut b = ParamsBuilder::new();
    b.m_cost(p.memory_kib)
        .t_cost(p.passes)
        .p_cost(p.parallelism)
        .output_len(p.out_len);
    if let Some(ad) = p.ad {
        b.data(AssociatedData::new(ad).map_err(|_| Fail::Failed)?);
    }
    let params = b.build().map_err(|_| Fail::Failed)?;
    let a = match p.secret {
        Some(s) => Argon2::new_with_secret(s, Algorithm::Argon2id, Version::V0x13, params)
            .map_err(|_| Fail::Failed)?,
        None => Argon2::new(Algorithm::Argon2id, Version::V0x13, params),
    };
    let mut out = vec![0u8; p.out_len];
    a.hash_password_into(password, salt, &mut out)
        .map_err(|_| Fail::Failed)?;
    Ok(out)
}
