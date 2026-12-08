# Hub and pairing (Phase 02, increment 02.1)

| Field | Value |
|---|---|
| Title | Hub and pairing (Phase 02, increment 02.1) |
| Status | Approved. Gate 02.1 passed (Reviewer, 2026-12-08, section 11) |
| Version | 0.2.0 |
| Last updated | 2026-12-08 |
| Linked requirements | [R15](../../.kiro/specs/personal-media-ecosystem/requirements.md) (15.2, 15.11), [R29](../../.kiro/specs/personal-media-ecosystem/requirements.md) (29.1), [R19](../../.kiro/specs/personal-media-ecosystem/requirements.md) (19.6, 19.11) |
| Basis | [phase-02-1-hub-pairing-proposal.md](./phase-02-1-hub-pairing-proposal.md) (design N1 to N9, dependencies D1 to D8 and N-CI, Reviewer decisions Q1 to Q5 of 2026-12-07); [device-identity.md](../08-security/device-identity.md) sections 3 to 7; [node-trust.md](../08-security/node-trust.md) section 8.1 |
| Scope | Hub process on Linux, Device side on Windows and Linux, pairing, sessions, revocation. The manifest, object and ingest endpoints are authenticated stubs; their content is increment 02.2 |

## 1. What exists

| Part | Content |
|---|---|
| `core/pme_identity` | Ed25519 key KI generated from the operating system random source; fingerprint = SHA-256 of the SubjectPublicKeyInfo; self-signed certificate rebuilt from the key at every load; key file stored once and never overwritten. Windows: DPAPI for the current user. Unix: mode 0600, and a key file others can read is refused |
| Catalog schema 1.3 | [`0004_schema_1_3.sql`](../../core/pme_catalog/migrations/0004_schema_1_3.sql): `pairing_token` (secret stored only as SHA-256), `device` (the registry; fingerprint unique for all time), `revocation_list_version`. Triggers refuse deletion, edits of identity fields, any change to a Revoked or Rejected entry, and a list version that does not grow. Every change and every refusal is one transaction together with its audit event in the existing hash chain |
| `core/pme_link` | Wire messages (`protocol`), pairing code (`code`), pinned TLS 1.3 for both sides with the one place the crypto provider is chosen (`tls`), the Device client (`client`) and the Device's own state (`device`). Example `device` for manual runs |
| `core/pme_hub` | The Hub: connection admission, per-request checks, pairing, sessions, revocation (`hub`); TLS server (`server`); local administration interface (`admin`); clock. Binary `pme_hub` |
| App | "Hub" tab and a "Pair with a Hub" button on the start screen: address, pairing code, device name; both fingerprints during confirmation; "Check the connection" when paired. Binding calls in `app/rust/src/hub.rs` |
| CI | Job `dependency-check`: cargo-deny 0.22.3 (pinned release, SHA-256 checked) over the core workspace and the app binding, rules in [`deny.toml`](../../deny.toml). The existing core and app jobs build and test the new crates on Windows and Linux |

## 2. Decisions taken while building (within the approved design)

| # | Decision | Reason |
|---|---|---|
| HP1 | **Registry decision right after the handshake.** TLS requires a client certificate and a valid handshake signature (proof that the peer holds the key). Right after the handshake the Hub looks the fingerprint up. A key in the registry, in any state, gets a channel so that it can be told its state. An unknown key gets a channel only while a pairing token is open, and then only pairing is served to it; every other request is refused and audited. With no token open, an unknown key's connection is closed before any request is read | A TLS alert cannot carry the reason code "revoked" (device-identity 6.5), and the audit entry needs the peer address and the presented fingerprint, which the verifier inside the handshake does not have |
| HP2 | **Pairing code**: version byte, token id (8 bytes), secret (16 bytes, 128 bits), the full Hub fingerprint (32 bytes) and a 3-byte typing check, in RFC 4648 base32: 96 characters in 24 groups of 4. Separators, spaces and case are ignored | The Device pins the Hub before it sends anything (ceremony step 4); the user carries one string. The typing check only catches mistakes; the secret and the pin are the controls |
| HP3 | **A new key for every pairing attempt.** The Device writes its key only after the Hub accepted the token. A Rejected or abandoned attempt deletes it | Principle 6: a key that was ever Rejected or Revoked is never offered again; the registry also refuses a known fingerprint |
| HP4 | **Confirmation by polling.** The Device asks `POST /v1/pair/status` every 2 seconds. When the user has confirmed at the Hub, the answer carries the first session (step 10). Past the token's expiry the entry becomes Rejected | No connection is held open for 15 minutes |
| HP5 | **Lifetimes**: pairing token 15 minutes (A-L01); access token 15 minutes (proposal N6, shorter than the A-N08 starting point of 1 hour); credential validity 30 days (A-I03), renewed and audited at every session start | As approved; the Hub renews an expired credential of an Active entry (device-identity 5, row 3) |
| HP6 | **Administration interface**: a Unix socket `admin.sock` of mode 0600 inside the Hub data folder, which must be mode 0700; the Hub refuses to start otherwise. The actor recorded in the audit log is `local-admin:uid=<n>` from the socket's peer credentials. On Windows the `pme_hub` binary has no administration interface | Reviewer decision Q5; the Hub runs on Linux (E1). This is the Hub's local administration credential of A-I05 for 02.1: being the Hub's owner account on the Hub host |
| HP7 | **Revocation**: the registry commit first, then every access token of the Device is voided, then its open connections are closed. Independently, every request reads the registry again | device-identity 6.2: refusal does not depend on reaching the Device; a token from before the revocation fails the registry check |
| HP8 | **Audit of refusals**: `access.refused` with the presented fingerprint (or `none`), peer address, request and reason; pairing refusals as `pairing.refused` with the precise reason. The Device receives only coarse reason codes; only `revoked` describes the registry entry | device-identity 5 and 6.5 |
| HP9 | **Rate limit**: 10 pairing presentations per source address per minute, in memory | A-I02 asks for a per-source limit; the value is an Assumption |
| HP10 | **TLS settings**: TLS 1.3 only (the rustls `tls12` feature is not compiled in), no session tickets, no resumption, no early data | node-trust 8.1 items 4 and 6: no downgrade, and no resumed session skips a revocation check |
| HP11 | **A Device told "revoked"** deletes its key and Hub pin. Media on the Device are not touched | device-identity 6.5: a convenience for a legitimate Device, not a security control |
| HP12 | **Device state folder of the app**: `%LOCALAPPDATA%\PersonalMedia\device` on Windows, `$XDG_DATA_HOME/personal-media/device` or `~/.local/share/personal-media/device` elsewhere. It belongs to the installation, not to a library | No new dependency (no path_provider) |
| HP13 | **Provider**: `pme_link::tls::provider()` returns the aws-lc-rs provider and is the only provider choice for TLS. Certificate signing uses rcgen with the same aws-lc-rs. On Windows x86_64 aws-lc-sys uses its shipped assembly objects (`prebuilt-nasm`, the rustls default) instead of requiring NASM | ADR-026 note (Q2): the stored key is PKCS#8, so a provider change changes no stored data |

## 3. Wire protocol (provisional ADR-012 transport, Q4)

HTTP/1.1 over the pinned TLS 1.3 channel. Every JSON body carries `"protocol": 1`; another value is refused with `protocol-version`. Bodies are limited to 64 KiB.

| Request | Who | Answer |
|---|---|---|
| `POST /v1/pair` `{token_id, secret, name, key_protection}` | Unknown key during a pairing window | 202 `{device_id, state: Enrolling, confirm_by}`; 403 `pairing-token-refused`; 429 `rate-limited` |
| `POST /v1/pair/status` | The key that presented the token | `Enrolling`, `Rejected`, or `Active` with the first session; 403 `revoked` |
| `POST /v1/session` | Active key | 200 `{session_id, access_token, expires_at, credential_expires_at, revocation_list_version}`; 403 `revoked` or `refused` |
| `GET /v1/manifest`, `GET /v1/objects/<hash>`, `POST /v1/ingest` | Active key with its own unexpired token (`Authorization: Bearer`) | 501 `{status: not_implemented, increment: 02.2}` after every check passed; 401 or 403 with a reason otherwise |

## 4. Acceptance criteria

| Criterion | Test | Result |
|---|---|---|
| **02-A1** An unpaired Device asking for the manifest, a media object and an ingest is refused three times, with three audit entries | `a01_unpaired_device_is_refused_three_times_with_three_audit_entries` (no pairing window: refused before any request is read, `request: connect`) and `a01_unpaired_device_during_a_pairing_window_is_refused_per_request` (pairing window open: each request refused with 403, audit entries name `GET /v1/manifest`, `GET /v1/objects/<hash>`, `POST /v1/ingest`) | Pass on Windows and Linux |
| **02-A6** A Device revoked while offline is refused on reconnect with the reason code "revoked", and its earlier sessions are invalid | `a06_device_revoked_while_offline_is_refused_on_reconnect_and_old_sessions_are_invalid`: the Device takes a session and goes away; the Hub revokes; the old token on a new connection with the Device's key is refused `revoked`; a new session is refused `revoked`; both refusals are audited; a Hub restart does not bring it back; the Device in the user's hands removes its credentials; pairing again makes a new key and the old entry stays Revoked | Pass on Windows and Linux |

## 5. Tests

| Suite | Tests | Content |
|---|---|---|
| `pme_identity` | 8, plus 1 on Unix | Fingerprint covers exactly the SPKI; key round trip; never overwritten; non-Ed25519 refused; DPAPI blob does not hold the key or its scalar (Windows); 0600 and refusal of 0640 (Unix); corrupt file refused |
| `pme_catalog` registry | 9 | Ceremony and audit; DI-01 (single use, 15 minutes, 5 wrong secrets); known key refused, also after revocation; confirmation deadline; terminal states; renewal; refusal audit; schema triggers; upgrade 1.2 to 1.3 |
| `pme_link` | 5 | Base32 vectors; code round trip and shape; every single-character change detected; malformed codes; secret never printed |
| `pme_hub` | 13, plus 1 on Unix | Over real TLS on loopback: full ceremony; a Hub with another key is refused and the token stays unused; mistyped code; 02-A1 (two tests); token binding, absence and expiry; 02-A6; revocation ends an open connection; unconfirmed pairing rejected; wrong secrets and rate limit; protocol version; client without certificate refused by TLS and audited; administration requests; data folder 0755 refused (Unix) |
| App binding | 1 | `pair_check_and_revoke_through_the_app_calls` against an in-process Hub |
| App widgets | 4 new (10 total) | Pairing shows both fingerprints, polls, then shows paired and stops polling; a wrong Hub is reported; a revoked device returns to the form with the reason; the Hub tab exists |

Totals: core workspace 137 tests on Windows and 136 on Linux (WSL Ubuntu 24.04, kernel 6.6). The app integration test passes on Windows; on Linux it runs in CI.

## 6. Weakening checks

Each change below was applied alone, the suite was run, and the file restored. All 17 were caught.

| # | Weakening | Caught by |
|---|---|---|
| M1 | The Device accepts any Hub key | `a_device_refuses_a_hub_with_another_key_and_the_token_stays_unused` |
| M2 | An unknown key is let in without a pairing window | `a01_unpaired_device_is_refused_three_times_with_three_audit_entries` (after it was tightened to require refusal at `connect`) |
| M3 | Requests skip the registry state | `a06_...`, `revocation_ends_an_open_connection` |
| M4 | Revocation keeps the access tokens | `a06_...` |
| M5 | An access token works on another key's connection | `a_paired_device_needs_its_own_unexpired_token_on_every_request` |
| M6 | Access tokens never expire | same |
| M7 | A pairing token can be used twice | `tokens_are_single_use_short_lived_and_voided_after_five_wrong_secrets` |
| M8 | Wrong secrets never void the token | same |
| M9 | Confirmation is accepted after the deadline | `confirmation_after_the_token_expired_rejects_the_entry` |
| M10 | Revocation leaves open connections | `revocation_ends_an_open_connection` |
| M11 | Refusals are not audited | both 02-A1 tests, `a06_...`, token test, no-certificate test |
| M12 | The client certificate is optional in TLS | `a_client_without_a_certificate_is_refused_at_the_handshake_and_audited` (after it was tightened to require the refusal from TLS itself, not from the check after the handshake) |
| M13 | The Windows key file is written without DPAPI | `key_file_round_trip_and_never_overwritten`, `the_key_file_does_not_hold_the_key_in_the_clear_on_windows` |
| M14 | The protocol version is not checked | `another_protocol_version_is_refused` |
| M15 | A revoked key may pair again | `a_key_already_in_the_registry_cannot_pair_again_even_after_revocation` |
| M16 | The Unix key file mode is not checked (Linux) | `unix_key_file_is_owner_only_and_an_open_one_is_refused` |
| M17 | The Hub data folder mode is not checked (Linux) | `the_hub_refuses_a_data_folder_other_users_can_open` |

## 7. Hub on Linux, Device on Windows

Run on 2026-12-08: `pme_hub serve --listen 0.0.0.0:7443` in WSL Ubuntu 24.04 (kernel 6.6.87), the example Device (`cargo run -p pme_link --example device`) on Windows, connected to `127.0.0.1:7443` through WSL's port forwarding. Steps and results:

1. `pme_hub pair start` printed the code and the Hub fingerprint `ce1f 3293 9bd8 a333 ec8c 8b18 32bb 7795`. The data folder was `drwx------`, `admin.sock` `srw-------`, `identity.key` `-rw-------`.
2. The Device paired and showed its fingerprint `f35c 21b3 39bc 2442 227c 080e 2763 0538`; `pme_hub pair list` showed the same fingerprint, key protection `platform-store` (DPAPI).
3. `pme_hub pair confirm` made it Active; the Device received its first session, then started a second one; manifest and ingest answered 501 "02.2".
4. `pme_hub revoke <id> lost`: list version 1. The Device's next check was refused "this device was revoked at the Hub" and its state folder was emptied. `pme_hub devices` shows the entry Revoked, reason lost.

Both ends ran on one physical computer; a second physical machine on a LAN was not tested.

### Running the Hub

```text
pme_hub --dir ~/.local/share/pme-hub serve --listen 0.0.0.0:7443
pme_hub pair start | pair list | pair confirm <id> | pair reject <id> | devices | revoke <id> <reason>
```

A systemd user unit, documented and not installed by the code:

```ini
[Unit]
Description=Personal Media Hub
[Service]
ExecStart=%h/.local/bin/pme_hub --dir %h/.local/share/pme-hub serve --listen 0.0.0.0:7443
Restart=on-failure
[Install]
WantedBy=default.target
```

## 8. Dependencies as built

All approved under Q1 and Q2. Versions from `core/Cargo.lock`.

| Crate | Version | Licence | Use |
|---|---|---|---|
| rustls | 0.23.48 | Apache-2.0 OR ISC OR MIT | TLS 1.3, custom verifiers (D1) |
| tokio-rustls | 0.26.6 | MIT OR Apache-2.0 | TLS on tokio (D1) |
| aws-lc-rs | 1.19.0 (aws-lc-sys 0.47.0) | ISC AND (Apache-2.0 OR ISC); aws-lc-sys adds OpenSSL | Provisional provider (D2, ADR-026 note) |
| tokio | 1.54.1 | MIT | Runtime; features rt, rt-multi-thread (Hub), net, time, sync, io-util, macros (D3) |
| hyper, hyper-util | 1.13.1, 0.1.21 | MIT | HTTP/1.1 client and server (D4) |
| serde, serde_json | 1.0.229, 1.0.x | MIT OR Apache-2.0 | Messages (D5) |
| rcgen | 0.14.12 | MIT OR Apache-2.0 | Self-signed certificates (D6) |
| getrandom | 0.4.x | MIT OR Apache-2.0 | Tokens and secrets (D7) |
| rustls-webpki, rustls-pki-types | 0.103.17, 1.16.0 | ISC; MIT OR Apache-2.0 | Reading a certificate's public key. Both were already dependencies of rustls; they are named directly because their types are needed |

cargo-deny: advisories, bans, licences and sources pass for both lockfiles. Running it on the app lockfile first found two yanked crates from 26.A (`futures-util 0.3.29`, `pin-project-lite 0.2.13`); they were updated within their semver range (0.3.34, 0.2.19). Size: the core lockfile grew by the crates of D1 to D7 and their dependencies; `aws-lc-sys` builds C code with the system compiler on both platforms.

## 9. Limitations (disclosed)

| # | Limitation | Where it is addressed |
|---|---|---|
| HL-01 | On Linux the Device and Hub keys are plain PKCS#8 in a 0600 file (Q3). Anyone who can read the file as that user or as root has the key | Secret Service or a hardware store later; K1 review in 02.3 |
| HL-02 | DPAPI protects the key against other users and against a copy of the file without the user's credentials, not against software running as the same user. No key is hardware-backed | Platform stores per device-identity 3.1 |
| HL-03 | The Hub's administrator credential is the Hub owner's operating system account (HP6). There is no separate administrator secret and no administrator Device role (device-identity 3.3) | Later increment |
| HL-04 | Each refused connection and request writes one audit event. A flood of connection attempts grows the audit log without a cap | Rate limiting of refusals, 02.2 or later |
| HL-05 | The pairing rate limit is per source address, in memory, and resets on restart | As above |
| HL-06 | An unknown key's TLS handshake completes from the client's point of view; the Hub closes the connection right after it (HP1) | Accepted: no request is read and the refusal is audited |
| HL-07 | One lock guards the registry and the session table; Catalog writes happen under it on the server threads. Throughput and latency are not measured | 26.E benchmark |
| HL-08 | The pairing code is 95 characters to type or paste; there is no QR code | QR on Android in 02.4 |
| HL-09 | The cross-platform run used one computer through WSL port forwarding (section 7) | A LAN run when a second machine is available |
| HL-10 | Android is not built. The aws-lc-sys build with the Android NDK is Unverified | 02.4 |
| HL-11 | The Hub does not tell a Device that its connection was closed because of a revocation; the Device learns "revoked" on its next request | By design (device-identity 6.5) |
| HL-12 | The pairing presentation trusts the display name only for display; names are limited to 100 characters without control characters, and nothing else is checked | By design (principle 1) |

## 10. For the gate

1. 02-A1 and 02-A6 pass on Windows and Linux; 17 of 17 weakening checks are caught.
2. ADR-012 and ADR-026 stay `Proposed` with their provisional notes. Before 02.3 the Reviewer confirms the ADR-026 criteria and weights and the spike runs.
3. The limitations HL-01 to HL-12 are accepted or turned into work.

## 11. Reviewer decisions (2026-12-08)

| # | Decision |
|---|---|
| G1 | Gate 02.1 passed: 02-A1 and 02-A6 accepted |
| G2 | Limitations HL-01 to HL-12 accepted as stated |
| G3 | The ADR-026 criteria and weights are confirmed, and the spike runs, at the start of 02.3 (before any K1 work). Until then aws-lc-rs stays the provisional TLS provider |
