//! Runs the spike steps for every suite compiled in and prints one line per result.
//!
//! ```text
//! cargo run --release --bin spike -- [kat|stream|bench|argon2|timing|all]
//! ```

use crypto_spike::{Aead, Argon2Params, Suite, kat, stream, suites, timing};
use std::time::Instant;

fn kat_all() {
    for s in suites() {
        for (name, v) in kat::run(s) {
            println!("S2 | {} | {name} | {v}", s.name());
        }
    }
    let outs: Vec<(String, String)> = suites()
        .iter()
        .map(|s| {
            (
                s.name().to_string(),
                kat::argon2id_plain(*s)
                    .map(|v| crypto_spike::hex(&v))
                    .unwrap_or_else(|e| format!("{e:?}")),
            )
        })
        .collect();
    for (n, h) in &outs {
        println!("S2 | {n} | Argon2id 64 MiB, 3 passes, 1 lane | {h}");
    }
}

fn stream_all() {
    for s in suites() {
        for a in Aead::ALL {
            match stream::attacks(s, a) {
                Ok(v) => {
                    let all = v.iter().all(|(_, r)| *r);
                    let list: Vec<String> = v
                        .iter()
                        .map(|(n, r)| format!("{n} {}", if *r { "refused" } else { "ACCEPTED" }))
                        .collect();
                    println!(
                        "S3 | {} | STREAM on {} | {} | {}",
                        s.name(),
                        a.name(),
                        if all { "pass" } else { "FAIL" },
                        list.join(", ")
                    );
                }
                Err(e) => println!("S3 | {} | STREAM on {} | {e:?}", s.name(), a.name()),
            }
        }
    }
    #[cfg(feature = "sodium")]
    {
        let v = crypto_spike::sodium::Sodium::secretstream_attacks();
        let all = v.iter().all(|(_, r)| *r);
        let list: Vec<String> = v
            .iter()
            .map(|(n, r)| format!("{n} {}", if *r { "refused" } else { "ACCEPTED" }))
            .collect();
        println!(
            "S3 | K-B libsodium | secretstream | {} | {}",
            if all { "pass" } else { "FAIL" },
            list.join(", ")
        );
    }
}

fn bench_all() {
    let chunk = vec![0x5au8; 1 << 20];
    let key: [u8; 32] = crypto_spike::random();
    for s in suites() {
        for a in Aead::ALL {
            let nonce = vec![1u8; a.nonce_len()];
            if s.seal(a, &key, &nonce, b"", &chunk).is_err() {
                println!("S5 | {} | {} | unsupported", s.name(), a.name());
                continue;
            }
            let t0 = Instant::now();
            for _ in 0..1024 {
                std::hint::black_box(s.seal(a, &key, &nonce, b"", &chunk).ok());
            }
            let secs = t0.elapsed().as_secs_f64();
            println!(
                "S5 | {} | {} seal 1 GiB | {:.0} MiB/s",
                s.name(),
                a.name(),
                1024.0 / secs
            );
        }
        let seed: [u8; 32] = crypto_spike::random();
        let pk = s.ed25519_public(&seed);
        let t0 = Instant::now();
        for i in 0..2000u32 {
            std::hint::black_box(s.ed25519_sign(&seed, &i.to_le_bytes()));
        }
        let sign = 2000.0 / t0.elapsed().as_secs_f64();
        let sig = s.ed25519_sign(&seed, b"m");
        let t0 = Instant::now();
        for _ in 0..2000 {
            std::hint::black_box(s.ed25519_verify(&pk, b"m", &sig));
        }
        let verify = 2000.0 / t0.elapsed().as_secs_f64();
        let t0 = Instant::now();
        for _ in 0..2000 {
            std::hint::black_box(s.x25519(&seed, &pk));
        }
        let dh = 2000.0 / t0.elapsed().as_secs_f64();
        println!(
            "S5 | {} | Ed25519 sign, verify; X25519 | {sign:.0}/s, {verify:.0}/s; {dh:.0}/s",
            s.name()
        );
    }
}

fn argon2_all() {
    for s in suites() {
        for (m, t, p) in [
            (64 * 1024, 3, 1),
            (64 * 1024, 3, 4),
            (256 * 1024, 3, 1),
            (256 * 1024, 3, 4),
        ] {
            let params = Argon2Params {
                memory_kib: m,
                passes: t,
                parallelism: p,
                out_len: 32,
                secret: None,
                ad: None,
            };
            let t0 = Instant::now();
            match s.argon2id(b"password", &[7u8; 16], &params) {
                Ok(_) => println!(
                    "S4 | {} | Argon2id {} MiB, {t} passes, {p} lane(s) | {:.0} ms",
                    s.name(),
                    m / 1024,
                    t0.elapsed().as_secs_f64() * 1000.0
                ),
                Err(e) => println!(
                    "S4 | {} | Argon2id {} MiB, {t} passes, {p} lane(s) | {e:?}",
                    s.name(),
                    m / 1024
                ),
            }
        }
    }
}

fn timing_all() {
    const N: usize = 100_000;
    for s in suites() {
        let s: &'static dyn Suite = s;
        for a in [Aead::ChaCha20Poly1305, Aead::Aes256Gcm] {
            let key: [u8; 32] = crypto_spike::random();
            let nonce = [3u8; 12];
            let Ok(ct) = s.seal(a, &key, &nonce, b"", &[0u8; 64]) else {
                continue;
            };
            // Fixed class: the tag differs in its first byte; random class: in a random byte.
            let r = timing::measure(&format!("{} open with a wrong tag", a.name()), N, |c| {
                let mut bad = ct.clone();
                let i = if c == 0 {
                    64
                } else {
                    64 + (crypto_spike::random::<1>()[0] as usize % 16)
                };
                bad[i] ^= 1;
                Box::new(move || {
                    std::hint::black_box(s.open(a, &key, &nonce, b"", &bad).is_err());
                })
            });
            println!(
                "S7 | {} | {} | |t| = {:.2} over {} samples",
                s.name(),
                r.name,
                r.t.abs(),
                r.samples
            );
        }
        let fixed = [9u8; 32];
        let base: [u8; 32] = crypto_spike::random();
        let r = timing::measure("X25519 with a fixed or a random scalar", N / 4, |c| {
            let k = if c == 0 {
                fixed
            } else {
                crypto_spike::random()
            };
            Box::new(move || {
                std::hint::black_box(s.x25519(&k, &base));
            })
        });
        println!(
            "S7 | {} | {} | |t| = {:.2} over {} samples",
            s.name(),
            r.name,
            r.t.abs(),
            r.samples
        );
        let r = timing::measure("Ed25519 sign with a fixed or a random key", N / 4, |c| {
            let k = if c == 0 {
                fixed
            } else {
                crypto_spike::random()
            };
            Box::new(move || {
                std::hint::black_box(s.ed25519_sign(&k, b"message"));
            })
        });
        println!(
            "S7 | {} | {} | |t| = {:.2} over {} samples",
            s.name(),
            r.name,
            r.t.abs(),
            r.samples
        );
    }
}

/// Follow-up of S7: both classes fixed, the wrong byte first (class 0) or last (class 1) in the
/// tag, and the same for a wrong ciphertext byte. An early-exit comparison would make class 0
/// faster in the tag case.
fn tagpos_all() {
    const N: usize = 100_000;
    for s in suites() {
        let s: &'static dyn Suite = s;
        for a in [Aead::ChaCha20Poly1305, Aead::Aes256Gcm] {
            let key: [u8; 32] = crypto_spike::random();
            let nonce = [3u8; 12];
            let Ok(ct) = s.seal(a, &key, &nonce, b"", &[0u8; 64]) else {
                continue;
            };
            for (label, first, last) in [
                ("tag byte 0 vs 15", 64usize, 79usize),
                ("ciphertext byte 0 vs 63", 0, 63),
            ] {
                let r = timing::measure(&format!("{} {label}", a.name()), N, |c| {
                    let mut bad = ct.clone();
                    bad[if c == 0 { first } else { last }] ^= 1;
                    Box::new(move || {
                        std::hint::black_box(s.open(a, &key, &nonce, b"", &bad).is_err());
                    })
                });
                println!("S7b | {} | {} | |t| = {:.2}", s.name(), r.name, r.t.abs());
            }
        }
    }
}

fn main() {
    let what = std::env::args().nth(1).unwrap_or_else(|| "all".into());
    println!("target {} {}", std::env::consts::OS, std::env::consts::ARCH);
    #[cfg(feature = "sodium")]
    println!("libsodium {}", crypto_spike::sodium::Sodium::version());
    match what.as_str() {
        "kat" => kat_all(),
        "stream" => stream_all(),
        "bench" => bench_all(),
        "argon2" => argon2_all(),
        "timing" => timing_all(),
        "tagpos" => tagpos_all(),
        _ => {
            kat_all();
            stream_all();
            argon2_all();
            bench_all();
            timing_all();
        }
    }
}
