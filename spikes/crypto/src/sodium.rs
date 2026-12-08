//! K-B: libsodium through `libsodium-sys-stable` (raw bindings, so this module is unsafe FFI).

use crate::{Aead, Argon2Params, Fail, R, Suite};
use libsodium_sys as ffi;
use std::sync::OnceLock;

pub struct Sodium {
    aes_available: bool,
}

impl Sodium {
    pub fn get() -> &'static Sodium {
        static S: OnceLock<Sodium> = OnceLock::new();
        S.get_or_init(|| {
            // SAFETY: sodium_init may be called more than once and from any thread.
            let r = unsafe { ffi::sodium_init() };
            assert!(r >= 0, "sodium_init failed");
            Sodium {
                // SAFETY: a query without arguments.
                aes_available: unsafe { ffi::crypto_aead_aes256gcm_is_available() } == 1,
            }
        })
    }

    pub fn version() -> String {
        // SAFETY: returns a static NUL-terminated string.
        unsafe { std::ffi::CStr::from_ptr(ffi::sodium_version_string()) }
            .to_string_lossy()
            .into_owned()
    }

    /// libsodium's own chunked construction, for the comparison of QK7.
    pub fn secretstream_attacks() -> Vec<(&'static str, bool)> {
        Sodium::get();
        let key: [u8; 32] = crate::random();
        let mut header = [0u8; ffi::crypto_secretstream_xchacha20poly1305_HEADERBYTES as usize];
        let abytes = ffi::crypto_secretstream_xchacha20poly1305_ABYTES as usize;
        let parts: Vec<Vec<u8>> = (0..4u8).map(|i| vec![i; 1000 + i as usize]).collect();
        let mut ct = Vec::new();
        // SAFETY: the state is initialised by init_push before use; buffers have the documented
        // sizes (message length plus ABYTES; HEADERBYTES).
        unsafe {
            let mut st = std::mem::zeroed::<ffi::crypto_secretstream_xchacha20poly1305_state>();
            ffi::crypto_secretstream_xchacha20poly1305_init_push(
                &mut st,
                header.as_mut_ptr(),
                key.as_ptr(),
            );
            for (i, p) in parts.iter().enumerate() {
                let tag = if i + 1 == parts.len() {
                    ffi::crypto_secretstream_xchacha20poly1305_TAG_FINAL as u8
                } else {
                    0
                };
                let mut c = vec![0u8; p.len() + abytes];
                ffi::crypto_secretstream_xchacha20poly1305_push(
                    &mut st,
                    c.as_mut_ptr(),
                    std::ptr::null_mut(),
                    p.as_ptr(),
                    p.len() as u64,
                    std::ptr::null(),
                    0,
                    tag,
                );
                ct.push(c);
            }
        }
        let open = |chunks: &[Vec<u8>]| -> bool {
            // SAFETY: as above, for pull.
            unsafe {
                let mut st = std::mem::zeroed::<ffi::crypto_secretstream_xchacha20poly1305_state>();
                if ffi::crypto_secretstream_xchacha20poly1305_init_pull(
                    &mut st,
                    header.as_ptr(),
                    key.as_ptr(),
                ) != 0
                {
                    return false;
                }
                let mut final_seen = false;
                for c in chunks {
                    if final_seen || c.len() < abytes {
                        return false;
                    }
                    let mut m = vec![0u8; c.len() - abytes];
                    let mut tag = 0u8;
                    if ffi::crypto_secretstream_xchacha20poly1305_pull(
                        &mut st,
                        m.as_mut_ptr(),
                        std::ptr::null_mut(),
                        &mut tag,
                        c.as_ptr(),
                        c.len() as u64,
                        std::ptr::null(),
                        0,
                    ) != 0
                    {
                        return false;
                    }
                    final_seen = tag == ffi::crypto_secretstream_xchacha20poly1305_TAG_FINAL as u8;
                }
                // The application must check that the stream ended with TAG_FINAL.
                final_seen
            }
        };
        assert!(open(&ct), "secretstream round trip");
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
        vec![
            ("truncation", !open(&truncated)),
            ("removal", !open(&removed)),
            ("reordering", !open(&reordered)),
            ("duplication", !open(&duplicated)),
            ("modification", !open(&modified)),
        ]
    }
}

type Enc = unsafe extern "C" fn(
    *mut u8,
    *mut u64,
    *const u8,
    u64,
    *const u8,
    u64,
    *const u8,
    *const u8,
    *const u8,
) -> i32;
type Dec = unsafe extern "C" fn(
    *mut u8,
    *mut u64,
    *mut u8,
    *const u8,
    u64,
    *const u8,
    u64,
    *const u8,
    *const u8,
) -> i32;

fn fns(aead: Aead) -> (Enc, Dec, usize) {
    match aead {
        Aead::Aes256Gcm => (
            ffi::crypto_aead_aes256gcm_encrypt,
            ffi::crypto_aead_aes256gcm_decrypt,
            ffi::crypto_aead_aes256gcm_NPUBBYTES as usize,
        ),
        Aead::ChaCha20Poly1305 => (
            ffi::crypto_aead_chacha20poly1305_ietf_encrypt,
            ffi::crypto_aead_chacha20poly1305_ietf_decrypt,
            ffi::crypto_aead_chacha20poly1305_ietf_NPUBBYTES as usize,
        ),
        Aead::XChaCha20Poly1305 => (
            ffi::crypto_aead_xchacha20poly1305_ietf_encrypt,
            ffi::crypto_aead_xchacha20poly1305_ietf_decrypt,
            ffi::crypto_aead_xchacha20poly1305_ietf_NPUBBYTES as usize,
        ),
    }
}

const ABYTES: usize = 16;

impl Suite for Sodium {
    fn name(&self) -> &'static str {
        "K-B libsodium"
    }

    fn seal(&self, aead: Aead, key: &[u8; 32], nonce: &[u8], aad: &[u8], pt: &[u8]) -> R {
        if aead == Aead::Aes256Gcm && !self.aes_available {
            return Err(Fail::Unsupported(
                "AES-256-GCM needs AES-NI or ARM crypto extensions",
            ));
        }
        let (enc, _, nlen) = fns(aead);
        if nonce.len() != nlen {
            return Err(Fail::Failed);
        }
        let mut out = vec![0u8; pt.len() + ABYTES];
        let mut olen = 0u64;
        // SAFETY: out has room for the plaintext and the tag; every pointer is valid for its length.
        let r = unsafe {
            enc(
                out.as_mut_ptr(),
                &mut olen,
                pt.as_ptr(),
                pt.len() as u64,
                aad.as_ptr(),
                aad.len() as u64,
                std::ptr::null(),
                nonce.as_ptr(),
                key.as_ptr(),
            )
        };
        if r != 0 {
            return Err(Fail::Failed);
        }
        out.truncate(olen as usize);
        Ok(out)
    }

    fn open(&self, aead: Aead, key: &[u8; 32], nonce: &[u8], aad: &[u8], ct: &[u8]) -> R {
        if aead == Aead::Aes256Gcm && !self.aes_available {
            return Err(Fail::Unsupported(
                "AES-256-GCM needs AES-NI or ARM crypto extensions",
            ));
        }
        let (_, dec, nlen) = fns(aead);
        if nonce.len() != nlen || ct.len() < ABYTES {
            return Err(Fail::Failed);
        }
        let mut out = vec![0u8; ct.len() - ABYTES];
        let mut olen = 0u64;
        // SAFETY: out has room for the plaintext; every pointer is valid for its length.
        let r = unsafe {
            dec(
                out.as_mut_ptr(),
                &mut olen,
                std::ptr::null_mut(),
                ct.as_ptr(),
                ct.len() as u64,
                aad.as_ptr(),
                aad.len() as u64,
                nonce.as_ptr(),
                key.as_ptr(),
            )
        };
        if r != 0 {
            return Err(Fail::Failed);
        }
        out.truncate(olen as usize);
        Ok(out)
    }

    fn hkdf_sha256(&self, salt: &[u8], ikm: &[u8], info: &[u8], len: usize) -> R {
        let mut prk = [0u8; ffi::crypto_kdf_hkdf_sha256_KEYBYTES as usize];
        let mut out = vec![0u8; len];
        // SAFETY: buffers of the documented sizes.
        unsafe {
            if ffi::crypto_kdf_hkdf_sha256_extract(
                prk.as_mut_ptr(),
                salt.as_ptr(),
                salt.len(),
                ikm.as_ptr(),
                ikm.len(),
            ) != 0
            {
                return Err(Fail::Failed);
            }
            if ffi::crypto_kdf_hkdf_sha256_expand(
                out.as_mut_ptr(),
                len,
                info.as_ptr() as *const _,
                info.len(),
                prk.as_ptr(),
            ) != 0
            {
                return Err(Fail::Failed);
            }
        }
        Ok(out)
    }

    fn ed25519_public(&self, seed: &[u8; 32]) -> [u8; 32] {
        let mut pk = [0u8; 32];
        let mut sk = [0u8; 64];
        // SAFETY: buffers of PUBLICKEYBYTES and SECRETKEYBYTES.
        unsafe { ffi::crypto_sign_seed_keypair(pk.as_mut_ptr(), sk.as_mut_ptr(), seed.as_ptr()) };
        pk
    }

    fn ed25519_sign(&self, seed: &[u8; 32], msg: &[u8]) -> [u8; 64] {
        let mut pk = [0u8; 32];
        let mut sk = [0u8; 64];
        let mut sig = [0u8; 64];
        // SAFETY: buffers of the documented sizes.
        unsafe {
            ffi::crypto_sign_seed_keypair(pk.as_mut_ptr(), sk.as_mut_ptr(), seed.as_ptr());
            ffi::crypto_sign_detached(
                sig.as_mut_ptr(),
                std::ptr::null_mut(),
                msg.as_ptr(),
                msg.len() as u64,
                sk.as_ptr(),
            );
        }
        sig
    }

    fn ed25519_verify(&self, public: &[u8; 32], msg: &[u8], sig: &[u8; 64]) -> bool {
        // SAFETY: buffers of the documented sizes.
        unsafe {
            ffi::crypto_sign_verify_detached(
                sig.as_ptr(),
                msg.as_ptr(),
                msg.len() as u64,
                public.as_ptr(),
            ) == 0
        }
    }

    fn x25519(&self, scalar: &[u8; 32], u: &[u8; 32]) -> [u8; 32] {
        let mut out = [0u8; 32];
        // SAFETY: 32-byte buffers. A low-order point gives -1; the output stays zero then.
        unsafe { ffi::crypto_scalarmult(out.as_mut_ptr(), scalar.as_ptr(), u.as_ptr()) };
        out
    }

    fn argon2id(&self, password: &[u8], salt: &[u8], p: &Argon2Params) -> R {
        if p.parallelism != 1 {
            return Err(Fail::Unsupported("crypto_pwhash has one lane only"));
        }
        if p.secret.is_some() || p.ad.is_some() {
            return Err(Fail::Unsupported(
                "crypto_pwhash takes no secret and no associated data",
            ));
        }
        if salt.len() != ffi::crypto_pwhash_SALTBYTES as usize {
            return Err(Fail::Unsupported("crypto_pwhash needs a 16-byte salt"));
        }
        let mut out = vec![0u8; p.out_len];
        // SAFETY: out has out_len bytes; salt has SALTBYTES.
        let r = unsafe {
            ffi::crypto_pwhash(
                out.as_mut_ptr(),
                p.out_len as u64,
                password.as_ptr() as *const _,
                password.len() as u64,
                salt.as_ptr(),
                p.passes as u64,
                p.memory_kib as usize * 1024,
                ffi::crypto_pwhash_ALG_ARGON2ID13 as i32,
            )
        };
        if r != 0 {
            return Err(Fail::Failed);
        }
        Ok(out)
    }
}
