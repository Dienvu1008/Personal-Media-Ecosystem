# Increment 02.3: K1, Interim_Backup and Protection_Receipt, design proposal

| Field | Value |
|---|---|
| Title | Increment 02.3: K1, Interim_Backup and Protection_Receipt, design proposal |
| Status | Approved. The Reviewer accepted Q1 to Q7 on 2026-12-10 (section 8); 02.3 implementation started |
| Version | 0.2.0 |
| Last updated | 2026-12-10 |
| Linked requirements | [R15](../../.kiro/specs/personal-media-ecosystem/requirements.md) (15.6 to 15.10), [R12](../../.kiro/specs/personal-media-ecosystem/requirements.md) (12.24), [R26](../../.kiro/specs/personal-media-ecosystem/requirements.md) (26.9 to 26.13), [R19](../../.kiro/specs/personal-media-ecosystem/requirements.md) (19.6, 19.7) |
| Basis | [phase-02-entry-plan.md](./phase-02-entry-plan.md) increment 02.3 and decision E6; [roadmap.md](./roadmap.md) criteria 02-A9 to 02-A12; [key-management.md](../08-security/key-management.md) sections 4 to 8; [restore-and-protection-policy.md](../07-backup-recovery/restore-and-protection-policy.md) section 4; [device-sync-and-ingestion.md](../05-synchronization/device-sync-and-ingestion.md) section 6; [ADR-026](../11-decisions/ADR-026.md) (Accepted: RustCrypto for K1); [ADR-012](../11-decisions/ADR-012.md) rule 5 |

## 1. What 02.3 must deliver

| Criterion | Text (roadmap) |
|---|---|
| 02-A9 | Hub-loss drill: with the Hub store removed, a restore from the Interim_Backup alone to an empty location restores every sampled valuable asset with a checksum match, and the report says "interim copy, restore tested" and not "validated" |
| 02-A10 | A deletion or Tombstone on the Hub does not remove the Interim_Backup copy, which still restores |
| 02-A11 | With no qualifying Interim_Backup configured, the Hub does not enable valuable-media ingestion, and zero Protection_Receipts are issued |
| 02-A12 | No encrypted object is written before the Recovery_Code is confirmed. A scan of logs and the Catalog finds zero key bytes |

Three parts: **K1** (the key hierarchy needed for an encrypted backup: Recovery_Code, recovery KEK, backup master key KB, a data key per object, the key store); the **Interim_Backup writer** (encrypted, versioned, never deleting, to an S3-compatible store with Object Lock) with a **restore command**; and the **Protection_Receipt** (ADR-012 rule 5), which lets a Device know an asset revision meets the Standard minimum. Device cleanup stays in 02.4. Vault (KX, unlock passphrase) is not part of 02.3; see Q3.

## 2. A fact that changes decision E6

E6 (2026-12-05) chose **MinIO with object lock in Docker for tests**. On 2026-12-10:

- The `minio/minio` repository on GitHub is **archived** (read-only; last push 2026-04-24), RS-866.
- `docker pull minio/minio:latest` fails ("repository does not exist"), and `quay.io/minio/minio:latest` answers 401. The image E6 named cannot be obtained.
- MinIO is AGPL-3.0, which the dependency rules (`deny.toml`) would not allow as a dependency; as a separate test server it was acceptable, but it is no longer published.

Two maintained, Apache-2.0 S3 servers were tested here with the same Object Lock probe (bucket with Object Lock; object written under COMPLIANCE retention of one day; delete of that version; object still readable):

| Server | Image (digest, created) | Result |
|---|---|---|
| **Versity Gateway** v1.12.0 (RS-867) | `versity/versitygw@sha256:6c597c8e…8158`, 2026-12-07 | Bucket lock enabled; retention COMPLIANCE recorded; delete refused "Access Denied because object protected by object lock"; object still readable |
| **SeaweedFS** 4.57 (RS-868) | `chrislusf/seaweedfs@sha256:ac75168c…9e6f`, 2026-12-07 | Same results; delete refused "Access Denied" |

Agent recommendation (Q1): **Versity Gateway** replaces MinIO for tests. It is a single binary serving a plain folder, starts in seconds, and its refusal message names Object Lock. The writer speaks plain S3, so the household's real target can be any S3 store with Object Lock; E6 already leaves that choice to before 02.3 exits.

## 3. Design decisions proposed

### 3.1 K1: keys

| # | Decision | Reason |
|---|---|---|
| K1-1 | **KR**, the recovery secret: 32 random bytes, generated on the Device where the user turns on the backup, never on the Hub. Shown once as a **Recovery_Code**: base32 in groups of 4 with a 4-byte checksum, like the pairing code. The user re-types it in full; only then may any encrypted object be written (02-A12). The Ecosystem stores a **verifier**: HKDF(KR, label `pme-verifier-v1`), which cannot be turned back into KR | key-management 5.1 and A-K06; base32 with a checksum is a published encoding (A-K05) |
| K1-2 | **Recovery KEK** = HKDF-SHA256(KR, label `pme-recovery-kek-v1`). Never stored | key-management 4.1 |
| K1-3 | **KB**, the backup master key: 32 random bytes, generated when the Interim_Backup is set up, wrapped at once under the recovery KEK and, for the Hub's daily use, under a **Hub key-wrapping key** kept like the Hub's identity key (file 0600, HL-01). KB never leaves the Hub and the Device in plaintext | key-management 4.2. In Phase 02 there is no separate Backup node, so the Hub writes the backup; this is disclosed (section 6) |
| K1-4 | **How KB reaches the Hub**: the Device that created KR sends the Hub only KB wrapped under the Hub's X25519 public key (sealed with HKDF and XChaCha20-Poly1305) over the pinned TLS channel, and the Hub stores KB wrapped under its own key-wrapping key. KR and the recovery KEK never leave the Device | KR is never sent over the network (key-management 4.2) |
| K1-5 | **DEK**: 32 random bytes per stored object, wrapped under KB with XChaCha20-Poly1305 (random 24-byte nonce). The **key store** is the list of wrapped DEKs and the wrapped KB, kept in the Hub Catalog and copied, encrypted, into the backup with every run | key-management 4.3, 5.3, 9.2 |
| K1-6 | **Object format**: header `PMEOBJ1` with algorithm id, key id and a 19-byte random nonce prefix; body = the STREAM construction on XChaCha20-Poly1305 with 1 MiB chunks; the header is the associated data of every chunk. One algorithm everywhere (no AES-GCM choice per device) | ADR-026 QS2; Q6 of ADR-026 answered with XChaCha20 because its random nonce needs no counter state and the spike measured it at 1.1 to 1.5 GiB/s |
| K1-7 | **No key bytes anywhere else**: key types are never `Debug`-printed, are zeroed on drop (`zeroize`), and are never written to the audit log, the Catalog (only wrapped forms and key ids), or error texts. A test scans the logs and the Catalog file for every key and the Recovery_Code (02-A12) | key-management 10, KM-02 |
| K1-8 | **Argon2id is not used in 02.3**: no passphrase exists until Vault. Its parameters wait for the phone measurement (QK6) | Nothing to derive from a passphrase yet |

### 3.2 Interim_Backup

| # | Decision | Reason |
|---|---|---|
| IB-1 | **Target**: an S3-compatible bucket with Object Lock and versioning, configured at the Hub (`pme_hub backup configure`). The Hub checks at configuration and before each run that versioning and default retention are on and that a test delete of a locked object is refused; otherwise the target does **not qualify** | restore-and-protection 4.1 conditions 2 to 4 |
| IB-2 | **Credential separation**: the Hub's S3 credential may put and get objects but not delete versions, shorten retention or bypass governance; COMPLIANCE mode, so even the bucket owner cannot shorten it. The setup checks this by trying and expecting refusals | condition 4 |
| IB-3 | **What is written**: each Stored_Object as one encrypted object named by an opaque id (HKDF of KB with label `object-name` and the content hash), never by content hash in the clear; and per run a **manifest** (object id, content hash, size, key id) and a **metadata export** (assets, revisions, components, tier) and the **key store**, all encrypted. Nothing is ever deleted by the writer | conditions 1 and 3; A-N06 |
| IB-4 | **Retention**: default bucket retention 30 days COMPLIANCE (tier row 9, Standard) | condition 2 |
| IB-5 | **Verify**: after each put the Hub reads the object back, decrypts and checks the content hash; a verification record per object with its date. A periodic verify command re-reads all | condition 5 |
| IB-6 | **Restore command** `pme_hub restore --from <target> --to <empty folder>`: needs only the target credential and the Recovery_Code; derives the recovery KEK, opens the key store, KB, the manifest and the export, decrypts every object, checks its hash, and writes a library (catalog and store) into the empty folder. Its report says **"interim copy, restore tested"**, never "validated" | 02-A9; restore-and-protection 4.2 |
| IB-7 | **S3 client**: no AWS SDK. A small S3 client over hyper, with Signature V4 written with `hmac` and `sha2` and tested against the AWS published test vectors and against Versity Gateway | Fewer dependencies; SigV4 is a published specification. New dependency: `hmac` (RustCrypto, same project as the approved crates) |

### 3.3 Protection_Receipt and the ingest gate

| # | Decision | Reason |
|---|---|---|
| PR-1 | **Ingest gate (02-A11)**: without a qualifying Interim_Backup, the Hub refuses offers with reason `no-protection-path`, so valuable media are not ingested into a Hub that cannot protect them. The Device keeps everything | 02-A11; R19.6 |
| PR-2 | **Protection_Receipt**: issued per asset revision when the Standard minimum holds: one HEALTHY Hub Replica plus a verified Interim_Backup copy on a different host and disk. Content as R26.9: asset and revision, tier, the verified copies with their destinations and verification times, content hash, receipt revision, issue time. Signed by the Hub's Ed25519 identity key, so the Device checks it with the pinned key | device-sync 6.1, 6.2; ADR-012 rule 5 |
| PR-3 | Receipts reach the Device through the manifest (`protected` change) and a `GET /v1/receipts` call; the Device stores them and shows "Protected (Standard): Hub and interim backup, verified on date". Deletion on the Device is not offered (02.4) | INV-029 |
| PR-4 | A receipt is never issued from the Device's copy, the staging file, an unverified object or a plain mirror | device-sync 6.3 |

### 3.4 App and Hub command-line tool

App: a "Protect my library" flow on the Hub screen: the loss disclosure of key-management 8.2, the Recovery_Code shown once, re-entry, then KB sent to the Hub; per-asset state "Protected" with the receipt. Hub: `pme_hub backup configure|check|run|verify|status`, `pme_hub restore`.

## 4. Dependencies (rule E8)

| # | Crate | Use | Note |
|---|---|---|---|
| N1 | `chacha20poly1305` 0.11, `hkdf` 0.13, `x25519-dalek` 3.0 | K1 (selected by ADR-026) | Approved by QS1; product use starts now |
| N2 | `zeroize` 1.x (RustCrypto) | Zeroing key memory | Already a dependency of the selected crates |
| N3 | `hmac` 0.13 (RustCrypto) | S3 Signature V4 | Small; same project |
| Test only | Versity Gateway Docker image, pinned by digest | Interim_Backup tests in CI and locally | Not a dependency of the product |

No AWS SDK, no MinIO client.

## 5. Questions for the Reviewer

| # | Question | Agent recommendation |
|---|---|---|
| Q1 | MinIO cannot be obtained (section 2). Replace it in E6 with **Versity Gateway** for tests, pinned by digest? (Alternative: SeaweedFS, which also passed) | Versity Gateway |
| Q2 | In Phase 02 the Hub holds KB and writes the Interim_Backup itself (no separate Backup node), with KB under a Hub key-wrapping key in a 0600 file, disclosed as a limitation? | Yes |
| Q3 | Vault (KX, unlock passphrase, Argon2id) stays out of 02.3; Vault assets stay on the Device as in 02.2 | Yes; Argon2id parameters need the phone (QK6) |
| Q4 | One object format: STREAM on XChaCha20-Poly1305, 1 MiB chunks, everywhere (K1-6)? | Yes |
| Q5 | Approve N1 to N3? | Yes |
| Q6 | Without a qualifying Interim_Backup the Hub refuses new offers (PR-1), including from Devices paired in 02.2? | Yes; that is what 02-A11 asks |
| Q7 | The real household target: decide when 02.3 exits (E6), with any S3 store that passes the IB-1 check? | Yes |

## 6. Limitations known in advance

- The Hub holds both the live copy and KB; someone with full control of the Hub can read the backup. The Object Lock still stops that person from deleting it (the purpose of the Interim_Backup). A separate Backup node is Phase 03.
- Interim_Backup is never "validated"; only "interim copy, restore tested on date X".
- Important and Critical assets stay below their minimum (restore-and-protection 4.3).

## 7. Plan after approval

1. Decisions recorded; E6 updated; ADR-012 set `Accepted` when the receipt works.
2. `pme_keys` crate: KR and Recovery_Code, verifier, KEKs, KB, DEKs, key store, object format; tests with known values and the 02-A12 scan.
3. S3 client with SigV4 vectors; Interim_Backup writer, checker, verify, restore; tests against Versity Gateway (Docker) on Windows and in CI.
4. Ingest gate and Protection_Receipt; schema 1.5.
5. 02-A9 to 02-A12 automated with weakening checks; the Hub-loss drill on Linux.
6. App flow; report and gate.

## 8. Reviewer decisions (2026-12-10)

The Reviewer accepted every recommendation of section 5: Versity Gateway replaces MinIO for tests, pinned by digest (Q1, E6 updated); the Hub holds KB and writes the Interim_Backup in Phase 02, disclosed (Q2); Vault stays out of 02.3 (Q3); one object format, STREAM on XChaCha20-Poly1305 with 1 MiB chunks (Q4); dependencies N1 to N3 (Q5); without a qualifying Interim_Backup the Hub refuses new offers, also from Devices paired in 02.2 (Q6); the household target is decided when 02.3 exits (Q7).
