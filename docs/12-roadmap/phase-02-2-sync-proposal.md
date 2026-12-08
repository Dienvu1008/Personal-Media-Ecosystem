# Increment 02.2: Sync and Ingest_Receipt, design proposal

| Field | Value |
|---|---|
| Title | Increment 02.2: Sync and Ingest_Receipt, design proposal |
| Status | Approved. The Reviewer accepted Q1 to Q7 on 2026-12-08 (section 7); 02.2 implementation started |
| Version | 0.2.0 |
| Last updated | 2026-12-08 |
| Linked requirements | [R26](../../.kiro/specs/personal-media-ecosystem/requirements.md) (26.1 to 26.8, 26.14), [R27](../../.kiro/specs/personal-media-ecosystem/requirements.md) (27.2 to 27.5), [R16](../../.kiro/specs/personal-media-ecosystem/requirements.md) |
| Basis | [phase-02-entry-plan.md](./phase-02-entry-plan.md) increment 02.2; [roadmap.md](./roadmap.md) criteria 02-A2, 02-A3, 02-A5, 02-A8; [device-sync-and-ingestion.md](../05-synchronization/device-sync-and-ingestion.md); [deletion-lifecycle-and-purge.md](../05-synchronization/deletion-lifecycle-and-purge.md) sections 2 to 5; [ADR-012](../11-decisions/ADR-012.md) with its provisional transport note; [hub-pairing-v1.md](./hub-pairing-v1.md) |

## 1. What 02.2 must deliver

A paired Device sends the photos and videos of its open library to the Hub. Each revision travels as one operation with a stable identifier, in chunks with a checksum each, and resumes after an interruption. The Hub stages the bytes, verifies them, issues an Ingest_Receipt, and then commits the revision into its own library. The Hub keeps Tombstones, measures each Device's offline time, and makes a Device that was away too long reconcile before it may send anything.

Acceptance in this increment:

| Criterion | Text (roadmap) |
|---|---|
| 02-A2 | The same ingest operation sent twice gives one revision and one Replica, and the second call returns the first outcome |
| 02-A3 | A transfer cut before the last chunk, and a transfer with one corrupted chunk, each commit zero Replicas and zero revisions |
| 02-A5 | A Device beyond its Maximum_Offline_Period that uploads a deleted asset without reconciling is not accepted |
| 02-A8 | An asset set to Hidden or Vault is absent from every surface that exists in the phase |

Not in 02.2: the Protection_Receipt and any Device cleanup (02.3 and 02.4), encryption at rest (K1, 02.3), Android (02.4).

Two of the criteria need things that do not exist yet. 02-A5 needs a deleted asset, so the Hub needs trash and Tombstones. 02-A8 needs a way to set an asset Hidden or Vault, so both the app and the Hub need that command. Both are part of this proposal.

## 2. Design decisions proposed

| # | Decision | Reason |
|---|---|---|
| S1 | **What travels**: every revision of every Active asset in the Device's open library, Original first, then its other revisions in order. One ingest operation per revision. Vault assets are not offered (see S9) | Revisions exist since 26.B; a revision without its Original has no asset to attach to |
| S2 | **Stable operation identifier**: 16 random bytes made by the Device when it first queues a revision, stored in the Device's Catalog, reused on every retry. The Hub records it with the Device id, content hash and outcome. A repeated identifier returns the recorded outcome and applies nothing. The same identifier with another content hash, or from another Device, is refused as a conflict. Identifiers are kept for good in 02.2 | device-sync section 2, rules 1 to 5; INV-006 |
| S3 | **Offer, then chunks**: `POST /v1/ingest` carries the operation id, content hash and size, the chunk size, the SHA-256 of every chunk, the original file name and time, the privacy class and, for a later revision, the Hub asset id. Chunks go as raw bytes in `PUT /v1/ingest/<op>/chunks/<n>`. `GET /v1/ingest/<op>` reports the state and which chunks the Hub holds, so a resumed transfer sends only the missing ones | device-sync section 3; raw bytes for bulk data as planned in D5 |
| S4 | **Chunk size 4 MiB**, SHA-256 per chunk. A chunk whose bytes do not match its declared hash is refused and not kept. Offer bodies may be up to 1 MiB (about 15,000 chunks, 60 GiB per file) | A-ADR12 leaves chunk size open; 4 MiB keeps a phone retry small. The value is an Assumption |
| S5 | **Staging**: chunks are written into one staging file per operation in the Hub's store staging folder, at their offsets. When every chunk is present, the Hub hashes the whole file. A mismatch discards the staged file and the operation goes back to "offered". On a match the file is synced to disk and the Ingest_Receipt is recorded in the same transaction that marks the operation Staged | device-sync 3.4, 4.1; INV-008. The store already has a staging folder and a sweep of old staging files |
| S6 | **Ingest_Receipt**: receipt id, operation id, the Device's asset and revision references, content hash, staging time. It means "the Hub has these bytes, verified" and nothing more. It never says protected, and no code path treats it as protection | device-sync 4.1; R26.7 |
| S7 | **Commit**: right after the receipt, the Hub runs the ingest commit gate: the Device is still Active, the bytes are verified, the operation is new or its outcome is returned, and the asset is not tombstoned. On pass, the staged file goes through the same pipeline as a folder import (store by content hash, metadata read in the sandboxed worker, one transaction) and becomes a new asset, or a new revision of the named Hub asset. Its Replica in the Hub store is recorded as verified. On reject nothing is created and the staged file is kept for investigation | device-sync 4.2; the import pipeline and its isolation already exist and are tested on Linux |
| S8 | **The Hub is a library**: `catalog.db` and `originals/` in the Hub data folder, with the parser worker installed next to `pme_hub`. Metadata the Hub reads from the bytes wins over the Device's (system-derived class). The same bytes from two Devices give two assets sharing one stored object | device-sync section 5, system-derived row; INV-012 |
| S9 | **Privacy**: a command sets an asset Normal, Hidden or Vault, in the app on the Device's own library and with `pme_hub asset` on the Hub, audited. A Hidden asset is offered, stored Hidden at the Hub, and left out of every listing: app timeline, Hub manifest, Hub command-line listings. **A Vault asset is not offered at all until K1 (02.3)**, because the Hub would otherwise hold Vault bytes unencrypted. In 02.2 the privacy class travels only with the offer; changing it after ingest is done at the Hub | INV-005, 02-A8; node-trust 4.5 (Vault keys) |
| S10 | **Trash and Tombstones at the Hub**: `pme_hub asset trash`, `restore` and `delete-now`. Trash moves the asset out of every listing and can be undone. Delete-now commits one Tombstone per revision (asset, revision, Authority_Epoch 1, deletion time, actor, command id), append-only. Tombstoned assets stay Trashed; no bytes are removed in 02.2 | deletion-lifecycle steps 2 and 3, section 2. Replica removal (step 4) needs the replica floor of 02.3 |
| S11 | **Manifest and checkpoint**: every change at the Hub that a Device may need (ingested, trashed, restored, tombstoned) is appended to a change log with a sequence number. `GET /v1/manifest?after=<seq>` returns the changes in the Device's scope (Normal assets only; Hidden and Vault never appear). The Device applies them and confirms with `POST /v1/checkpoint`; the Hub records the checkpoint and that time as the Device's last completed sync. A checkpoint never moves backward | device-sync 1.2 to 1.4 |
| S12 | **Maximum_Offline_Period**: a configured value per Device class, changed only with `pme_hub config offline-period <class> <days>` and audited. Starting values from deletion-lifecycle 3.2: desktop or laptop 90 days, phone or tablet 30 days. The Device class is sent at pairing (Windows and Linux: desktop). Offline time is measured by the Hub from its last completed sync of that Device, or from pairing if it never completed one | deletion-lifecycle 3.1 to 3.3 |
| S13 | **Reconciliation gate**: a Device past its period gets sessions marked "reconciliation required". Until it has fetched the Tombstones and the manifest and confirmed a checkpoint, every offer and chunk is refused with `reconcile-first` and audited. After that, an offer that names a tombstoned Hub asset is refused with `tombstoned`, and the app shows the conflict | deletion-lifecycle 5.2 to 5.4; INV-030; 02-A5 |
| S14 | **Conflict choices in the app**: for a revision whose Hub asset is tombstoned, the user chooses "send as a new asset" (a new operation without the Hub asset id) or "keep only on this device". Nothing is deleted on the Device | deletion-lifecycle 5.4; no Device deletion before 02.4 |
| S15 | **Device sync engine** in `pme_link` (module `sync`). It works on the open library through the single Catalog writer, so in the app it runs on the library's writer thread. Progress events go to the app like import progress. App: "Send to Hub" on the Hub screen, per-asset state on the asset screen ("At the Hub, not yet protected"), and Hide or Move to Vault on the asset screen | ui-shell U4 single writer |
| S16 | **Metadata**: no user-entered or AI metadata exists yet, so 02.2 syncs only bytes, the original name and time, and the privacy class at offer time. The four conflict classes are recorded in the design and applied when the first user-edited field exists | device-sync section 5 |
| S17 | **Object download** (`GET /v1/objects/<hash>`) stays an authenticated stub. No feature reads Hub bytes on a Device in 02.2 | No consumer yet (rule against speculative features) |

## 3. Schema 1.4 (additive)

| Table | Role | Content |
|---|---|---|
| `ingest_operation` | Hub | Operation id, Device id, kind (original or revision), target Hub asset, content hash, size, chunk size and chunk hashes, received-chunk map, original name and time, privacy class, state (Receiving, Staged, Committed, Rejected), receipt id and staging time, outcome asset and revision, reject reason. States only move forward |
| `tombstone` | Hub | Asset, revision, Authority_Epoch, deletion time, actor, command id. Append-only |
| `sync_change` | Hub | Sequence, asset, kind, time. Append-only |
| `offline_period` | Hub | Device class and seconds |
| `device` (new columns) | Hub | Device class, checkpoint sequence, last completed sync time, reconciliation state |
| `sync_offer` | Device | Local revision, operation id, content hash, state, Hub asset and revision ids, the Ingest_Receipt as received, conflict state |

Every change is audited in the existing chain.

## 4. Dependencies

None expected. Everything above uses crates already approved: sha2, rusqlite, tokio, hyper, serde and the existing core crates. If the implementation turns out to need one, it is proposed before it is added (rule E8).

## 5. Questions for the Reviewer

| # | Question | Agent recommendation |
|---|---|---|
| Q1 | Vault assets stay only on the Device until K1 (02.3); Hidden assets are sent and stay Hidden at the Hub (S9)? | Yes |
| Q2 | Deletion in 02.2 only at the Hub, by command (trash, restore, delete now). Automatic Tombstones when trash retention ends, and delete requests sent from a Device, come later (S10)? | Yes |
| Q3 | Maximum_Offline_Period starting values 90 days for desktops and laptops and 30 days for phones and tablets, configurable at the Hub and audited; a Device that never completed a sync counts from pairing (S12)? | Yes, recorded as Assumptions of confidence Low |
| Q4 | The Hub keeps a full library and reads metadata itself in the sandboxed worker, which must be installed next to `pme_hub` (S7, S8)? | Yes |
| Q5 | Chunk size 4 MiB (S4)? | Yes, as an Assumption to measure in 26.E |
| Q6 | Object download stays a stub in 02.2 (S17)? | Yes |
| Q7 | After reconciliation, a revision whose Hub asset was deleted: the user chooses "send as a new asset" or "keep only on this device", and nothing is deleted on the Device (S14)? | Yes |

ADR-012 is confirmed or revised at the end of 02.2, as decided under Q4 of 02.1.

## 6. Plan after approval

1. Decisions recorded; Assumptions entered in the assumptions log.
2. Schema 1.4 with its refusal tests.
3. Hub: ingest operations, staging, receipt, commit gate, Tombstones, change log, offline-period gate; `pme_hub asset` and `config` commands.
4. Device: sync engine in `pme_link`, privacy command on the local library.
5. 02-A2, 02-A3, 02-A5 and 02-A8 as automated tests over real TLS, with weakening checks; a run with the Hub on Linux and the Device on Windows.
6. App: Send to Hub, per-asset state, Hide and Move to Vault, conflict choices.
7. Report, ADR-012 confirmation proposal, gate.

## 7. Reviewer decisions (2026-12-08)

The Reviewer accepted every recommendation of section 5: Q1 (Vault stays on the Device until K1, Hidden is sent and stays Hidden), Q2 (deletion only at the Hub by command in 02.2), Q3 (offline periods 90 and 30 days, from pairing when no sync completed), Q4 (the Hub keeps a full library and reads metadata in the sandboxed worker), Q5 (chunk size 4 MiB), Q6 (object download stays a stub) and Q7 (conflict choices, no deletion on the Device). The values of Q3 and Q5 and the offer size limit are recorded as Assumptions A-SY01 to A-SY04 in the [assumptions log](../10-validation/assumptions-log.md), confidence Low.
