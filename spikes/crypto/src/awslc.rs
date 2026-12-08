//! K-C: aws-lc-rs, with Argon2id from RustCrypto `argon2` (gate G-3 companion).

use crate::{Aead, Argon2Params, Fail, R, Suite};
use aws_lc_rs::{aead, agreement, hkdf, signature};

pub struct AwsLc;

struct Len(usize);

impl hkdf::KeyType for Len {
    fn len(&self) -> usize {
        self.0
    }
}

fn key(aead_: Aead, k: &[u8; 32]) -> Result<aead::LessSafeKey, Fail> {
    let alg = match aead_ {
        Aead::Aes256Gcm => &aead::AES_256_GCM,
        Aead::ChaCha20Poly1305 => &aead::CHACHA20_POLY1305,
        Aead::XChaCha20Poly1305 => {
            return Err(Fail::Unsupported("no XChaCha20-Poly1305 in aws-lc-rs aead"));
        }
    };
    Ok(aead::LessSafeKey::new(
        aead::UnboundKey::new(alg, k).map_err(|_| Fail::Failed)?,
    ))
}

impl Suite for AwsLc {
    fn name(&self) -> &'static str {
        "K-C aws-lc-rs"
    }

    fn seal(&self, aead_: Aead, k: &[u8; 32], nonce: &[u8], aad: &[u8], pt: &[u8]) -> R {
        let key = key(aead_, k)?;
        let n = aead::Nonce::try_assume_unique_for_key(nonce).map_err(|_| Fail::Failed)?;
        let mut buf = pt.to_vec();
        key.seal_in_place_append_tag(n, aead::Aad::from(aad), &mut buf)
            .map_err(|_| Fail::Failed)?;
        Ok(buf)
    }

    fn open(&self, aead_: Aead, k: &[u8; 32], nonce: &[u8], aad: &[u8], ct: &[u8]) -> R {
        let key = key(aead_, k)?;
        let n = aead::Nonce::try_assume_unique_for_key(nonce).map_err(|_| Fail::Failed)?;
        let mut buf = ct.to_vec();
        let pt = key
            .open_in_place(n, aead::Aad::from(aad), &mut buf)
            .map_err(|_| Fail::Failed)?;
        Ok(pt.to_vec())
    }

    fn hkdf_sha256(&self, salt: &[u8], ikm: &[u8], info: &[u8], len: usize) -> R {
        let prk = hkdf::Salt::new(hkdf::HKDF_SHA256, salt).extract(ikm);
        let info = [info];
        let okm = prk.expand(&info, Len(len)).map_err(|_| Fail::Failed)?;
        let mut out = vec![0u8; len];
        okm.fill(&mut out).map_err(|_| Fail::Failed)?;
        Ok(out)
    }

    fn ed25519_public(&self, seed: &[u8; 32]) -> [u8; 32] {
        use signature::KeyPair;
        let kp = signature::Ed25519KeyPair::from_seed_unchecked(seed).expect("seed");
        kp.public_key().as_ref().try_into().expect("32 bytes")
    }

    fn ed25519_sign(&self, seed: &[u8; 32], msg: &[u8]) -> [u8; 64] {
        let kp = signature::Ed25519KeyPair::from_seed_unchecked(seed).expect("seed");
        kp.sign(msg).as_ref().try_into().expect("64 bytes")
    }

    fn ed25519_verify(&self, public: &[u8; 32], msg: &[u8], sig: &[u8; 64]) -> bool {
        signature::UnparsedPublicKey::new(&signature::ED25519, public)
            .verify(msg, sig)
            .is_ok()
    }

    fn x25519(&self, scalar: &[u8; 32], u: &[u8; 32]) -> [u8; 32] {
        let k =
            agreement::PrivateKey::from_private_key(&agreement::X25519, scalar).expect("scalar");
        agreement::agree(
            &k,
            agreement::UnparsedPublicKey::new(&agreement::X25519, u),
            (),
            |s| Ok(s.try_into().expect("32 bytes")),
        )
        .unwrap_or([0u8; 32])
    }

    fn argon2id(&self, password: &[u8], salt: &[u8], p: &Argon2Params) -> R {
        crate::rustcrypto_argon2(password, salt, p)
    }
}
