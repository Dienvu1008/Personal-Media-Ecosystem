//! K-A: RustCrypto with the dalek crates. Pure Rust.

use crate::{Aead, Argon2Params, Fail, R, Suite};
use aes_gcm::aead::{KeyInit, Payload};

pub struct RustCrypto;

fn aead_op<C: KeyInit + aes_gcm::aead::Aead>(
    key: &[u8; 32],
    nonce: &[u8],
    aad: &[u8],
    data: &[u8],
    seal: bool,
) -> R {
    let c = C::new_from_slice(key).map_err(|_| Fail::Failed)?;
    let n = aes_gcm::aead::Nonce::<C>::try_from(nonce).map_err(|_| Fail::Failed)?;
    let p = Payload { msg: data, aad };
    if seal {
        c.encrypt(&n, p).map_err(|_| Fail::Failed)
    } else {
        c.decrypt(&n, p).map_err(|_| Fail::Failed)
    }
}

impl Suite for RustCrypto {
    fn name(&self) -> &'static str {
        "K-A RustCrypto"
    }

    fn seal(&self, aead: Aead, key: &[u8; 32], nonce: &[u8], aad: &[u8], pt: &[u8]) -> R {
        match aead {
            Aead::Aes256Gcm => aead_op::<aes_gcm::Aes256Gcm>(key, nonce, aad, pt, true),
            Aead::ChaCha20Poly1305 => {
                aead_op::<chacha20poly1305::ChaCha20Poly1305>(key, nonce, aad, pt, true)
            }
            Aead::XChaCha20Poly1305 => {
                aead_op::<chacha20poly1305::XChaCha20Poly1305>(key, nonce, aad, pt, true)
            }
        }
    }

    fn open(&self, aead: Aead, key: &[u8; 32], nonce: &[u8], aad: &[u8], ct: &[u8]) -> R {
        match aead {
            Aead::Aes256Gcm => aead_op::<aes_gcm::Aes256Gcm>(key, nonce, aad, ct, false),
            Aead::ChaCha20Poly1305 => {
                aead_op::<chacha20poly1305::ChaCha20Poly1305>(key, nonce, aad, ct, false)
            }
            Aead::XChaCha20Poly1305 => {
                aead_op::<chacha20poly1305::XChaCha20Poly1305>(key, nonce, aad, ct, false)
            }
        }
    }

    fn hkdf_sha256(&self, salt: &[u8], ikm: &[u8], info: &[u8], len: usize) -> R {
        let h = hkdf::Hkdf::<sha2::Sha256>::new(Some(salt), ikm);
        let mut out = vec![0u8; len];
        h.expand(info, &mut out).map_err(|_| Fail::Failed)?;
        Ok(out)
    }

    fn ed25519_public(&self, seed: &[u8; 32]) -> [u8; 32] {
        ed25519_dalek::SigningKey::from_bytes(seed)
            .verifying_key()
            .to_bytes()
    }

    fn ed25519_sign(&self, seed: &[u8; 32], msg: &[u8]) -> [u8; 64] {
        use ed25519_dalek::Signer;
        ed25519_dalek::SigningKey::from_bytes(seed)
            .sign(msg)
            .to_bytes()
    }

    fn ed25519_verify(&self, public: &[u8; 32], msg: &[u8], sig: &[u8; 64]) -> bool {
        let Ok(vk) = ed25519_dalek::VerifyingKey::from_bytes(public) else {
            return false;
        };
        vk.verify_strict(msg, &ed25519_dalek::Signature::from_bytes(sig))
            .is_ok()
    }

    fn x25519(&self, scalar: &[u8; 32], u: &[u8; 32]) -> [u8; 32] {
        let s = x25519_dalek::StaticSecret::from(*scalar);
        s.diffie_hellman(&x25519_dalek::PublicKey::from(*u))
            .to_bytes()
    }

    fn argon2id(&self, password: &[u8], salt: &[u8], p: &Argon2Params) -> R {
        crate::rustcrypto_argon2(password, salt, p)
    }
}
