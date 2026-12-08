//! The pass or fail part of the spike (S2, S3), run by `cargo test` on every platform.

use crypto_spike::{Aead, kat, stream, suites};

#[test]
fn known_answer_tests() {
    let mut failures = Vec::new();
    for s in suites() {
        for (name, v) in kat::run(s) {
            println!("{} | {name} | {v}", s.name());
            if v == "FAIL" {
                failures.push(format!("{} {name}", s.name()));
            }
        }
    }
    assert!(failures.is_empty(), "{failures:?}");
}

#[test]
fn stream_construction_refuses_every_attack() {
    for s in suites() {
        for a in Aead::ALL {
            match stream::attacks(s, a) {
                Ok(v) => {
                    for (attack, refused) in v {
                        assert!(refused, "{} {} accepted {attack}", s.name(), a.name());
                    }
                }
                Err(crypto_spike::Fail::Unsupported(why)) => {
                    println!("{} {}: {why}", s.name(), a.name())
                }
                Err(e) => panic!("{} {}: {e:?}", s.name(), a.name()),
            }
        }
    }
}

#[cfg(feature = "sodium")]
#[test]
fn libsodium_secretstream_refuses_every_attack() {
    for (attack, refused) in crypto_spike::sodium::Sodium::secretstream_attacks() {
        assert!(refused, "secretstream accepted {attack}");
    }
}

/// Where two candidates offer the same function without a published vector (Argon2id with one
/// lane, XChaCha20-Poly1305), their outputs must agree.
#[test]
fn candidates_agree_with_each_other() {
    let all = suites();
    let argon: Vec<_> = all
        .iter()
        .filter_map(|s| kat::argon2id_plain(*s).ok())
        .collect();
    assert!(
        argon.windows(2).all(|w| w[0] == w[1]),
        "Argon2id outputs differ"
    );
    let key = [5u8; 32];
    let nonce = [6u8; 24];
    let x: Vec<_> = all
        .iter()
        .filter_map(|s| {
            s.seal(Aead::XChaCha20Poly1305, &key, &nonce, b"a", b"hello")
                .ok()
        })
        .collect();
    assert!(
        x.windows(2).all(|w| w[0] == w[1]),
        "XChaCha20-Poly1305 outputs differ"
    );
    for s in &all {
        for a in Aead::ALL {
            let n = vec![1u8; a.nonce_len()];
            let Ok(c) = s.seal(a, &key, &n, b"", b"x") else {
                continue;
            };
            for t in &all {
                if let Ok(p) = t.open(a, &key, &n, b"", &c) {
                    assert_eq!(p, b"x", "{} to {} with {}", s.name(), t.name(), a.name());
                }
            }
        }
    }
}
