# ADR-026 spike report: K-A RustCrypto, K-B libsodium, K-C aws-lc-rs

| Field | Value |
|---|---|
| Title | ADR-026 spike report: K-A RustCrypto, K-B libsodium, K-C aws-lc-rs |
| Status | Approved. The Reviewer selected on 2026-12-08 (section 6) |
| Version | 0.3.0 |
| Last updated | 2026-12-10 |
| Linked requirements | [R15](../../.kiro/specs/personal-media-ecosystem/requirements.md) (15.9, 15.10), [R18](../../.kiro/specs/personal-media-ecosystem/requirements.md) (18.1, 18.4, 18.6), [R19](../../.kiro/specs/personal-media-ecosystem/requirements.md) (19.5) |
| Basis | [phase-02-3-adr026-criteria.md](./phase-02-3-adr026-criteria.md) (weights, gates G-1 to G-4, candidates, plan S1 to S9; Reviewer decisions QK1 to QK8); [ADR-026](../11-decisions/ADR-026.md) sections 4 and B.2 to B.8; code and raw output in [`spikes/crypto`](../../spikes/crypto) (`results-windows.txt`, `results-linux.txt`) |

## 1. Setup

| Item | Value |
|---|---|
| Machines | Windows 11, Intel Core i5-12400F (AES-NI), 15.8 GiB, rustc 1.98.0, MSVC. WSL Ubuntu 24.04 on the same machine, kernel 6.6, GCC 13.3, rustc 1.100.1. Android arm64 cross-compiled from Windows with NDK 28.2.13676358; the phone is not connected (E4), so nothing ran on Android |
| Versions | K-A: aes-gcm 0.11.1, chacha20poly1305 0.11.0, argon2 0.6.0, hkdf 0.13.0, ed25519-dalek 3.0.0, x25519-dalek 3.0.0. K-B: libsodium-sys-stable 1.24.6 with libsodium 1.0.22. K-C: aws-lc-rs 1.19.0 (aws-lc-sys 0.47.0) with argon2 0.6.0 |
| Code | `spikes/crypto`: one interface (`Suite`), the same known-answer tests, the same STREAM construction and the same measurements for each candidate. The spike is never used for user data. CI job `crypto-spike` runs its tests on Windows and Linux |
| Licences and advisories | `cargo deny check` on the spike lockfile: advisories, bans, licences and sources pass |

## 2. Results by step

### S1 Build (C3, C4, gate G-4)

| Platform | K-A | K-B | K-C |
|---|---|---|---|
| Windows x86_64 (MSVC) | Built, tests pass | Built, tests pass. The crate links a precompiled MSVC static library shipped inside the crate, checked with a minisign signature at build time | Built, tests pass (C and C++ compiled; Windows assembly shipped as objects) |
| Linux x86_64 (GCC) | Built, tests pass | Built, tests pass. libsodium compiled from source with `./configure` and `make` | Built, tests pass |
| Android arm64 (from Windows) | Tests and size probe built | **Failed**: the build script runs `./configure`, which needs a Unix shell; no precompiled library for Android | Tests and size probe built |
| Android run, iOS, macOS | Not run (no phone yet, no Mac) | Not run | Not run |

Build-time dependencies counted with `cargo tree` (normal and build edges, minus the 3 crates of the empty spike): K-A 45, K-B 50 (4 at run time; the rest build `minisign` checking and `vcpkg` or `pkg-config` lookup), K-C 23.

Gate G-4 (Windows, Linux and Android arm64 from the Rust core): **K-A and K-C pass; K-B fails** on the Android build from the Windows development host, which is the host the Flutter build runs on. An Android build of K-B from a Linux host was not tried (no NDK in WSL), so it is Unverified.

### S2 Known-answer tests (C9, gate G-3)

| Test | K-A | K-B | K-C |
|---|---|---|---|
| RFC 8439 2.8.2 ChaCha20-Poly1305 | pass | pass | pass |
| GCM specification cases 13 and 14, AES-256-GCM | pass | pass (AES-NI present) | pass |
| RFC 5869 case 1, HKDF-SHA256 | pass | pass | pass |
| RFC 8032 7.1 test 1, Ed25519 | pass | pass | pass |
| RFC 7748 5.2, X25519 | pass | pass | pass |
| RFC 9106 5.3, Argon2id (4 lanes, secret, associated data) | pass | **not offered**: `crypto_pwhash` has one lane and takes no secret or associated data | pass (RustCrypto argon2) |
| Tag, ciphertext and associated-data changes refused, all three AEADs | pass | pass | pass for two; XChaCha20-Poly1305 not offered |
| Argon2id 64 MiB, 3 passes, 1 lane: same output across candidates | same | same | same |
| XChaCha20-Poly1305: K-A and K-B outputs equal; each opens the other's | equal | equal | not offered |

Gate G-3 holds for all three: each has a 256-bit AEAD, HKDF, Ed25519 and X25519, and Argon2id itself (K-A, K-B) or from the named companion (K-C).

### S3 Chunked AEAD (C5, C9 item b)

The STREAM construction of the criteria document (nonce = per-object prefix, 32-bit counter, last-chunk flag; header as associated data) refused truncation, removal, reordering, duplication, modification and a changed header on every AEAD each candidate offers: K-A on three AEADs, K-B on three, K-C on two. libsodium's `secretstream` refused the same five attacks; it needs the application to check that the stream ends with `TAG_FINAL`, as its documentation says, otherwise truncation at a chunk boundary passes.

### S4 Argon2id (input to A-K02, not scored)

| Parameters | K-A Windows / Linux | K-B Windows / Linux | K-C Windows / Linux |
|---|---|---|---|
| 64 MiB, 3 passes, 1 lane | 82 / 113 ms | 65 / 80 ms | 84 / 136 ms |
| 64 MiB, 3 passes, 4 lanes | 84 / 115 ms | not offered | 84 / 129 ms |
| 256 MiB, 3 passes, 1 lane | 385 / 532 ms | 271 / 351 ms | 356 / 527 ms |
| 256 MiB, 3 passes, 4 lanes | 373 / 510 ms | not offered | 362 / 498 ms |

The RustCrypto argon2 crate shows no gain from 4 lanes in this build (it computes lanes in one thread unless its parallel feature is enabled; not enabled in the spike). libsodium is about 25 to 35 percent faster on one lane. The weakest Device is a phone; these desktop numbers do not set any parameter (QK6).

### S5 Throughput, single thread (reported, not scored)

| | K-A Windows / Linux | K-B Windows / Linux | K-C Windows / Linux |
|---|---|---|---|
| AES-256-GCM, MiB/s | 1,875 / 2,958 | 3,010 / 5,095 | 1,645 / 4,436 |
| ChaCha20-Poly1305, MiB/s | 1,164 / 1,415 | 848 / 1,485 | 1,178 / 2,140 |
| XChaCha20-Poly1305, MiB/s | 1,142 / 1,458 | 856 / 1,564 | not offered |
| Ed25519 sign, verify per s | 38,505, 30,381 / 40,828, 29,820 | 24,771, 14,344 / 40,693, 26,472 | 12,216, 6,849 / 74,336, 32,332 |

All are far above what a Device or the Hub needs for media (a 1 GiB video encrypts in under a second on the slowest figure). The low K-C signing rate on Windows comes from the spike rebuilding the key object on every call, not from the algorithm.

### S6 Size added to a stripped release build (C7)

| Platform | K-A | K-B | K-C |
|---|---|---|---|
| Windows x86_64 | +250 KiB | +269 KiB | +1,328 KiB |
| Linux x86_64 | +242 KiB | +312 KiB | +2,589 KiB |
| Android arm64 | +152 KiB | build failed | +1,774 KiB |

K-C's size is mostly the AWS-LC C library. The product already contains it for TLS (02.1), so choosing K-C adds little to today's app; choosing K-A adds about 0.25 MiB.

### S7 Timing check (C8)

Welch's t over two input classes, 190,000 samples for AEAD opening with a wrong tag and 47,500 for X25519 and Ed25519 signing with a fixed or random secret, after dropping the slowest 5 percent; |t| above 4.5 would suggest a dependence. Final runs: every value below 4.5 on both platforms (largest 2.24 on Windows, 2.16 on Linux).

A first version of the harness reported |t| from 5.8 to 13.1 for K-C's AEAD opening on Windows, in three runs. A follow-up with both classes fixed (wrong byte first or last in the tag, or in the ciphertext) showed nothing (|t| at most 2.3), and after the harness was changed to prepare every input before measuring (the random class had drawn a random number right before each timed call), the values fell below 2.2. The first result was a harness artefact, not a property of AWS-LC. This check is indicative only: one desktop processor, a busy operating system, no Android run.

### S8 API review (C5)

| | K-A | K-B | K-C |
|---|---|---|---|
| AEAD use | Safe Rust types; the caller supplies a nonce on each call; nothing stops nonce reuse except the construction around it | Only raw C bindings exist in the crate used; every call in the spike is `unsafe` with raw pointers and lengths | Safe Rust types; the nonce must pass through `Nonce::try_assume_unique_for_key`, and sealing keys bound to a `NonceSequence` exist; the key type used for explicit nonces is named `LessSafeKey` |
| Failed open | `Err`, no plaintext | return code; the output buffer must be ignored by the caller | `Err`, no plaintext |
| Key memory | `zeroize` support in the crates (feature) | `sodium_memzero` and locked memory helpers exist (RS-803) | not checked |
| Argon2id API | full RFC 9106 parameters | one lane, no secret or associated data | from K-A's crate |

### S9 Coexistence

The spike links all three candidates into one binary on Windows and Linux and its tests pass, so aws-lc-rs (the TLS provider since 02.1) coexists with RustCrypto and with libsodium. With K-C the TLS provider and the data-at-rest library would be the same, but K-C still needs RustCrypto's argon2, so every choice uses two code bases.

## 3. Measured scores and totals

Weights of the criteria document (QK1). Changes from the research scores are marked with the step that gave the evidence. `U` is no evidence.

| Criterion (weight) | K-A RustCrypto | K-B libsodium | K-C aws-lc-rs + argon2 |
|---|---|---|---|
| C1 Audit (14) | 2 (unchanged: 2020 audit of the two AEAD crates only) | 2 (unchanged) | U (unchanged) |
| C2 Maintenance (8) | 3 | 3 | 2 |
| C3 Platforms (12) | 2 (S1: three built; Apple by documentation) | **1** (S1: Android build failed through the product's build path) | 3 (S1: three built; Apple documented, RS-830, RS-831) |
| C4 FFI fit (14) | 3 (S1: no non-Rust build step) | 1 (S1: C library; precompiled on MSVC, `./configure` elsewhere) | 2 (S1: compiles C and C++) |
| C5 Misuse resistance (12) | 2 | **1** (S8: raw bindings only) | 3 (S8) |
| C6 Licence (6) | 3 (dalek BSD-3-Clause allowed, RS-862, RS-863) | 3 | 2 (bundled code under the OpenSSL licence) |
| C7 Binary size (4) | **3** (S6) | **3** (S6, desktop) | **2** (S6) |
| C8 Constant time (12 + 2 = 14) | 2 (documented design with limits, RS-809; S7 no indication) | 2 (S7 no indication) | **2** (S7 no indication; research 1) |
| C9 Algorithms, six items (16) | 3 (S2, S3: all six) | 3 (S2, S3: all six; Argon2id restricted) | 3 (S2, S3: six with the companion; no XChaCha20) |
| **Evidence-only total** | **82.7** | **65.3** | **70.7** |
| **Neutral total** (`U` = 1.5) | 82.7 | 65.3 | 77.7 |
| **Equal weights** (`U` = 0) | 85.2 | 70.4 | 70.4 |

K-A leads under all three totals. K-B fails gate G-4 as things stand; scored anyway for comparison.

## 4. Recommendation

1. **Select K-A, the RustCrypto crates with the dalek crates, for data at rest and key handling (K1)**: AES-256-GCM and XChaCha20-Poly1305 (`aes-gcm`, `chacha20poly1305`), Argon2id (`argon2`), HKDF (`hkdf`), Ed25519 (`ed25519-dalek`), X25519 (`x25519-dalek`). It is pure Rust, the smallest, built for all three platforms that can be built here, passed every known-answer test including the full RFC 9106 Argon2id vector, and showed no timing indication.
2. **Keep aws-lc-rs as the rustls provider for TLS 1.3** (QK3: two libraries). Moving TLS to RustCrypto would need a rustls provider that has no stable release (ADR-026 B.3.2), so it is not proposed. `pme_identity` keeps rcgen with aws-lc-rs for certificates; Ed25519 identity keys stay PKCS#8, so a later change of the certificate signer changes no stored data.
3. **The chunked format is the Ecosystem's STREAM construction** (QK7), specified independently of any library, on a per-object key. The AEAD and nonce layout (AES-256-GCM with a 7-byte prefix, or XChaCha20-Poly1305 with a 19-byte prefix) is a question for the K1 proposal (ADR-026 Q6, A-K01).
4. ADR-026 is then set `Accepted` with this selection.

### What the selection does not settle

| Open item | When |
|---|---|
| Runs on Android: the spike tests and the Argon2id timing on the phone (QK6); Argon2id cost parameters wait for them | **Done 2026-12-10**, section 7. The cost parameters are set with Vault |
| iOS and macOS are not built or run | When those platforms are in scope |
| An independent audit of `argon2`, `hkdf` and the dalek crates; the 2020 audit covers only the two AEAD crates (UC-801, UC-802) | ADR-026 Q7, before Phase 03 |
| Constant-time behaviour on processors without constant-time multiplication (RS-809); the timing check ran on one desktop processor | Android run done (section 7, no leak seen on one phone); a review of the target devices remains |
| Argon2id lanes: the spike built `argon2` without its parallel feature | K1 proposal |

## 5. Question for the Reviewer

| # | Question | Agent recommendation |
|---|---|---|
| QS1 | Select K-A (RustCrypto with the dalek crates) for K1, keep aws-lc-rs as the TLS provider, and set ADR-026 `Accepted`? Alternatives: K-C (aws-lc-rs for data at rest too, with RustCrypto argon2), or wait for the Android run before selecting | Select K-A now; the Android run gates the Argon2id parameters, not the library |
| QS2 | The chunked format is the Ecosystem's STREAM construction, not libsodium's secretstream? | Yes |

## 6. Reviewer decisions (2026-12-08)

| # | Decision |
|---|---|
| QS1 | K-A (RustCrypto with the dalek crates) is selected for K1; aws-lc-rs stays the TLS provider; ADR-026 is `Accepted` |
| QS2 | The chunked format is the Ecosystem's STREAM construction, not libsodium's secretstream |

## 7. Android run (2026-12-10)

Phone: Samsung SM-N975F (Galaxy Note10+), Exynos 9825, Android 12 (API 31), 11 GiB RAM, over wireless debugging. K-A and K-C were cross-compiled from Windows with NDK 28.2 (`--features rustcrypto,awslc`; K-B does not build for Android from Windows, section 2). Raw output: [`spikes/crypto/results-android.txt`](../../spikes/crypto/results-android.txt).

| Step | K-A RustCrypto (selected) | K-C aws-lc-rs | Desktop K-A, for comparison |
|---|---|---|---|
| Spike tests (S1) | 3 of 3 pass | built with K-A in one binary | 3 of 3 |
| Known-answer tests (S2) | all pass; Argon2id output equal to the desktop value | all pass except XChaCha20 (not offered) | all pass |
| STREAM attacks (S3) | pass on AES-256-GCM, ChaCha20 and XChaCha20 | pass on AES-256-GCM and ChaCha20 | pass |
| Argon2id 64 MiB, 3 passes | 268 ms (1 lane), 267 ms (4 lanes) | 269 ms, 266 ms | 85 ms |
| Argon2id 256 MiB, 3 passes | 1,191 ms (1 lane), 1,163 ms (4 lanes) | 1,150 ms, 1,152 ms | 379 ms |
| XChaCha20-Poly1305 seal, 1 GiB (the PMEOBJ1 cipher) | 280 MiB/s | not offered | 1,142 MiB/s |
| AES-256-GCM / ChaCha20-Poly1305 seal | 536 / 279 MiB/s | 398 / 282 MiB/s | 1,875 / 1,164 MiB/s |
| Ed25519 sign, verify; X25519 per second | 14,360, 8,720; 9,785 | 24,359, 9,298; 13,985 | 38,505, 30,381; 30,694 |
| Timing check (S7), largest |t| | 1.09 | 1.61 | |

The product's `pme_keys` tests (7) also pass on the phone. Reading: the phone is about 3 times slower than the desktop for Argon2id and about 4 times for XChaCha20. At 280 MiB/s, encrypting a 4 GiB video takes about 15 seconds of CPU time. Argon2id at 256 MiB and 3 passes takes about 1.2 s on this phone, inside the usual target of about 1 s for an unlock; the parameters are chosen when Vault is designed, from these numbers and an older phone if one is available. 4 lanes give no gain, as on the desktop (the parallel feature is off). The timing check saw no leak on this processor (all |t| below 4.5); it is one run on one phone, not a proof.
