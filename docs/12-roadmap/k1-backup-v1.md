# K1, Interim_Backup and Protection_Receipt (Phase 02, increment 02.3)

| Field | Value |
|---|---|
| Title | K1, Interim_Backup and Protection_Receipt (Phase 02, increment 02.3) |
| Status | Approved. Gate 02.3 passed (Reviewer, 2026-12-10, section 12) |
| Version | 0.2.0 |
| Last updated | 2026-12-10 |
| Linked requirements | [R26](../../.kiro/specs/personal-media-ecosystem/requirements.md) (26.9 to 26.12), [R27](../../.kiro/specs/personal-media-ecosystem/requirements.md) (27.3), [R19](../../.kiro/specs/personal-media-ecosystem/requirements.md) (19.6) |
| Basis | [phase-02-3-proposal.md](./phase-02-3-proposal.md) (design K1-1 to PR-4, Reviewer decisions Q1 to Q7 of 2026-12-10); [key-management.md](../08-security/key-management.md) sections 4 to 8; [restore-and-protection-policy.md](../07-backup-recovery/restore-and-protection-policy.md) section 4; [ADR-026](../11-decisions/ADR-026.md); [ADR-012](../11-decisions/ADR-012.md) rule 5; [sync-v1.md](./sync-v1.md) |
| Scope | The keys needed for an encrypted backup (Recovery_Code, recovery KEK, KB, one data key per object), the Interim_Backup writer with its check, verify and restore, the ingest gate, the signed Protection_Receipt and the app's "Protect my library" flow. No Vault encryption, no Device cleanup (02.4), no separate Backup node (Phase 03) |

## 1. What exists

| Part | Content |
|---|---|
| `core/pme_keys` (new crate) | `Key` (32 bytes, zeroed on drop, `Debug` prints no bytes): HKDF derivation, `seal`/`open` with XChaCha20-Poly1305 and a random 24-byte nonce, `wrap`/`unwrap` of keys. `RecoverySecret` (KR): the Recovery_Code (base32, 4-byte checksum, 58 characters in groups of 4), the recovery KEK, the verifier. `SealKey`: the Hub's X25519 key for receiving KB. `object.rs`: the PMEOBJ1 format (43-byte header, STREAM on XChaCha20-Poly1305, 1 MiB chunks, header as associated data) |
| Catalog schema 1.5 | [`0006_schema_1_5.sql`](../../core/pme_catalog/migrations/0006_schema_1_5.sql). Hub: `backup_target`, `backup_key` (set once; KB only wrapped under the Hub key and under the recovery KEK, and the verifier), `backup_object` (never deleted, identity fields fixed), `backup_run`, `protection_receipt` (append-only). Device: `held_receipt` (never changed). Code in `core/pme_catalog/src/backup.rs` |
| S3 client | `core/pme_hub/src/s3.rs` over hyper: Signature V4 written with `hmac` and `sha2`, tested against the AWS published vectors and against Versity Gateway. Bucket with Object Lock, default retention, versioning and lock reads, put, get, list, delete of a version |
| Hub | `core/pme_hub/src/backup.rs`: target check, configure, run, verify, restore, receipts. The ingest gate in `ingest.rs`. New routes `GET /v1/backup`, `POST /v1/backup/key`, `GET /v1/receipts`. The seal key `hub-seal.key` is created with the Hub, stored like `identity.key` |
| Hub command-line tool | `pme_hub backup configure --endpoint --bucket --access-key [--region] [--create-bucket]` (secret from `PME_S3_SECRET_KEY`), `backup check`, `backup run`, `backup verify`, `backup status`; `pme_hub restore --endpoint --bucket --access-key [--region] --to <empty folder>`, Recovery_Code on standard input, no running Hub needed. `serve` runs a backup every 10 minutes once a key is set |
| Device | `core/pme_link/src/protection.rs`: `enable` (makes KB after the code is confirmed, seals it to the Hub, sends it with KB wrapped under the recovery KEK), `verify_receipt`, `fetch_receipts`. The sync engine stops offering after `no-protection-path` and fetches receipts after the checkpoint |
| App | Hub screen: "Protect my library" (state from the Hub, the disclosure, the Recovery_Code shown once, re-entry, protection on) and a "newly protected" count after a send. Asset screen: "Protected (Standard)" with the receipt date only when a verified receipt is held. Binding: `protection_disclosure`, `protection_status`, `start_protection`, `confirm_protection`, `cancel_protection`; `AssetHubState.protected` and `protected_at`; `SyncProgressInfo.receipts` |

## 2. Decisions taken while building (within the approved design)

| # | Decision | Reason |
|---|---|---|
| KB1 | **Run index**: each run writes `runs/<run_id>/index.json`: the key id, KB under the recovery KEK, the verifier, and an index sealed with KB that holds every verified object (opaque name, content hash, size, DEK under KB) and the metadata export (assets, revisions, components, lifecycle, privacy, tier, Tombstone flag). Restore reads the newest run | IB-3: the bucket and the Recovery_Code alone are enough |
| KB2 | **Object names** are the id of HKDF(KB, `pme-object-name-v1:<content hash>`), 32 hex characters, under `objects/` | IB-3: no content hash in the clear |
| KB3 | **The target check** (IB-1, IB-2) runs at configuration and before every run: versioning Enabled, Object Lock on with a COMPLIANCE default retention of at least 30 days, and a refused delete of a locked version, tried with the Hub's own credential on a small probe object under `probe/` | Conditions 2 to 4 of restore-and-protection 4.1 |
| KB4 | **Ingest gate**: the Hub refuses an offer with 409 `no-protection-path` unless a target qualifies **and** the backup key is set. The Device stops offering for the rest of the run and keeps everything | PR-1, Q6; a key without a qualifying target protects nothing |
| KB5 | **KB is set once**: a second `POST /v1/backup/key` is refused 409 `backup-key-set` and audited; the schema refuses a second row as well | A second KB would orphan the copies made under the first |
| KB6 | **Receipt conditions**: a receipt is issued for a revision a Device sent (committed ingest), of an Active Standard asset, whose Hub Replica is HEALTHY with a verification time and whose every component has a verified interim copy. A copy whose periodic re-read fails loses its verification time, and no receipt is issued from it until it verifies again | PR-2, PR-4 |
| KB7 | **Receipts are signed** with the Hub's Ed25519 identity key. The Device checks that the public key hashes to the pinned Hub fingerprint and that the signature verifies, then keeps the receipt. A refused receipt is not kept, is audited on the Device, and its sequence number is marked so it is not fetched again | PR-2 |
| KB8 | **Receipts reach the Device** through `GET /v1/receipts?after=<seq>` after each send's checkpoint. The manifest carries no `protected` change | Simpler than PR-3's two paths; one path is enough because the Device asks after every send. Disclosed as KL-08 |
| KB9 | **A run with nothing new writes no index**: when no object was copied and the index content equals the last index this process wrote, the run writes nothing | The 10-minute loop would otherwise add one locked index object per run |
| KB10 | **S3 details**: plain `http://` endpoints only; every object PUT and the lock configuration PUT carry `x-amz-checksum-sha256`, which Versity requires on locked buckets | KL-05 |
| KB11 | **The Recovery_Code in the app**: KR is made in Rust and stays in process memory between "show" and "confirm"; it is zeroed when the flow ends or is cancelled. Dart holds the code only while it is on screen. The confirmation of the disclosure is recorded in the Device folder (`protection-confirmed.json`: disclosure version, time, key id) | key-management 5.1, 8.2 |
| KB12 | **"Verified on"** in the app is the issue time of the newest held receipt for the asset. Both copies were verified at or before that time | PR-3 |
| KB13 | **Deviations in names**: the restore command takes `--endpoint --bucket --access-key` instead of `--from <target>` (IB-6); the verifier label is `pme-recovery-verifier-v1` instead of `pme-verifier-v1` (K1-1) | Same behavior; the names follow the configure command and the other labels |

## 3. Wire protocol additions

| Request | Answer |
|---|---|
| `GET /v1/backup` (session) | 200 `{protocol, configured, qualified, key_set, key_id?, seal_public}` |
| `POST /v1/backup/key` (session, ingest scope) `{protocol, key_id, verifier, kb_under_recovery, kb_sealed}` | 200 `{protocol, key_id}`; 409 `backup-key-set`; 400 `bad-request` |
| `GET /v1/receipts?after=<seq>` (session) | 200 `{protocol, hub_public_key, receipts: [{seq, hub_revision_id, receipt, signature}]}`, at most 1000, only revisions this Device sent |
| `POST /v1/ingest` | now also 409 `no-protection-path` |

The receipt is a JSON object with `format`, `receipt_id`, `receipt_revision`, `hub_asset_id`, `hub_revision_id`, `content_hash`, `size`, `tier`, `copies` (the Hub copy and the interim backup copy, each with destination and verification time), `issued_at` and `statement`. The signature covers the exact JSON text.

## 4. Acceptance criteria

All tests in this section run against Versity Gateway v1.12.0 (pinned digest) with real TLS between Device and Hub on loopback.

| Criterion | Tests | Result |
|---|---|---|
| **02-A9** Hub-loss drill: with the Hub store removed, a restore from the Interim_Backup alone to an empty location restores every sampled valuable asset with a checksum match, and the report says "interim copy, restore tested" and not "validated" | `a09_a10_after_a_deletion_and_the_loss_of_the_hub_the_bucket_and_the_code_restore_everything` (pme_hub): three files (2 KB, 2 MiB, 70 KB) sent and backed up; the Hub folder is deleted; restore refuses a non-empty folder, a random code and a mistyped code; restore into an empty folder gives 3 assets, 3 revisions, 3 objects, no failures; every restored object's SHA-256 equals the original bytes; the statement starts "interim copy, restore tested on" and does not contain "validated". All three assets were sampled | Pass on Windows and Linux (WSL Ubuntu 24.04) |
| **02-A10** A deletion or Tombstone on the Hub does not remove the Interim_Backup copy, which still restores | Same test: after `delete_now` on one asset, a delete of each locked copy with the Hub's credential is refused 403; the next run writes a new index (the Tombstone changed the export) and no new copy; the restore brings the deleted asset back, in the Trash, with a matching checksum | Pass on Windows and Linux |
| **02-A11** With no qualifying Interim_Backup configured, the Hub does not enable valuable-media ingestion, and zero Protection_Receipts are issued | `a11_without_a_qualifying_interim_backup_nothing_is_ingested_and_no_receipt_is_issued`: with no target, and then with a target whose retention is 1 day and a backup key set, the send is refused `no-protection-path`, the Hub library stays empty, a run fails, the bucket holds no object, zero receipts, the refusal is audited. `a_target_without_a_default_retention_or_with_a_wrong_credential_does_not_qualify`. App: `protect_my_library_then_items_become_protected` (refusal before a target exists) | Pass on Windows and Linux |
| **02-A12** No encrypted object is written before the Recovery_Code is confirmed. A scan of logs and the Catalog finds zero key bytes | `a12_nothing_is_written_before_the_code_is_confirmed_and_no_key_bytes_are_stored`: with a qualifying target and no key, the offer is refused, a run fails with a message naming the Recovery_Code, and `objects/` and `runs/` are empty. After the code is confirmed: one copy, which starts with `PMEOBJ1` and contains no 64-byte run of the plaintext. The scan reads every file under the Hub and Device folders (Catalogs with their WAL files, stores, key files, staging) plus the administration status output and every audit record, and looks for KR, the Recovery_Code with and without dashes, the recovery KEK, KB and every DEK, raw and in hex: zero found. A planted KB in a log file is found (the scan works) | Pass on Windows and Linux |

## 5. Tests

| Suite | New tests | Content |
|---|---|---|
| `pme_keys` | 7 | Stable derived keys and ids; wrapping bound to the key and the label; Recovery_Code round trip, checksum and verifier; base32; sealing to the Hub key; PMEOBJ1 at every chunk edge; truncation, extension, reordering and changes refused |
| `pme_hub` S3 | 3 unit, 1 live | SigV4 against the AWS vectors (get-vanilla, S3 GET Object); bucket with lock, put, get, list, refused delete, wrong secret |
| `pme_hub` backup | 6 | The four criteria (four tests), a forged receipt refused by the Device (another key, changed text, another Hub), a copy that failed its re-read gets no receipt until it verifies |
| `pme_identity` | 1 | Secret files round trip |
| `pme_catalog` | adapted | Version strings and the 1.5 tables in the upgrade tests |
| App binding | 1 | `protect_my_library_then_items_become_protected`: no target, refusal, configure, disclosure required, code length, a typo refused, the code typed in capitals with spaces accepted, the code forgotten afterwards, the confirmation record holds no code, send, Hub run, send again, the item Protected with a receipt time |
| App widgets | 4 (16 total) | The flow (no code before the disclosure is accepted, the code leaves the screen, a wrong code is refused, protection on); cancelling forgets the code; no target says what to run at the Hub; an asset is Protected only with a receipt for every revision |

Totals: core workspace 177 tests on Windows and 176 on Linux; app binding 4 tests on both; widget tests 16. CI starts Versity in the `core-linux` job and sets `PME_REQUIRE_S3=1`, so the backup tests cannot be skipped there. The Windows CI job has no Linux containers, so the backup tests skip there; they were run on Windows locally against Versity in Docker Desktop.

## 6. Weakening checks

Each change was applied alone (one combined change is marked) and the named suite run.

| # | Weakening | Caught by |
|---|---|---|
| W1 | The ingest gate is off | `a11_...`, `a12_...` |
| W2 | The retention minimum is 1 day instead of 30 | `a11_...` |
| W3 | A target that does not qualify still opens the protection path | `a11_...` |
| W4 | A run does not require a qualifying target | `a11_...` |
| W5 | The restore statement says "validated" | `a09_a10_...` |
| W6 | The Device does not check the Hub fingerprint of the receipt key | `a_forged_receipt_is_refused_by_the_device` |
| W7 | The Device does not check the receipt signature | `a_forged_receipt_is_refused_by_the_device` |
| W8 | Restore writes into a folder that is not empty | `a09_a10_...` |
| W9 | Restore makes every asset Active | `a09_a10_...` |
| W10 | The Hub accepts a second backup key | `a12_...` (after a test of the refusal on the wire was added; at first only the Device's own check stopped it) |
| W11 | A receipt is issued from a copy that is not verified | Removing one of the two conditions in the candidate query is not caught, because the other still holds. Both removed together: `a_copy_that_failed_its_reread_gets_no_receipt` (added for this) |
| W12 | Restore skips its own checksum comparison | **Not caught**: the store refuses the object anyway, because `put` checks the expected content hash. The comparison is a second layer |
| W13 | A run skips its index although the export changed | `a09_a10_...` |
| W14 | (app) The code can be shown before the disclosure is accepted | widget test of the flow |
| W15 | (app) The code stays in memory and on screen during re-entry (combined change) | widget test of the flow |
| W16 | (app) Protected is shown without a receipt | widget test `the asset screen shows its Hub state...` |
| W17 | (binding) `start_protection` ignores the disclosure | `protect_my_library_then_items_become_protected` |
| W18 | (binding) The confirmation does not compare the typed code | `protect_my_library_then_items_become_protected` |

17 of 18 are caught; W12 is a redundant second check. The weakening checks of 02.1 and 02.2 still apply; their tests pass (the 02.2 Hub tests run with the gate off, `require_interim_backup: false`, and the gate has its own tests here).

## 7. Hub-loss drill and the command-line tool on Linux

The 02-A9 test ran in WSL Ubuntu 24.04 against Versity in Docker on the same computer (2026-12-10): pass, as on Windows. The command-line tool was run there against a `pme_hub serve` process: `backup configure --create-bucket` created the bucket and reported "The Interim_Backup target qualifies"; `backup status` showed the target, no key, zero copies and "This is an interim copy: restore tested, never 'validated'"; `backup run` and `backup verify` refused with "no backup key yet: the Recovery_Code was not confirmed on a Device"; `restore` from that bucket refused with "the target holds no backup run"; a secret given on the command line was refused. The S3 secret was found in `backup-credential.key` (mode 0600) only, not in the Catalog or its WAL. A full drill through the command-line tool with a real Device was not run; the automated drill covers the same functions.

## 8. Dependencies

As approved (Q5): `chacha20poly1305` 0.11.0, `hkdf` 0.13.0, `x25519-dalek` 3.0.0 (N1), `zeroize` 1.9 (N2), `hmac` 0.13.0 (N3); `ed25519-dalek` 3.0.0 is now a direct dependency of `pme_link` for receipt checks (it was already in the tree with the same version through the selected crates). The app lockfile gained the same 23 packages as the core lockfile, at the same versions. Test only: Versity Gateway, pinned by digest in CI.

## 9. Limitations (disclosed)

| # | Limitation | Where it is addressed |
|---|---|---|
| KL-01 | The Hub holds the live copy and KB; someone with full control of the Hub can read the backup. Object Lock still stops that person from deleting it | Separate Backup node, Phase 03 (Q2) |
| KL-02 | The Interim_Backup is an interim copy; it is never reported as "validated" | By design |
| KL-03 | Important and Critical assets stay below their minimum; receipts are issued for Standard only | restore-and-protection 4.3; Phase 03 |
| KL-04 | The check proves versioning, COMPLIANCE default retention of at least 30 days and a refused delete of a locked version. It does not prove that the credential cannot change the bucket's lock configuration, nor that the target is on a different host and disk from the Hub | The household target choice (Q7) and its setup notes |
| KL-05 | The S3 client speaks plain `http://` only. Objects and the index are encrypted and SigV4 never sends the secret, but object names, sizes and timing are visible on the network, and a cloud target needs TLS | Before a target outside the home network is chosen (Q7) |
| KL-06 | Each check writes a small probe object (24 bytes) that stays locked for 30 days; with the 10-minute loop that is up to 144 a day, about 4,300 in steady state | Run the delete probe less often, if the Reviewer prefers (gate question 4) |
| KL-07 | Restore reads the newest run only; there is no choice of an older run. A tombstoned asset comes back in the Trash with its bytes; the Tombstone itself is not restored | Recovery_Points, Phase 03 |
| KL-08 | Receipts reach the Device only through `GET /v1/receipts` after a send (KB8); an item shows Protected after the next send that follows the Hub's backup run | Background sync, 02.4 |
| KL-09 | Backups run every 10 minutes in `serve` or on command; the periodic re-read (`backup verify`) runs only on command | A schedule setting, later |
| KL-10 | The key-recovery check with reminders (key-management 7.2) is not built; the code is checked only at setup and by `restore` | Later, with the posture view |
| KL-11 | The disclosure confirmation is recorded in the Device folder, not in the library audit log; the Hub audit records `backup.key-set` with the Device | Accepted for 02.3 |
| KL-12 | Each run index holds the whole key store and export; its size grows with the library and is not measured. The "nothing changed" memory is per process, so the first run after a restart writes one index | 26.E measurements |
| KL-13 | Only Versity Gateway was tested as a target | The household target (Q7) is tested with the same check before use |
| KL-14 | The administration interface is Linux only, so `pme_hub backup` commands run on a Linux Hub; the library tests run on Windows and Linux. On Android only `pme_keys` was run (7 tests pass on the phone, 2026-12-10); the app on Android is 02.4 | 02.4 |

## 10. ADR-012

ADR-012 is set `Accepted` (version 0.2.0) under decision G2 of 02.2: rule 5 now runs with the signed Protection_Receipt. Rule 7 still has nothing to apply to.

## 11. For the gate

1. 02-A9 to 02-A12 pass on Windows and Linux; 17 of 18 weakening checks are caught and the 18th is a redundant second check.
2. ADR-012 is `Accepted` as G2 of 02.2 said.
3. The limitations KL-01 to KL-14 are accepted or turned into work.
4. KL-06: keep the delete probe before every run, as IB-1 says, or run it at configuration and once a day (the cheap reads of versioning and lock configuration stay before every run)?
5. Q7, the household's real backup target: which S3 store with Object Lock? If it is outside the home network, TLS to the target (KL-05) comes first.

## 12. Reviewer decisions (2026-12-10)

| # | Decision |
|---|---|
| G1 | Gate 02.3 passed: 02-A9, 02-A10, 02-A11 and 02-A12 accepted |
| G2 | Limitations KL-01 to KL-14 accepted as stated |
| G3 | KL-06: the delete probe stays before every run, as IB-1 says |
| G4 | Q7 (the household target) is still open: the Reviewer asked for an explanation of S3 stores and TLS first |
