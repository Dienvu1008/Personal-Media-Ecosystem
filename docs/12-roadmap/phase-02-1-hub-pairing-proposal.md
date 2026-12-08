# Increment 02.1: Hub and pairing, design and dependency proposal

| Field | Value |
|---|---|
| Title | Increment 02.1: Hub and pairing, design and dependency proposal |
| Status | Approved. The Reviewer answered Q1 to Q5 on 2026-12-07 (section 6); 02.1 implementation started |
| Version | 0.2.0 |
| Last updated | 2026-12-07 |
| Linked requirements | [R15](../../.kiro/specs/personal-media-ecosystem/requirements.md) (15.2, 15.11), [R29](../../.kiro/specs/personal-media-ecosystem/requirements.md) (29.1), [R19](../../.kiro/specs/personal-media-ecosystem/requirements.md) (19.6, 19.11) |
| Basis | [phase-02-entry-plan.md](./phase-02-entry-plan.md) increment 02.1 (02-A1, 02-A6); [device-identity.md](../08-security/device-identity.md) sections 3 to 7; [node-trust.md](../08-security/node-trust.md) section 8.1; [ADR-012](../11-decisions/ADR-012.md) and [ADR-026](../11-decisions/ADR-026.md) (both `Proposed`) |

## 1. What 02.1 must deliver

A Hub process on Linux; Device identity (a key pair KI per Device, its fingerprint, a self-signed certificate); pairing with a one-time token valid 15 minutes and fingerprint confirmation on both screens; mutual TLS 1.3 where each side trusts the other **only** through a pinned fingerprint (no certificate authority); the registry checked at every session and every request; revocation that refuses an offline Device on reconnect with the reason code "revoked" and invalidates its earlier sessions.

Acceptance in this increment: **02-A1** (an unpaired Device asking for the manifest, a media object and an ingest is refused three times, with three audit entries) and **02-A6** (a Device revoked while offline is refused on reconnect, and its earlier sessions are invalid). The manifest, object and ingest endpoints exist in 02.1 only as authenticated stubs; their content comes in 02.2.

These rules are already fixed by device-identity.md and node-trust.md. What is open is how to build them, and with which libraries.

## 2. Design decisions proposed

| # | Decision | Reason |
|---|---|---|
| N1 | **Three new crates.** `pme_identity` (key generation, fingerprint, certificate, key storage; no network); `pme_hub` (registry, pairing, session checks, the server; library plus a `pme_hub` binary); `pme_link` (the Device side: pair, connect, call). No network code enters `pme_catalog`, `pme_storage`, `pme_import` or `pme_browse` | Keeps the network out of the Domain_Core (ER-08); one place per concern |
| N2 | **Registry in the Hub's Catalog**, schema 1.3 (additive): `device` (id, name, KI fingerprint and public key, roles, state Active or Revoked, created and revoked times), `pairing_token` (stored as a hash, role set, expiry, used flag), `revocation_list_version`. Every pairing, refusal and revocation is an audit event in the existing hash chain. Revoked entries are never deleted | device-identity sections 3.2, 6.3, 9; the audit chain already exists |
| N3 | **Fingerprint** = SHA-256 of the certificate's SubjectPublicKeyInfo, shown as 8 groups of 4 hex digits and compared in full by the code. `sha2` is already a dependency | device-identity section 3.1 ("short grouped string") |
| N4 | **Key type Ed25519** for KI, stored as PKCS#8 (a standard format, not tied to any library) | key management section 3.2; a later library change does not change the stored key |
| N5 | **Pinning in the TLS handshake**: both sides use a custom certificate verifier that accepts exactly the expected fingerprint (the Device: the Hub fingerprint received out of band; the Hub: any fingerprint during pairing only, then only Active registry entries). TLS 1.3 only, no fallback, no session resumption across a revocation | node-trust 8.1 items 1, 2, 4, 6 |
| N6 | **Access tokens**: 32 random bytes per session, held only in Hub memory, bound to Device id, fingerprint and session id, valid 15 minutes, refused once the Device is Revoked. A Hub restart ends all sessions | device-identity section 5; A-N08 |
| N7 | **Hub address** typed by the user as `host:port` (or read from the pairing code); no discovery in 02.1 | INV-004: no Device joins by discovery alone; discovery is a later convenience |
| N8 | **Hub runs on Linux** as a user process (a systemd user unit is documented, not installed by the code). The Device side runs on Windows and Linux in 02.1 and on Android in 02.4. The Hub also builds on Windows for tests | E1 |
| N9 | **UI**: a "Pair with a Hub" screen (address, code, both fingerprints to compare, confirm); the Hub's pairing initiation and its fingerprint confirmation are a command-line tool in 02.1 (`pme_hub pair start`, `pme_hub pair confirm`, `pme_hub revoke`) | A Hub UI is not in scope; device-identity 3.3 lets an authorized actor at the Hub initiate |

## 3. Dependencies proposed (rule E8)

Figures read from crates.io on 2026-12-07 (latest stable version, last release, licence). None is added before approval. Versions are pinned through `Cargo.lock`; `cargo audit` is not yet in CI (gap recorded in Phase 01) and is proposed in N-CI below.

| # | Need | Proposed | Alternatives | Why the proposal |
|---|---|---|---|---|
| D1 | TLS 1.3 | **rustls** 0.23.x (Apache-2.0 OR ISC OR MIT) with **tokio-rustls** 0.26.x (MIT OR Apache-2.0) | native-tls (system OpenSSL or SChannel: per-platform behaviour, harder fingerprint pinning, no TLS 1.3 control on every platform); OpenSSL bindings (a C dependency to build on five platforms) | Pure Rust, TLS 1.3 only can be enforced, custom verifiers are a supported API, same code on Windows, Linux and Android |
| D2 | Crypto provider under rustls, and for certificate signing | **Provisional: aws-lc-rs** 1.19.x (ISC AND (Apache-2.0 OR ISC)), the rustls default. **Bound to ADR-026**: chosen behind rustls's `CryptoProvider` interface, so a switch is one line plus a rebuild | ring 0.17.14 (Apache-2.0 AND ISC; last release March 2025, and ADR-026 records a maintenance hiatus in 2025, RS-823); RustCrypto provider for rustls (not yet a stable release, Unverified) | It is the maintained default of rustls. **ADR-026 is not decided by this**: see section 4, question Q2 |
| D3 | Async runtime | **tokio** 1.54.x (MIT) | smol 2.0.x (Apache-2.0 OR MIT, smaller, but hyper and tokio-rustls expect tokio); plain threads with blocking rustls (no runtime, but one thread per connection and no timers) | rustls, hyper and the Android story all assume tokio; it is the most used runtime |
| D4 | Protocol over TLS | **HTTP via hyper** 1.13.x (MIT) with hyper-util 0.1.x, **no web framework** | an own length-prefixed message protocol over TLS (fewest dependencies, but framing, errors and resumable ranges are written by hand); gRPC with tonic 0.14.x and protobuf (code generation, larger); QUIC with quinn 0.11.x (good for mobile networks later, more moving parts) | Standard and inspectable; byte ranges for the resumable transfer of 02.2 come for free; no framework (ER-03) |
| D5 | Message encoding | **serde** 1.0.x and **serde_json** 1.0.x (MIT OR Apache-2.0); every message carries a protocol version | CBOR (ciborium, smaller on the wire); protobuf (with D4 gRPC) | Readable in audits and logs; size does not matter for control messages; bulk bytes go raw in 02.2 |
| D6 | Self-signed certificates | **rcgen** 0.14.x (MIT OR Apache-2.0), built on the same crypto provider | writing the X.509 DER by hand (error-prone, against ER-22) | Standard certificates with the KI key |
| D7 | Secure randomness (tokens, session ids) | **getrandom** 0.4.x (MIT OR Apache-2.0), the operating system source | the crypto provider's random source (couples token generation to D2) | ADR-026 constraint: randomness behind an infrastructure interface; smallest dependency |
| D8 | Storage of the KI private key | **No new crate in 02.1.** Windows: DPAPI (user-bound encryption, through the `windows-sys` already used). Linux: a file of mode 0600 in the user's data folder | keyring 4.2.x (MIT OR Apache-2.0): Windows Credential Manager, macOS Keychain, Linux Secret Service. Secret Service needs a running desktop keyring, which a headless Linux Hub usually lacks | DPAPI is the Windows platform store. On Linux it is weaker than a secret store; this is disclosed (device-identity 3.1 asks for the platform store "where available") and revisited with K1 in 02.3 |
| N-CI | Dependency checks | **cargo-deny** (licences and advisories) in CI, pinned version, run on every PR | cargo-audit (advisories only) | Several new dependencies arrive in 02.1; licence and advisory checks should start with them |

Expected size: tokio, hyper, rustls and aws-lc-rs bring in roughly 60 to 90 crates (estimate, Unverified until built). aws-lc-rs builds C code; on this machine cmake and a C compiler exist on Windows and Linux; the Android NDK build is checked in 02.4 (Unverified).

## 4. Questions for the Reviewer

| # | Question | Agent recommendation |
|---|---|---|
| Q1 | Approve dependencies D1, D3 to D7, and the dependency check N-CI? | Yes |
| Q2 | **ADR-026 and TLS.** ADR-026 says the crypto library is chosen only after its spike, with criteria and weights that the Reviewer confirms first, and before K1. 02.1 needs TLS now. Options: (a) use aws-lc-rs provisionally for TLS and certificates in 02.1 behind the provider interface, and run the ADR-026 spike before 02.3 (K1), which then confirms or replaces it; (b) run the ADR-026 spike first, then start 02.1 with its result; (c) use ring provisionally instead | (a): the TLS provider can be swapped without changing stored data (the key is PKCS#8, certificates are regenerated), so 02.1 does not commit ADR-026. Before 02.3 the Reviewer confirms the ADR-026 weights and the spike runs |
| Q3 | Key storage on Linux: a 0600 file in 02.1 (D8), with Secret Service optional later? | Yes, disclosed as a limitation |
| Q4 | **ADR-012** is `Proposed` and leaves the wire format open. Choosing HTTP with JSON control messages (D4, D5) fixes it in practice. Record this as a provisional ADR-012 decision now, confirmed at the end of 02.2 when sync runs on it? | Yes |
| Q5 | The Hub's admin actions (start pairing, confirm, revoke) as a command-line tool in 02.1, a UI later? | Yes |

## 5. Plan after approval

1. Decisions and approvals recorded; ADR-012 and ADR-026 notes added.
2. `pme_identity` with key, fingerprint, certificate and storage tests (both platforms).
3. Schema 1.3 registry, with migration and refusal tests.
4. `pme_hub` and `pme_link`: pinned mutual TLS, pairing ceremony, session tokens, revocation; tests with a Hub and Devices in one process, plus a Hub binary on Linux and a Device on Windows over the network.
5. 02-A1 and 02-A6 as automated tests, with weakening checks (for example: accept any certificate; skip the registry check on a request; keep a token valid after revocation).
6. App: "Pair with a Hub" screen.
7. Report and gate.
## 6. Reviewer decisions (2026-12-07)
| # | Decision |
|---|---|
| Q1 | D1, D3 to D7 and N-CI approved. Two crates of the rustls project are named directly: `rustls-webpki`, to read the public key of a peer certificate for the fingerprint, and `rustls-pki-types`, the certificate and key types it takes. Both are already dependencies of rustls (same versions), so the dependency tree does not grow. `http-body-util` is not used |
| Q2 | Option (a). aws-lc-rs is the provisional provider for TLS and certificate signing in 02.1, selected in one place behind rustls's `CryptoProvider`. ADR-026 stays `Proposed`; before 02.3 the Reviewer confirms its criteria and weights and the spike runs, and its result confirms or replaces this provider. Note added to ADR-026 section 8 |
| Q3 | D8 approved: DPAPI on Windows, a file of mode 0600 on Linux, Secret Service optional later. Disclosed as a limitation |
| Q4 | HTTP/1.1 over TLS 1.3 with JSON control messages is recorded as a provisional ADR-012 transport decision, confirmed or revised at the end of 02.2. ADR-012 stays `Proposed`. Note added to ADR-012 section 8 |
| Q5 | The Hub's administration (start pairing, list, confirm, reject, revoke) is a command-line tool in 02.1; a UI comes later |
