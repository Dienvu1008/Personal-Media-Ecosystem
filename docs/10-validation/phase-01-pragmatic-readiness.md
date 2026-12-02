# Phase 01 Pragmatic Readiness Assessment and Transition Plan

| Field | Value |
|---|---|
| Title | Phase 01 Pragmatic Readiness Assessment and Transition Plan |
| Status | Draft |
| Version | 0.1.1 |
| Last updated | 2026-11-30 |
| Linked requirements | [R19](../../.kiro/specs/personal-media-ecosystem/requirements.md) (19.1, 19.2, 19.11), [R24](../../.kiro/specs/personal-media-ecosystem/requirements.md) (24.1, 24.6), [R25](../../.kiro/specs/personal-media-ecosystem/requirements.md) (25.4) |

## 1. Executive assessment

**Where the Blueprint stands.** The Blueprint has been through an extended period of architectural planning and three remediation cycles (Reviewer remediation tasks 19 to 21, recorded in the [change register](./change-register.md)). The [final report](./final-report.md) verdict on the repository state of 2026-11-30 is **NOT READY for Roadmap_Phase 01**: 0 of 11 acceptance groups passed (87 PASS, 11 FAIL, 23 PENDING, 7 BLOCKED-RD-05 of 128 checks), 26 High risks with 0 Reviewer acceptances, RD-05 open, 88 of 108 decision-register rows open. That verdict stands; this document does not reopen it.

**What Phase 01 is.** Phase 01 is intentionally narrow: one Device, Mode A, local catalog, import and basic browse, with the ingest gate and tier assignment. No network, no Hub, no sync, no backup, no replication, no encryption, no AI, no Vault data, and no claim that the library is protected (section 3). The narrowness is the design: each phase proves only what it builds.

**The central finding.** Almost all of the failing checks, open decisions and open risks do **not** block Phase 01. They belong to Phase 02 to Phase 08 machinery (Hub, receipts, backup, replication, failover, mobile, AI) that a single-Device, no-network, no-backup phase never touches. The per-item reasoning is in sections 5 (blocker triage), 7 to 10 (decision bundles, risks, assumptions, checks) and 11 (RD-05 and O-2).

**The minimum sufficient blocking surface.** The new Phase 01 entry gate (section 14) requires only: the six Phase 01-exposed High-risk Reviewer dispositions (RK-T01, RK-T02, RK-T05 scoped to its measurement aspect, RK-S05, RK-C04, RK-C03), a few hygiene items (the authorized Author pass: stray file, `__pycache__`/`.pyc`, dates, index rows), and the Phase 01-exposed ADR and check items (the corrected 01-A4 target, the missing spike/fuzzing criteria, the Phase 01 read-model and test-design artifacts). Nothing else in the 128-check, 263-assumption, 88-decision mass gates the start.

**RD-05 and O-2.** Neither blocks Phase 01 at all. Every RD-05 sub-decision and the O-2 Critical 1-hour RPO capacity gap concern Backup_Subsystem and Recovery_Point machinery first enforced in Phase 03. The only Phase 01 obligation is that the Catalog schema version and the asset/revision/replica aggregate shape must not preclude the later designs (two constraints carried into the Phase 01 design, section 12).

**The foundation is sound.** The core invariants Phase 01 enforces (INV-001, INV-012, INV-016), the ingest gate with tier assignment, the storage-abstraction boundary (ADR-024, Accepted) and the schema-versioning commitment (offline versioning, three version numbers from the first release) are all in good shape: their supporting checks (C-03, C-04, C-08 to C-10, D-02 to D-05, G-05/G-06/G-08, K-06) are PASS. The Blueprint is a sound foundation to build Phase 01 on.

**Conclusion.** Phase 01 can proceed once the entry gate is passed: the Reviewer records the six dispositions (mitigation, verification or acknowledgment, per section 5.1.1) with their conditions, authorizes the hygiene pass, and approves the gate checklist (section 16 lists exactly those decisions). Everything else stays honestly open at its own phase gate.

## 2. Role of this proposal

This document is written by the Author as decision support. It proposes; it does not decide. No Reviewer authority is exercised here: no check result is changed, no risk is accepted, no ADR status moves, no document other than this one is touched. The Reviewer's mission principles apply throughout: progressive validation, minimum sufficient architecture, safety is non-negotiable (the invariants marked "first enforced" in Phase 01 are enforced for real, not deferred), explicit uncertainty (every guess is labelled), and phase-specific readiness (a gap that belongs to Phase 03 is not a Phase 01 blocker, and must not be smuggled in either direction).

### 2.1 Reconciliation of open-decision counts (59 / 88 / 89)

Three figures have circulated. They count different things, and none of them is wrong at the moment it was taken.

| Figure | What it counted | When |
|---|---|---|
| 59 | Open rows in the reviewer-remediation-plan decision register as it stood after task 21.5, before task 21.20 expanded the register with new decision rows (D-28 to D-38 and the per-risk D-09 rows). | End of task 21.5 |
| 88 | Open rows in the register as of 2026-11-30 after task 21.20 (108 total rows, 20 Decided, 88 Open). | Task 21.20 |
| 89 | A recount that includes one Decided row whose decision text contains the word "open" ("Decided for all but RD-05, which is open"). Counting by substring rather than by the status cell over-counts by one. | Reviewer recount |

**Authoritative counting criteria** (reproducible: parse the decision-register table in [reviewer-remediation-plan.md](./reviewer-remediation-plan.md), one row per table line beginning `| D-`, `| O2-`, `| LD-` or `| RK-`; the status is the third column, matched exactly, not by substring):

| Level | Count |
|---|---|
| Total register rows | 108 |
| Decided rows | 20 |
| **Open rows** | **88** |
| — top-level decisions (D-00 to D-38) | 38 (10 Decided, 28 Open) |
| — sub-decisions (D-xx-letter, D-05a-x, LD-1 to 6, O2-1 to 7) | 44 (10 Decided, 34 Open) |
| — individual risk disposition records (D-09/RK-…, 26 High risks) | 26 (all Open, as "Reviewer acceptance: Pending") |

No historical record was modified to produce this reconciliation. The 59 figure is historical and correct for its date; the 89 figure is a counting artifact; **88 is the authoritative current open count**.

The verdict of the [final report](./final-report.md) stands. What this document adds is the per-item answer to the question the verdict does not answer: which of the open items actually bear on Phase 01, and which belong to later gates. That classification is itself a proposal for the Reviewer to confirm or overturn. Structure: section 3 states the authoritative Phase 01 scope; sections 4 to 6 draw the dependency map, triage the blockers and derive the minimum architecture (TASK A, D); sections 7 to 11 dispose of the open mass (decision bundles, 26 High risks, 263 Assumptions in 14 families, 41 non-PASS checks) and count the result (TASK B); sections 12 to 15 carry the RD-05/O-2 disposition (TASK C), the validation levels (TASK E), the entry gate (TASK F) and the vertical slice (TASK G); section 16 lists the Reviewer decisions the entry gate needs; section 18 states what remains open and why that is acceptable.

Disposition codes used throughout:

| Code | Meaning |
|---|---|
| A | Must resolve before Phase 01 starts |
| B | Validate during Phase 01 implementation (Phase 01 exit evidence) |
| C | Provisional, with a named guardrail |
| D | Defer to a named later phase gate |
| E | Reassess scope (park with the phase gate that re-reads necessity) |
| F | Not applicable to Phase 01 (no action, no gate) |

## 3. Phase 01 authoritative scope

The authoritative scope is [roadmap section 5.2](../12-roadmap/roadmap.md#52-phase-01-local-media-foundation). The field values are quoted from that section so that later sections of the consolidated proposal can cite one source.

- **Objective (quoted):** "A user can import and manage a media library on one Device with no network and no account, with Originals never modified."
- **Scope (quoted):** "One Device, Mode A. Catalog, Asset, Revision, Component and Replica aggregates. Local storage of Originals. Media discovery and local import. The ingest gate with tier assignment. Derived content kept apart from Originals. Basic browse of imported media."
- **Non-goals (quoted):** "No Hub. No sync, pairing or Device cleanup. No backup beyond what the user does by hand. No replication. No encryption of the library (K1 starts in Phase 02). No AI. No Vault data. No claim that the library is protected."
- **Modules (quoted):** "`catalog-core`, `governance-kernel` (ingest gate, audit), `storage-abstraction` (local driver), plus the application and presentation shell."
- **Invariants (quoted):** "INV-001 (first enforced), INV-012 and INV-016 (first enforced). Verified through FF-001, FF-012, FF-016 (A)." Per [invariants.yaml](../03-governance/invariants.yaml): INV-001 "Indexing must never modify original media"; INV-012 "The system must not merge logically distinct assets solely because content hashes match"; INV-016 "Every committed asset must have a defined protection policy."
- **Deliverables (quoted):** "A Device build of the Catalog and import path. Reference dataset runs RD-S and RD-M for Catalog size (ADR-006). The UI technology and core decision confirmed or reopened (ADR-001, ADR-002). Originals immutability mechanism implemented (ADR-008). Asset and Replica model implemented (ADR-007). Deduplication approach implemented (ADR-016). Storage abstraction local driver (ADR-024)."
- **Acceptance (quoted):** 01-A1 (Originals unchanged, open-for-write refused), 01-A2 (equal checksums, no pairing rule: two Media_Assets, no merge), 01-A3 (tier assignment fails: no commit, zero committed assets without a tier), 01-A4 (offline operation on the Small Library Scenario with Catalog p95 targets met or measured against), 01-A5 (source folder byte-identical after import).
- **Exit criteria (quoted):** 01-A1 to 01-A5 pass; FF-001, FF-012 and FF-016 A criteria pass and the R criteria of INV-001, INV-012 and INV-016 re-read; the Catalog benchmark replaces or confirms the Assumptions of RK-T02 and ADR-006 moves to a Reviewer-recorded status; the posture display shows single-copy, unreplicated.

Mode A is the Standalone Device mode of [operating-modes section 3.1](../02-architecture/operating-modes.md#31-mode-a-standalone-device). The risks the roadmap assigns to Phase 01 are RK-T01, RK-T02, RK-T08, RK-S05, RK-P05, RK-C04 (roadmap 5.2 "Risks" row), with the single-copy state explicitly recorded as a known gap closed from Phase 02 for Hub-held media.

## 4. TASK A — Phase 01 dependency map

Five lists. An item appears in exactly one list at a time; the list states what Phase 01 does with the item, not whether the item is good architecture.

### 4.1 List 1 — Direct Phase 01 dependencies (Phase 01 actually needs these)

| Dependency | Why Phase 01 needs it | Source |
|---|---|---|
| INV-001, INV-012, INV-016 + FF-001, FF-012, FF-016 | The three invariants "first enforced" in Phase 01, verified through their fitness functions. 01-A1 to 01-A3 are their acceptance tests. | roadmap 5.2; invariants.yaml |
| `catalog-core` (Catalog, Asset, Revision, Component, Replica aggregates) | Every Phase 01 capability is a Catalog operation. | roadmap 5.2 "Modules" |
| `governance-kernel` reduced to the ingest gate with tier assignment plus the audit log | INV-016 and the Commit_Gate condition: "passes only if a Protection_Tier is assigned" (X2, media-discovery 3.2 step 4). | media-discovery 3.2; roadmap 5.2 |
| `storage-abstraction` local driver | Originals are written once and never modified; the driver is the only writer. | ADR-024 (Accepted); roadmap 5.2 |
| Media identity model (content-addressed identity, checksum on write, pairing rules, Provenance_Status) | Import by copy, Asset/Revision creation, the "no merge on checksum alone" capability. | domain-lifecycle sections 1.2, 1.3, 3; media-discovery 3.2, 5, 6, 7 |
| ADR-001 (UI technology) and ADR-002 (Shared core technology), both Proposed | Phase 01 is the phase that confirms or reopens them; they gate the presentation shell and the core binding. | roadmap 5.2 Deliverables; ADR index |
| ADR-006 (Database choice), Proposed | The Catalog store choice; 01-A4 measures it on RD-S/RD-M and the exit criterion moves its status. | roadmap 5.2 Deliverables and Exit |
| ADR-007 (Asset versus Replica modeling), Proposed | The aggregate model Phase 01 implements. | roadmap 5.2 Deliverables |
| ADR-008 (Originals immutability mechanism), Proposed | 01-A1 and INV-001 depend on the mechanism, not on intent. | roadmap 5.2 Deliverables |
| ADR-016 (Deduplication approach), Accepted | "Deduplication approach implemented" is a deliverable; dedup must coexist with INV-012. | roadmap 5.2 Deliverables; ADR index |
| ADR-024 (Storage abstraction), Accepted | The local driver and the port the later drivers attach to. | roadmap 5.2 Deliverables |
| Catalog schema versioning from the first release | Quoted from the Data migration row: later phases migrate the schema "under the offline, versioning and migration rules". | roadmap 5.2; offline-versioning-migration |
| Untrusted-parser isolation (RK-S05) | "Media files are untrusted input. Parsers are isolated from key material." The roadmap's Security row makes this a Phase 01 statement. | roadmap 5.2 Security; risk-register RK-S05 |
| Derived content separation | "Derived content kept apart from Originals" is in Scope; 01-A1 covers it. | roadmap 5.2 Scope |
| Posture display | "Posture display: single-copy, unreplicated" is a capability and an exit criterion. | roadmap 5.2 Domain capabilities, Exit |
| Benchmark plan reference datasets RD-S, RD-M and the Catalog SLO rows (SLO-01 to SLO-03 targets, benchmark B-01 to B-03) | 01-A4 requires the runs and the p95 comparison. | sensitivity-benchmark-slo sections 5.3, 5.4, 6.2 |
| RD-04 date convention and the five-field header | Process hygiene that keeps the Phase 01 record auditable. | reviewer-decisions; CONVENTIONS |

### 4.2 List 2 — Boundaries Phase 01 must PRESERVE although the feature is later

These are the load-bearing walls. Deferring the feature is allowed; deferring the boundary is not, because every later phase is cheaper to build when the boundary already exists, and more expensive to retrofit after data exists.

1. **Original immutability (INV-001 / ADR-008).** Enforced in Phase 01 for its own sake; preserved forever.
2. **Content-addressed identity.** Component and Replica identity is by content hash, so dedup (ADR-016) and replication (Phase 04) reference the same object identity. If Phase 01 invents a path-based identity, Phase 04 cannot attach.
3. **Catalog schema version from the first release.** A schema without a version cannot be migrated under the offline versioning rules; the Phase 02/03 migrations become one-way doors.
4. **No-merge rule (INV-012).** Two files, equal hashes, no pairing rule: two Media_Assets. The dedup implementation (ADR-016) stores one copy of the bytes but never collapses the asset identity.
5. **Tier assignment inside the ingest transaction.** 01-A3: an ingest whose tier assignment fails does not commit. A post-commit tier backfill would make INV-016 unenforceable later under concurrent Hub ingestion.
6. **Storage-abstraction port (ADR-024).** The local driver implements the port; the Interim_Backup (Phase 02), Backup_Repository (Phase 03) and remote Replica (Phase 04) targets attach at the port, not by forking the write path.
7. **Derived content separation.** Thumbnails, previews and extracted metadata live outside Originals storage. Preserved so that no later phase's read model ever writes into an Original.
8. **Posture honesty.** The display says single-copy, unreplicated, no claim of protection. This is the same honesty discipline that later forces "interim copy, restore tested" and "not ransomware-resilient" wording; it is learned or lost in Phase 01.
9. **Append-only local audit log.** The audit entries that Phase 02 turns into per-command Hub audit (02-A1) grow from the Phase 01 local log; an overwrite-capable log cannot be hardened later without losing the record.
10. **Single-writer repository discipline.** One process owns the Catalog write path. Epoch and lease machinery is unnecessary now, but the write path must be the only one, so that fencing (Phase 04) constrains a path that never multiplied.

### 4.3 List 3 — Dependencies validatable DURING Phase 01 implementation

Phase 01 is a measurement phase for these; the roadmap expects their Assumptions to be replaced by values (roadmap 5.2 Exit; final report section 12 item 6).

- **Catalog size and performance on RD-S/RD-M (RK-T02, ADR-006).** 01-A4 is the measurement; the exit criterion explicitly replaces or confirms the RK-T02 Assumptions.
- **SQLite choice (ADR-006).** Moved from Proposed to a Reviewer-recorded status by the Phase 01 exit. The repository interface (RK-T02 mitigation: "Hide the store behind a repository interface") keeps the swap possible if the benchmark fails.
- **Dedup thresholds (ADR-016).** Byte-level savings on the reference datasets and the no-merge interaction are observable in Phase 01.
- **UI framework (ADR-001) and core binding (ADR-002).** Confirmed or reopened by Phase 01. The risk-disposition notes a missing per-platform spike criterion for RK-T01 (risk-disposition section 4.2: "A per-platform spike (read the media library, run a background task, call the core). 01-A1 to 01-A5 test other things.") — a proposed roadmap amendment the Reviewer has not approved.
- **Parser isolation and fuzzing posture (RK-S05).** The isolation spike and fuzzing are Phase 01 work; the disposition records that 01-A1 "checks that indexers do not write Originals. It does not test parser isolation."
- **Capacity_Model top sensitivity inputs that need only a photo library or disks** (benchmark plan B-07, B-08, B-10; roadmap and sensitivity-benchmark-slo section 6.1: benchmarks that need only disks, networks or a photo library "can run earlier, on bare hardware"), which feed RK-T05's measurement debt.
- **SLO-02/SLO-03 latency targets in the Phase 01 shape** (browse is in scope; search arrives with the index, so only the browse target is a Phase 01 measurement, per B-02).

### 4.4 List 4 — Later-phase-only dependencies

Phase 01 must not build these, and their open state is not a Phase 01 blocker (section 5 shows the per-item reasoning).

- Sync protocol, manifests, checkpoints, resumable chunked transfer (ADR-012, ADR-013, Phase 02).
- Ingest_Receipt and Protection_Receipt issuance (Phase 02; 02-A2, 02-A4).
- Authority epochs, leases, fencing, split-brain prevention (ADR-022, ADR-023, Phase 04; F-01/F-02 open decisions D-28/D-29).
- Run liveness for backup runs (O-1, LD-1 to LD-6; Phase 03).
- Recovery_Point six-state lifecycle and VALIDATED semantics (Phase 03; RD-05).
- K1/K2 key management and ADR-026 crypto library selection (Phase 02 and Phase 03; D-11 open).
- Replication, scrubbing, repair, failover, distributed health model (Phase 04; ADR-018, ADR-025).
- AI runtime, AI_Provenance, consent (Phase 07; ADR-009, ADR-014).
- RPO/RTO commitments for any tier (Phase 03 owns the first RPO proof; Phase 01 makes none).
- Device pairing, revocation, offline reconciliation, Maximum_Offline_Period (Phase 02 and Phase 05).

### 4.5 List 5 — Requirements possibly unnecessary for the current product scope (classify only; nothing is deleted)

Each is a "reassess scope" candidate with a reason. None is removed by this proposal; each is parked with the phase gate where its necessity should be re-read. The scope risk that covers over-engineering is RK-C02 ("The Blueprint is larger than a household product needs"), whose contingency is "Cut optional topologies and tiers from the first release. Keep the documented ones as later phases."

| Candidate | Reason it may be unnecessary | Reassess at |
|---|---|---|
| Multi-site topology F and complete-site-loss machinery (runbook 08, site-loss scenarios) | A single-household, one-site deployment may never need cross-site RPO; topology F is the most expensive cell of the deployment-topology matrix. | Phase 03 entry, with the RPO/RTO matrix review (D-19) |
| Ceph/MinIO-adjacent distributed-storage scale machinery (research docs feeding Phase 04 placement and scrubbing at cluster scale) | A household Ecosystem likely never runs a storage cluster; the storage-abstraction remote drivers may only ever face object storage and local disks. | Phase 04 entry |
| AI runtime detail (ADR-014 per-platform runtimes, model set, six task SLOs) | AI is optional and off by default in the product vision; the runtime detail is large relative to a local-first library. | Phase 06/07 entry, before any AI build |
| NAS power-matrix cells (platform-capability-matrix sleep/suspend/wake cells for NAS hosts, RK-P05 detail) | Only matters if a Hub runs on a NAS; if the Ecosystem stays single-Device-plus-one-Hub on desktop hardware, the matrix rows are dormant. | Phase 02 entry (Hub platform choice) |
| Witness/quorum machinery for topology B split-brain (failover section 6.1) | Irrelevant below two nodes plus witness; a household may cap at two nodes. | Phase 04 entry |
| Detailed tier-row-3 (Important/Critical below-minimum) accounting (DD-06) | The household may run everything at Standard/Critical with no row-3 exposure; the accounting is Phase 02 policy anyway. | Phase 02, with DD-06 |

Classification only. The Reviewer may keep every item; each is documented as a later phase, which is the contingency RK-C02 already names.

## 5. TASK A (continued) — Blocker triage

The final report blocks Phase 01 on: 11 failing checks, 23 PENDING, 7 BLOCKED-RD-05, 26 High risks without acceptance, RD-05, and 4 failing mechanical validations, within 88 open decision-register rows. The question per item: does it actually block Phase 01, or does it belong to a later gate? "Blocks Phase 01" below means: without it, Phase 01 cannot honestly start, or cannot honestly exit, or it removes a safety boundary that Phase 01 enforces.

### 5.1 J-08 — Reviewer disposition of the 26 High risks

**Does it block Phase 01: YES — but only through the Phase 01-exposed subset.** R24.6 requires every open Critical or High risk to have a recorded Reviewer acceptance before the phase starts. That gate is real and cannot be worked around by this document. The pragmatic reading is which of the 26 actually touch Phase 01.

Of the 26 High risks, the ones exposed by Phase 01 (cross-referencing risk-disposition section 4 table and roadmap 5.2):

- **RK-T01** (Flutter/Rust core platform access) — Phase 01, exposure 6, proposed "Mitigate further". Phase 01 builds the shell and the core binding; residual risk is real on day one. Blocks.
- **RK-T02** (SQLite/FTS5/sqlite-vec scale) — Phase 01, exposure 6, proposed "Defer" (the risk itself is deferred to measurement, not to a later phase: 01-A4 is the test). Blocks.
- **RK-S05** (media parser exploit) — Phase 01, exposure 6, low detectability, proposed "Mitigate further". Phase 01 ingests untrusted files. Blocks; and the disposition records a missing criterion (the parser-isolation spike and fuzzing that 01-A1 does not cover), so the acceptance should carry that condition.
- **RK-C04** (Blueprint not validated by an implementation) — Phase 01, exposure 6, proposed "Retain". Phase 01 is precisely the first implementation; the risk exists until Phase 01 runs. Blocks, on the three conditions the disposition lists.
- **RK-T05** (Capacity_Model inputs unmeasured, tier RPO/RTO unreachable) — phase "RD-05 O-2, then Phase 01". The RPO half is Phase 03; the measurement half is Phase 01 (top sensitivity inputs B-07, B-10). Blocks in its measurement aspect only; the O-2 capacity-gap aspect belongs to the Phase 03 design and should be accepted for Phase 01 start with that scoping recorded.
- **RK-C03** (roadmap ratings are Assumptions) — "Each phase boundary". Touches Phase 01 at its exit review. Blocks only at the exit, not at the start.

The other 20 High risks carry Phase 02 to Phase 08 phases (risk-disposition section 4: RK-T03/T06 Phase 04/05, RK-D01 to D08 Phase 02 to 04, RK-S01 to S04 Phase 02 to 03, RK-S07 Phase 07, RK-P01/P02 Phase 05, RK-C01 Phase 03/04, RK-O01 to O04 Phase 03/04). None is exposed by a single-Device, no-network, no-backup phase: their failure modes need a Hub, credentials, backup repositories, replication or AI, none of which exists in Phase 01. Acceptance of those 20 before Phase 01 would be acceptance of documentary adequacy for systems Phase 01 never builds; the honest gate for each is its own phase entry. This scoping is a proposal the Reviewer must record (it is exactly decision D-09, applied per risk).

Note on the two remaining roadmap-named Phase 01 risks: **RK-T08** (missing decoder / unreadable Live or Motion Photo pair) is rated L Medium, I Low — not High, so it does not enter the R24.6 set; its mitigation ("Never alter Originals. Show a placeholder and keep the file") is Phase 01 behavior. **RK-P05** (firewall/sleep/container limits on desktop and NAS) is rated Medium/Medium, not High; its Phase 01 content is only the desktop-listener part. Both are register-tracked but not J-08 blockers.

**Gate where the non-Phase-01 risks belong:** each risk's own phase entry, per its register row.

### 5.1.1 Per-risk disposition of the six Phase 01-exposed risks

"Disposition" and "acceptance" are not equivalent. A disposition records the Reviewer's chosen treatment: mitigation, avoidance, acceptance of residual, or verification-driven deferral. Blind acceptance is appropriate for at most one of the six. The per-risk table:

| Risk | Blocks entry or exit | Appropriate disposition | Evidence required | Reviewer decision | Reversible |
|---|---|---|---|---|---|
| RK-T01 (Flutter/Rust platform access) | Entry (the stack is chosen when the first line is written) | **Mitigation** via the Phase 01 spike and benchmarks; residual noted, not accepted blind | Spike result on the Phase 01 target platform; benchmark B-01 arm | Record "proceed under mitigation" with the residual (UI binding fragility) stated | Yes — ADR-001/002 reopen cheaply before Phase 02 |
| RK-T02 (SQLite/FTS5 scale) | **Exit** (01-A4 measures it) | **Verification** — measure, then decide; not acceptance at entry | 01-A4 benchmark on RD-S and RD-M, p95 targets | If the measurement misses, decide whether ADR-006 reopens (databases swap before Phase 02 at moderate cost; the schema-version rule eases it) | Yes, before Phase 02 |
| RK-T05 (unmeasured capacity inputs), measurement aspect | Exit (the top inputs are replaced by 01-A4 data) | **Verification** — replace A-CM inputs with measured values | 01-A4 benchmark report | Confirm the replaced inputs; the O-2 half stays Phase 03 | Yes |
| RK-S05 (media parser exploit) | **Entry** (the isolation design must exist) and exit (fuzzing) | **Mitigation** — LEVEL 1 isolation design before implementation; acceptance only of the residual after isolation is verified | Parser-isolation design; fuzz harness run in Phase 01 | Record the isolation approach as sufficient, or require a stronger boundary (process isolation) | Partly — a shipped weak boundary is costly to retrofit; the design choice is reversible, the released code less so |
| RK-C04 (Blueprint not validated by implementation) | Entry (the risk is live until Phase 01 runs) | **Acknowledgment, not acceptance** — Phase 01 is itself the mitigation; the residual shrinks as 01-A1..A5 pass | Phase 01 exit criteria 01-A1..A5 | Record the acknowledgment with the exit criteria as the risk-reduction plan | N/A (the disposition dissolves at exit) |
| RK-C03 (roadmap ratings are Assumptions) | **Exit** (exit review re-checks ratings) | **Verification** — re-read the ratings at exit against measured effort | Exit review record | Confirm or adjust the complexity ratings | Yes |

None of the six requires acceptance as its primary treatment. What the entry gate actually needs is a **recorded Reviewer disposition per risk** — mitigation, verification or acknowledgment — with the residual stated where one remains. The gate item is therefore re-worded from "six acceptances" to "six dispositions" throughout this document (see the correction note in section 17).

### 5.1.2 R24.6 normative authority — the dependency the scoping creates

R24.6 is quoted verbatim in [requirements.md](../../.kiro/specs/personal-media-ecosystem/requirements.md), Requirement 24, criterion 6: "THE final report SHALL state that the Blueprint is ready to begin Roadmap_Phase 01 only when every acceptance group has passed and every open Critical or High risk has a recorded Reviewer acceptance."

The six-risk scoping of J-08 is a **narrowing of that normative gate**, and this proposal cannot apply it silently. Read literally, R24.6 conditions the Blueprint-readiness statement on all 11 groups passing and all 26 open High risks having recorded acceptances. Neither holds. The proposal's position is that R24.6, as written, governs what the *final report* may state about Blueprint-wide readiness, while phase-scoped engineering start-up is a different decision the requirements do not name. That reading is itself an interpretation, and it carries a dependency:

- **If the Reviewer accepts the reading**, no amendment is needed. The final report continues to state NOT READY under R24.6, the register records the per-risk dispositions, and the Phase 01 start decision (D-10) cites both.
- **If the Reviewer rejects the reading**, then starting Phase 01 before all 26 risks have recorded acceptances (or the 11 groups pass) requires an **amendment to R24.6** (Appendix F, next free AM id), redefining the readiness statement as phase-scoped. This proposal does not draft that amendment; it names the dependency.

This is decision **D-39** (new, proposed): *Confirm that Phase 01 may start under the scoped entry gate while the R24.6 Blueprint-readiness statement remains NOT READY, or direct an amendment to R24.6.* The J-08 scope decision (D-12/D-12a) and the six per-risk dispositions (D-09 rows) are recorded together with it.

### 5.2 I-07 — RPO/RTO gaps (I-08 now PASS)

**Does it block Phase 01: NO.** I-07 fails on RPO/RTO gaps recorded across the rpo-rto-matrix, deployment topologies, recovery test plan and runbooks (final report section 11: "Revise topology, RPO or RTO for model findings F1 to F5 and RM-F2 to RM-F10"). Phase 01 makes no RPO commitment: roadmap 5.2 Non-goals — "No claim that the library is protected" — and the posture display states single-copy, unreplicated. No RPO is owed, so no RPO gap is open, in Phase 01. The gaps are Phase 03 design debt (backup and disaster recovery) and Phase 04 (failover). One caveat belongs to Phase 01: the posture honesty boundary (List 2 item 8) exists precisely because the protection does not; the display must not soften while I-07 stays open. **Future gate: Phase 03 entry (RPO/RTO reconciliation, D-19), Phase 04 for failover values.**

### 5.3 K-03 — runbook values

**Does it block Phase 01: NO.** K-03 fails on remaining runbook value issues (runbooks 1 to 13, Phase 03 drill targets). Phase 01 has no failure runbook to execute: there is no Hub, no repository, no replication to recover. RK-O01 (exposure 9, no runbook executed) is likewise a Phase 03 risk by its own disposition. **Future gate: Phase 03 entry, with the baseline drill set (03-A7, 03-A8).**

### 5.4 C-02 — remaining sidecar-wording ambiguity

**Does it block Phase 01: conditionally NO — the residual can be provisional, with one Phase 01-owned caveat.** C-02 fails on the sidecar wording of media-discovery section 7, SC-MM-07, SC-MM-09, the annotation read model and the Hidden view projection (final report section 11). Phase 01 implements the pairing rules, including sidecars (SC-MM-05, domain-lifecycle 3.4, media-discovery section 7). The honest analysis:

- The Phase 01 no-merge guarantee (01-A2, INV-012) is about checksums, not pairing: equal hashes never merge, and the default pairing outcome is "uncertain pairing awaiting review" (media-discovery 3.2 step 5). The sidecar residual ambiguity — exactly when a stem link is reliable versus when the sidecar is an unattached file — resolves to the conservative branch under uncertainty: "Missing or ambiguous target: the sidecar is stored as an unattached file and is not deleted" (media-discovery section 7 Outcome row). Whatever the final wording, the ambiguous case never merges and never deletes. So INV-012 and 01-A2 are safe under a provisional reading.
- The residual still matters for Phase 01 quality: an over-conservative sidecar rule leaves users with unattached XMP files they must re-pair by hand. That is a usability defect, not a safety defect.
- The annotation read model and Hidden view projection rows are Phase 07 and Phase 08 surfaces; they do not enter Phase 01 at all.

**Conclusion:** not a Phase 01 start blocker. The Author fix (sidecar wording) is scheduled work (final report section 11 assigns it to the Author after authorization) and should land before the Phase 01 exit so SC-MM-05 is tested against final wording; if it does not, Phase 01 implements the conservative branch and records the provisional decision in the assumptions log. **Future gate for the later items: Phase 07 (annotation read model), Phase 08 (Hidden view).**

### 5.5 B-12 — ADR-009 without source

**Does it block Phase 01: NO.** ADR-009 is the AI provenance schema (ADR index; R14.3 to R14.9). AI first appears in Phase 07 (roadmap phase order; RK-T07 and RK-S07 are Phase 07). The defect (no Basis source for ADR-009, decision D-24) is documentation debt in a decision Phase 01 does not implement. **Future gate: Phase 06/07 entry; the Author fix can proceed any time after authorization.**

### 5.6 C-06 — Read_Model register completeness (and C-07)

**Does it block Phase 01: partially — YES for the rows Phase 01 uses, NO for the rest.** C-06 fails because two named read models (annotation read model, Hidden view projection) lack register rows and two rows are malformed (group-C-D C-06 observation). Phase 01 builds Device-side read models: the timeline/browse projection and the thumbnail cache, both of which now have rows after register row 21.7. What Phase 01 needs is: source of truth (the Catalog), rebuild procedure (re-derive), staleness limit, and the non-writer rule for its own projections. The missing rows are later-phase surfaces. **Verdict:** Phase 01 start is not blocked, but the Phase 01 read models must be registered with the three fields before exit, and the malformed rows should be repaired in the same Author pass as C-02. **Future gate: Phase 07/08 for the missing rows.**

### 5.7 F-02, F-01 — failover promotion checks and keys epoch

**Do they block Phase 01: NO.** D-29 (promotion health and catalog-currency checks) and D-28 (keys epoch) are Phase 04 decisions (failover, ADR-022/023). Phase 01 has one process and no key material. **Future gate: Phase 04 entry.**

### 5.8 J-03, J-04, J-09, J-10 — roadmap criteria, ADR-026 sequencing, log fields

- **J-03 (stale roadmap criteria, five criteria, D-38):** partially Phase 01-relevant. If any of the five ranges touches the Phase 01 acceptance section (the 01-A4 SLO comparison), the Phase 01 exit must use the corrected values; otherwise Phase 03+. The Reviewer should confirm which of the five touch Phase 01 when deciding D-38. Treated as a Phase 01-exit caveat, not a start blocker.
- **J-04 (ADR-026 selection and K1 sequencing, D-11):** NO. ADR-026 (cryptographic library, Proposed, Confidence Low, no library selected) gates K1, and K1 is Phase 02 (roadmap 5.2 Non-goals: "No encryption of the library (K1 starts in Phase 02)"; Phase 02 rules item 5). Phase 01 holds no key material, so no library choice constrains it. **Must resolve before Phase 02.**
- **J-09 (assumptions log lacks validation-plan field) and J-10 (unverified-claims index lacks validation-action field, D-17):** NO. Process-bookkeeping defects. Phase 01's own measurements will populate the top-ranked Assumptions anyway (final report section 10: the Capacity_Model inputs are "the first to measure"). The fields should exist so Phase 01 can record its measurements against them — an Author edit after authorization, not a start blocker.

### 5.9 Stray file, BOM/pycache, dates, K-10, K-11

- **K-10 (headers/dates, D-04a/D-04b/D-13):** NO for Phase 01 start. Housekeeping: 7 future-dated headers, 7 placeholders, one Status value without a comma. Nothing in it touches safety or Phase 01 content. Should be fixed in the general Author pass.
- **K-11:** PASS already (index completeness).
- **Stray file** `docs/00-product/rd-05-run-liveness-proposal.md` and the `__pycache__`/`.pyc` (D-20 series, cleanup-scope-proposal options A to D): NO. Mechanical hygiene. The stray file is un-indexed and must eventually be moved or indexed, but nothing in Phase 01 depends on it.
- **BOM/CRLF census (validation 13):** NO. Encoding state changes are housekeeping (D-20c).

All classified as pre-Phase 01 housekeeping, not safety blockers. They are the cheapest items on the board and their resolution costs nothing but an authorized Author pass.

### 5.10 DD-06 — Important/Critical below minimum on tier row 3

**Does it block Phase 01: NO.** DD-06 is a Phase 02 policy decision (restore-and-protection-policy section 10 item 1; reviewer-decisions section 5.1: "Important and Critical assets below minimum on tier row 3 during Phase 02"). It concerns how the Hub treats tier-row-3 shortfalls during Phase 02, after receipts exist. Phase 01 assigns the default Standard tier in the ingest transaction and makes no protection claims. **Future gate: Phase 02 entry.**

### 5.11 RD-05 — Recovery_Point machinery

**Does it block Phase 01: NO, with two non-negotiable caveats.** Every RD-05 sub-decision — guarded INVALID transitions, G1-C confirmations, deadline parameters, run liveness O-1, the O-2 Critical RPO capacity gap, AM-16 — is about the Backup_Subsystem and the Recovery_Point lifecycle, first enforced in Phase 03 (roadmap 5.4). The seven BLOCKED-RD-05 checks (C-05, D-01, G-03, G-04, G-10, I-09, K-12) are Group C, D, G, I and K checks on backup and lifecycle documents. Phase 01 contains no Recovery_Point, no backup run, no repository.

The caveats, which are List 2 boundaries restated:

1. **The Catalog schema must not preclude them.** Recovery_Points reference Catalog snapshots by schema version (roadmap 5.4 Data migration: "The Catalog schema version of each Recovery_Point is recorded"). Phase 01's schema therefore carries its version and keeps the asset/revision/replica shape that later Recovery_Point manifests walk. This is List 2 item 3 and the roadmap's own Data migration row.
2. **The asset model must not preclude them.** The Replica aggregate exists in Phase 01 (roadmap 5.2 Scope) with exactly one local replica per asset; the model must allow the Phase 04 placement and the Phase 03 backup references to add rows, not to reshape identity.

None of the RD-05 sub-decisions affects a Phase 01 component. **Future gate: Phase 03 entry; RD-05 must be decided and AM-16 created before the Phase 03 design is final, and the O-2 gap before any Critical-tier RPO is promised.**

### 5.12 Blocker triage summary

| Item | Blocks Phase 01? | Where it belongs |
|---|---|---|
| J-08 (26 High risks) | Yes, via the Phase 01-exposed subset: RK-T01, RK-T02, RK-S05, RK-C04 at start; RK-T05 (measurement aspect) at start, RK-C03 at exit | Other 20: each risk's own phase entry (D-09 per-risk) |
| I-07 (RPO/RTO) | No | Phase 03 (D-19), Phase 04 |
| K-03 (runbook values) | No | Phase 03 |
| C-02 (sidecar wording) | No (conservative branch is safe); Author fix before Phase 01 exit | Annotation read model: Phase 07; Hidden view: Phase 08 |
| C-06 (Read_Model register) | Only the Phase 01 rows (timeline, thumbnails) | Missing rows: Phase 07/08 |
| B-12 (ADR-009) | No | Phase 06/07 |
| F-01, F-02 | No | Phase 04 (D-28, D-29) |
| J-03 | Only if a corrected range touches 01-A4 | Phase 01 exit caveat; D-38 |
| J-04 (ADR-026/K1) | No | Must resolve before Phase 02 (D-11) |
| J-09, J-10 | No | Author process fix (D-17) |
| Stray file, pyc, BOM, K-10 | No | Pre-Phase 01 housekeeping (D-20 series, D-04a/b) |
| DD-06 | No | Phase 02 |
| RD-05 (all sub-decisions) | No; schema and asset model must not preclude (List 2) | Phase 03 entry |

The resulting Phase 01 start condition, as this proposal proposes it: the Reviewer records acceptances for the Phase 01-exposed High risks (with the missing spike/fuzzing criteria as conditions where the disposition names them), the Author's scheduled C-02/C-06/K-10/housekeeping pass lands, and the two List 2 caveats are written into the Phase 01 design as constraints. Everything else stays at its own gate. This is a proposal; only the Reviewer can convert it into the Phase 01 start decision.

## 6. TASK D — Minimum Phase 01 architecture

Per subsystem: the disposition (implement now reduced / interface only / deferred), the Phase 01 requirement that justifies it, what happens if deferred, whether it protects an essential boundary, and the simpler Phase 01 shape.

| Subsystem | Disposition | Phase 01 requirement (evidence) | If deferred | Boundary protected? | Simpler Phase 01 shape |
|---|---|---|---|---|---|
| Governance kernel | **Implement now (reduced)** | The ingest gate with tier assignment in the transaction (01-A3, INV-016) and the audit log (media-discovery 3.2 step 4; roadmap 5.2 Modules) | INV-016 is unenforceable; 01-A3 fails; no gate exists to harden for Phase 02 receipts | Yes: the Commit_Gate is the boundary every later phase's authority machinery hangs on | Ingest gate (checksum verified, tier assigned, source and provenance recorded) plus an append-only local audit log. No Policy engine (mode selection is fixed Mode A), no CG-04 to CG-09 beyond the ingest and tier rules, no receipt issuance |
| Storage abstraction | **Implement now (reduced)** | Local storage of Originals, driver written once (roadmap 5.2 Scope; ADR-024 deliverable) | Originals have no single controlled writer; ADR-024 drivers cannot attach in Phase 02 to 04 without a rewrite | Yes: the port is the boundary (List 2 item 6) | One local filesystem driver behind the ADR-024 port. No remote targets, no credentials, no versioned object stores |
| Media identity and metadata | **Implement now** | Content-addressed identity, checksum on write, pairing rules, metadata extraction read-only (roadmap 5.2 Domain capabilities; media-discovery 3.2, 3.3) | No dedup, no stable identity for Phase 02 sync to reference; INV-012 cannot be expressed | Yes: content-addressed identity and Original immutability (List 2 items 1, 2, 7) | Hash-on-write, Component and Revision aggregates, four pairing outcomes with the conservative default, extraction that opens read-only into Catalog records |
| Read models | **Implement now (reduced)** | Basic browse of imported media (roadmap 5.2 Scope) | No browse; no posture surface | Yes: non-writer discipline is learned here (C-06) | Timeline projection and thumbnail cache, rebuilt from the Catalog, staleness trivial (same process, in-memory or on-demand), registered per the Read_Model rules |
| Repository write ownership | **Implement now (reduced)** | Single-writer local Catalog (catalog-core; ADR-006) | Concurrent writers corrupt the Catalog; no single authority to fence later | Yes: single-writer discipline (List 2 item 10) | One process owns the SQLite database (or the ADR-006 store) through one repository interface. No epochs, no leases, no fencing tokens; the write path is designed so there is exactly one |
| Synchronization | **Deferred** (no interface work beyond schema versioning) | No sync is a non-goal (roadmap 5.2 Non-goals) | Nothing: Phase 02 builds it whole | Indirectly: the Catalog schema version is what Phase 02 migrates (List 2 item 3) | None. The migration rules document owns the contract |
| Replication | **Deferred** | No replication is a non-goal; posture says unreplicated | Nothing; the single-copy gap is disclosed, not hidden | Yes, via the posture display and the one-replica asset model (List 2 item 8) | None. The Replica aggregate exists with exactly one local row per stored object |
| Backup/recovery | **Deferred** | No backup beyond what the user does by hand (roadmap 5.2 Non-goals) | Nothing; Phase 03 builds it | Yes, via the schema caveat (section 3.11): Recovery_Points must be able to reference Catalog snapshots and asset/revision rows later without identity surgery | None. Posture display carries the honest statement |
| Distributed health monitoring | **Deferred (N/A)** | One process, no network | Nothing: there is nothing distributed to monitor | No | A local log line and the posture display; the Phase 04 health model attaches to the audit log and the storage port later |
| AI services | **Deferred** | No AI is a non-goal | Nothing | No | None |
| Multi-platform integration | **Interface only** | The shared core contract (ADR-002, Proposed) is what Phase 01 confirms or reopens | A platform port in Phase 05 would fork the core | Yes: the core/UI contract (roadmap 5.2 Deliverables) | The Device build runs on one desktop platform; the UI talks to the core through the one binding the spike tests. No platform matrix work |

The test of this shape is the acceptance table: every 01-Ax criterion has a component that satisfies it, and no component exists that no criterion exercises. That is the minimum-sufficient-architecture discipline applied.

### 6.1 Minimum Phase 01 architecture diagram

```mermaid
flowchart LR
  subgraph UI["Presentation shell (ADR-001, Proposed)"]
    BROWSE["Browse / timeline"]
    POSTURE["Posture display: single-copy, unreplicated"]
    IMPORT["Import UI"]
  end
  subgraph CORE["Shared core (ADR-002, Proposed)"]
    DISCOVERY["Media discovery and import"]
    IDENTITY["Media identity: checksum on write, pairing rules, provenance"]
    PARSE["Metadata extraction (read-only, parsers isolated - RK-S05)"]
    GATE["Governance kernel (reduced): ingest gate + tier assignment + append-only audit log"]
    REPO["Repository (single writer): catalog-core store, schema-versioned (ADR-006)"]
    RM["Read models (reduced): timeline projection, thumbnail cache"]
  end
  subgraph STORE["storage-abstraction (ADR-024): local driver"]
    ORIGINALS[("Originals - immutable (INV-001, ADR-008)")]
    DERIVED[("Derived content - separate")]
  end
  UI <--> CORE
  IMPORT --> DISCOVERY --> IDENTITY --> GATE
  GATE -->|commit: tier must be assigned - INV-016| REPO
  IDENTITY -->|bytes written once| STORE
  PARSE -->|read-only| ORIGINALS
  GATE -->|audit entries| REPO
  REPO --> RM --> BROWSE
  REPO --> POSTURE
  DERIVED <-.generated from Originals.- PARSE
```

Dependencies, not data flow, are what matters: the ingest gate is the only committer to the repository; Originals are reachable read-only by the parsers and write-only by the storage driver; the read models never write; the posture display reads the repository, not an assumption.


## 7. TASK B — Open-decision bundles

The decision register ([reviewer-remediation-plan](./reviewer-remediation-plan.md) section 9) has 108 rows: 20 Decided, 88 Open (the register count; the section-10 summary names 86 of them plus sub-rows that the register counts separately — the RD-05 row D-05 is counted once in the summary and per-sub-decision elsewhere). Rather than triaging 88 rows one by one, they group naturally into nine bundles by destination. Every individual id stays visible. The owner is the Reviewer unless delegated. "Reassessment gate" names where the bundle is next examined.

| # | Bundle | Member ids (register rows) | Disposition | Reason | Phase 01 impact | Evidence / validation method | Deferral consequence | Owner | Reassessment gate |
|---|---|---|---|---|---|---|---|---|---|
| 1 | RD-05 core (Recovery_Point guarded transitions, G1-C, parameters, run liveness O-1) | D-05, D-05a-2b, D-05a-2c, D-05a-3, D-05a-4, D-05a-5, LD-1, LD-2, LD-3, LD-4, LD-5, LD-6, D-05a-7, D-05a-8 | D (Phase 03 entry) | All sub-decision objects (Backup_Subsystem state machine, CG-06 evidence table, verification deadline, run leases, `run_seq`, fence tokens) belong to machinery first enforced in Phase 03 (roadmap 5.4). Phase 01 has no Recovery_Point, no backup run, no repository. Section 5.11 verified the two List 2 caveats (schema version, aggregate shape) as the only Phase 01-relevant obligations | None. Phase 01 must only not preclude the Phase 03 design: catalog schema version from first release (ADR-006 store, offline-versioning section 4), and the asset/revision/replica aggregate shape of ADR-007 unchanged | section 12. Before Phase 03 design is final: G1-C confirmations, parameter set, run-liveness option, AM-16 created; seven blocked checks (section 4) then re-run | The seven BLOCKED-RD-05 checks stay blocked; Phase 03 design cannot start until resolved; RK-D04 and RK-T05 stay "Decide first" | Reviewer | Phase 03 entry (AM-16 adoption per D-05a-8) |
| 2 | O-2 RPO capacity gap | O2-1, O2-2, O2-3, O2-4, O2-5, O2-6, O2-7 | D (Phase 03 entry, feeding the Phase 03 design; interacts with RK-T05/RK-D04 acceptance now) | The Critical 1-hour RPO is a backup commitment; Phase 01 makes no protection claim (roadmap 5.2 Non-goals, posture display single-copy). Section 12 carries the five-alternative comparison and the Reviewer questions | None directly. The RPO commitments that fail the necessary test (full re-read 1.25 h to 25.84 h, capacity-gap section 6) bind only a Phase 03 build. RK-T05's measurement aspect is handled in bundle 3 | section 12 five-alternative table; no alternative may be claimed to satisfy 1 h without quantitative evidence; no G1-C adoption, no parameters finalized | A Phase 03 built on an unresolved O-2 either weakens the RPO silently or misses it; the decision questions must be answered before the Phase 03 design is final | Reviewer | Phase 03 entry (with D-19 bundle) |
| 3 | Phase 01-exposed High-risk dispositions | D-09/RK-T01, D-09/RK-T02, D-09/RK-T05, D-09/RK-S05, D-09/RK-C04, D-09/RK-C03 | A (scoped: dispositions recorded before Phase 01 start; R24.6 via J-08 — see the R24.6 dependency note in section 5.1.2) | These six are the High risks the roadmap's Phase 01 risk row and its phase column actually expose (section 5.1). T05 needs scoping (measurement aspect in Phase 01, RPO aspect to Phase 03); C03 binds at the Phase 01 exit review | Blocks the start until the Reviewer records the six acceptances, with the missing-criterion conditions (per-platform spike for T01, parser-isolation/fuzzing criterion for S05, measurement criterion for T05) | Reviewer decision records in reviewer-decisions.md; conditions become Phase 01 exit evidence (section 13 (levels 1 and 2)) | Without them, J-08 fails for the only risks Phase 01 can fail | Reviewer | At record time; re-read at Phase 01 exit |
| 4 | Non-Phase-01 High-risk dispositions (20) | D-09/RK-T03, D-09/RK-T06, D-09/RK-D01, D-09/RK-D02, D-09/RK-D03, D-09/RK-D04, D-09/RK-D06, D-09/RK-D07, D-09/RK-D08, D-09/RK-S01, D-09/RK-S02, D-09/RK-S03, D-09/RK-S04, D-09/RK-S07, D-09/RK-P01, D-09/RK-P02, D-09/RK-C01, D-09/RK-O01, D-09/RK-O02, D-09/RK-O04 | D (acceptance at each risk's own phase entry; the acceptance entry may be recorded now as "accepted for Phase 01 start, evidence due at phase N") | Their failure modes need a Hub, credentials, backup repositories, replication, mobile platforms or AI, none of which Phase 01 builds (section 5.1). Accepting documentary adequacy for unbuilt systems at Phase 01 would empty the gate of meaning; the honest gate is each risk's phase entry. RK-D04's "Decide first" halves on RD-05: the RD-05 half rides bundle 1, the acceptance half rides Phase 03 | None. Note the J-08 bundle (section 10) proposes the Reviewer formally scope J-08 to the Phase 01 subset, which converts this bundle from a blocker into recorded deferrals | Each risk's own phase entry criterion named in its D-09 question (02-A1 to 02-A9, 03-A1 to 03-A8, 04-A1 to 04-A7, 05-A4, 07-A5, 08-A2, 08-A4), plus the missing-criterion roadmap amendments the disposition names (D07, D08, O02, P01, O04 probes) | If a risk's phase starts without its acceptance recorded, that phase's entry gate fails; no Phase 01 consequence | Reviewer | Each phase entry, per risk |
| 5 | ADR-026 / crypto library / K1 sequencing | D-11 | D (Phase 02, K1 gate; selection may land as a Phase 01 or Phase 02 prototype, per ADR-026 section 7) | Phase 01 holds no key material (roadmap 5.2 Non-goals: "No encryption of the library (K1 starts in Phase 02)"). ADR-026 is Proposed, no library selected; J-04 is PENDING on exactly this and stays PENDING until the K1 gate | None. The crypto library may be chosen during Phase 01's prototype work if convenient (ADR-026's own revisit condition names Phase 02 planning or 180 days, whichever first) | K1 gate in Phase 02: ADR-026 Accepted or a recorded exception (node-trust section 7.3), library spike (A-ADR26-05 re-read), key-management Approved (00-A3 condition) | K1 slips to Phase 03 entry with a recorded exception (roadmap 5.3 rule 5) if not settled | Reviewer | Phase 02 K1 gate (D-11) |
| 6 | ADR-001/002/006 Proposed, Phase 01 deliverable decisions | (no open register row — these are ADR statuses, not register rows) | B (Phase 01 exit criteria; confirm or reopen during Phase 01) | The roadmap 5.2 Deliverables row names ADR-001 (UI), ADR-002 (core), ADR-006 (database) as "confirmed or reopened" by Phase 01, and the exit criterion moves ADR-006 to a Reviewer-recorded status after the 01-A4 benchmark. ADR-007 and ADR-008 (Proposed) are implemented in Phase 01 and validated by 01-A1/01-A2 | Direct: these are Phase 01's own work items. They do not block the start; they are the exit | 01-A4 benchmark on RD-S/RD-M replaces the RK-T02 assumptions; the per-platform spike (RK-T01 condition) confirms ADR-001/002; ADR-007 survives 01-A2 (no merge) and ADR-008 survives 01-A1 (immutability) | If Phase 01 exits without the confirm-or-reopen record, the exit criterion itself fails | Architect, record by Reviewer | Phase 01 exit |
| 7 | Model values and RPO/RTO wording | D-19, D-19a, D-19b, D-19c, D-19d, D-19e, D-16 (DD-06) | D (D-19 series: Phase 03 entry with the RPO/RTO reconciliation; D-16: Phase 02 entry) | All concern backup RPO/RTO figures, runbook expected values and tier row 3 policy: Phase 03 and Phase 02 obligations. Phase 01 owes no RPO, no RTO, no tier row 3 exposure (single-copy posture, default Standard tier, no Hub) | None. D-19e and O2-1/O2-5 overlap (same gap) and are resolved together at Phase 03 entry | Phase 03 entry reconciliation: revised matrix cells, runbook values, tier-table amendment if D-16 option (b) chosen | A Phase 03 entry that inherits unrecorded model contradictions fails I-07 a second time; DD-06 unresolved at Phase 02 entry leaves tier row 3 undefined for Hub-held valuable media | Reviewer | Phase 03 entry (D-19 series), Phase 02 entry (D-16) |
| 8 | Architecture questions (later-phase subsystems) | D-03b, D-28, D-29, D-30, D-31, D-32 | D (D-03b: Phase 02 entry; D-28, D-29: Phase 04 entry; D-30: Phase 02 exit, because P-ID-1 pairing rules ship with pairing; D-31, D-32: Phase 03/04 with the repair gate and health model) | Keys epoch and promotion checks are failover machinery (Phase 04, ADR-022/023). Device decommissioning is Phase 02 lifecycle. P-ID-1 (exported-edit pairing) touches the pairing rules Phase 01 implements in their conservative default, but the deterministic `derived-from` rule is not needed until edits are exported (Phase 02 surfaces); Phase 01 keeps outcome 4 (new ingest) for any produced file | Near zero. D-30's Phase 01 caveat: Phase 01 implements the conservative pairing branch (media-discovery 3.2 step 5) and records the provisional decision in the assumptions log (same guardrail as C-02) | F-01/F-02 unblock when D-28/D-29 decide (Phase 04); E-03 unblocks on D-31/D-32; C-01 waits on Phase 02 receipt definitions | Failover design (Phase 04) and repair gate (Phase 04) cannot be finalized; no Phase 01 build waits on them | Reviewer | Phase 02 entry (D-03b, D-30), Phase 04 entry (D-28, D-29, D-31, D-32) |
| 9 | Documentation and process hygiene (pre-Phase 01 Author pass) | D-04a, D-04b, D-13, D-20, D-20a, D-20b, D-20c, D-15a, D-17, D-18, D-21, D-33, D-34, D-35, D-36, D-37, D-38 | A (hygiene subset: D-20b stray file, D-20 generated `.pyc`, D-04a/D-04b dates, D-13 vocabulary confirmation, D-37 design.md links — land before Phase 01 start as one authorized Author pass); D (rest: D-33, D-34, D-35 with Phase 02/03 security documents; D-18 with Phase 02; D-21 with the final report; D-36 when a directory scheme is next touched; D-38 with the Phase 01 exit, because one of its five criteria is 01-A4) | The hygiene items are the cheapest on the board and nothing in Phase 01 depends on them, but they should land before the Phase 01 record begins, so the implementation-phase change register starts clean. D-38 is split: if any of the five stale criteria touches 01-A4's SLO comparison, the corrected target must exist before the Phase 01 exit (section 5.8) | D-20b/D-20/D-04a/D-04b/D-13/D-37: cosmetic only. D-38: the 01-A4 arm needs the corrected target before exit. D-15a: prioritizes the same Author pass | One backup, one Author pass, mechanical validation Run 3, index update (the stray file moves or is deleted; `.pyc` removed; dates set) | Unresolved D-38 leaves 01-A4 passable without a pass-or-fail target (J-03 stays FAIL, its 01-A4 arm unresolved at exit) | Author (executes), Reviewer (authorizes) | Before Phase 01 start (hygiene), Phase 01 exit (D-38 arm), later phase entries (rest) |

Bundle count against the register: 19 + 7 + 6 + 20 + 1 + 0 + 7 + 6 + 17 = 83 named open rows plus the five D-09/RK-nnn rows counted inside bundles 3 and 4 (26 total) minus the six in bundle 3 leaves bundle 4 at 20; the register's remaining rows (D-09 itself, D-10, D-12, D-12a, D-22, D-23, D-24, D-25, D-26b, D-27) fall as follows: **D-09 and D-12/D-12a** are the J-08 scoping decisions (A, recorded with bundle 3: D-09 is the per-risk vehicle; D-12/D-12a settle the exposure-9 band and the two rating proposals, purely bookkeeping with no Phase 01 build consequence); **D-10** is the readiness decision itself (A: the Reviewer's Phase 01 start decision, fed by this proposal); **D-22, D-23, D-24, D-25, D-26b, D-27** (ADR source evidence and assumption bookkeeping) are D to Phase 06/07 entry (ADR-009's source, A-11 confidence, A-09 status judgments, provisional registration, count method) — except D-24's B-12 row, which is triaged in section 4 as F for Phase 01 (Phase 06/07), and D-27's J-09 arm, which is D-17's wording question.

## 8. TASK B — The 26 High risks against Phase 01

Exposure 6 or 9 from [risk-register section 3](./risk-register.md#3-exposure-summary-and-reviewer-acceptance); disposition proposals from [risk-disposition section 3](./risk-disposition.md). "Phase 01 exposes it" means the failure mode is reachable inside the Phase 01 scope (one Device, no network, no backup, no key material). Only the roadmap-listed Phase 01 risks can block the start; the others defer to their own phase gate. Evidence levels (section 13): LEVEL 1 = pre-implementation (executable test design or formal proof), LEVEL 2 = Phase 01 implementation evidence.

| Risk | L / I / Exp | Phase 01-exposed? | Disposition for Phase 01 | Gate / evidence owed |
|---|---|---|---|---|
| RK-T01 (Flutter/Rust core platform access) | M / H / 6 | Yes (roadmap-named; builds shell and core binding) | A — Reviewer disposition (mitigation) before start, with condition | LEVEL 1: per-platform spike design (read media library, background task, call core) defined as a Phase 01 exit criterion; LEVEL 2: spike executed (roadmap amendment per D-09/RK-T01 question 1) |
| RK-T02 (SQLite/FTS5/sqlite-vec scale) | M / H / 6 | Yes (roadmap-named; 01-A4 is the test) | A — disposition (verification) before start: measure at 01-A4, then decide | LEVEL 1: repository interface design (swap possible); LEVEL 2: 01-A4 benchmark on RD-S/RD-M, measured p95 against SLO targets, ADR-006 status recorded |
| RK-T03 (Catalog replication standby lag) | M / H / 6 | No (needs Phase 04 standby) | D — Phase 04 entry | 04-A7, 04-A3 plus catalog-replication benchmark |
| RK-T05 (Capacity_Model inputs unmeasured) | H / M / 6 | Yes, measurement aspect (phase "RD-05 O-2, then Phase 01") | A — disposition (verification) for start scoped to measurement; O-2/RPO aspect is D Phase 03 | LEVEL 2: Phase 01 criterion measuring the top-ranked inputs (B-07, B-08, B-10 need only a photo library and disks); RPO half decided with O-2 (section 12) |
| RK-T06 (Mobile background limits) | H / M / 6 | No (Phase 02/05) | D — Phase 05 entry | 05-A4 on iOS with real library |
| RK-D01 (Valuable media on one Hub) | M / H / 6 | No (no Hub in Phase 01) | D — Phase 02 entry | 02-A9, 02-A11, 02-A4 (Interim_Backup, cleanup guard) |
| RK-D02 (Silent corruption spreads) | M / H / 6 | No (scrub/repair is Phase 04) | D — Phase 04 entry | 04-A1, 04-A6 corruption injection, scrub benchmark |
| RK-D03 (Ransomware reaches backup) | M / H / 6 | No (no backup) | D — Phase 03 entry | 03-A2, 03-A4, 03-A8 drills, isolation probes |
| RK-D04 (Backup cannot be restored) | M / H / 6 | No (no backup) | D — Phase 03 entry, after RD-05 decides | 03-A1, 03-A3, 03-A7, 03-A9 restore drills; RD-05 first (bundle 1) |
| RK-D06 (Device deletes before receipt) | M / H / 6 | No (no cleanup, no receipts) | D — Phase 02 entry | 02-A4, 02-A5 fault-injection |
| RK-D07 (Hidden failure domain) | M / H / 6 | No | D — Phase 04 entry | 04-Ax plus the failure-domain probe criterion (roadmap amendment) |
| RK-D08 (Second failure in rebuild window) | M / H / 6 | No | D — Phase 04 entry | Rebuild benchmark criterion (roadmap amendment) |
| RK-S01 (Lost Device keeps access) | M / H / 6 | No (no Hub, no credentials) | D — Phase 02 entry | 02-A1, 02-A6 revocation drill |
| RK-S02 (No non-exportable key store) | M / H / 6 | No (no key material; ADR-026 Proposed) | D — Phase 02 K1 gate | ADR-026 settled or exception recorded; secret-store spike (D-11) |
| RK-S03 (Vault leak) | M / H / 6 | No (no Vault, no decryption) | D — Phase 08 entry | 08-A2, 08-A4; Vault disabled before then |
| RK-S04 (Sync credential shortens retention) | M / H / 6 | No | D — Phase 03 entry | 03-A4 credential-isolation probes |
| RK-S05 (Media parser exploit) | M / H / 6 | Yes (Phase 01 ingests untrusted files; low detectability) | A — disposition (mitigation) before start, with the isolation-design condition | LEVEL 1: parser-isolation design (isolation boundary, no key material reachable — none exists, fuzzing harness plan); LEVEL 2: isolation spike and fuzzing criterion in Phase 01, repeated in Phase 02 (01-A1 does not cover it, disposition 4.2) |
| RK-S07 (Face data without consent) | M / H / 6 | No (no AI) | D — Phase 07 entry | 07-A5; face tasks disabled |
| RK-P01 (App-store policy) | M / H / 6 | No (desktop Device, no store) | D — Phase 05 entry | Store-policy review criterion (roadmap amendment) |
| RK-P02 (iOS unattended ingestion) | H / M / 6 | No | D — Phase 05 entry | 05-A4 iOS BGProcessingTask test |
| RK-C01 (Replication before backup) | M / H / 6 | No (ordering risk; binds Phase 03 exit / 04 entry) | D — Phase 03 exit / Phase 04 entry | Phase 03 exit criteria; INV-007/015/020; rating question D-12a separate |
| RK-C03 (Roadmap ratings are Assumptions) | H / M / 6 | Yes, at the exit review (phase "Each phase boundary") | A at exit — disposition (verification) recorded for start, re-read at Phase 01 exit | LEVEL 2: Phase 01 exit re-reads A-RP01 (complexity L, Medium) against delivered scope; amendment if order changes |
| RK-C04 (Blueprint not validated by implementation) | H / M / 6 | Yes (roadmap-named; Phase 01 is the validation) | A — acknowledgment (not acceptance): Phase 01 itself is the risk reduction, on the three conditions | LEVEL 2: Phase 01 itself is the evidence; prototype results and benchmark plan replace the highest-ranked assumptions; RK-C04 reassessment trigger if ADR-007/008 disprove |
| RK-O01 (No runbook executed; exposure 9) | H / H / 9 | No (no runbooks executable without backup) | D — Phase 03 entry | 02-A9 hub-loss drill, then 03-A7/03-A8 drill set; D-12 band question is bookkeeping |
| RK-O02 (User skips drills; stale claims) | H / M / 6 | No (no protection claims to go stale) | D — Phase 04 entry | 04-A5 plus stale-evidence test (roadmap amendment) |
| RK-O04 (Throughput below model) | H / M / 6 | No (no transfers; measurement feeds from Phase 01 inputs) | D — Phase 03 entry | Throughput benchmark criterion; Phase 01's B-07/B-10 runs reduce its input uncertainty |

Phase 01 start therefore needs exactly six recorded High-risk dispositions (RK-T01, RK-T02, RK-T05 measurement-scoped, RK-S05, RK-C04, RK-C03), of which RK-C03's substance is the exit re-read. The 20 non-exposed risks defer with their own gates (D-09 per-risk; the register's "Defer" wording already names the condition phase). RK-T08 (L/M, exposure 2) and RK-P05 (M/M, exposure 4) are roadmap-named but not High: RK-T08's mitigation ("never alter Originals, placeholder, keep the file") is Phase 01 behavior tested by 01-A1/01-A5; RK-P05's Phase 01 content is only the desktop listener, tested by an install test on the first platform.

## 9. TASK B — Assumption families

263 Assumptions (High 3, Medium 71, Low 189), counted by the section-1.3 rule of the [assumptions log](./assumptions-log.md). Phase 01 does not need any family "validated"; it needs (a) the families its own criteria will measure to have their validation-plan slots, and (b) no family whose value is a Phase 01 design input to be silently wrong. Counts are of section-2 rows per family.

| Family | Id range | Count | Disposition | Reason |
|---|---|---|---|---|
| Tier, storage, replication values | A-101 to A-119, A-131 to A-144 | 31 | D (Phase 03/04 gates), except the default-tier and posture values Phase 01 displays (A-117 default Standard is roadmap-quoted) | Phase 01 assigns default Standard and makes no copy-count promise; tier minimums bind from Phase 02/03 |
| Failover | A-F01 to A-F06 | 6 | D Phase 04 | No failover in Phase 01 |
| Catalog replication | A-C01 to A-C05 | 5 | D Phase 04 | No standby in Phase 01 |
| Node/Device lifecycle | A-L01 to A-L03 | 3 | D Phase 02 | No pairing, no drain in Phase 01 |
| Backup, restore, validation policy | A-B, A-R, A-VP | 18 | D Phase 03 (backup/restore rows), C for any row Phase 01's posture display quotes (none of the A-B values are displayed in Phase 01) | No backup in Phase 01 |
| Runbook RPO/RTO values | A-D01 to A-D10 | 10 | D Phase 03 | Phase 01 owes no RPO/RTO |
| Security: identity, keys, node trust, Vault, threat model | A-I, A-K, A-N, A-V, TM-A01 to TM-A04 | 37 | D Phase 02/08, except **TM-A04** ("parsers can be isolated enough to limit a decoder exploit", Low) | TM-A04 is a Phase 01 design input (RK-S05): C with guardrail — treat as provisional, record the isolation spike result against it in Phase 01 |
| AI | A-A01 to A-A14 | 14 | F / D Phase 07 | No AI in Phase 01 |
| Media discovery (MA) | MA-01 to MA-09 | 8 | B — validated during Phase 01 (pairing behavior, sidecar conflict display MA-09, format signals) and C where the C-02 sidecar wording is provisional | These are exactly the assumptions Phase 01's ingest and pairing implement |
| Capacity_Model | A-CM01 to A-CM30 | 30 | B for the top-ranked inputs Phase 01 can measure (B-07, B-08, B-10 need only a photo library or disks), D for the transfer/verify inputs (Phase 02/03) | Roadmap exit: 01-A4 replaces or confirms; RK-T05 measurement aspect |
| Sensitivity, benchmark, SLOs | A-SB01 to A-SB10 | 10 | B (SLO-01/SLO-02 targets and B-01/B-02 design run in Phase 01; SLO-03 search later, with the index), D for the rest | Browse and ingest SLOs are Phase 01 measurements |
| Deployment topologies, RPO/RTO matrix, recovery tests | A-DT, A-RM, A-RT | 22 | D Phase 03/04 | Topology and recovery values bind backup/failover phases |
| Roadmap ratings, MVP, ADR basis | A-RP00 to A-RP08, A-MVP, A-ADR rows (incl. A-ADR26-01 to 05) | 29 | B for A-RP01 (re-read at Phase 01 exit), D for the others; A-ADR26 rows D Phase 02 (K1) | A-RP01 is the Phase 01 complexity rating the exit re-reads |
| RD-05 provisional (deadline, liveness, parameters, capacity gap) | A-B05 to A-B09, A-CG01 to A-CG05, A-LV01 to A-LV15, A-RM07, A-RM08, PE-1 to PE-10 | 37 | D Phase 03 (all provisional, nothing adopted, D-26b confirmation open) | None names a Phase 01 mechanism; they ride the RD-05 decision |

Phase 01 measurement debt concentrated in three families: A-CM (top inputs), A-SB (SLO-01/02 basis), MA (pairing). The J-09/J-10 validation-plan and validation-action fields (D-17) should exist before Phase 01 records those measurements — an Author edit, not a gate.

## 10. TASK B — The 41 non-PASS checks

Current results (final-report section 4.2, agent inspection, Reviewer unconfirmed): FAIL 11, PENDING 23, BLOCKED-RD-05 7. The 41 checks, each exactly once, with the current-result column of the five assessment files as the single source:

- **FAIL (11):** B-12, C-02, C-06, F-02, I-07, J-03, J-08, J-09, J-10, K-03, K-10
- **PENDING (23):** A-04, A-06, A-07, A-08, B-03, B-10, C-01, C-07, D-11, E-03, E-04, E-09, F-01, F-10, G-02, G-09, H-09, J-04, J-11, J-12, K-02, K-04, K-09
- **BLOCKED-RD-05 (7):** C-05, D-01, G-03, G-04, G-10, I-09, K-12

Primary disposition is the phase the check's subject belongs to; secondary implementation conditions (for example the J-03 01-A4 arm, the C-06 timeline-row completion, the C-02 author fix) are stated inside each row and do not change the primary category.

### 10.1 FAIL (11)

| Check | Subject | Disposition | Reason |
|---|---|---|---|
| B-12 | ADR-009 cites no source (D-24, D-22) | F for Phase 01 / D Phase 06-07 entry | ADR-009 is the AI provenance schema; AI is Phase 07. Author fix can proceed any time after authorization |
| C-02 | Sidecar/revision wording residual (SC-MM-07, SC-MM-09, annotation read model, Hidden view) | C with guardrail (conservative branch: ambiguous sidecar stored unattached, never merged, never deleted) | The no-merge guarantee (01-A2, INV-012) is safe under the conservative reading (media-discovery section 7 Outcome row); usability defect only. Author fix should land before Phase 01 exit so SC-MM-05 tests final wording |
| C-06 | Read_Model register completeness | C with guardrail for Phase 01; D Phase 07/08 for missing rows | Phase 01's rows (timeline, thumbnails) exist; must carry source-of-truth, rebuild, staleness fields before exit. Missing annotation/Hidden rows are later-phase surfaces |
| F-02 | Promotion health/catalog-currency checks (D-29) | D Phase 04 | Failover machinery; one process in Phase 01 |
| I-07 | RPO/RTO model gaps (D-19 series) | D Phase 03 (D Phase 04 for failover values) | Phase 01 makes no RPO/RTO commitment; posture display must not soften while open |
| J-03 | Stale roadmap criteria, five criteria (D-38) | C with guardrail — the 01-A4 arm must be corrected before Phase 01 exit; the other four (04-A7, 05-A4, 06-A3, 07-A6) D to their phases | 01-A4 cites p95 targets no SLO defines; the Phase 01 exit cannot run against an unmeasurable criterion |
| J-08 | Reviewer disposition of the 26 High risks (D-09) | A, scoped to the Phase 01 risks (six of 26: RK-T01, T02, T05, S05, C04, C03) | The R24.6 gate is real and cannot be bypassed; the honest scope is the exposed subset (section 5.1). The Reviewer must record a disposition per exposed risk (mitigation, verification or acknowledgment — not necessarily acceptance) plus the J-08 scoping itself (D-09 per-risk + D-12/D-12a + D-39 for the R24.6 reading) |
| J-09 | Assumptions log lacks validation-plan field (D-17) | D (Phase 03), with a pre-Phase 01 Author edit recommended | Process bookkeeping; Phase 01's measurements should be recordable against the field, but its absence does not block |
| J-10 | Unverified-claims index lacks validation-action field (D-17) | D, same | Same |
| K-03 | Runbook value issues (D-19) | D Phase 03 | No runbook executable in Phase 01 |
| K-10 | Headers, dates, one Status text (D-04a, D-04b, D-13) | A (hygiene pass) | Cheapest items; land before Phase 01 starts so the implementation record begins clean |

### 10.2 PENDING (23)

| Check | Subject | Disposition | Reason |
|---|---|---|---|
| A-04 | Prerequisite wording (D-17) | D (wording ruling with D-17) | No Phase 01 mechanism |
| A-06 | Open lessons rows | D Phase 02+ | Research hygiene |
| A-07 | Research label coverage | D Phase 02+ | Research hygiene |
| A-08 | Unverified provider claims (cloud) | D Phase 03 | No cloud target in Phase 01 |
| B-03 | Logical layers wording (D-17) | D | Wording ruling |
| B-10 | Mode capability coverage, stricter re-read | C for Phase 01 (Mode A rows exist and pass; the strict rule re-reads the full list) | Phase 01 implements Mode A only |
| C-01 | Receipt linkage wording | D Phase 02 | Receipts are Phase 02 |
| C-07 | Catalog replication register gaps | D Phase 04 | No standby |
| D-11 | INV-031/032 citation cleanup residue | F for Phase 01 (doc hygiene; rows 21.11 applied) | Nothing pending on Phase 01 |
| E-03 | Repair gate ownership (D-31, D-32) | D Phase 04 | No repair in Phase 01 |
| E-04 | Node-class definition source | D Phase 02 | Node classes bind at pairing |
| E-09 | Purge exemption below minimum (D-33) | D Phase 02/03 | No purge in Phase 01 |
| F-01 | Keys epoch (D-28) | D Phase 04 | No keys |
| F-10 | Runbook step-condition wording | D Phase 03 | No runbooks |
| G-02 | Backup-architecture rules awaiting RD-05 | D Phase 03 (blocked in substance by bundle 1) | No backup |
| G-09 | RPO/RTO matrix basis reconciliation | D Phase 03 (rides D-19) | Phase 01 owes no RPO |
| H-09 | Key-store crypto-erasure window (D-35) | D Phase 02/03 | No keys |
| J-04 | ADR-026 selection and K1 sequencing (D-11) | D Phase 02 (K1 gate) | No key material in Phase 01 |
| J-11 | Executable artifact inventory | A (hygiene: the `.pyc` removal, D-20) | Housekeeping |
| J-12 | Code listings ruling (D-18) | D (Phase 02, with the R23.4 ruling) | No Phase 01 build depends |
| K-02 | Pending process rows as GAP (D-21) | D (resolves with the final-report acceptance, D-10) | Process criterion |
| K-04 | Glossary term use | D (with the next consistency pass) | Hygiene |
| K-09 | Appendix F dates | D (with the D-10 acceptance pass) | Hygiene |

### 10.3 BLOCKED-RD-05 (7)

| Check | Disposition | Reason |
|---|---|---|
| C-05 | D Phase 03 | Recovery_Point state machine (bundle 1) |
| D-01 | D Phase 03 | Same |
| G-03 | D Phase 03 | Same |
| G-04 | D Phase 03 | Same |
| G-10 | D Phase 03 | Same |
| I-09 | D Phase 03 | Same |
| K-12 | D Phase 03 | Same |

All seven unblock simultaneously when RD-05 is decided and AM-16 is created (D-05a-8); none can move earlier, and none touches Phase 01.

### 10.4 PASS checks that are Phase 01-relevant gate items

From the 87 PASS rows, the ones Phase 01 relies on at start or exit (traceability to section 14):

- **A-11 / B-04 / B-06** (ADR basis and technology-table links, repaired rows): Phase 01's deliverable ADRs (001, 002, 006, 007, 008, 016, 024) have a Basis (B-12's residual is ADR-009 only).
- **C-03, C-04, C-08, C-09, C-10** (domain model, lifecycle, pairing outcomes, no-merge rules): the Phase 01 identity and pairing design rests on them; 01-A2 re-tests the behavior.
- **D-02 to D-05, D-07 to D-10** (governance kernel, Commit_Gate, ingest transaction): 01-A3 re-tests the gate.
- **E-01, E-02** (subsystem separation): the minimum architecture of section 6 depends on the single-owner rule.
- **G-05, G-06, G-08, G-11, G-12** (storage architecture, storage abstraction, local driver rules): the Phase 01 local driver attaches at the ADR-024 port.
- **H-01 to H-08, H-10** (threat model: media as untrusted input, INV-001-relevant): the RK-S05 isolation design is built on these.
- **I-01 to I-06, I-08, I-10** (capacity model consistency, deterministic output): 01-A4's benchmark harness compares against this model.
- **J-01, J-02, J-05, J-06, J-07, J-13** (roadmap structure, phase dependencies, exit criteria presence): Phase 01's own criteria come from the roadmap section Phase 01 quotes.
- **K-01, K-06, K-08, K-11, K-13** (index, invariants.yaml status, amendment log): the schema-versioned catalog and the invariant set Phase 01 enforces.

These PASS results are agent inspection (Author's own); the Reviewer's confirmation of at least the Phase 01-relevant subset should be part of the start record (gate item 10 (section 14)).

## 11. TASK B — Summary

| Category | A (before Phase 01) | B (Phase 01 evidence) | C (provisional + guardrail) | D (later phase) | E / F |
|---|---|---|---|---|---|
| Open decision rows (88) | 6 risk dispositions (D-09 rows, mitigation/verification/acknowledgment per 5.1.1) + D-09/D-12/D-12a scoping + D-10 start + hygiene rows (D-04a, D-04b, D-13, D-20, D-20a, D-20b, D-20c, D-37, D-38's 01-A4 arm, D-15a as the pass's work order) | ADR-001/002/006 confirm-or-reopen, D-05a-8's schema caveats carried into the Phase 01 design | D-30's conservative pairing branch | 59 rows across bundles 1, 2, 4, 5, 7, 8 and the deferred arm of 9 | D-24/B-12 (F for Phase 01) |
| 26 High risks | 6 exposed (T01, T02, T05, S05, C04, C03-at-exit) | same 6, as LEVEL 1/2 evidence | — | 20 to their phase gates | — |
| 14 assumption families (263 rows) | — | A-CM top inputs, A-SB (SLO-01/02), MA, A-RP01 | TM-A04, MA-09 provisional rows | 10 families | A-A (F for Phase 01) |
| 41 non-PASS checks | J-08 (scoped), K-10, J-11 (hygiene) | (J-03's 01-A4 arm at exit) | B-10, C-02, C-06, J-03 | 35 rows (incl. all 7 BLOCKED-RD-05, D Phase 03) | B-12 (F for Phase 01) |

The Phase 01 blocking surface is therefore: six recorded risk dispositions (with their missing-criterion roadmap amendments), the J-08 scope decision, the hygiene Author pass (stray file, `.pyc`, dates, vocabulary, `design.md` links), and the corrected 01-A4 target before exit. Everything else in the 128-check, 263-assumption, 88-decision mass belongs to a later gate and stays honestly open.

## 12. TASK C — RD-05 and O-2

Sources for this section: [rd-05-capacity-gap](./rd-05-capacity-gap.md) (sections 6, 8, 9), [rd-05-deadline-proposal](./rd-05-deadline-proposal.md), [rd-05-run-liveness-proposal](./rd-05-run-liveness-proposal.md), [roadmap section 5.2](../12-roadmap/roadmap.md#52-phase-01-local-media-foundation), and the documents named inline.

### 12.1 Which RD-05 decisions are foundational to Phase 01: none

Every RD-05 sub-decision concerns the Backup_Subsystem, the Recovery_Point six-state lifecycle, the verification deadline, run liveness and repository fencing — machinery first enforced in Phase 03 (roadmap 5.4). Phase 01 contains no backup, no second writer, no repository, no run. Verified per sub-decision:

- Guard structure (D-05a-1/-2b/-2c), parameters k/D_min/D_cap/r (D-05a-3/-4), run liveness O-1 (D-05a-5, LD-1 to LD-6), open items LO-1 to LO-11 (D-05a-7), AM-16 (D-05a-8): all consume CG-06, backup-architecture section 5.1, domain-lifecycle 5.5 — Phase 03 documents.
- O-2 (O2-1 to O2-7): the Critical 1-hour backup RPO capacity gap. Phase 01 makes no protection claim (roadmap 5.2 Non-goals: "No claim that the library is protected"; posture display: single-copy, unreplicated).

**The Phase 01-adjacent obligation** is only that the Phase 01 schema and asset model must not preclude the Phase 03/04 designs. Verification that the existing rules protect this boundary:

1. **Catalog schema version.** [offline-versioning-migration section 4](../05-synchronization/offline-versioning-migration.md#4-versioning-scheme-requirement-303) defines three independent version numbers, each `MAJOR.MINOR` and stored inside the artifact it describes (the catalog schema among them), with compatibility rules and a change log (section 5). A MAJOR change that alters an Invariant-relevant field needs a migration, and migrations start only from a protected state (section 6.1). As long as Phase 01 releases the Catalog with its `schema_version` from the first build (roadmap 5.2 Data migration row), Phase 03 can record and walk schema versions in Recovery_Point manifests. The rule protects the boundary; the risk is only that Phase 01 forgets to carry the version, which the entry gate (gate item 7 (section 14)) makes explicit.
2. **Asset model.** [ADR-007](../11-decisions/ADR-007.md) (Proposed) separates Media_Asset / Media_Revision / Media_Component / Stored_Object / Replica, with "adding, removing or repairing a Replica does not change the Media_Asset or Media_Revision" and equal hashes meaning equal Stored_Objects but never equal assets. Phase 03 backup references and Phase 04 placement add Replica rows and Recovery_Point records; they do not reshape identity. [ADR-008](../11-decisions/ADR-008.md) makes Originals content-addressed Stored_Objects with no overwrite path in the storage abstraction, so a Phase 03 repository writer composes with, rather than replaces, the Phase 01 write discipline. ADR-024 (Accepted) keeps the port.
3. **Residual exposure.** ADR-007 and ADR-008 are **Proposed**. This is not a minor detail: a Proposed ADR has not been accepted by the Reviewer, and its decisions are therefore provisional. The proposal treats them as the working model because (a) the roadmap directly names them as Phase 01 deliverables and (b) Phase 01 is precisely the implementation run that validates or reopens them. What is normative now is the Invariant text (INV-001: "The original bytes of an ingested media file must not be altered or deleted by the Ecosystem"; INV-012: "Two Media_Assets that have the same checksum and no pairing rule that relates them must never be merged") and the content-addressing rule that falls from them. What is provisional is the precise data-model shape (the Replica sub-object, the Component-level separation, the Stored_Object vs. Media_Revision boundary). The entry gate carries this honestly: gate items for the Invariant enforcement designs are normative; gate items for the ADR-007 aggregate shape are provisional until the Phase 01 exit record.

Conclusion: **no RD-05 decision is foundational to Phase 01.** The deferral is safe provided the two List 2 caveats (schema version carried; aggregate shape kept without foreclosing Phase 03/04 designs) are written into the Phase 01 design as constraints.

### 12.2 ADR-007 / ADR-008 and the Proposed-status dependency

The roadmap names ADR-007 (asset/replica model) and ADR-008 (immutability mechanism) as Phase 01 deliverables, but both are still Proposed. Phase 01 will implement their decisions before the Reviewer has accepted either. This creates a real, though bounded, dependency. The honest classification:

| Constraint | Status | Source |
|---|---|---|
| Original immutability after ingest | **Normative** (Invariant INV-001, Appendix C, AM-01) | invariants.yaml, INV-001 |
| No merge on checksum without a pairing rule | **Normative** (Invariant INV-012) | invariants.yaml, INV-012 |
| Catalog schema version carried from first release | **Normative** (R30.3, offline-versioning-migration section 4) | Blueprint doc, roadmap 5.2 |
| Storage-abstraction port in front of the object store | **Normative** (ADR-024, Accepted) | ADR-024 |
| Derived content kept apart from Originals | **Normative** (roadmap 5.2 scope, derived-content separation rule) | roadmap, media-discovery |
| The five-aggregate shape (Asset/Revision/Component/Stored_Object/Replica) | **Provisional** (ADR-007, Proposed) | ADR-007 |
| Content-addressed write-once mechanism details | **Provisional** (ADR-008, Proposed) | ADR-008 |
| The UI/core stack (Flutter, Rust, SQLite) | **Provisional** (ADR-001/002/006, Proposed, confirmed at Phase 01 exit) | ADR-001, ADR-002, ADR-006 |

Can ADR-001, ADR-002 and ADR-006 genuinely remain Proposed until Phase 01 exit? **Yes**, with one condition. The exit criteria already name their confirmation. The irreversibility risk is low and bounded: Flutter and the Rust core can be swapped before Phase 02 begins (the core is a library, the catalog schema is versioned and migratable, and the storage port isolates the object store); SQLite can be replaced before the first Hub deployment if 01-A4 shows it cannot hold the Small and Medium targets. The condition is that no Phase 02 commitment (sync protocol, hub design) is frozen against a Phase 01 implementation that has not yet passed 01-A1 to 01-A5. The roadmap already prevents this (Phase 02 depends on Phase 01 exit), so the dependency is safe. The same argument covers ADR-007/008: their implementation is reversible through the schema-version rule and the absence of a deployed multi-node ecosystem, and their Phase 01 exit record is the intended confirmation. The Reviewer's decision (D-40, new, proposed): *accept this reading, or direct that ADR-001/002/006/007/008 be moved to Accepted at the Phase 01 start decision so the implementation runs on recorded decisions.*

### 12.3 O-2: the five-alternative comparison

The gap ([rd-05-capacity-gap](./rd-05-capacity-gap.md) section 6.5): a full manifest re-read per run cannot meet the Critical 1-hour backup RPO for Medium, Large and Very Large libraries on the reference tiers (1.25 h to 25.84 h; cloud 9.3 h at best for Large/VL). The RPO stays 1 hour in the tier table and the Reviewer has directed that it not be weakened. The five alternatives, in the framing of this proposal. **No alternative below is claimed to satisfy the 1-hour RPO; none is adopted; no parameter is finalized; G1-C is not adopted.**

| # | Alternative | Feasibility | Effect on commitments | Evidence needed before any adoption | Complexity | Operational consequences | Risks |
|---|---|---|---|---|---|---|---|
| 1 | **Restrict library size for the initial release**: only Small (and, if measured, Medium) libraries are offered the Critical 1-hour backup RPO; larger libraries are documented as unsupported for that commitment in the first backup release | Feasible now. The full re-read meets 1 h only at Small scale (cloud low case 28 min; local better). It is a scope decision, not a mechanism change | The tier-table promise survives unchanged for supported sizes; the product restricts who may rely on it. Larger libraries get no Critical backup RPO claim at all | User-need statement for Critical assets by library size; measured `T_verify` on RD-S (the only defensible basis); a documented eligibility rule | Low (documentation and gating logic) | Users with Large libraries cannot buy into the Critical tier promise; they stay Important-tier or unprotected until a later release | A size restriction can hide the gap instead of closing it if not stated in the protection view; boundary between "supported" and "not supported" must be measured, not assumed |
| 2 | **Size-dependent RPO commitments** (the concrete form of gap-doc alternative (e)): tier row 15 gains a per-scenario backup RPO; e.g. a Backup RPO derived from measured `T_verify` (Large base on HT-3: at least 6.95 h, about 14 h with sequential runs; a value is not proposed here) | Feasible; changes the target, not the mechanism | **Weakens the promise** — this is a change of the tier table and of the user-facing claim, and the Reviewer has said not to weaken the RPO. Contrary to that direction unless the Reviewer reverses it by amendment with reason and residual risk under R12.22 | Reviewer decision recorded as an amendment; shortest backup RPO per scenario from a measured benchmark; user-need statement for the backup-dependent scenarios; edits to topologies, matrix, runbooks, validation policy, risk register | Medium (one coordinated document set) | Users see a longer Critical backup RPO on exactly the scenarios Replicas do not cover (ransomware, deletion, site loss) | Main risk per the gap document: it lowers the promise where protection is weakest; can be done by wording, which would be a silent weakening |
| 3 | **Change the verification architecture** (gap-doc alternatives (a) incremental, (b) chunk/Merkle, (c) sampled-at-VERIFIED, (d) parallel/off-host) | (a) and (c) conflict with the wording of Requirement 12.10 ("every object re-read") and need a ruling plus amendment; (b) adds little over (a) for immutable content-addressed objects; (d) needs multiple read paths (7 to 26 for Large, 5 to 17 for Very Large) and is outside home setups; no combination is shown to satisfy 1 h for Large and Very Large in low, base and high cases | Potentially preserves the 1-hour commitment, but **only if the arithmetic is later proven**: (a) has no steady change-volume input in the model; (c) weakens what COMMITTED proves and moves the full read to the validation deadline; (d) is hardware-gated | For (a): steady change-volume figure, delta-verify benchmark, negative tests, property test on reuse; for (c): corruption-rate evidence (none exists, OQ-12), detection-probability fault injection, deadline-fit benchmark; for (d): read-scaling benchmarks, verifier threat analysis, verifier-failure tests | High (new evidence classes, guard rewrites, CG-06 evidence table changes, credential class for verifiers) | (a) couples RPO to validation health; (c) may show "backed up" for a point later found bad; (d) adds 120 TB/day read loads (Large base, hourly) and a new trusted party | Each is the alternative most likely to be read as having closed the gap when it has not; (c) is the likeliest silent weakening |
| 4 | **Defer the 1-hour RPO until evidence exists**: keep the 1-hour Critical RPO as the stated target, record it as not shown reachable for Medium and larger, and gate any Critical-tier backup promise on a measured `T_verify` (and, if chosen, one of (a) to (d)) that demonstrates it | Feasible now; this is O2-1 ("accept and keep open") plus a build rule: no release asserts the Critical backup RPO until a benchmark proves the path | The commitment stays as written (no weakening); no product may rely on it yet. The gap is disclosed, not resolved | Decision record only; later, the benchmark evidence (throughput inputs A-CM15/16/28 measured, or an alternative's own evidence set) | Low now, deferred cost later | Users are told the Critical backup RPO is a target, not a met commitment; posture wording must say so | Deferral can become indefinite; Phase 03 entry must re-read it (D-19e/O2-5 runbook cells still quote 1 h and must carry the open-gap label) |
| 5 | **Critical-only manifest or other justified alternative**: scope Recovery_Points for the Critical tier to Critical Originals plus the whole Catalog (gap-doc section 8.6, observation, not an analysed alternative) | The documents do not decide whether a Critical-only scope is allowed; the arithmetic does not rescue it — high-case `T_verify` still exceeds 1 h for Medium (2.03 h), Large (3.93 h) and Very Large (2.45 h), because the Critical share of high-case bytes is 15 percent | Would narrow what the point covers, not meet 1 h at high case; base cases fit (Medium 0.19 h, Large 0.36 h, VL 0.22 h) | A ruling that Critical-only scopes are allowed (Requirement 12.10/12.23 reading), the scope rule in backup-architecture, cut rules for partial scopes, and the same measured-throughput basis | Medium (scope machinery, cut rules, manifest semantics) | Smaller, faster runs for the Critical tier; Standard/Important media then rely on separate, slower points | If read as meeting 1 h, it is only in base cases; the high case still fails, and the Commit_Gate scope rules must prevent a Critical-only point being shown as full protection |

### 12.4 Recommendation (proposal, for the Reviewer)

**Recommend option 4, with option 1 as the interim posture, and option 3's evidence program (without adoption) as the Phase 03 work item.** Concretely: record that the 1-hour Critical backup RPO is a stated target, not a demonstrated one; do not build any Phase 03 release that asserts it for Medium or larger libraries until a measured `T_verify` (or a ruled-and-amended alternative (a) to (d) with its own evidence) shows the path; and for the first backup release, restrict the Critical-tier eligibility to library sizes where the full re-read demonstrably fits (Small, measured on RD-S; Medium only if measured). Option 2 (size-dependent RPO) is the honest long-term form **if** the Reviewer later decides to weaken the tier promise by amendment with recorded reason and residual risk; it is not proposed now because it contradicts the standing direction. Option 5 is a useful complement (smaller points for the Critical tier) but is not decided in the documents and does not meet the high case.

### 12.5 The exact Reviewer decision questions (existing register rows, plus the framing question)

1. **O2-1** (accept and keep open): do you accept that the Critical 1-hour RPO is not reachable by the full manifest re-read for Medium, Large and Very Large on the reference tiers, and keep the concern open, the RPO staying 1 hour in the tier table?
2. **O2-3 / O2-7**: which alternative, if any, to evaluate further — (a) incremental, (b) chunk/Merkle, (c) sampled, (d) parallel/off-host — or none, knowing no combination is shown to satisfy 1 hour for Large and Very Large?
3. **O2-4**: the ruling on the wording of Requirement 12.10 ("every object re-read"), which (a), (b) and (c) conflict with; `requirements.md` is not edited without a ruling and an amendment.
4. **O2-2 / D-19c**: the measurement basis of the Backup RPO (age of newest COMMITTED or newest VALIDATED point) — name it in the wording.
5. **O2-5 / D-19e**: treatment of the documents that assume the 1-hour backup RPO (DT-4c, DT-5, DT-6, runbook expected RPO) until the gap is resolved — amendment-log entry required for any change (R17.10).
6. **O2-6**: the Capacity_Model extension (verify-read figure, steady change volume) — commission as a separate task?
7. **Framing question for this proposal**: do you adopt the recommendation of section 12.3 — option 4 (defer the 1-hour commitment until evidence exists) with option 1 as the interim eligibility restriction (Critical-tier backup promise initially limited to library sizes where the full re-read is measured to fit) — or choose another combination of the five alternatives?
8. **RK-T05 (D-09/RK-T05) and RK-D04 (D-09/RK-D04)**: after (1) to (7), the residual-risk acceptances that consume the O-2 outcome, including the RK-T05 rating question (D-12a).

## 13. TASK E — Validation levels

Four levels. A level states what evidence is sufficient **before** a claim is made, so that no phase claims more than its evidence (posture honesty, INV-034 wording discipline).

### 13.1 LEVEL 1 — Pre-implementation (design, executable test design or formal proof)

| Field | Content |
|---|---|
| What it covers | INV-001, INV-012, INV-016 enforcement design (the test designs of FF-001, FF-012, FF-016); the no-merge rule; ingest atomicity (tier assignment in the commit transaction, 01-A3); the single-writer catalog model; parser isolation (RK-S05 isolation boundary design); the append-only local audit log design; the storage-abstraction port and the no-overwrite rule (ADR-008 section 4 item 2) |
| Sufficient evidence | An **executable test design**: a test file, property statement (PBT generators and invariants) or harness spec that a machine can run once code exists — for INV-001: "checksum before/after every indexing operation, open-for-write refused" as a runnable assertion set; for INV-012: a PBT property over generated file pairs; for INV-016: a commit-transaction negative test. Or a formal proof where the claim is structural (single-writer: the write path is proven to be one process by construction; append-only: no truncation operation exists in the audit interface) |
| NOT sufficient | Prose intent ("the system will never modify Originals"); a design document with no runnable assertion; a checklist; an ADR saying the mechanism exists without the test that would falsify it |
| 01-Ax mapping | 01-A1, 01-A2, 01-A3 have LEVEL 1 stages: their test designs exist and are reviewed before implementation starts. 01-A5 has a LEVEL 1 stage (import-by-copy contract: the source path is opened read-only by design). 01-A4 has no LEVEL 1 stage (a benchmark needs running code); its harness design is LEVEL 1 |

### 13.2 LEVEL 2 — Implementation (unit, integration, PBT, benchmark)

| Field | Content |
|---|---|
| What it covers | Catalog performance (01-A4, SLO-01 ingest, SLO-02 browse, benchmarks B-01/B-02); deduplication behavior and thresholds (ADR-016); pairing rules in execution (SC-MM-05, MA family); the UI browse path; the posture display; the per-platform spike (RK-T01 condition); the parser-isolation spike and fuzzing (RK-S05 condition) |
| Sufficient evidence | Passing unit and integration suites; PBT runs (INV-001, INV-012 properties over generated inputs); the 01-A4 benchmark run on RD-S with the harness of the sensitivity-benchmark plan, p95 measured against the SLO target or the gap recorded (D-38 corrected target); spike reports |
| NOT sufficient | A demo; a smoke run without samples; a p95 estimated from the model; a benchmark on a non-reference dataset |
| 01-Ax mapping | All of 01-A1 to 01-A5 pass at LEVEL 2 (01-A1/02/03/05 as test reports, 01-A4 as the benchmark). The exit criteria are LEVEL 2 by definition |

### 13.3 LEVEL 3 — Operational (real hardware, real network, real failure injection)

| Field | Content |
|---|---|
| What it covers | RPO/RTO demonstrations, restore and ransomware drills, runbook execution, scrub and corruption injection, failover matrix, throughput on reference profiles — all Phase 02 to 04 evidence |
| Sufficient evidence | Drill and benchmark reports on the reference profiles (PM/PL) with real injected failures; runbooks executed and updated |
| NOT sufficient | Simulation; a run on developer hardware outside the profile; a tabletop walkthrough |
| 01-Ax mapping | None required for Phase 01 exit. The only LEVEL 3-adjacent Phase 01 item is the 01-A4 benchmark's hardware note (record the actual hardware against the profile rule of the benchmark plan section 6.5) |

### 13.4 LEVEL 4 — Future capabilities (absent in Phase 01)

| Field | Content |
|---|---|
| What it covers | Sync, receipts, backup, replication, encryption, AI, Vault: every capability Phase 01 excludes. Their designs may exist (they do, in the Blueprint); their validation levels are assigned by their own phases |
| Sufficient evidence | Not applicable to Phase 01; each later phase assigns its own levels when its exit criteria are written |
| NOT sufficient | Any Phase 01 claim about these capabilities (including the posture display saying "protected" — it must say single-copy, unreplicated) |
| 01-Ax mapping | None |

**Level discipline in one sentence each:** Level 1 proves the design is falsifiable before code exists; Level 2 proves the code; Level 3 proves the system on real hardware under real failures; Level 4 is not claimed at all in Phase 01.

## 14. TASK F — Phase 01 entry gate

A checklist the Reviewer can sign. "Must require" and "must not require" follow the proposal instruction. Each item traces to existing checks or names the new evidence it needs.

| # | Gate item | Traceability (existing check / register row) | Evidence state |
|---|---|---|---|
| 1 | **01-A1 to 01-A5 defined and measurable** (the five acceptance criteria of roadmap 5.2, with the D-38-corrected 01-A4 target: p95 targets named for RD-S) | J-01, J-02, J-13 (roadmap structure, PASS); J-03 (FAIL, its 01-A4 arm) | Needs new evidence: the corrected 01-A4 SLO reference (J-03 arm) before exit; the other four arms defer to Phases 04-07 |
| 2 | **INV-001/012/016 enforcement design in executable-testable form** (FF-001, FF-012, FF-016 A-criteria test designs; LEVEL 1) | C-03, C-04, C-08, C-09, C-10 (PASS: domain model, lifecycle, no-merge, pairing outcomes); K-06 (PASS: invariants.yaml schema) | Needs new evidence: the test designs themselves do not exist as artifacts — the FF A-criteria are defined but no test file or property statement has been written |
| 3 | **Parser isolation design** (RK-S05: untrusted-input boundary, parser sandbox or process isolation, fuzzing harness plan) | H-01 to H-08 (PASS: threat model, media-as-untrusted-input); risk-disposition 4.2 (the missing criterion) | Needs new evidence: no isolation design artifact exists; its roadmap amendment (D-09/RK-S05 question 1) must be approved with the risk acceptance |
| 4 | **Single-writer catalog model** (one process owns the write path; repository interface keeps the store swappable, ADR-006 mitigation) | A-11 (PASS: ADR basis); E-01, E-02 (PASS: subsystem separation); D-02 to D-05 (PASS: governance kernel) | Needs new evidence: a one-page write-ownership statement in the Phase 01 design (structural, LEVEL 1) |
| 5 | **Catalog schema version rule from the first release** (three version numbers, offline-versioning section 4; version constant present in the first schema) | D-07 (PASS: traceability rows); K-01 (PASS: index/consistency) | Needs new evidence: the Phase 01 design names the version constant and the change-log file (design-time, cheap) |
| 6 | **Phase 01-exposed High risks dispositioned by the Reviewer** (RK-T01, RK-T02, RK-T05 measurement-scoped, RK-S05, RK-C04, RK-C03; J-08 formally scoped to this subset) | J-08 (FAIL → the scope decision); D-09 rows; D-12, D-12a | Needs the Reviewer's six acceptance records and the J-08 scoping record; the missing-criterion amendments (T01 spike, S05 fuzzing, T05 measurement) approved with them |
| 7 | **Deferred capabilities explicitly excluded** (the Phase 01 Non-goals list written into the Phase 01 design: no Hub, sync, pairing, cleanup, backup, replication, encryption, AI, Vault; the posture display says single-copy, unreplicated) | J-05, J-06 (PASS: phase dependencies and non-goals structure); List 4 (section 4.5) | Needs new evidence: the exclusion list restated in the Phase 01 design (documentation, cheap) |
| 8 | **No unresolved Phase 01-critical safety blocker** (the A-dispositions of sections 7 to 11 cleared: hygiene pass landed — stray file removed or moved, `.pyc` removed, dates set, vocabulary confirmed, `design.md` link rule settled; C-02/C-06 guardrails recorded) | K-10 (FAIL, hygiene), J-11 (PENDING, `.pyc`), D-20b, D-20c, D-13, D-37; C-02, C-06 | Needs the authorized Author pass and its mechanical-validation Run 3 |
| 9 | **The two RD-05 boundary caveats carried as constraints** (schema version; aggregate shape) | D-05a-8 (open, Phase 03); section 5.11 | Needs new evidence: the constraints written into the Phase 01 design (no RD-05 decision needed) |
| 10 | **Reviewer approval of the gate** (the Phase 01 start decision, D-10, recording: the six dispositions, the scoping, the PASS-subset confirmation of section 10.4, and this checklist) | D-10 (open); RD-07 row 24.5 | The decision itself |

**Must NOT require (and this gate does not):** all 263 assumptions validated (the Phase 01 families measure in Phase 01, the rest at their gates); future ADRs final (ADR-026 decides at the Phase 02 K1 gate; ADR-001/002/006 confirm or reopen inside Phase 01, not before it); all 26 risks accepted (20 defer to their own phase entries); roadmap-wide groups passing (the 35 later-phase non-PASS checks stay honestly open at their gates).

## 15. TASK G — The Phase 01 vertical slice

The slice, in one sentence: **import a folder of photos, browse them; Originals are immutable; two equal-checksum files never merge.** It is the thinnest build that makes 01-A1 to 01-A5 runnable. This section is a specification for the Phase 01 plan; **implementation does not begin now.**

### 15.1 Components (minimum, per section 6)

| Component | Content | Notes |
|---|---|---|
| catalog-core (reduced) | SQLite (ADR-006, Proposed — confirmed or reopened by this slice's benchmark) schema with `schema_version` from the first migration; Media_Asset, Media_Revision, Media_Component, Stored_Object, Replica (one local row per stored object) per ADR-007 | Single writer: one process, one repository interface; no epochs, no leases |
| Ingest gate (governance-kernel reduced) | Checksum on write + Protection_Tier assignment (default Standard) in one transaction; the commit fails if no tier (01-A3, INV-016, FF-016); append-only local audit log of ingest, commit and refusal events | The audit entries are the seed of the Phase 02 per-command audit |
| Local storage driver | Content-addressed object store behind the ADR-024 storage-abstraction port; write-once, no overwrite operation (ADR-008 section 4 item 2); derived content (thumbnails, extracted metadata) in a separate tree | The port is the boundary every later driver attaches to |
| Media identity | Hash-on-write, pairing rules with the four outcomes and the conservative default (uncertain pairing awaiting review); sidecar handling per the conservative branch (C-02 guardrail: ambiguous sidecar stored unattached, never merged, never deleted) | 01-A2 is the no-merge test |
| Metadata extraction | Read-only parsers, isolated (RK-S05 design): parsers open Originals read-only, run behind the isolation boundary, produce Catalog records only | The isolation spike and fuzzing run against this component |
| Timeline read model + browse UI | Timeline projection and thumbnail cache, rebuilt from the Catalog, registered with the Read_Model fields (C-06 guardrail); browse p95 is the SLO-02 measurement | Non-writer discipline: read models never write |
| Posture display | Reads the repository, not an assumption: single-copy, unreplicated, library unencrypted on the Device (platform volume layer) | The exit criterion checks this display |

### 15.2 Deferred (everything else)

Sync, manifests, checkpoints, receipts, cleanup, Interim_Backup, K1, epochs/leases/fencing, Recovery_Points, replication, scrub, repair, failover, health model, AI, Vault, platform ports beyond the first, search index (SLO-03), albums, map, edit/revision creation UI. None is stubbed with dead code; the three required interfaces below are the only forward-looking surfaces.

### 15.3 Required interfaces (the forward-looking surface, exactly three)

1. **storage-abstraction port** (ADR-024, Accepted): the local driver implements it; Phase 02's Interim_Backup target, Phase 03's Backup_Repository and Phase 04's remote Replica attach at this port, never by forking the write path.
2. **ingest-committed event**: the audit/event the gate emits on commit (asset, revision, tier, checksum, timestamp) — what Phase 02's sync and receipt machinery subscribe to.
3. **schema version constant**: the catalog's `schema_version` and its change log, per offline-versioning section 4 — what every later migration reads.

### 15.4 Test strategy

| Test | Type | Covers |
|---|---|---|
| INV-001 property: checksum of every Original unchanged across all indexing/derived-generation operations; open-for-write on an Original refused | PBT (LEVEL 1 design, LEVEL 2 run) | 01-A1, FF-001 |
| INV-012 property: generated file pairs with equal checksums and no pairing rule always yield two Media_Assets and one Stored_Object | PBT | 01-A2, FF-012 |
| Ingest atomicity: tier-assignment failure leaves zero committed rows and a refusal audit entry | Integration | 01-A3, FF-016 |
| 01-A3 integration: end-to-end import of the reference folder, source checksum comparison | Integration | 01-A5 |
| Benchmark harness (B-01 ingest, B-02 browse on RD-S; B-03 search deferred with the index) | Benchmark | 01-A4 |
| Parser-isolation spike + fuzzing harness | Security test | RK-S05 condition |
| Per-platform spike (first platform) | Spike | RK-T01 condition |

### 15.5 First platform recommendation

From the [technology evaluation](../01-research/technology-evaluation.md): UI technology Flutter with native modules (recommendation 2.6, confidence Low, Native as fallback); shared core Rust bound with flutter_rust_bridge if Flutter stands (recommendation 3.5). From the [platform capability matrix](../01-research/platform-capability-matrix.md): Windows media access is **supported** (pictures/videos library capabilities, RS-627; UC-601 notes the unpackaged-app path is unverified — the spike must confirm it) and background work is supported (Task Scheduler, RS-629). **Recommendation: build the vertical slice as a Windows desktop application** (Flutter shell over the Rust core), the platform where the capability matrix is greenest for a Device and where RK-P05's desktop-listener content is a non-issue. macOS and Linux are equally "supported" for media access and are the porting targets of Phase 05; none of them is a Hub platform, so no NAS/desktop-listener matrix work enters the slice.

### 15.6 Rollback

The slice is disposable by design: delete the catalog database and the content-addressed object store; the user's source folders are byte-identical (01-A5, INV-001), so nothing is lost. No other state exists (no keys, no receipts, no remote copies). The rollback procedure is one paragraph in the Phase 01 design and is tested once as part of 01-A5's source-integrity check.

### 15.7 Success criteria

01-A1 to 01-A5 (roadmap 5.2) pass at LEVEL 2; the exit criteria land: FF-001/012/016 A-criteria pass and the R-criteria re-read; the benchmark replaces or confirms the RK-T02 assumptions and ADR-006 moves to a Reviewer-recorded status; the posture display shows single-copy, unreplicated; ADR-001/002 are confirmed or reopened by the spike; the parser-isolation and per-platform spike criteria (if amended in) are met.

### 15.8 Stop conditions

1. **Parser isolation is impossible** on the first platform at acceptable cost (the isolation boundary cannot be drawn around the decoder set): stop, record, escalate RK-S05 to the Reviewer — do not proceed with in-process parsers.
2. **Original immutability is unenforceable** at the OS level in a way ADR-008's hash-verification design cannot detect (verification reads cannot be made reliable): stop — INV-001 is non-negotiable.
3. **Catalog p95 is off by an order of magnitude** on RD-S against the SLO targets (not merely missed: a structural miss that the repository interface cannot bridge by tuning): stop, run the ADR-006 contingency evaluation (SQLite → PostgreSQL split is the documented fallback), and re-enter through the gate.

Any stop condition fires as a Phase 01 exit failure with an amendment-log entry; it is not silently absorbed.


## 16. Reviewer decisions required for Phase 01 entry gate

Exactly the decisions the Reviewer must make before Phase 01 starts. Nothing else on the board gates the start.

1. **The six High-risk dispositions** (gate item 6, D-09 rows; the J-08 scoping is recorded with them, D-12/D-12a as bookkeeping):
   - **RK-T01** (Flutter/Rust core platform access), with the per-platform spike criterion approved as the roadmap amendment.
   - **RK-T02** (SQLite/FTS5/sqlite-vec scale), with the deferral-to-measurement condition (01-A4 is the test).
   - **RK-T05** (Capacity_Model inputs unmeasured), scoped to its measurement aspect; the RPO aspect defers to Phase 03 with O-2.
   - **RK-S05** (media parser exploit), with the parser-isolation spike and fuzzing criterion approved as the roadmap amendment.
   - **RK-C04** (Blueprint not validated by an implementation), on the three conditions the disposition lists.
   - **RK-C03** (roadmap ratings are Assumptions), accepted for start; its substance is the re-read at the Phase 01 exit.
2. **The stray-file decision** (D-20b): remove or move `docs/00-product/rd-05-run-liveness-proposal.md` to `docs/10-validation/` (where its five RD-05 companions live), with the index row updated either way.
3. **The hygiene decisions that affect K-07, K-10 and K-11**: authorize the single Author pass (stray file per decision 2, `__pycache__`/`.pyc` removal per D-20, future-dated headers set per D-04a/D-04b, vocabulary confirmation per D-13, the `design.md` link rule per D-37), so the Phase 01 implementation record begins clean.
4. **Approval of the entry gate checklist itself** (gate item 10, D-10): the Reviewer's Phase 01 start decision, recording the six dispositions, the J-08 scoping, the PASS-subset confirmation of section 10.4, and this checklist.
5. **Optional, not a start blocker: the O-2 interim posture** (section 12.3, option 4 with option 1 as the interim eligibility restriction). This can be decided after Phase 01 starts but before Phase 03 planning.
6. **The R24.6 reading (D-39, new):** confirm that Phase 01 may start under the scoped entry gate while the R24.6 Blueprint-readiness statement remains NOT READY, or direct an amendment to R24.6. Without one or the other, the six-risk scoping is a silent narrowing of a normative requirement (section 5.1.2).
7. **The Proposed-ADR reading (D-40, new):** confirm that ADR-001/002/006/007/008 may remain Proposed while Phase 01 implements them, with their status recorded at the Phase 01 exit — or direct that they be moved to Accepted at the Phase 01 start decision (section 12.2).

## 17. Files created or modified; corrections of version 0.1.1

- Created: `docs/10-validation/phase-01-pragmatic-readiness.md` (version 0.1.0, merged from the three temporary parts, which were deleted).
- **Version 0.1.1 corrections** (task 23, this revision):
  1. Added the decision-count reconciliation (section 2.1): 59 (historical, task 21.5), 88 (authoritative, status-cell count of 108 rows), 89 (a substring-count artifact).
  2. Replaced "six High-risk acceptances" with "six High-risk dispositions" throughout, and added the per-risk disposition table (section 5.1.1): entry/exit blocking, mitigation vs. verification vs. acknowledgment, evidence, reversibility. None of the six requires blind acceptance.
  3. Added the R24.6 normative-dependency note (section 5.1.2, decision D-39): the six-risk scoping narrows a normative gate and needs either a recorded reading or an amendment.
  4. Added the exact 41-check classification (section 10): every check id appears exactly once; FAIL 11, PENDING 23, BLOCKED-RD-05 7.
  5. Added section 12.2 (ADR-007/008 Proposed-status dependency): which constraints are normative (INV-001/012, schema version, storage port, derived separation) and which provisional (aggregate shape, write-once mechanism, UI/core stack), with the ADR-001/002/006 remain-Proposed analysis (decision D-40).
  6. Section 12 subsections renumbered (12.2 ADR status, 12.3 O-2, 12.4 recommendation, 12.5 questions).
- Deleted (in version 0.1.0, at merge time): `docs/10-validation/_phase01-part1.md`, `_phase01-part2.md`, `_phase01-part3.md` (the three temporary parts).

- No requirement, invariant, risk status, ADR status, acceptance result or normative architecture document was modified.

## 18. Remaining uncertainties

What is deliberately left open, and why that is acceptable for a Phase 01 start:

- **RD-05 is open and AM-16 is not created.** Acceptable because every RD-05 sub-decision concerns Backup_Subsystem and Recovery_Point machinery first enforced in Phase 03 (section 12); the seven BLOCKED-RD-05 checks unblock together at Phase 03 entry, and Phase 01 carries only the two boundary constraints (schema version, aggregate shape).
- **The 20 non-Phase-01 High risks are all Pending.** Acceptable because their failure modes need a Hub, credentials, backup repositories, replication, mobile platforms or AI, none of which Phase 01 builds; the honest gate for each is its own phase entry (section 8).
- **ADR-001, ADR-002 and ADR-006 remain Proposed.** Acceptable, and intended: the roadmap names them as Phase 01 deliverables, confirmed or reopened at the Phase 01 exit (section 7, bundle 6). Resolving them before Phase 01 would be resolving them without the implementation evidence that is the point of Phase 01.
- **The O-2 Critical 1-hour RPO capacity gap is open.** Acceptable because it is a backup commitment, Phase 03-gated; Phase 01 makes no protection claim and its posture display states single-copy, unreplicated.
- **The assumption count is authoritative at 263.** The three Phase 01 measurement families (A-CM top inputs, A-SB, MA) are validated inside Phase 01; the rest ride their own gates.
- **26 future-dated document headers** remain classified as unverified future dates in the date audit. Acceptable because they are housekeeping (D-04a/D-04b), resolved by the authorized Author pass; nothing in Phase 01 depends on them.
- **The stray file and `__pycache__` remain in place.** Acceptable because both are mechanical hygiene resolved by the same Author pass (decisions 2 and 3 of section 16); nothing in Phase 01 depends on either.

Author-judgment caveats carried from the merged parts (all provisional, all Reviewer-confirmable):

- The classification of the 20 non-Phase-01 High risks as "not exposed by Phase 01" is the Author's reading of the register's Phase column and the roadmap non-goals. It is unconfirmed (D-09 is per-risk and open). If the Reviewer reads any of them as start-blocking, the Phase 01 start condition grows by exactly that risk's acceptance.
- The O-2 recommendation (option 4 plus provisional option 1) is the Author's. It preserves the Reviewer's no-weakening direction but leaves the gap open; only the Reviewer's answers to the section 12.4 questions settle it. No 1-hour RPO satisfaction is claimed for any alternative.
- The five-alternative table's feasibility judgments reuse the gap document's Low-confidence figures (A-CM inputs unmeasured); a benchmark can move any cell.
- The C-02 sidecar residual is safe only under the conservative branch (ambiguous sidecar stored unattached, never merged, never deleted); the final wording is not yet fixed, so Phase 01 implements the conservative branch and logs the provisional decision.
- The minimum architecture's "one local replica row per stored object" shape assumes ADR-007 (Proposed) survives Phase 01 implementation as written; if the implementation disproves it, RK-C04's reassessment trigger fires and the amendment log records the change.
- The validation-level assignment (especially "a benchmark needs running code, so 01-A4 has no LEVEL 1 stage") is a proposal for the Reviewer to confirm; the fitness-functions document may already intend harness designs as R-criteria evidence.
- The entry gate's "new evidence" column assumes the Phase 01 design document does not yet exist; when it is written, gate items 2, 4, 5, 7 and 9 collapse into its sections and the gate re-reads them there.
- The vertical slice's Windows-first recommendation rests on RS-627/RS-629 (Documented) and the unverified UC-601 (unpackaged file access); the spike must confirm the unpackaged path or the slice runs packaged.
- RD-05's non-impact on Phase 01 assumes the schema-versioning and aggregate-shape caveats are carried into the Phase 01 design; if they are not, the deferral becomes a debt.
- This document creates no authority: no check result, risk status, decision, ADR status or phase gate is changed by it.
