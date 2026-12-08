//! Known-answer tests (S2). Each returns (name, outcome) where the outcome is "pass", "FAIL" or
//! "unsupported: <why>".

use crate::{Aead, Argon2Params, Fail, Suite, unhex};

fn verdict(r: Result<bool, Fail>) -> String {
    match r {
        Ok(true) => "pass".into(),
        Ok(false) => "FAIL".into(),
        Err(Fail::Unsupported(why)) => format!("unsupported: {why}"),
        Err(Fail::Failed) => "FAIL".into(),
    }
}

fn key32(h: &str) -> [u8; 32] {
    unhex(h).try_into().expect("32 bytes")
}

/// RFC 8439 section 2.8.2.
fn chacha20poly1305(s: &dyn Suite) -> Result<bool, Fail> {
    let key = key32("808182838485868788898a8b8c8d8e8f909192939495969798999a9b9c9d9e9f");
    let nonce = unhex("070000004041424344454647");
    let aad = unhex("50515253c0c1c2c3c4c5c6c7");
    let pt = b"Ladies and Gentlemen of the class of '99: If I could offer you only one tip for the future, sunscreen would be it.";
    let expected = unhex(
        "d31a8d34648e60db7b86afbc53ef7ec2a4aded51296e08fea9e2b5a736ee62d6\
         3dbea45e8ca9671282fafb69da92728b1a71de0a9e060b2905d6a5b67ecd3b36\
         92ddbd7f2d778b8c9803aee328091b58fab324e4fad675945585808b4831d7bc\
         3ff4def08e4b7a9de576d26586cec64b6116\
         1ae10b594f09e26a7e902ecbd0600691",
    );
    let ct = s.seal(Aead::ChaCha20Poly1305, &key, &nonce, &aad, pt)?;
    let back = s.open(Aead::ChaCha20Poly1305, &key, &nonce, &aad, &ct)?;
    Ok(ct == expected && back == pt)
}

/// The GCM specification (McGrew and Viega), test cases 13 and 14 (256-bit key of zeros).
fn aes256gcm(s: &dyn Suite) -> Result<bool, Fail> {
    let key = [0u8; 32];
    let nonce = [0u8; 12];
    let t13 = s.seal(Aead::Aes256Gcm, &key, &nonce, &[], &[])?;
    let t14 = s.seal(Aead::Aes256Gcm, &key, &nonce, &[], &[0u8; 16])?;
    Ok(t13 == unhex("530f8afbc74536b9a963b4f1c4cb738b")
        && t14 == unhex("cea7403d4d606b6e074ec5d3baf39d18d0d1c8a799996bf0265b98b5d48ab919")
        && s.open(Aead::Aes256Gcm, &key, &nonce, &[], &t14)? == [0u8; 16])
}

/// Tag check of every AEAD: one flipped bit in the tag or the ciphertext is refused.
fn aead_rejects(s: &dyn Suite, aead: Aead) -> Result<bool, Fail> {
    let key: [u8; 32] = crate::random();
    let nonce = vec![7u8; aead.nonce_len()];
    let ct = s.seal(aead, &key, &nonce, b"aad", b"some plaintext")?;
    let mut bad_tag = ct.clone();
    let last = bad_tag.len() - 1;
    bad_tag[last] ^= 1;
    let mut bad_ct = ct.clone();
    bad_ct[0] ^= 0x80;
    Ok(s.open(aead, &key, &nonce, b"aad", &bad_tag).is_err()
        && s.open(aead, &key, &nonce, b"aad", &bad_ct).is_err()
        && s.open(aead, &key, &nonce, b"other", &ct).is_err()
        && s.open(aead, &key, &nonce, b"aad", &ct)? == b"some plaintext")
}

/// RFC 5869 test case 1 (HKDF-SHA256).
fn hkdf(s: &dyn Suite) -> Result<bool, Fail> {
    let okm = s.hkdf_sha256(
        &unhex("000102030405060708090a0b0c"),
        &[0x0b; 22],
        &unhex("f0f1f2f3f4f5f6f7f8f9"),
        42,
    )?;
    Ok(okm
        == unhex(
            "3cb25f25faacd57a90434f64d0362f2a2d2d0a90cf1a5a4c5db02d56ecc4c5bf34007208d5b887185865",
        ))
}

/// RFC 8032 section 7.1, test 1.
fn ed25519(s: &dyn Suite) -> Result<bool, Fail> {
    let seed = key32("9d61b19deffd5a60ba844af492ec2cc44449c5697b326919703bac031cae7f60");
    let public = s.ed25519_public(&seed);
    let sig = s.ed25519_sign(&seed, b"");
    let expected: [u8; 64] = unhex(
        "e5564300c360ac729086e2cc806e828a84877f1eb8e5d974d873e065224901555fb8821590a33bacc61e39701cf9b46bd25bf5f0595bbe24655141438e7a100b",
    )
    .try_into()
    .expect("64");
    let mut bad = sig;
    bad[10] ^= 1;
    Ok(
        public.to_vec()
            == unhex("d75a980182b10ab7d54bfed3c964073a0ee172f3daa62325af021a68f707511a")
            && sig == expected
            && s.ed25519_verify(&public, b"", &sig)
            && !s.ed25519_verify(&public, b"", &bad)
            && !s.ed25519_verify(&public, b"x", &sig),
    )
}

/// RFC 7748 section 5.2, first vector.
fn x25519(s: &dyn Suite) -> Result<bool, Fail> {
    let out = s.x25519(
        &key32("a546e36bf0527c9d3b16154b82465edd62144c0ac1fc5a18506a2244ba449ac4"),
        &key32("e6db6867583030db3594c1a424b15f7c726624ec26b3353b10a903a6d0ab1c4c"),
    );
    Ok(out.to_vec() == unhex("c3da55379de9c6908e94ea4df28d084f32eccf03491c71f754b4075577a28552"))
}

/// RFC 9106 section 5.3 (Argon2id with secret and associated data, 4 lanes).
fn argon2id(s: &dyn Suite) -> Result<bool, Fail> {
    let tag = s.argon2id(
        &[1u8; 32],
        &[2u8; 16],
        &Argon2Params {
            memory_kib: 32,
            passes: 3,
            parallelism: 4,
            out_len: 32,
            secret: Some(&[3u8; 8]),
            ad: Some(&[4u8; 12]),
        },
    )?;
    Ok(tag == unhex("0d640df58d78766c08c037a34a8b53c9d01ef0452d75b65eb52520e96b01e659"))
}

/// Argon2id without secret, associated data or lanes, which every candidate offers; checked
/// against the other candidates' output in the tests (no RFC vector exists for it).
pub fn argon2id_plain(s: &dyn Suite) -> R2 {
    s.argon2id(
        b"correct horse battery staple",
        b"0123456789abcdef",
        &Argon2Params {
            memory_kib: 64 * 1024,
            passes: 3,
            parallelism: 1,
            out_len: 32,
            secret: None,
            ad: None,
        },
    )
}

type R2 = crate::R;

pub fn run(s: &dyn Suite) -> Vec<(&'static str, String)> {
    let mut v = vec![
        ("RFC 8439 ChaCha20-Poly1305", verdict(chacha20poly1305(s))),
        ("GCM spec cases 13, 14 AES-256-GCM", verdict(aes256gcm(s))),
        ("RFC 5869 HKDF-SHA256 case 1", verdict(hkdf(s))),
        ("RFC 8032 Ed25519 test 1", verdict(ed25519(s))),
        ("RFC 7748 X25519 5.2", verdict(x25519(s))),
        ("RFC 9106 5.3 Argon2id", verdict(argon2id(s))),
    ];
    for a in Aead::ALL {
        v.push((
            match a {
                Aead::Aes256Gcm => "tag check AES-256-GCM",
                Aead::ChaCha20Poly1305 => "tag check ChaCha20-Poly1305",
                Aead::XChaCha20Poly1305 => "tag check XChaCha20-Poly1305",
            },
            verdict(aead_rejects(s, a)),
        ));
    }
    v
}
