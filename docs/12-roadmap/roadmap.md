# Roadmap_Phase 00 to 08

| Field | Value |
|---|---|
| Title | Roadmap_Phase 00 to 08 |
| Status | Draft |
| Version | 0.2.1 |
| Last updated | 2026-11-30 |
| Linked requirements | [R19](../../.kiro/specs/personal-media-ecosystem/requirements.md) (19.1, 19.2, 19.3, 19.4, 19.5, 19.6, 19.7, 19.8, 19.11, 19.12) |

## 1. Purpose and reading guide

This document defines the nine Roadmap_Phases 00 to 08 in dependency order. The phase names follow Requirement 19.1 and amendment AM-04: Phase 03 is the backup, recovery and disaster recovery baseline, and Phase 04 is multi-node replication, scrubbing, repair and failover.

Each phase in section 5 has the same fields: objective, scope, non-goals, dependencies, capabilities, Invariants, security implications, data migration, risks, deliverables, deferred work, complexity, acceptance criteria and exit criteria.

Terms follow the [glossary](../02-architecture/glossary.md). Module names follow the [module catalog](../02-architecture/modular-monolith-evaluation.md). The roadmap contains no calendar dates and no durations. Ordering comes only from dependencies.

The MVP_A and MVP_B evaluation (Requirement 19.9, 19.10) is a separate document. It uses the phase dependencies stated here: MVP_A (Local Library plus One Hub) needs Phases 00 to 03, and MVP_B (Local Library plus Multi-Node Protection) needs Phases 00 to 04.

Amendment AM-14 ([amendment log](../10-validation/amendment-log.md)) is authoritative for this definition. Phases 00 to 02 are an internal cut, named A-MVP01. They are not a release of MVP_A. The Phase 03 baseline dependency and the Phase 02 cleanup rule (no Device cleanup of Important or Critical media before Phase 03, and no valuable media on one Hub without an independent protection path, Requirement 19.7) stay unchanged. The design table that lists MVP_A as Phases 00, 01, 02 is superseded by AM-14.

### 1.1 Evidence names used in acceptance criteria (Requirement 19.12)

Every acceptance criterion in section 5 names the evidence that shows it. These evidence families are used:

| Evidence name | What it is | Defined in |
|---|---|---|
| FF-nnn (R or A) | A Fitness_Function. R is the document review criterion. A is the automated check. | [fitness-functions.md](../03-governance/fitness-functions.md) |
| KM-nn | A key-management test or check. | [key-management.md](../08-security/key-management.md) |
| RT-xxnn, Group A to F | A recovery test or drill. | [recovery-test-plan.md](../10-validation/recovery-test-plan.md) |
| Runbook NN | A disaster recovery runbook drill. | [runbooks](../07-backup-recovery/runbooks/00-overview.md) |
| Property n | A correctness property of the design test set. | Named in the Fitness_Function entries and the design. |
| Failover matrix | The nine failover scenarios. | [failover.md](../06-storage/failover.md) |
| Benchmark | A run of the benchmark plan with the stated reference dataset and SLO. | [sensitivity-benchmark-slo.md](../10-validation/sensitivity-benchmark-slo.md) |
| Review record | A signed entry in the [reviewer decisions](../10-validation/reviewer-decisions.md) document. | |
| Test report | An automated test run archived with the phase exit record. | Produced in the phase. |

A criterion is measurable when it has a pass or fail outcome stated as a count, a state, a refusal or a checksum match. Where a numeric target depends on a value that is still an Assumption, the criterion names the Assumption and uses the measured value when one exists.

## 2. Complexity rubric and Assumptions (Requirement 19.3)

Complexity is relative. It compares phases with each other and gives no effort, cost or duration.

| Label | Meaning |
|---|---|
| S | One module changes. No Critical Invariant is first enforced. No unverified claim blocks the phase. |
| M | Up to two modules change, or several documents only. At most three Critical Invariants are first enforced. |
| L | Three or four modules change, or four to seven Critical Invariants are first enforced, or several unverified platform claims must be resolved. |
| XL | Three or more modules change and eight or more Critical Invariants are first enforced, or a failure-injection test set is part of the exit. |

Each rating is an Assumption. The confidence level is a judgment based on the count of modules, the count of Critical Invariants first enforced (from [invariant-catalog.md](../03-governance/invariant-catalog.md)), and the count of unverified claims the phase depends on. It is not a measurement. The ratings are registered in the [assumptions log](../10-validation/assumptions-log.md) with the identifiers below when the consistency review (task 17.5) runs. Risk [RK-C03](../10-validation/risk-register.md#26-scope-risks) covers the chance that these ratings are wrong.

| ID | Statement | Confidence | Depended on by |
|---|---|---|---|
| A-RP00 | Phase 00 has complexity M. It is documents only and is large in volume. | Medium | This document |
| A-RP01 | Phase 01 has complexity L. It delivers the Catalog, Originals handling, the ingest gate and a local import. It enforces one Critical Invariant (INV-001) and depends on unmeasured Catalog benchmarks (UC-003). | Medium | This document |
| A-RP02 | Phase 02 has complexity L. It delivers sync, pairing, the Protection_Receipt and the Interim_Backup, and first enforces six Critical Invariants. | Low | This document |
| A-RP03 | Phase 03 has complexity XL. It delivers the backup engine with six states, restore validation, K1 and K2 and runbook drills, and first enforces ten Critical Invariants. | Low | This document |
| A-RP04 | Phase 04 has complexity XL. It delivers placement, the Replica state machine, scrubbing, repair, authority and failover with a nine-scenario matrix, and first enforces seven Critical Invariants. | Low | This document |
| A-RP05 | Phase 05 has complexity L. Complexity depends on platform-policy claims that are unverified (RK-P01, RK-P02). | Low | This document |
| A-RP06 | Phase 06 has complexity M. It builds on the existing Catalog and enforces no new Critical Invariant. | Medium | This document |
| A-RP07 | Phase 07 has complexity L. Model choice, licences and quality are unverified (RK-T07, RK-L01). | Low | This document |
| A-RP08 | Phase 08 has complexity L. The unlock behavior per platform is unverified (RK-S02, RK-S03). | Low | This document |

## 3. Dependency rules and checks (Requirement 19.4)

### 3.1 Rules

1. A phase depends only on earlier phases (a lower number). No phase depends on a later phase.
2. No capability depends on a mechanism that a later phase delivers. Where a capability needs a mechanism, the mechanism is delivered in the same or an earlier phase, or the capability is not in the phase.
3. Phase 03 precedes Phase 04. Phase 04 does not start its exit review until the Phase 03 exit criteria pass (RK-C01).
4. No Device cleanup feature ships before Protection_Receipt enforcement exists (Phase 02 rule, section 5.3).
5. Valuable media never accumulates on one Hub without an independent protection path (section 4).
6. The Ecosystem does not rely on multi-node replication as its primary resilience mechanism until the Phase 03 baseline has passed (section 4.3).

### 3.2 Phase dependency table

| Phase | Depends on phases | Needed from each |
|---|---|---|
| 00 | None | Not applicable |
| 01 | 00 | Approved architecture, Invariants_Spec, Governance_Kernel documents, key-management design |
| 02 | 00, 01 | Catalog, Originals handling, ingest gate. K1 from Phase 02 itself (section 6) |
| 03 | 00, 01, 02 | Catalog snapshots, Protection_Receipt, Interim_Backup to replace, K1 records |
| 04 | 00, 01, 02, 03 | Backup baseline, validated Recovery_Points, K1 and K2 records |
| 05 | 00, 01, 02, 03, 04 | Core sync, backup and replication behavior that is stable enough to port |
| 06 | 00, 01, 02 | Catalog and Read_Models (Phase 01). The Privacy_Class filter checks FF-005 and FF-011 (Phase 02) |
| 07 | 00, 01, 02, 06 | Governance proposal path (Phase 00 and 01), Privacy_Class and the AI exclusion of Vault (Phase 02), organized library surfaces (Phase 06) |
| 08 | 00, 01, 02, 03 | Key-management design (Phase 00), K1 (Phase 02), K2 (Phase 03) |

Phases 05, 06, 07 and 08 do not depend on one another except where the table says so. Phase 06 does not depend on Phase 03, 04 or 05. Phase 07 does not depend on Phase 03, 04 or 05. Phase 08 does not depend on Phase 04, 05, 06 or 07, because K3 (multi-node key work) sits in Phase 04 and is not needed for the Vault user experience on one Hub. If Phase 08 is delivered on a multi-node deployment, it uses K3 from Phase 04, and Phase 08 then also depends on Phase 04. That dependency is backward, so it is allowed.

### 3.3 Mechanism check

| Capability | Mechanism it needs | Delivered in | Check |
|---|---|---|---|
| Interim_Backup is encrypted | K1 (Recovery_Code, KB, per-object DEKs) | Phase 02 | Same phase. Gate in section 6. |
| Device cleanup | Protection_Receipt issuance and validation | Phase 02 | Same phase. Cleanup ships after enforcement. |
| Receipt for Important and Critical tiers | A VALIDATED Recovery_Point chain | Phase 03 | Cleanup for these tiers is deferred to Phase 03 (section 5.3). |
| Encrypted Backup_Repository shown to restore | K2 key-recovery drill | Phase 03 | Same phase. |
| Multi-node rotation after revocation | K3 | Phase 04 | After K1 and K2. |
| Replica repair source | Verified Replica and a VALIDATED Recovery_Point fallback | Phase 04, Phase 03 | Earlier phase. |
| AI jobs never read Vault | ai-scheduler assignment rule, Privacy_Class filter | Phase 02 (FF-011), Phase 07 | Earlier phase. |
| Vault unlock user interface | K4 | Phase 08 | Same phase. No Vault data is stored before Phase 08 ships the Vault experience. |

## 4. Protection ordering rules

### 4.1 Valuable media and one Hub (Requirement 19.7)

Valuable media is media with Protection_Tier Important or Critical, plus any asset that the user marks as valuable, plus every Standard asset that the Hub holds as its only copy once the Device cleanup feature exists. Phase 01 has no Hub. A Phase 01 library lives on one Device and the protection posture shows it as single-copy and unreplicated (node-trust section 6.5, Mode A).

From Phase 02 on, the Hub applies these rules:

1. The Hub enables ingestion of valuable media only after a qualifying Interim_Backup target is configured and has passed a write and read-back probe ([Interim_Backup definition](../07-backup-recovery/restore-and-protection-policy.md#41-definition)). Until then, the Device keeps its copy, the asset shows as unprotected, and no Protection_Receipt is issued.
2. A Hub that holds an ingested valuable asset without a verified Interim_Backup copy or a later VALIDATED Recovery_Point shows that asset as under-protected in the health model and counts Time_At_Risk.
3. From Phase 03 on, the Backup_Subsystem replaces the Interim_Backup for a scope only after a VALIDATED Recovery_Point holds every asset of that scope. The Interim_Backup is not deleted before then.
4. In Phase 04 and later, a Replica is never counted as the backup (INV-007, INV-015).

### 4.2 No Device cleanup before Protection_Receipt enforcement (Requirement 19.6)

The Device cleanup feature is not part of the Phase 01 deliverables. It is part of Phase 02 and ships only together with the Protection_Receipt check on the Device (INV-029) and the Hub-side issuance rule. The exit evidence is FF-029 (A) and Property 23.

### 4.3 Backup baseline before reliance on replication (Requirement 19.8)

Phase 03 exit criteria must pass before the Ecosystem treats multi-node replication as its primary resilience mechanism. Phase 04 deliverables therefore state their protection claims in terms of the Phase 03 baseline: a Replica adds availability and repair sources, and the backup remains the protection against deletion, corruption and ransomware. A Phase 04 feature that reports an asset as protected on Replicas alone, with no verified backup copy, is a defect. The evidence is FF-007, FF-015 and FF-025 (A) in Phase 04, which build on the Phase 03 results.

## 5. Phases

Common links for all phases: the [risk register](../10-validation/risk-register.md), the [Invariant catalog](../03-governance/invariant-catalog.md) and the [Fitness_Functions](../03-governance/fitness-functions.md). Risks are listed by identifier.

### 5.1 Phase 00: Architecture, Governance, Security Foundations and Key-Management Design

| Field | Content |
|---|---|
| Objective | Fix the architecture, governance rules, security model and key-management design in reviewed documents, so that implementation phases do not re-derive load-bearing decisions. |
| Scope | The Blueprint documents under `docs/`: product vision, research, architecture and domain model, Invariants_Spec, Governance_Kernel, Fitness_Functions, threat model, media, sync, storage, backup, security and key-management design, AI architecture, validation documents, ADRs and this roadmap. |
| Non-goals | No application code. No benchmark runs beyond the prototypes that reduce the highest-ranked Assumptions. No product choice that an ADR leaves `Proposed` without a revisit condition. |
| Dependencies on phases | None. |
| Dependencies on modules | None (documents only). |
| Domain capabilities | None delivered. Defines the capabilities of all later phases. |
| Invariants | All 32 Active and Adopted Invariants are defined. Verification is by R criterion of each Fitness_Function (FF-001 to FF-034, 32 entries). |
| Security implications | The threat model and the key-management design exist before any key is generated. The cryptographic library choice is recorded in an ADR before Phase 02. No custom cryptography (ER-22). |
| Data migration | None. No user data exists. |
| Risks | [RK-T05](../10-validation/risk-register.md#21-technical-risks), RK-C02, RK-C03, RK-C04, RK-C05, RK-D05, RK-S02, RK-L03, RK-L04. |
| Deliverables | The documents above. [ADR-001 to ADR-025](../11-decisions/README.md), including [ADR-004](../11-decisions/ADR-004.md) (Hub versus peer-to-peer), [ADR-005](../11-decisions/ADR-005.md) (modular monolith) and [ADR-010](../11-decisions/ADR-010.md) (Vault and Privacy_Class). [ADR-026](../11-decisions/ADR-026.md), the cryptographic library ADR named in key-management section 13, open decision 1 (status Proposed, confidence Low, no library selected, added under Reviewer decision RD-02). [Key-management design](../08-security/key-management.md). |
| Deferred work | Library selection results that need a prototype (first prototype in Phase 01 or Phase 02). Every benchmark of the benchmark plan. |
| Complexity | M (Assumption A-RP00, confidence Medium). |

**Acceptance criteria**

| # | Criterion | Evidence |
|---|---|---|
| 00-A1 | Every Active and Adopted Invariant has one Fitness_Function and every R criterion passes. Count is 32 of 32. | Fitness_Functions coverage table (section 3), review record. |
| 00-A2 | Every ADR in the ADR index has a status, an Evaluation_Table or Research_Source reference, and a revisit condition. | ADR index, review record. |
| 00-A3 | The key-management document is Approved and [ADR-026](../11-decisions/ADR-026.md), the ADR for the cryptographic library selection, exists (status may be `Proposed`). ADR-026 is `Proposed` with Confidence Low and selects no library. The selection is a Phase 01 or Phase 02 prototype result, and K1 (Phase 02 gate) needs it settled first. | Document header, ADR file. |
| 00-A4 | Every cross-document link resolves and every defined term matches the glossary. | Consistency review (task 17.5) report. |
| 00-A5 | Every open Critical or High risk has a Reviewer acceptance entry. | [Risk register section 3](../10-validation/risk-register.md#3-exposure-summary-and-reviewer-acceptance), review record. |

**Exit criteria**

- All acceptance criteria 00-A1 to 00-A5 pass.
- Every acceptance group of the Blueprint has passed (Requirement 24.6).
- The Phase 01 start decision is recorded by the Reviewer.
- Invariant verification (Requirement 19.11): the R criterion of every Invariant passes, as 00-A1 shows.

### 5.2 Phase 01: Local Media Foundation

| Field | Content |
|---|---|
| Objective | A user can import and manage a media library on one Device with no network and no account, with Originals never modified. |
| Scope | One Device, Mode A. Catalog, Asset, Revision, Component and Replica aggregates. Local storage of Originals. Media discovery and local import. The ingest gate with tier assignment. Derived content kept apart from Originals. Basic browse of imported media. |
| Non-goals | No Hub. No sync, pairing or Device cleanup. No backup beyond what the user does by hand. No replication. No encryption of the library (K1 starts in Phase 02). No AI. No Vault data. No claim that the library is protected. |
| Dependencies on phases | 00. |
| Dependencies on modules | `catalog-core`, `governance-kernel` (ingest gate, audit), `storage-abstraction` (local driver), plus the application and presentation shell. |
| Domain capabilities | Import by copy, checksum on write, Asset and Revision creation, Protection_Tier assignment in the ingest transaction (default Standard), pairing rules for related files (no merge on checksum alone), local browse of the Catalog. Posture display: single-copy, unreplicated. |
| Invariants | INV-001 (first enforced), INV-012 and INV-016 (first enforced). Verified through FF-001, FF-012, FF-016 (A). |
| Security implications | Media files are untrusted input. Parsers are isolated from key material (RK-S05). No key material exists yet, so the key-management design has no implementation in this phase. The library is unencrypted on the Device and relies on the platform volume layer. This is stated in the posture display. |
| Data migration | Existing libraries are imported by copy. The source files are not changed (INV-001). The Catalog schema carries a version from its first release, so later phases migrate it under [the offline, versioning and migration rules](../05-synchronization/offline-versioning-migration.md). |
| Risks | RK-T01, RK-T02, RK-T08, RK-S05, RK-P05, RK-C04. The single-copy state of a Device library is a known gap. It is closed from Phase 02 for Hub-held media. |
| Deliverables | A Device build of the Catalog and import path. Reference dataset runs RD-S and RD-M for Catalog size ([ADR-006](../11-decisions/ADR-006.md)). The UI technology and core decision confirmed or reopened ([ADR-001](../11-decisions/ADR-001.md), [ADR-002](../11-decisions/ADR-002.md)). Originals immutability mechanism implemented ([ADR-008](../11-decisions/ADR-008.md)). Asset and Replica model implemented ([ADR-007](../11-decisions/ADR-007.md)). Deduplication approach implemented ([ADR-016](../11-decisions/ADR-016.md)). Storage abstraction local driver ([ADR-024](../11-decisions/ADR-024.md)). |
| Deferred work | Sync and Hub (Phase 02). Backup (Phase 03, with the Interim_Backup for Hub-held media in Phase 02). Search, albums and map (Phase 06). Other platforms (Phase 05). |
| Complexity | L (Assumption A-RP01, confidence Medium). |

**Acceptance criteria**

| # | Criterion | Evidence |
|---|---|---|
| 01-A1 | The checksum of every Original is equal before and after an indexing run, and an open-for-write call by an indexer on an Original is refused. | FF-001 (A) test report. |
| 01-A2 | Two files with equal checksums and no pairing rule give two Media_Assets and no merge. | FF-012 (A) test report. |
| 01-A3 | An ingest whose tier assignment fails does not commit, and a query for committed assets without a tier returns zero rows. | FF-016 (A) test report. |
| 01-A4 | With the network disabled, import, browse and revision creation work for a library of the Small Library_Scenario (10,000 photos and 500 videos) and the Catalog p95 targets of the SLO section are met, or the measured value is recorded against the target. | Benchmark on RD-S, Test report. |
| 01-A5 | Importing a source folder leaves every source file byte-identical (checksum match for 100 percent of sampled files). | Test report. |

**Exit criteria**

- 01-A1 to 01-A5 pass.
- Invariant verification (Requirement 19.11): FF-001, FF-012 and FF-016 A criteria pass, and the R criteria of INV-001, INV-012 and INV-016 are re-read against the implemented components.
- The Catalog benchmark results replace or confirm the Assumptions of RK-T02, and [ADR-006](../11-decisions/ADR-006.md) is moved from `Proposed` to a status the Reviewer records.
- The posture display shows the library as single-copy and unreplicated.

### 5.3 Phase 02: Device Synchronization, Controlled Ingestion, Protection_Receipt and Interim Independent Protection

| Field | Content |
|---|---|
| Objective | A Device can send media to one Hub under controlled ingestion, and the Hub never holds valuable media without an independent protection path. A Device frees its local copy only after a valid Protection_Receipt. |
| Scope | Pairing and Device identity. Sync sessions, manifests and checkpoints. Resumable chunked transfer. Ingest_Receipt and Protection_Receipt. The Interim_Backup. Device cleanup (gated). Reconciliation of long-offline Devices. K1 foundation key management. Privacy_Class filters on the surfaces that exist. The AI-exclusion rule for Vault in job assignment. |
| Non-goals | No full backup, Recovery_Point lifecycle or VALIDATED state (Phase 03). No second Replica or multi-node placement (Phase 04). No key rotation or recovery drill (K2, Phase 03). No Vault user experience (Phase 08). No iOS background ingestion promise (Phase 05). |
| Dependencies on phases | 00, 01. |
| Dependencies on modules | `sync-engine`, `governance-kernel` (ingest gate, receipt issuance, cleanup guard), `security-kernel` (Device identity, K1), `storage-abstraction` (Interim_Backup target), `catalog-core`. |
| Domain capabilities | Pair a Device. Sync metadata. Ingest with stable operation identifiers. Issue an Ingest_Receipt after staging and checksum verification. Issue a Protection_Receipt only at the tier minimum, counting a qualifying Interim_Backup as the backup copy where the tier allows (Standard). Device cleanup after a valid Protection_Receipt. Reconcile before submitting after the Maximum_Offline_Period. Revoke a Device. |
| Invariants | INV-004, INV-005, INV-008, INV-010, INV-011 and INV-029 (Critical, first enforced), INV-003, INV-006, INV-009 and INV-030 (High, first enforced). Verified through FF-003, FF-004, FF-005, FF-006, FF-008, FF-009, FF-010, FF-011, FF-029, FF-030 (A). |
| Security implications | Device identity is checked at the Hub for every command (INV-004). Pairing uses a one-time token with fingerprint confirmation (RK-S06). K1 applies: the Interim_Backup is a backup copy that [node-trust section 6.2](../08-security/node-trust.md#62-requirement-per-protection_tier) requires to be encrypted at the object layer, with credentials that give the Hub no delete right on the Interim_Backup (Interim_Backup condition 4). No encrypted object is written before the Recovery_Code is confirmed (KM-05). No key bytes appear in logs or the Catalog (KM-02). |
| Data migration | The Phase 01 Device Catalog is registered with the Hub. Existing Device assets are ingested through the controlled ingestion flow and keep their Device copy until a valid Protection_Receipt exists. The Catalog schema migrates under the versioning rules. Unprotected Phase 01 assets are shown as such. |
| Risks | RK-D01, RK-D06, RK-S01, RK-S06, RK-T06, RK-O04, RK-D05 (K1 loss disclosure). |
| Deliverables | Hub with sync endpoint ([ADR-013](../11-decisions/ADR-013.md)). Sync protocol ([ADR-012](../11-decisions/ADR-012.md)). Hub-versus-peer decision implemented ([ADR-004](../11-decisions/ADR-004.md)). Backup versus sync separation in the Interim_Backup writer ([ADR-011](../11-decisions/ADR-011.md)). Vault and Privacy_Class filter ([ADR-010](../11-decisions/ADR-010.md)). K1 per [key-management section 12](../08-security/key-management.md#12-roadmap-placement-requirement-195). Interim_Backup writer and restore command. Hub-loss drill procedure. |
| Deferred work | Device cleanup for Important and Critical tiers (needs a VALIDATED Recovery_Point chain, Phase 03). Replacement of the Interim_Backup (Phase 03). K2 (Phase 03). Multi-node placement (Phase 04). Platform ports (Phase 05). |
| Complexity | L (Assumption A-RP02, confidence Low). |

**Phase 02 rules (Requirements 19.6, 19.7)**

1. **Interim_Backup is required for valuable media.** A valuable asset ingested into a Hub has a qualifying Interim_Backup copy before a Protection_Receipt is issued for it.
2. **No Device cleanup before Protection_Receipt enforcement.** The cleanup feature, the cleanup guard on the Device and the Hub issuance rule ship in one release. No build with the cleanup feature and without the guard is released.
3. **Tier limit.** An Interim_Backup meets the backup row of the Standard tier only. For Important and Critical assets, the Protection_Receipt is not issued until Phase 03, so Device cleanup for those tiers waits ([restore-and-protection-policy section 4.3](../07-backup-recovery/restore-and-protection-policy.md#43-effects-on-tiers-and-the-interim_backup-lifecycle)).
4. **An unversioned mirror is not an Interim_Backup.** It is not counted and not described as a backup.
5. **K1 gate.** K1 is a Phase 02 gate. If a Phase 02 scope decision defers the encrypted Interim_Backup, K1 moves to Phase 03 entry, and the Phase 02 Interim_Backup carries a recorded exception under [node-trust section 7.3](../08-security/node-trust.md#73-exceptions). The default plan is K1 in Phase 02. See section 6.

**Acceptance criteria**

| # | Criterion | Evidence |
|---|---|---|
| 02-A1 | An unpaired Device requesting the manifest, a media object and an ingest is refused each time, and each attempt has an audit entry (three of three refusals, three audit entries). | FF-004 (A) test report. |
| 02-A2 | The same ingest operation sent twice gives one revision and one Replica, and the second call returns the first outcome. | FF-006 (A). |
| 02-A3 | A transfer cut before the last chunk, and a transfer with one corrupted chunk, each commit zero Replicas and zero revisions. | FF-008 (A). |
| 02-A4 | Local cleanup with only an Ingest_Receipt is refused. A Hub storage failure injected between the two receipts leaves the Device copy intact. | FF-029 (A), Property 23. |
| 02-A5 | A Device beyond its Maximum_Offline_Period that uploads a deleted asset without reconciling is not accepted. | FF-030 (A), Property 24. |
| 02-A6 | A Device revoked while offline is refused on reconnect and its earlier sessions are invalid. | FF-010 (A). |
| 02-A7 | An AI proposal for a user-confirmed field is rejected. An AI result for revision N against an asset at N+1 is rejected. A job queued before an asset becomes Vault is cancelled. | FF-003, FF-009, FF-011 (A). |
| 02-A8 | An asset set to Hidden or Vault is absent from every surface that exists in the phase. | FF-005 (A). |
| 02-A9 | Hub-loss drill: with the Hub store removed, a restore from the Interim_Backup alone to an empty location restores every sampled valuable asset with a checksum match, and the report says "interim copy, restore tested" and not "validated". | Hub-loss drill report, restore-and-protection-policy section 4.1 condition 1 and 4.2. |
| 02-A10 | A deletion or Tombstone on the Hub does not remove the Interim_Backup copy, which still restores. | Test report (Interim_Backup condition 2). |
| 02-A11 | With no qualifying Interim_Backup configured, the Hub does not enable valuable-media ingestion, and zero Protection_Receipts are issued. | Test report. |
| 02-A12 | No encrypted object is written before the Recovery_Code is confirmed. A scan of logs and the Catalog finds zero key bytes. | KM-05, KM-02. |

**Exit criteria**

- 02-A1 to 02-A12 pass.
- **Interim_Backup:** every valuable asset ingested in the exit test has a qualifying Interim_Backup copy with a verification record (Requirement 19.6).
- **Cleanup gate:** a release inventory shows that the cleanup feature appears only in builds that contain the Protection_Receipt guard. 02-A4 passes on every build that contains the cleanup feature (Requirement 19.6).
- **Invariant verification (Requirement 19.11):** FF-003, FF-004, FF-005, FF-006, FF-008, FF-009, FF-010, FF-011, FF-029 and FF-030 A criteria pass.
- The K1 record is complete: K1 delivered, or the exception record under node-trust section 7.3 is signed and K1 is listed as Phase 03 entry.
- The Phase 02 risks RK-D01 and RK-D06 have a Reviewer acceptance entry after the drills.

### 5.4 Phase 03: Versioned Backup, Recovery and Disaster Recovery Baseline

| Field | Content |
|---|---|
| Objective | Establish full versioned backup with restore validation and a disaster recovery baseline, so that the Ecosystem has protection against deletion, corruption and ransomware that does not rely on replication. |
| Scope | The Backup_Subsystem and Backup_Repository. The six-state Recovery_Point lifecycle through VALIDATED. Consistent_Cut. Restore with seven steps and no overwrite. Restore validation by sampling. Retention independent of sync. Credential isolation. Catalog snapshots in each Recovery_Point. K2. Disaster recovery runbooks and the first drills. Replacement of the Interim_Backup. Receipts for Important and Critical tiers. |
| Non-goals | No multi-node replication or failover (Phase 04). No Replica repair from other nodes. No Vault user experience (Phase 08). No claim of ransomware resilience for a repository that fails the isolation probes. |
| Dependencies on phases | 00, 01, 02. |
| Dependencies on modules | `backup-engine`, `catalog-core` (Catalog snapshot), `storage-abstraction` (Backup_Repository targets), `security-kernel` (K1, K2), `governance-kernel`, `health-observability` (backup status). |
| Domain capabilities | Create a Recovery_Point. Verify and commit it. Validate it by restore of a stratified sample. Report status wording that uses "validated" only for VALIDATED. Restore single assets, folders and the Catalog. Run key-recovery drills. Rotate CR, passphrase, KR and master keys. Retire the Interim_Backup for a scope after a VALIDATED point holds the scope. |
| Invariants | INV-002, INV-007, INV-015, INV-017, INV-020, INV-024, INV-027, INV-028, INV-033 and INV-034 (Critical, first enforced). Verified through FF-002, FF-007, FF-015, FF-017, FF-020, FF-024, FF-027, FF-028, FF-033, FF-034 (A). |
| Security implications | K2 is delivered. Credentials of the Hub and sync components have no delete right and no retention right on the Backup_Repository (INV-027, INV-020). The Vault encryption gate refuses a Vault object without an encrypted backup path (INV-033). A repository that cannot meet isolation is labelled not ransomware-resilient. The loss warnings of key-management section 8.3 are shown. |
| Data migration | Interim_Backup content and history are covered by retained Recovery_Points before the Interim_Backup is retired for a scope. The Catalog schema version of each Recovery_Point is recorded. Existing unencrypted Interim_Backup content, if the K1 exception was used in Phase 02, is re-encrypted into the Backup_Repository and the exception record is closed. |
| Risks | RK-D03, RK-D04, RK-D05, RK-S04, RK-O01, RK-O02, RK-O03, RK-O04, RK-L02, RK-P03, RK-P04, RK-C01. |
| Deliverables | Backup architecture implemented ([ADR-011](../11-decisions/ADR-011.md), [ADR-021](../11-decisions/ADR-021.md)). Disaster recovery and storage health ([ADR-025](../11-decisions/ADR-025.md)). Storage abstraction for remote Backup_Repository targets ([ADR-024](../11-decisions/ADR-024.md)). K2 per [key-management section 12](../08-security/key-management.md#12-roadmap-placement-requirement-195). Backup engine licence and platform review (RK-L02). Runbooks 01 to 13 reviewed, with the drills of the baseline set. Restore validation sampler. |
| Deferred work | Replica placement, scrubbing, repair and failover (Phase 04). Multi-node key rotation (K3, Phase 04). Vault backup user interface (Phase 08). |
| Complexity | XL (Assumption A-RP03, confidence Low). |

**Acceptance criteria**

| # | Criterion | Evidence |
|---|---|---|
| 03-A1 | An asset in a TRANSFERRED point is not reported as backed up. An asset is reported as backed up only from COMMITTED, and the VALIDATED state requires a restore validation result. | FF-002, FF-024, FF-034 (A), Property 14, Property 15. |
| 03-A2 | After a sync deletion, earlier Recovery_Points still contain the asset and it restores. After a Tombstone, the Backup_Repository content is unchanged. | FF-007, FF-015 (A). |
| 03-A3 | A point whose catalog refers to a missing object fails at VERIFIED. A run that fails midway leaves the previous VALIDATED point byte-identical. | FF-017, FF-028 (A). |
| 03-A4 | A retention reduction with a sync credential is denied. Deletion of repository content with Hub credentials is refused. | FF-020, FF-027 (A). |
| 03-A5 | A backup of a Vault asset without an encrypted path is refused, and a scan of a repository finds zero Vault objects in plaintext. | FF-033 (A), Property 13. |
| 03-A6 | The key-recovery drill passes on a clean Device with the Recovery_Code and a repository copy. An encrypted Backup_Repository without a passed drill is shown as NEVER_RUN. | KM-06, KM-07. |
| 03-A7 | Groups A, B, C and D of the recovery test plan pass, and at least one Group E drill passes for the Standard and Important tiers. RT-DR01, RT-DR06, RT-DR07 and RT-DR12 pass and each result is recorded. | [Recovery test plan](../10-validation/recovery-test-plan.md), baseline exit gate. |
| 03-A8 | At least one disaster recovery runbook is proven end to end on a clean target. Runbook 01 (primary disk failure) and Runbook 05 (ransomware infection) are executed and their results recorded. | Runbook drill reports. |
| 03-A9 | The Important and Critical tier assets in the exit test have a VALIDATED Recovery_Point chain, and the Hub issues a Protection_Receipt for them. | Test report, Protection_Receipt records. |
| 03-A10 | The Interim_Backup is retired for a scope only when a VALIDATED Recovery_Point holds every asset of that scope. A retirement attempt with a missing asset is refused. | Test report. |

**Exit criteria**

- 03-A1 to 03-A10 pass.
- **K2:** the drill of 03-A6 passes. K2 is part of the exit for any encrypted Backup_Repository or encrypted off-site copy.
- **Baseline before replication:** the Phase 03 exit review is recorded before any Phase 04 exit review starts (rule 3 in section 3.1, Requirement 19.8).
- **Invariant verification (Requirement 19.11):** FF-002, FF-007, FF-015, FF-017, FF-020, FF-024, FF-027, FF-028, FF-033 and FF-034 A criteria pass. FF-029 and FF-030 are re-run with the Backup_Subsystem active.
- The unvalidated claims of RK-D03 and RK-D04 each have a Reviewer acceptance entry after the drills.

### 5.5 Phase 04: Multi-Node Replication, Integrity Scrubbing, Repair and Failover

| Field | Content |
|---|---|
| Objective | Add Replicas on several Storage_Nodes with verified health, scrubbing, repair from verified sources and controlled failover, on top of the Phase 03 backup baseline. |
| Scope | Storage_Node enrollment and trust. Placement policy. Replica state machine. Integrity scrubbing and quarantine. Verified-source repair. Catalog replication to a standby. Authority_Epoch, lease, promotion and demotion. Storage health model. K3. |
| Non-goals | No new backup mechanism. No reliance on Replicas as backup. No cross-platform ports beyond the node platforms selected for the first release (Phase 05). No Vault user experience (Phase 08). |
| Dependencies on phases | 00, 01, 02, 03. |
| Dependencies on modules | `replication-engine`, `integrity-repair`, `health-observability`, `governance-kernel` (authority and promotion), `security-kernel` (node trust, K3), `catalog-core`, `storage-abstraction`, `backup-engine` (fallback source). |
| Domain capabilities | Enroll a node. Place Replicas by tier. Verify before HEALTHY. Scrub on the tier cadence. Quarantine and repair. Report Time_At_Risk. Promote a standby with fencing. Reconcile a rejoining node. |
| Invariants | INV-013, INV-014, INV-018, INV-019, INV-021, INV-022 and INV-023 (Critical, first enforced), INV-025 and INV-026 (High, first enforced). Verified through FF-013, FF-014, FF-018, FF-019, FF-021, FF-022, FF-023, FF-025, FF-026 (A). |
| Security implications | Node trust and enrollment per the node-trust document. K3: rotation after node revocation across several nodes. Failure domains count only when Verified (RK-D07). Stale primaries are fenced (INV-021, INV-022). Every Replica read passes an integrity check (INV-013). |
| Data migration | Existing single-copy Hub assets are placed on additional nodes by the placement policy. Backup content is not changed. The Catalog is replicated to a standby by snapshot first ([ADR-023](../11-decisions/ADR-023.md) interim position). |
| Risks | RK-T03, RK-T04, RK-D02, RK-D07, RK-D08, RK-D09, RK-O02, RK-O05, RK-O06, RK-P04, RK-C01. |
| Deliverables | Storage_Node model ([ADR-017](../11-decisions/ADR-017.md)). Replication mode ([ADR-018](../11-decisions/ADR-018.md)). Placement policy and checksum algorithm ([ADR-019](../11-decisions/ADR-019.md)). Integrity and scrubbing ([ADR-020](../11-decisions/ADR-020.md)). Failover and authority ([ADR-022](../11-decisions/ADR-022.md)). Split-brain prevention and Catalog replication ([ADR-023](../11-decisions/ADR-023.md)). Storage health ([ADR-025](../11-decisions/ADR-025.md)). K3. Failover matrix test set. Catalog replication benchmark. |
| Deferred work | Additional node platforms (Phase 05). Advanced split-brain hardening beyond the baseline fencing, such as hardware-backed witness options (Phase 08). |
| Complexity | XL (Assumption A-RP04, confidence Low). |

**Acceptance criteria**

| # | Criterion | Evidence |
|---|---|---|
| 04-A1 | A move to HEALTHY without a checksum match is refused. With one Replica marked CORRUPTED, restore and repair do not read it. A repair whose only source has no verification result is refused. | FF-013, FF-018, FF-023 (A). |
| 04-A2 | After one node is failed, every Replica on the other nodes still exists. Media with no Catalog entry is quarantined and not deleted. | FF-014 (A), Property 20, Property 25. |
| 04-A3 | The failover matrix of nine scenarios passes (nine of nine). A promotion while the old authority is reachable and has not confirmed demotion is refused. A write with a lower epoch is rejected. | FF-019, FF-021 (A), Failover matrix, Property 27, Property 28. |
| 04-A4 | A node rejoining with a lower epoch and divergent writes does not change the promoted node's state, and its writes are quarantined. | FF-022 (A), Property 29. |
| 04-A5 | After a tier is raised, the asset is not reported fully protected until verified copies meet the new target. A node with unknown or critical storage health advertises no healthy capacity and receives no new placement. | FF-025, FF-026 (A), Property 16. |
| 04-A6 | Corruption injected into one Replica on each supported node platform is detected by scrub, quarantined and repaired from a verified source, and the repair completes with a checksum match. | Corruption injection test report, scrub benchmark (A-135). |
| 04-A7 | The Catalog replication benchmark meets the lag bound of 5 minutes (A-C01) for the Large Library_Scenario, or the result is recorded and [ADR-023](../11-decisions/ADR-023.md) is revised to option (a). | Benchmark, ADR-023 revision. |
| 04-A8 | A report on an asset that has Replicas but no verified backup copy does not say "protected". Zero such reports in the test set. | FF-007, FF-025 (A) with the Phase 03 baseline. |

**Exit criteria**

- 04-A1 to 04-A8 pass.
- The Phase 03 exit record is complete and dated before the Phase 04 exit record (rule 3 in section 3.1).
- **Invariant verification (Requirement 19.11):** FF-013, FF-014, FF-018, FF-019, FF-021, FF-022, FF-023, FF-025 and FF-026 A criteria pass. FF-007, FF-015 and FF-020 are re-run with replication active.
- K3 passes a rotation after the revocation of one node in a three-node test.
- RK-D02, RK-D07, RK-D08 and RK-T04 have a Reviewer acceptance entry after the tests.

### 5.6 Phase 05: Cross-platform Expansion

| Field | Content |
|---|---|
| Objective | Bring the supported Device and node platforms to parity on core sync, backup and storage behavior. |
| Scope | Additional Device platforms (mobile, desktop) and node platforms (NAS, desktop, server) selected from the [platform capability matrix](../01-research/platform-capability-matrix.md). Platform-specific secure-store use. Platform background and permission handling. |
| Non-goals | No new core behavior. No platform that cannot meet the key-holding rules is given a key-holding role (RK-S02). No promise of unattended iOS ingestion beyond what the platform matrix supports. |
| Dependencies on phases | 00, 01, 02, 03, 04. |
| Dependencies on modules | All core modules through their public interfaces. Presentation and platform integration layers. |
| Domain capabilities | The Phase 01 to Phase 04 capabilities on each added platform, within the limits recorded per platform. |
| Invariants | No new Invariant is first enforced. Each Fitness_Function of Phase 01 to Phase 04 re-runs per platform. |
| Security implications | Per-platform secret store and non-exportable key use (RK-S02). Platform protection status is shown. A platform without a secret store gets no key-holding role. App-store and platform policy limits apply (RK-P01, RK-P02). |
| Data migration | None for the Catalog schema. Device registration on each new platform follows the Phase 02 pairing flow. |
| Risks | RK-T01, RK-T06, RK-S02, RK-P01, RK-P02, RK-P05, RK-L03. |
| Deliverables | One build per added platform. Platform capability results per platform. UI stack decision confirmed per platform ([ADR-001](../11-decisions/ADR-001.md)). Updated platform capability matrix. |
| Deferred work | Platforms that fail the policy or secret-store checks. Features that need platform capabilities the research does not verify. |
| Complexity | L (Assumption A-RP05, confidence Low). |

**Acceptance criteria**

| # | Criterion | Evidence |
|---|---|---|
| 05-A1 | On each added platform, the Phase 01 and Phase 02 A criteria listed in sections 5.2 and 5.3 pass. | Per-platform test report. |
| 05-A2 | On each added platform that holds keys, a secret-store test shows that no key bytes are written outside the store. | KM-02 per platform. |
| 05-A3 | Each added platform has an entry in the platform capability matrix with every limit stated and each claim marked Verified or Unverified. | Updated matrix, review record. |
| 05-A4 | The overnight ingest of the base-case burst on each mobile platform completes or reports the exact platform limit that stopped it. | Device test report ([RK-T06](../10-validation/risk-register.md#21-technical-risks)). |

**Exit criteria**

- 05-A1 to 05-A4 pass for every platform declared supported at release. A platform that does not pass is listed as unsupported and not shipped.
- **Invariant verification (Requirement 19.11):** the A criteria of FF-001, FF-004, FF-006, FF-008, FF-029 and FF-013 pass on each added platform that implements the matching capability.

### 5.7 Phase 06: Media Organization

| Field | Content |
|---|---|
| Objective | Give the user albums, tags, a timeline, search, a map view and playback over the Catalog. |
| Scope | Albums, tags, collections, timeline, full-text search, map view and media playback delivery. Read_Models for these surfaces. |
| Non-goals | No AI-derived tags or search (Phase 07). No Vault surface (Phase 08). No new sync or storage behavior. |
| Dependencies on phases | 00, 01, 02. |
| Dependencies on modules | `catalog-core` (Read_Models), `security-kernel` (Privacy_Class filter), `governance-kernel` (user-confirmed metadata), `storage-abstraction` (derived content). |
| Domain capabilities | Organize and find assets. User-confirmed metadata classes. Derived thumbnails and previews as separate Stored_Objects. |
| Invariants | No new Invariant is first enforced. INV-001, INV-005 and INV-012 are re-verified on the new surfaces. |
| Security implications | Every new surface (gallery, search, timeline, map view) applies the Privacy_Class filter. A Hidden or Vault asset appears on none of them (INV-005). Location data in the map view is subject to the Privacy_Class and consent rules. |
| Data migration | Catalog schema migration for albums, tags and indexes. Rebuild of search and map indexes from the Catalog. No change to Originals. |
| Risks | RK-T02, RK-T08, RK-S03 (leak into caches, for Hidden items), RK-C02. |
| Deliverables | Organization features. Search index (FTS5, [ADR-006](../11-decisions/ADR-006.md)). Media discovery and management behavior of the [media document](../04-media/media-discovery-and-management.md). |
| Deferred work | AI-based search and clustering (Phase 07). Vault browsing (Phase 08). |
| Complexity | M (Assumption A-RP06, confidence Medium). |

**Acceptance criteria**

| # | Criterion | Evidence |
|---|---|---|
| 06-A1 | An asset set to Hidden or Vault is absent from gallery, search, timeline and map view, before and after a restore from a Recovery_Point. | FF-005 (A). |
| 06-A2 | After indexing and thumbnail generation, the checksum of every Original is equal before and after. | FF-001 (A). |
| 06-A3 | Search, timeline and map queries on the Medium Library_Scenario meet the p95 targets of the SLO section, or the measured value is recorded. | Benchmark on RD-M. |
| 06-A4 | A user-confirmed field is unchanged after any system-derived update. | FF-003 (A). |

**Exit criteria**

- 06-A1 to 06-A4 pass.
- **Invariant verification (Requirement 19.11):** FF-001, FF-003, FF-005 and FF-012 A criteria pass on the Phase 06 surfaces.

### 5.8 Phase 07: AI Intelligence

| Field | Content |
|---|---|
| Objective | Add optional AI tasks that propose metadata through the Governance_Kernel and never change domain state directly. |
| Scope | The `ai-scheduler`, the AI proposal pipeline, AI_Provenance recording, the six AI tasks of the [AI architecture](../09-ai/ai-architecture.md), consent handling for face and contact data, model management. |
| Non-goals | No AI on Vault media. No cloud AI by default. No dependence of any core capability on AI. No automatic override of user-confirmed metadata. |
| Dependencies on phases | 00, 01, 02, 06. |
| Dependencies on modules | `ai-scheduler`, `governance-kernel` (Policy stage and proposal path), `catalog-core`, `security-kernel` (Privacy_Class). |
| Domain capabilities | Propose tags, captions or groups as AnnotationProposals with provenance. Accept or reject by user. Run jobs with Policy limits. Revoke consent and delete face data. |
| Invariants | No new Invariant is first enforced. INV-003, INV-009 and INV-011 are re-verified against real AI jobs. |
| Security implications | Vault never enters an unprotected AI pipeline (INV-011). Face data is local-only by default and consent revocation reaches offline and restored copies (RK-S07). Model licences are reviewed (RK-L01). |
| Data migration | AI-derived data lives in its own class and schema. It can be deleted without changing Originals or user-confirmed data. Restored data gets consent revocations reapplied. |
| Risks | RK-T07, RK-S07, RK-L01, RK-L03. |
| Deliverables | AI runtime ([ADR-014](../11-decisions/ADR-014.md)). AI provenance schema ([ADR-009](../11-decisions/ADR-009.md)). Face and contact privacy ([ADR-015](../11-decisions/ADR-015.md)). Model licence review per model. Model evaluation on a labelled corpus. |
| Deferred work | Cloud AI options. Tasks that fail the evaluation. Vault-safe AI (not planned). |
| Complexity | L (Assumption A-RP07, confidence Low). |

**Acceptance criteria**

| # | Criterion | Evidence |
|---|---|---|
| 07-A1 | With AI disabled, the Phase 01 to Phase 06 A criteria still pass (parity test, zero regressions). | Parity test report. |
| 07-A2 | Every AI-derived value has an AI_Provenance record. The count of AI-derived values without provenance is zero in the test set. | Test report, ADR-009 schema check. |
| 07-A3 | An AI proposal for a user-confirmed field is rejected and a stale result is rejected, with real AI jobs. | FF-003, FF-009 (A). |
| 07-A4 | A job queued before the asset becomes Vault is cancelled, and a late result is discarded. | FF-011 (A). |
| 07-A5 | After face consent is revoked, face data is deleted on online, offline and restored nodes, within the deadline set in Policy. | Consent revocation test (RK-S07). |
| 07-A6 | Each enabled AI task meets its model evaluation target and each model has a recorded licence review. | Model evaluation report, ADR review record. |

**Exit criteria**

- 07-A1 to 07-A6 pass for every task enabled at release. A task that fails is disabled and listed as deferred.
- **Invariant verification (Requirement 19.11):** FF-003, FF-009 and FF-011 A criteria pass with real AI jobs.

### 5.9 Phase 08: Vault User Experience and Advanced Security and Resilience

| Field | Content |
|---|---|
| Objective | Deliver the Vault user experience and advanced security features on top of the K1 and K2 groundwork. |
| Scope | Vault unlock and lock experience. KX unlock policy. Optional threshold split of KR. Hardware security key support. Advanced revocation. Advanced split-brain hardening beyond baseline fencing. Vault backup policy interface. Per-platform leak tests. |
| Non-goals | No change to the K1 and K2 formats without an ADR. No back door to Vault data. No cloud-held keys. |
| Dependencies on phases | 00, 01, 02, 03. When Phase 08 runs on a multi-node deployment, also Phase 04 (K3). |
| Dependencies on modules | `security-kernel`, `backup-engine` (Vault backup policy), `governance-kernel`, `catalog-core`, presentation layer. |
| Domain capabilities | Create, unlock and use Vault items. Choose an unlock policy. Back up Vault items only through an encrypted policy. Revoke Devices with the advanced revocation paths. |
| Invariants | No new Invariant is first enforced. INV-005, INV-010, INV-011 and INV-033 are re-verified with real Vault data. |
| Security implications | Vault bytes are decrypted only on an unlocked Device, in memory or in a cache under a droppable key. Vault data does not reach platform backups, thumbnail caches, share sheets or the AI pipeline (RK-S03). Vault backup is off by default (A-V07). K4 is delivered. |
| Data migration | None for existing data, because no Vault data is stored before this phase. Items that a user moves into Vault are re-encrypted under KX, and earlier plaintext copies and caches are purged by the deletion lifecycle. Backups made before the move follow the retention rules and the user is told which copies exist. |
| Risks | RK-S01, RK-S03, RK-P03, RK-D05. |
| Deliverables | Vault user interface. K4 per [key-management section 12](../08-security/key-management.md#12-roadmap-placement-requirement-195). Per-platform Vault leak tests (VT-15). Vault key-version check (A-V08). [Vault and Privacy_Class decision](../11-decisions/ADR-010.md) confirmed. |
| Deferred work | Features beyond the baseline that need unverified platform capabilities. |
| Complexity | L (Assumption A-RP08, confidence Low). |

**Acceptance criteria**

| # | Criterion | Evidence |
|---|---|---|
| 08-A1 | An asset set to Hidden or Vault is absent from gallery, search, timeline and map view, before and after a restore, with real Vault data. | FF-005 (A). |
| 08-A2 | A backup of a Vault asset without an encrypted path is refused, and a scan of all repositories finds zero Vault objects in plaintext. | FF-033 (A), Property 13. |
| 08-A3 | A Device revoked while offline is refused on reconnect, including under the advanced revocation path. | FF-010 (A). |
| 08-A4 | Per-platform leak tests find zero decrypted Vault bytes in platform backups, thumbnail caches and share sheets on each supported platform. | VT-15 report. |
| 08-A5 | The key-recovery drill passes with Vault data present, using the Recovery_Code only. | KM-06 repeated, Runbook 09. |

**Exit criteria**

- 08-A1 to 08-A5 pass.
- **Invariant verification (Requirement 19.11):** FF-005, FF-010, FF-011 and FF-033 A criteria pass with real Vault data.
- The K4 record is complete and the total-key-loss outcome is shown to the user in the Vault creation flow.

## 6. Key-management placement (Requirement 19.5)

This table applies [key-management section 12](../08-security/key-management.md#12-roadmap-placement-requirement-195). Open decision 3 of that document (whether K1 is a Phase 02 gate or Phase 03 entry) is resolved here as: **K1 is a Phase 02 gate by default, with a recorded exception path to Phase 03 entry.** The reason is that node-trust section 6.2 requires the Interim_Backup to be encrypted, and encryption cannot be added to already written data without re-encrypting it.

| Slice | Phase | Gate or exit evidence |
|---|---|---|
| Design | 00 | Key-management document Approved. Cryptographic library ADR exists (00-A3). |
| K1, foundation | 02 (Phase 02 gate). Exception path: Phase 03 entry, with a recorded exception under node-trust section 7.3 and a Reviewer entry. | KM-05, KM-02 (02-A12). Under the exception, the exception record and a Phase 03 entry check that K1 passes before any Backup_Repository write. |
| K2, recovery and rotation | Within 03 | KM-06, KM-07 (03-A6). |
| K3, multi-node | 04 | Rotation after revocation of one node in a three-node test (Phase 04 exit). |
| K4, Vault UX and advanced | 08 | Section 5.9 acceptance criteria. |
| Crypto-erasure | K1 records from Phase 02, purge verification with K2 in Phase 03 | Per-object DEK map exists from the first encrypted write. Purge key-destruction check in Phase 03 test report. |

Dependency check: no phase before Phase 03 needs K2 or later. Phase 02 needs only K1. Phase 04 and any off-site or encrypted backup rely on K1 and K2 and need nothing from Phase 04 or later. Phase 08 relies on K1 and K2.

If the exception path is used, Phase 02 loses no stated exit criterion except 02-A12, which moves to Phase 03 entry. The Interim_Backup then carries the "plaintext by declared exception" label in the health model until K1 is delivered. The Standard-tier receipt is still allowed under node-trust section 7.3 only if the exception is within the limits of tier-table row 18.

## 7. Fitness_Function first-automation phases

The first-automation phase of each Fitness_Function follows [fitness-functions.md section 4](../03-governance/fitness-functions.md#4-automation-path). Section 4 of that document says its assignment is confirmed when the roadmap is written. This roadmap confirms it without change.

| Phase of first automation | Fitness_Functions | Phase section | Acceptance criteria |
|---|---|---|---|
| 00 (R criteria only) | All 32 | 5.1 | 00-A1 |
| 01 | FF-001, FF-012, FF-016 | 5.2 | 01-A1, 01-A2, 01-A3 |
| 02 | FF-003, FF-004, FF-005, FF-006, FF-008, FF-009, FF-010, FF-011, FF-029, FF-030 | 5.3 | 02-A1 to 02-A8 |
| 03 | FF-002, FF-007, FF-015, FF-017, FF-020, FF-024, FF-027, FF-028, FF-033, FF-034 | 5.4 | 03-A1 to 03-A5 |
| 04 | FF-013, FF-014, FF-018, FF-019, FF-021, FF-022, FF-023, FF-025, FF-026 | 5.5 | 04-A1 to 04-A5 |
| 05 to 08 | None first automated. Re-run per platform, surface or data set. | 5.6 to 5.9 | 05-A1, 06-A1, 06-A2, 06-A4, 07-A3, 07-A4, 08-A1 to 08-A3 |

Count check: 3 + 10 + 10 + 9 = 32. Every Active and Adopted Invariant has its Fitness_Function automated in exactly one first phase. Phase 05 and later phases add no new Fitness_Function.

Until a check is automated, the R criterion is the evidence, and the Reviewer marks an Invariant incomplete if the R criterion fails (Requirement 16.8).

## 8. Risk and ADR links by phase

| Phase | Risks ([risk register](../10-validation/risk-register.md)) | ADRs ([index](../11-decisions/README.md)) |
|---|---|---|
| 00 | RK-T05, RK-S02, RK-D05, RK-L03, RK-L04, RK-C02, RK-C03, RK-C04, RK-C05 | [ADR-003](../11-decisions/ADR-003.md), [ADR-004](../11-decisions/ADR-004.md), [ADR-005](../11-decisions/ADR-005.md), [ADR-010](../11-decisions/ADR-010.md) |
| 01 | RK-T01, RK-T02, RK-T08, RK-S05, RK-P05 | [ADR-001](../11-decisions/ADR-001.md), [ADR-002](../11-decisions/ADR-002.md), [ADR-006](../11-decisions/ADR-006.md), [ADR-007](../11-decisions/ADR-007.md), [ADR-008](../11-decisions/ADR-008.md), [ADR-016](../11-decisions/ADR-016.md), [ADR-024](../11-decisions/ADR-024.md) |
| 02 | RK-D01, RK-D06, RK-S01, RK-S06, RK-T06, RK-O04 | [ADR-004](../11-decisions/ADR-004.md), [ADR-010](../11-decisions/ADR-010.md), [ADR-011](../11-decisions/ADR-011.md), [ADR-012](../11-decisions/ADR-012.md), [ADR-013](../11-decisions/ADR-013.md) |
| 03 | RK-D03, RK-D04, RK-D05, RK-S04, RK-O01, RK-O02, RK-O03, RK-L02, RK-P03, RK-P04, RK-C01 | [ADR-011](../11-decisions/ADR-011.md), [ADR-021](../11-decisions/ADR-021.md), [ADR-024](../11-decisions/ADR-024.md), [ADR-025](../11-decisions/ADR-025.md) |
| 04 | RK-T03, RK-T04, RK-D02, RK-D07, RK-D08, RK-D09, RK-O05, RK-O06 | [ADR-017](../11-decisions/ADR-017.md), [ADR-018](../11-decisions/ADR-018.md), [ADR-019](../11-decisions/ADR-019.md), [ADR-020](../11-decisions/ADR-020.md), [ADR-022](../11-decisions/ADR-022.md), [ADR-023](../11-decisions/ADR-023.md), [ADR-025](../11-decisions/ADR-025.md) |
| 05 | RK-T01, RK-T06, RK-S02, RK-P01, RK-P02 | [ADR-001](../11-decisions/ADR-001.md), [ADR-012](../11-decisions/ADR-012.md) |
| 06 | RK-T02, RK-T08, RK-C02 | [ADR-006](../11-decisions/ADR-006.md), [ADR-016](../11-decisions/ADR-016.md) |
| 07 | RK-T07, RK-S07, RK-L01 | [ADR-009](../11-decisions/ADR-009.md), [ADR-014](../11-decisions/ADR-014.md), [ADR-015](../11-decisions/ADR-015.md) |
| 08 | RK-S01, RK-S03, RK-D05, RK-P03 | [ADR-010](../11-decisions/ADR-010.md), [ADR-014](../11-decisions/ADR-014.md) |

## 9. Requirement coverage

| Requirement | Where addressed |
|---|---|
| 19.1 | Section 5 (phase names), section 1 |
| 19.2 | Section 5 (each phase table) |
| 19.3 | Section 2 (rubric, Assumptions A-RP00 to A-RP08). No dates or durations appear in this document. |
| 19.4 | Section 3 (rules, dependency table, mechanism check) |
| 19.5 | Section 6, phases 5.1, 5.4, 5.9 |
| 19.6 | Section 4.2, section 5.3 (rules and exit criteria) |
| 19.7 | Section 4.1, section 5.3 |
| 19.8 | Section 3.1 rules 3 and 6, section 4.3, section 5.4 and 5.5 exit criteria |
| 19.11 | The Invariant verification line in every phase exit criteria list |
| 19.12 | Acceptance criteria tables with an Evidence column, and section 1.1 |
| 19.9, 19.10 | Not in this document. Covered by the MVP evaluation document (task 15.2). Phase dependencies for it are in section 1 and 3.2. |

## 10. Open items

- A-RP00 to A-RP08 are registered in the [assumptions log](../10-validation/assumptions-log.md#213-roadmap-a-rp-mvp-evaluation-a-mvp-and-adr-basis-a-adr) (task 16).
- Confirm with the Reviewer that Phase 06 may depend on Phase 02 for the Privacy_Class filter checks (section 3.2).
- Set the Phase 03 and Phase 04 numeric targets after the Capacity_Model measurements replace Assumptions (A-111, A-112, A-113, A-135).
- Reviewer reading of node-trust row 10 (Interim_Backup as a Backup_Repository) decides whether the Standard cell for an Interim_Backup is "required" or "recommended". This roadmap uses "required".
