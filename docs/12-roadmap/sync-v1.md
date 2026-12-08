# Sync and Ingest_Receipt (Phase 02, increment 02.2)

| Field | Value |
|---|---|
| Title | Sync and Ingest_Receipt (Phase 02, increment 02.2) |
| Status | Approved. Gate 02.2 passed (Reviewer, 2026-12-08, section 12) |
| Version | 0.2.0 |
| Last updated | 2026-12-08 |
| Linked requirements | [R26](../../.kiro/specs/personal-media-ecosystem/requirements.md) (26.1 to 26.8, 26.14), [R27](../../.kiro/specs/personal-media-ecosystem/requirements.md) (27.2 to 27.5), [R16](../../.kiro/specs/personal-media-ecosystem/requirements.md) |
| Basis | [phase-02-2-sync-proposal.md](./phase-02-2-sync-proposal.md) (design S1 to S17, Reviewer decisions Q1 to Q7 of 2026-12-08); [device-sync-and-ingestion.md](../05-synchronization/device-sync-and-ingestion.md); [deletion-lifecycle-and-purge.md](../05-synchronization/deletion-lifecycle-and-purge.md) sections 2 to 5; [hub-pairing-v1.md](./hub-pairing-v1.md) |
| Scope | Device to Hub ingest of the open library, Ingest_Receipt, the Hub's commit gate into its own library, trash and Tombstones at the Hub, manifest and checkpoint, the Maximum_Offline_Period gate, Hidden and Vault. No Protection_Receipt, no Device cleanup, no encryption (02.3, 02.4) |

## 1. What exists

| Part | Content |
|---|---|
| Catalog schema 1.4 | [`0005_schema_1_4.sql`](../../core/pme_catalog/migrations/0005_schema_1_4.sql). Hub: `ingest_operation` (one row per stable operation identifier; identity fields fixed; state only forward; an Ingest_Receipt is never changed), `tombstone` and `sync_change` (append-only), `offline_period`, and new `device` columns (class, checkpoint that never moves backward, last completed sync, reconciliation flag). Device: `sync_offer` (one per local revision) and `hub_asset` (a Tombstone there is final). Code in `core/pme_catalog/src/sync.rs` |
| Hub | `core/pme_hub/src/ingest.rs`: offer, chunk and status endpoints, staging, whole-content check, Ingest_Receipt, commit gate, manifest, Tombstones, checkpoint, offline-period gate. The Hub now keeps a full library (`catalog.db`, `originals/`, sandboxed worker); the commit goes through `Importer::ingest_staged`, the same store and metadata path as a folder import |
| Hub command-line tool | `pme_hub assets`, `pme_hub asset show|trash|restore|delete-now|hide|unhide <id>`, `pme_hub config offline-period <desktop|phone> [days]`, all audited |
| Device | `core/pme_link/src/sync.rs`: the sync engine over the open library; `pme_link` client calls for offer, chunk, status, manifest, Tombstones and checkpoint |
| App | Hub screen: "Send to the Hub" with progress, the things to decide after a deletion at the Hub, with "Send as a new item" and "Keep only on this device". Asset screen: where the asset stands with the Hub, and Visible, Hidden or Vault. Binding: `sync_to_hub`, `set_privacy`, `asset_hub_state`, `sync_conflicts`, `resolve_conflict` |

## 2. Decisions taken while building (within the approved design)

| # | Decision | Reason |
|---|---|---|
| SB1 | **Locking**: Catalog writes happen under the Hub lock. Chunk hashing, writing to the staging file and the whole-content hash happen outside it. Request handlers run on blocking threads | A 4 MiB chunk or a large file hash does not stop other Devices' requests |
| SB2 | **`pme_sandbox::Container` is `Send` and `Sync`** (two `unsafe impl` lines with a written justification): it owns one SID allocation freed once in `drop`, with no thread affinity | The Hub's importer sits behind a mutex shared by request threads; until now the importer lived on one thread only |
| SB3 | **Receipt and commit in one request**: the request that completes the last chunk verifies the whole content, syncs the file, records the receipt, and runs the commit gate. An operation left Staged (the Hub stopped in between) is committed by the next offer or chunk of the same operation | One round trip; a crash between the two steps loses nothing and creates nothing twice |
| SB4 | **Manifest = change log**: each entry is (sequence, Hub asset, change kind, time) for assets that are Normal now. The Device tracks only Hub assets it sent itself | Enough for Tombstones, trash and restore to reach the Device; no metadata sync exists yet (S16) |
| SB5 | **One checkpoint per Device, held at the Hub**; the session grant tells the Device where to resume | The Hub measures offline time from its own records (deletion-lifecycle 3.3) |
| SB6 | **Reconciliation ends** only with a checkpoint at the change-log head, in a session that fetched the Tombstones | deletion-lifecycle 5.2: the Device "confirms it applied them" |
| SB7 | **Targets in the trash**: an offer for a revision of a trashed Hub asset is refused with `asset-trashed` and not recorded; the Device keeps it queued and sends it after a restore. A tombstoned target is refused with `tombstoned` and becomes a conflict on the Device | A trash can still be undone; a Tombstone cannot |
| SB8 | **Vault never leaves the Device**, in four places: it is never queued, never read as pending, refused by the Hub's offer check, and refused by the schema (`privacy_class IN ('Normal','Hidden')`) | Q1; INV-005 |
| SB9 | **Hidden at the Hub**: stored Hidden; left out of the manifest, the Tombstone list, `pme_hub assets` (only counted) and the Hub library's browse listing | 02-A8 |
| SB10 | **Metadata**: the Hub reads it again from the bytes in its own sandbox; an Original without container time gets the file time the Device reported | device-sync section 5, system-derived class |
| SB11 | **Body limits per route**: chunks 4 MiB, offers 1 MiB, control messages 64 KiB | A-SY01, A-SY04 |
| SB12 | **The app's privacy change is local.** For an asset already at the Hub, the class at the Hub changes only with `pme_hub asset hide|unhide` | S9, approved under Q1; no metadata sync in 02.2 |

## 3. Wire protocol additions (provisional ADR-012 transport)

| Request | Answer |
|---|---|
| `POST /v1/ingest` `{op_id, hub_asset_id?, content_hash, size, chunk_size, chunk_hashes, original_name, source_mtime_ns, privacy}` | 200 `IngestStatus {state, missing, receipt?, hub_asset_id?, hub_revision_id?, reject_reason?}`; a known identifier returns its recorded state; 409 `operation-conflict`, `tombstoned`, `asset-trashed`, `reconcile-first` |
| `PUT /v1/ingest/<op>/chunks/<n>` raw bytes | 200 `IngestStatus`; 422 `chunk-checksum` (not kept) |
| `GET /v1/ingest/<op>` | 200 `IngestStatus` (resume: which chunks are missing) |
| `GET /v1/manifest?after=<seq>` | 200 `{entries, head, more}` |
| `GET /v1/tombstones` | 200 `{tombstones}` of Normal assets |
| `POST /v1/checkpoint {seq}` | 200 `{checkpoint, reconcile_required}` |
| `POST /v1/session` | now also `checkpoint` and `reconcile_required` |

The Ingest_Receipt carries `meaning: "transport acknowledgement only; not protection"`.

## 4. Acceptance criteria

| Criterion | Tests (pme_hub, real TLS on loopback) | Result |
|---|---|---|
| **02-A2** The same ingest operation sent twice gives one revision and one Replica, and the second call returns the first outcome | `a02_the_same_operation_sent_twice_gives_one_revision_and_one_replica` (a 9 MiB, three-chunk file; the offer and a chunk sent again return the same asset, revision and receipt; one asset, one stored object, one HEALTHY Replica, one `ingest.committed` event); `a02_a_second_sync_run_creates_nothing` (engine, with a revision) | Pass on Windows and Linux |
| **02-A3** A transfer cut before the last chunk, and a transfer with one corrupted chunk, each commit zero Replicas and zero revisions | `a03_a_cut_transfer_and_a_corrupted_chunk_commit_nothing` (cut: state Receiving, no receipt, nothing in the Hub library; corrupted: 422 and the chunk stays missing; then resuming sends only the missing chunk and commits); `a03_chunks_that_do_not_add_up_to_the_declared_content_are_discarded` | Pass on Windows and Linux |
| **02-A5** A Device beyond its Maximum_Offline_Period that uploads a deleted asset without reconciling is not accepted | `a05_a_device_past_its_offline_period_that_uploads_a_deleted_asset_is_not_accepted`: after 91 days away, an offer naming the tombstoned asset and an offer of a new asset are refused `reconcile-first`, audited, nothing recorded; a checkpoint without fetching Tombstones does not end reconciliation; the engine reconciles, the revision becomes a conflict, the Hub asset keeps its revisions and its Tombstone; "send as a new asset" then creates a new asset | Pass on Windows and Linux |
| **02-A8** An asset set to Hidden or Vault is absent from every surface that exists in the phase | `a08_hidden_and_vault_assets_are_absent_from_every_surface`: the Vault bytes never reach the Hub; the Hidden asset is stored Hidden and absent from the manifest, the change log read, `pme_hub assets`, and the Hub library's timeline listing. On the Device the read models already leave both out (INV-005 tests of `pme_browse`); the app binding test shows a Vault item leaving the timeline | Pass on Windows and Linux |

## 5. Tests

| Suite | New tests | Content |
|---|---|---|
| `pme_catalog` sync | 11 | Repeated operation returns its outcome; incomplete operations are never staged; offer validation (Vault refused before K1); revisions attach to their Hub asset and not to a deleted one; trash, restore and Tombstones; Hidden and Vault left out of changes and listings; checkpoints, offline periods and reconciliation; Device offers queued once in order without Vault; Tombstone to conflict and the two choices; schema triggers; upgrade 1.3 to 1.4 |
| `pme_hub` sync | 11 | The four criteria above (six tests), resume after a Hub restart, an operation left Staged committed once on the next offer, offline period inside the limit and its configuration, trash, restore and delete-now reaching the Device, a revoked Device cannot send |
| App binding | 1 | `send_a_library_to_the_hub_through_the_app_calls`: pairing, import, Vault, send, Hub state per asset, deletion at the Hub, a new revision becomes a conflict, keep only on this device |
| App widgets | 2 (12 total) | Sending shows progress, the end and the decisions; the asset screen shows its Hub state and sets Hidden or Vault |

Totals: core workspace 159 tests on Windows and 158 on Linux (WSL Ubuntu 24.04); app binding 3 tests on both; widget tests 12; the Windows integration test passes. The existing 02.1 tests were adapted to the manifest and ingest no longer being stubs.

## 6. Weakening checks

Each change was applied alone and the named suite run. All 15 were caught. Four (W2, W10, W13, W14) were first caught only by a second layer or by another package's tests; the two Catalog tests concerned now assert the refusal message of the code itself.

| # | Weakening | Caught by |
|---|---|---|
| W1 | A repeated operation identifier is treated as new | `a02_the_same_operation_sent_twice...`, `a_transfer_resumes_after_a_hub_restart` |
| W2 | A committed operation can be committed again | `a_repeated_operation_returns_its_outcome_and_creates_nothing` |
| W3 | An incomplete operation can be staged | `an_incomplete_operation_is_never_staged_or_committed` |
| W4 | The whole-content checksum is not checked | `a03_chunks_that_do_not_add_up...` |
| W5 | A chunk is kept without checking its checksum | `a03_a_cut_transfer_and_a_corrupted_chunk_commit_nothing` |
| W6 | Changes are accepted without the offline gate | `a05_...` |
| W7 | Offline time is never exceeded | `a05_...`, `a_device_within_its_period...` |
| W8 | Reconciliation ends without fetching the Tombstones | `a05_...` |
| W9 | An offer naming a tombstoned asset is not refused at the offer | `a05_...` |
| W10 | Vault revisions are read as pending | `device_offers_queue_once_in_order_and_skip_vault` |
| W11 | Hidden assets appear in the manifest | `a08_...` |
| W12 | Hidden assets appear in the Hub listing | `a08_...` |
| W13 | A Tombstone at the Hub does not stop pending revisions | `a_tombstone_at_the_hub_becomes_a_conflict_the_user_resolves` |
| W14 | The Hub's Catalog accepts a Vault offer | `offers_are_validated` |
| W15 | An operation left Staged is not committed later | `an_operation_left_staged_is_committed_on_the_next_offer` |

The 17 weakening checks of 02.1 still apply; their tests pass unchanged in substance.

## 7. Hub on Linux, Device on Windows

Run on 2026-12-08: `pme_hub serve` in WSL Ubuntu 24.04 with `pme_worker` next to it; the example Device (`cargo run -p pme_link --example device`) on Windows through WSL's port forwarding. Pairing, then three generated JPEG files (2 MB, 9.5 MB, 3 KB) imported into a Windows library and sent: `SyncProgress { total: 3, committed: 3, sent_bytes: 11503000, failed: 0 }`. A second run sent nothing (`total: 0`). `pme_hub assets` listed the three; `pme_hub asset delete-now` on one wrote one Tombstone and the asset shows `Trashed ... deleted`; the next Device run applied it. The Hub's `ingest-staging/` folder was empty after the commits. Both ends ran on one computer.

## 8. Dependencies

No new crate. `pme_link` now uses `pme_catalog` and `pme_storage` (workspace crates); `pme_hub` uses `pme_import` and `pme_storage`. Request bodies of raw bytes use a small body type over `hyper::body::Bytes` instead of `http-body-util`. cargo-deny passes for both lockfiles.

## 9. Limitations (disclosed)

| # | Limitation | Where it is addressed |
|---|---|---|
| SL-01 | A tombstoned asset's bytes and Replica stay at the Hub; nothing is removed | Replica removal with the Replica floor, 02.3 or later |
| SL-02 | No automatic Tombstone when trash retention ends; a Device cannot ask for a deletion | Later increment (Q2) |
| SL-03 | A privacy change after ingest is not synced in either direction (SB12) | Metadata sync, later |
| SL-04 | One library per paired Device: the checkpoint is held per Device (SB5). A second library on the same Device would miss earlier changes | Later, with multi-library support |
| SL-05 | Changes of a Hidden asset, including its deletion, are not shown to Devices; a Device that re-offers a revision of a deleted Hidden asset is still refused at the offer | By design (SB9) |
| SL-06 | The manifest carries change kinds only, not revision identifiers and checksums; there is no full manifest comparison after a lost checkpoint (device-sync 1.3); the Device resumes from the Hub's checkpoint | Later, with metadata sync |
| SL-07 | Commits, including the sandboxed metadata read, run one at a time under the Hub lock; throughput is not measured | 26.E |
| SL-08 | Staging files of Rejected operations, and of offers never finished, are kept with no sweep | Later; the files are listed by the store reconciliation |
| SL-09 | Chunk size, offer size and offline periods are Assumptions A-SY01 to A-SY04 (confidence Low) | 26.E measurements |
| SL-10 | Sync runs only when the user presses Send; no background sync | Android work, 02.4 |
| SL-11 | The Device hashes each pending file again before offering it | Accepted; it detects a damaged local copy |
| SL-12 | Being at the Hub is one copy at the Standard tier. Nothing is protected; the app and the receipt say so | Protection_Receipt, 02.3 |
| SL-13 | Operation identifiers are kept for good; there is no retention rule | Accepted for Phase 02 (device-sync 2, rule 5 needs at least the longest period) |
| SL-14 | The cross-platform run used one computer through WSL | A LAN run when a second machine is available |

## 10. ADR-012 confirmation proposal

The provisional transport note of ADR-012 (Q4 of 02.1) said it is confirmed or revised at the end of 02.2. Rules 1 to 4, 6, 8 and 9 of ADR-012 section 4 now run on that transport: manifest and revision identifiers (in the reduced form of SB4), session states, stable operation identifiers, chunked transfer with a per-chunk checksum and staging, authority, long offline reconciliation, and no backup deletion (there is no backup yet). Rule 5 is half done (the Ingest_Receipt exists, the Protection_Receipt is 02.3), and rule 7 has nothing to apply to yet (no user or AI metadata).

| Option | Effect |
|---|---|
| (a) Confirm the transport now (HTTP/1.1 over pinned TLS 1.3, JSON control messages, raw chunks); ADR-012 stays `Proposed` and is set `Accepted` when 02.3 adds the Protection_Receipt | The ADR is accepted when all its rules run |
| (b) Set ADR-012 `Accepted` now, with rule 5's Protection_Receipt and rule 7 recorded as not yet implemented | Earlier acceptance, with open items written into an accepted decision |

Agent recommendation: (a).

## 11. For the gate

1. 02-A2, 02-A3, 02-A5 and 02-A8 pass on Windows and Linux; 15 of 15 weakening checks are caught.
2. ADR-012: option (a) or (b) of section 10.
3. The limitations SL-01 to SL-14 are accepted or turned into work.
4. Next: 02.3 starts with the ADR-026 criteria and weights and the spike (G3 of 02.1).

## 12. Reviewer decisions (2026-12-08)

| # | Decision |
|---|---|
| G1 | Gate 02.2 passed: 02-A2, 02-A3, 02-A5 and 02-A8 accepted |
| G2 | ADR-012 option (a): the transport is confirmed now; ADR-012 stays `Proposed` and is set `Accepted` when 02.3 adds the Protection_Receipt |
| G3 | Limitations SL-01 to SL-14 accepted as stated |
