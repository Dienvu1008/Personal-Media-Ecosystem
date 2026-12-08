//! S6 probe: every function of one suite, with inputs from the command line so nothing is
//! optimised away.
use crypto_spike::{Aead, Argon2Params, Suite};

fn main() {
    let arg = std::env::args().nth(1).unwrap_or_default();
    let mut k = [0u8; 32];
    for (i, b) in arg.bytes().enumerate().take(32) {
        k[i] = b;
    }
    let s: &dyn Suite = &crypto_spike::rustcrypto::RustCrypto;
    let mut acc = 0usize;
    for a in Aead::ALL {
        let n = vec![k[0]; a.nonce_len()];
        if let Ok(c) = s.seal(a, &k, &n, b"h", arg.as_bytes()) {
            acc += s.open(a, &k, &n, b"h", &c).map(|p| p.len()).unwrap_or(0);
        }
    }
    acc += s
        .hkdf_sha256(&k, &k, b"i", 32)
        .map(|v| v[0] as usize)
        .unwrap_or(0);
    let sig = s.ed25519_sign(&k, arg.as_bytes());
    acc += s.ed25519_verify(&s.ed25519_public(&k), arg.as_bytes(), &sig) as usize;
    acc += s.x25519(&k, &k)[0] as usize;
    let p = Argon2Params {
        memory_kib: 64,
        passes: 1,
        parallelism: 1,
        out_len: 16,
        secret: None,
        ad: None,
    };
    acc += s
        .argon2id(arg.as_bytes(), &[1u8; 16], &p)
        .map(|v| v[0] as usize)
        .unwrap_or(0);
    println!("{acc}");
}
