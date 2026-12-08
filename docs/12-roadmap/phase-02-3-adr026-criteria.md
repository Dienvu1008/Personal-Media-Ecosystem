# Increment 02.3 start: ADR-026 criteria, weights and spike plan

| Field | Value |
|---|---|
| Title | Increment 02.3 start: ADR-026 criteria, weights and spike plan |
| Status | Approved. The Reviewer accepted QK1 to QK8 on 2026-12-08 (section 9); the spike started |
| Version | 0.2.0 |
| Last updated | 2026-12-08 |
| Linked requirements | [R15](../../.kiro/specs/personal-media-ecosystem/requirements.md) (15.9, 15.10), [R18](../../.kiro/specs/personal-media-ecosystem/requirements.md) (18.1, 18.4, 18.6), [R19](../../.kiro/specs/personal-media-ecosystem/requirements.md) (19.5) |
| Basis | [ADR-026](../11-decisions/ADR-026.md) section 4 steps 1 to 3, sections B.2, B.5 and B.7; Reviewer decision G3 of 02.1 ([hub-pairing-v1.md](./hub-pairing-v1.md) section 11); [key-management.md](../08-security/key-management.md) section 3.2; [phase-02-entry-plan.md](./phase-02-entry-plan.md) increment 02.3 |

## 1. Why this comes first

ADR-026 selects no cryptographic library. It names three steps before K1 work: the Reviewer confirms or changes the criteria and weights (step 1), a spike builds the same test set for each candidate the Reviewer carries forward (step 2), and the Reviewer selects (step 3). G3 of 02.1 places steps 1 and 2 at the start of 02.3. This document prepares step 1 and plans step 2. The criteria and weights of ADR-026 section B.2 are Assumption A-ADR26-01 until the Reviewer confirms them.

## 2. What changed since the research of 2026-11-30

| Change | Effect on the criteria |
|---|---|
| ADR-001 and ADR-002 are Accepted: Flutter UI, Rust core, flutter_rust_bridge | FFI fit (C4) is now a concrete question: a crate inside the Rust core, built by the app build on each platform |
| TLS 1.3 already runs on rustls with a replaceable provider (02.1, provisional aws-lc-rs) | TLS no longer has to come from the data-at-rest library. Using two libraries (A-ADR26-02) is what the product already does |
| Building aws-lc-sys in 02.1 needed a C compiler and CMake, and on Windows shipped assembly objects instead of NASM | A non-Rust build step is a real cost on every platform and toolchain, the Android NDK included (still Unverified, HL-10) |
| Platforms that can be built and run here: Windows x86_64, Linux x86_64 (WSL and CI), Android arm64 by cross-compiling with the installed NDK; the phone is not connected yet (E4). No macOS or iOS machine | The spike can measure three of the five platforms. iOS and macOS stay scored from documentation |
| Crate registry data read on 2026-12-08 (RS-859 to RS-865): the RustCrypto crates and the dalek crates have releases between 2026-03-30 and 2026-08-27; the dalek crates are BSD-3-Clause; `libsodium-sys-stable` 1.24.6 (MIT OR Apache-2.0) was released 2026-11-12 | C2 evidence for RustCrypto improves. The licence rubric (C6) must name BSD-3-Clause, which `deny.toml` already allows |

## 3. Criteria and weights: current and proposed

Each criterion is still scored 0 to 3 with the rubric of ADR-026 section B.2, except where the last column says otherwise. Weights sum to 100.

| ID | Criterion | Current weight | Proposed weight | Proposed rubric change and reason |
|---|---|---|---|---|
| C1 | Audit status | 14 | 14 | None |
| C2 | Maintenance and release activity | 10 | 8 | None to the rubric. Most candidates now have dated releases, so the criterion separates them less |
| C3 | Platform coverage (Android, iOS, Windows, macOS, Linux) | 12 | 12 | After the spike, "documented" for Windows, Linux and Android is replaced by "built and tested in the spike" |
| C4 | FFI fit with the Rust core and the Flutter build | 10 | 14 | None to the rubric. Raised because every non-Rust build step must work on MSVC, GCC and the Android NDK through the app build (lesson of 02.1) |
| C5 | Misuse resistance | 10 | 12 | None to the rubric. Raised because K1 creates a key per object and needs a strict nonce rule (ADR-026 section 7.1) |
| C6 | Licence | 6 | 6 | Score 3 also for BSD-2-Clause, BSD-3-Clause and Zlib, the permissive licences `deny.toml` allows |
| C7 | Binary size | 4 | 4 | After the spike, scored on the measured size added to a release build |
| C8 | Constant-time guarantees | 12 | 14 | After the spike, the timing check of section 6 counts as test evidence. Raised because Devices run other software on the same processor (UC-815) |
| C9 | Algorithm coverage | 22 | 16 | Item (g) TLS 1.3 is removed: TLS stays with rustls, whose provider is chosen separately. Six items remain, (a) to (f). Score 3: all six; 2: four or five; 1: two or three; 0: none or one. Item (b), the chunked streaming AEAD, counts when the library has one or when the standard construction of section 6 can be built on its AEAD |
| | **Sum** | 100 | 100 | |

### 3.1 Gates before scoring (proposed)

A candidate that fails a gate is not scored.

| Gate | Condition |
|---|---|
| G-1 | Permissive licence for the library and its bundled code (C6 score 3) |
| G-2 | Not documented as unmaintained |
| G-3 | Provides AES-256-GCM or XChaCha20-Poly1305, HKDF, Ed25519 and X25519 itself; Argon2id itself or from one named companion crate |
| G-4 | Builds from the Rust core for Windows x86_64, Linux x86_64 and Android arm64 in the spike |

### 3.2 Totals

Three totals, as in ADR-026: evidence-only (`U` counts 0), neutral (`U` counts 1.5), and a sensitivity check. The proposed sensitivity check is equal weights (each criterion one ninth), replacing the C4 and C9 swap, which no longer means much once C9 has no TLS item.

### 3.3 The research scores under the proposed weights

For comparison only: the scores of ADR-026 section B.5, with C9 recounted without item (g), and one cell updated from RS-859 to RS-865 (RustCrypto C2 from 2 to 3: releases within 12 months). The spike replaces these scores.

| Criterion (proposed weight) | libsodium | RustCrypto | ring | aws-lc-rs | OpenSSL | BoringSSL |
|---|---|---|---|---|---|---|
| C1 Audit (14) | 2 | 2 | U | U | 1 | U |
| C2 Maintenance (8) | 3 | 3 | 1 | 2 | 3 | 1 |
| C3 Platforms (12) | 3 | 2 | 1 | 3 | 1 | 1 |
| C4 FFI fit (14) | 1 | 3 | 2 | 2 | 1 | 1 |
| C5 Misuse resistance (12) | 2 | 2 | 3 | 3 | 1 | 2 |
| C6 Licence (6) | 3 | 3 | U | 2 | 3 | U |
| C7 Binary size (4) | U | U | U | U | U | U |
| C8 Constant time (14) | 2 | 2 | 1 | 1 | 1 | U |
| C9 Algorithms, six items (16) | 3 (6) | 2 (5) | 2 (4) | 2 (4) | 2 (5) | 2 (4) |
| **Evidence-only total** | **73.3** | **73.3** | **43.3** | **58.0** | **46.7** | **30.0** |
| **Neutral total** | 75.3 | 75.3 | 55.3 | 67.0 | 48.7 | 49.0 |

libsodium and RustCrypto tie under the proposed weights. The research already said their order changes with the weights; the spike evidence on C1, C3, C4, C7 and C8 is what separates them.

## 4. Candidates proposed for the spike

| # | Candidate | Crates | Why carried |
|---|---|---|---|
| K-A | RustCrypto with the dalek crates | `aes-gcm` 0.11.1, `chacha20poly1305` 0.11.0, `argon2` 0.6.0, `hkdf` 0.13.0, `ed25519-dalek` 3.0.0, `x25519-dalek` 3.0.0 | Top total; pure Rust (no build step); audit only for the two AEAD crates (2020) |
| K-B | libsodium through `libsodium-sys-stable` 1.24.6 | one crate that builds or links libsodium 1.0.x | Top total; one C library with every algorithm and a streaming construction; the Rust binding and its five-platform build are Unverified (UC-809) |
| K-C | aws-lc-rs with `argon2` from RustCrypto | `aws-lc-rs` 1.19.0 (already in the product for TLS), `argon2` 0.6.0 | Would make one provider serve TLS and data at rest; no Argon2id of its own (UC-805) |

Not carried: ring (no Argon2id; the 2025 maintenance gap, RS-823; lowest maintenance score), OpenSSL (C library, low misuse resistance, three of five platforms documented), BoringSSL (no API stability guarantee, RS-845).

## 5. Spike plan

The spike lives in `spikes/crypto`, like the earlier spikes. Its code is never used for user data (ADR-026 section 4). Each candidate implements the same small interface: AEAD seal and open, the chunked construction, Argon2id, HKDF, Ed25519 sign and verify, X25519.

| Step | What is measured | Criterion |
|---|---|---|
| S1 | Build and test on Windows x86_64 (MSVC), Linux x86_64 (GCC, WSL and CI), Android arm64 (cross-compiled with NDK 28.2; run on the phone when it is connected, E4) | C3, C4, G-4 |
| S2 | Known-answer tests: RFC 8439 (ChaCha20-Poly1305), NIST GCM vectors (AES-256-GCM), RFC 5869 (HKDF-SHA256), RFC 8032 (Ed25519), RFC 7748 (X25519), RFC 9106 (Argon2id) | C9, G-3 |
| S3 | Chunked AEAD: the standard construction (STREAM: a per-object nonce prefix, a chunk counter and a last-chunk flag in the nonce; truncation, removal, reordering, duplication and modification must each fail to open), built on each candidate's AEAD; for K-B also libsodium's secretstream | C5, C9 (b) |
| S4 | Argon2id time and memory at 64 MiB with 3 passes and at 256 MiB with 3 passes (RFC 9106, RS-858) on Windows and Linux now; on the phone later | Input to key management A-K02, not scored |
| S5 | AEAD throughput on a 1 GiB file, single thread | Reported, not scored |
| S6 | Size added to a release build of a test library, per platform | C7 |
| S7 | Timing check: a Welch t-test over many runs of tag verification and of Ed25519 verification, with fixed and random inputs, own code, no dependency | C8 |
| S8 | API review: nonce types, key types, zeroing of key memory, error handling on a failed open | C5 |
| S9 | Coexistence: the candidate and rustls with aws-lc-rs in one binary (K-C: the same provider) | Reported |

The result is a spike report with the measured scores, the three totals and a recommendation. The Reviewer then selects (ADR-026 step 3), and only then does K1 work start.

## 6. Dependencies for the spike (rule E8)

The crates of section 4 are spike dependencies only; none enters the product before the selection. Versions, release dates and licences from RS-859 to RS-865 and the product lockfile. The Android target needs `rustup target add aarch64-linux-android` (a toolchain component, not a dependency).

## 7. Questions for the Reviewer

| # | Question | Agent recommendation |
|---|---|---|
| QK1 | Confirm the proposed weights of section 3 (or keep the weights of ADR-026 B.2)? | Proposed weights |
| QK2 | Confirm the gates G-1 to G-4? | Yes |
| QK3 | Remove TLS from C9 and treat two libraries (data at rest, and the TLS provider) as acceptable, which settles A-ADR26-02? | Yes; it is what the product already does |
| QK4 | Carry K-A, K-B and K-C into the spike? | Yes |
| QK5 | Approve the spike crates of section 4 (spike only, not product)? | Yes |
| QK6 | Android: build and unit-test by cross-compiling now; run times and the Argon2id measurement on the phone when it is connected. The library choice can be made before that; the Argon2id cost parameters wait for the phone measurement | Yes |
| QK7 | The chunked format: measure both the standard STREAM construction and libsodium's secretstream, and decide the Ecosystem format after the spike (ADR-026 Q4)? | Yes; agent preference: the standard construction, so the format does not depend on one library |
| QK8 | FIPS validation is not a requirement (A-ADR26-04 confirmed)? | Yes |

## 8. Plan after approval

1. Decisions recorded; ADR-026 notes (A-ADR26-01 and A-ADR26-02 resolved or changed).
2. Spike S1 to S9 for each candidate on Windows and Linux, Android build.
3. Spike report with measured scores and a recommendation; the Reviewer selects.
4. 02.3 proposal: K1, Interim_Backup with MinIO object lock (E6), Protection_Receipt, with its own questions.

## 9. Reviewer decisions (2026-12-08)

The Reviewer accepted every recommendation of section 7: the proposed weights of section 3 (QK1), the gates G-1 to G-4 (QK2), TLS removed from C9 and two libraries acceptable (QK3), candidates K-A, K-B and K-C (QK4), the spike crates of section 4 for the spike only (QK5), Android cross-compiled now and measured on the phone later, with the Argon2id cost parameters waiting for that measurement (QK6), both chunked constructions measured and the format decided after the spike (QK7), and FIPS not a requirement (QK8). ADR-026 records the effect on its Assumptions.
