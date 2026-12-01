# Acceptance Groups A to K

| Field | Value |
|---|---|
| Title | Acceptance Groups A to K |
| Status | Draft |
| Version | 0.1.1 |
| Last updated | 2026-11-30 |
| Linked requirements | [R24](../../.kiro/specs/personal-media-ecosystem/requirements.md) (24.1, 24.2) |

## 1. Purpose and how to use it

Requirement 24.1 defines eleven acceptance groups: A Product, B Architecture, C Domain, D Governance, E Distributed Storage, F Failover, G Backup, H Security, I Quantitative, J Execution Readiness and K Consistency. This document lists the checks of each group. Each check names one requirement ID, one Blueprint document path and one evidence type (Requirement 24.2). The Reviewer runs the checks, and the final report (task 17.6, Requirement 24.4 to 24.6) records the result of each group and, for a failed check, the failing check, the affected documents and the remediation (Requirement 24.5).

A group passes only when every check in it passes. The Blueprint is ready to begin Roadmap_Phase 01 only when every group has passed and every open Critical or High risk in the [risk register](./risk-register.md) has a recorded Reviewer acceptance (Requirement 24.6).

This document defines the checks. It does not record results. The result column lives in the final report so that this document stays stable between review runs.

### 1.1 Evidence types

| Code | Evidence type | What the Reviewer inspects |
|---|---|---|
| DOC | Document section review | The named section exists and states the required content in full. |
| TBL | Table or list inspection | The named table or list is complete: every required row or item is present, with its mandatory columns filled. |
| XREF | Cross-reference check | Identifiers, links or numbers in the document resolve against the target document or against Appendices A to F. |
| CALC | Calculation reproduction | The Capacity_Model script or recorded formulas reproduce the stated figures, and each input has an Assumption identifier. |
| SCN | Scenario walk-through | A scenario in the [Scenario_Catalog](./scenario-catalog.md) covers the criterion, with preconditions, actions, expected outcome and linked Invariants. |
| TRACE | Traceability row check | The criterion has a row in the [Traceability_Matrix](./traceability-matrix.md) with no GAP mark. |
| DEC | Recorded decision | A recorded ADR, Reviewer decision, Assumption or amendment-log entry exists for the item. |

### 1.2 Conventions for check rows

- Check IDs use the form `A-01`. The first letter is the group.
- Requirement IDs are written `R<requirement>.<criterion>`, for example `R1.2`. They refer to [requirements.md](../../.kiro/specs/personal-media-ecosystem/requirements.md).
- Document paths are relative links from this directory. A check that spans a family of documents names the family once and the pass condition says how many documents to open.
- The pass condition is the observable outcome that makes the check pass. A check with no observable outcome is not listed.
- Every check also needs a TRACE row for its criterion. Group K check K-02 covers that once for all groups, so the rows below do not repeat it.

## 2. Group A: Product

Scope: vision, principles, operating models, research and platform feasibility, and the media-handling expectations of the product.

| Check | Requirement | Document path | Evidence | Pass condition |
|---|---|---|---|---|
| A-01 | R1.1 | [vision](../00-product/vision.md) | DOC | The vision defines the Universal Photo and Video Manager and the distributed personal media storage system. |
| A-02 | R1.2 | [vision](../00-product/vision.md) | TBL | Every named principle (local-first, privacy-by-design and the others listed in R1.2) has a one-paragraph rationale. |
| A-03 | R1.3, R1.4 | [vision](../00-product/vision.md) | DOC | Non-goals include "no application code is written"; personas and the six platforms are listed. |
| A-04 | R2.1 | [operating-modes](../02-architecture/operating-modes.md) | TBL | Modes A to D are each defined with capabilities, roles and prerequisites. |
| A-05 | R2.4 | [operating-modes](../02-architecture/operating-modes.md) | TBL | Every permitted Operating_Mode transition has a Data_Preservation_Guarantee. |
| A-06 | R4.1, R4.2 | the 15 product documents in `docs/01-research` (see [research-conventions](../01-research/research-conventions.md)) | TBL | A research document exists for each product of R4.1, and each covers the topics of R4.2 and ends with adopted, rejected and open lessons (R4.9). |
| A-07 | R4.6, R4.7 | [research-conventions](../01-research/research-conventions.md) | XREF | Every Research_Source has a URL and access date, and every claim carries exactly one of Documented, Observed, Inferred or Unverified. |
| A-08 | R4.8 | [unverified-claims-index](./unverified-claims-index.md) | DOC | No closed-source internal architecture is stated as fact, and each such claim is listed as Unverified. |
| A-09 | R5.1, R5.2, R5.4 | [platform-capability-matrix](../01-research/platform-capability-matrix.md) | TBL | The matrix covers all six platforms and every required capability area, and each cell has one status with a source. |
| A-10 | R5.5 | [platform-capability-matrix](../01-research/platform-capability-matrix.md) | DOC | Each partially supported or unsupported cell records a fallback or a platform limitation. |
| A-11 | R6.3, R6.5 | [technology-evaluation](../01-research/technology-evaluation.md) | XREF | Every Evaluation_Table has a recommendation, a confidence level and a link to the ADR that records the selection. |
| A-12 | R13.1, R13.7 | [media-discovery-and-management](../04-media/media-discovery-and-management.md) | DOC | Discovery and format support are defined, and an unsupported format keeps the Original and is marked unsupported for derived content. |
| A-13 | R30.1 | [offline-versioning-migration](../05-synchronization/offline-versioning-migration.md) | TBL | Mode A without a network and Mode B without a reachable Hub list each capability as available, reduced or unavailable. |

## 3. Group B: Architecture

Scope: system context, logical layers, subsystem separation, deployment topologies and the decision records.

| Check | Requirement | Document path | Evidence | Pass condition |
|---|---|---|---|---|
| B-01 | R7.1 | [context](../02-architecture/context.md) | DOC | The context diagram shows users, Devices, Hubs, nodes and the optional cloud component. |
| B-02 | R7.2 | [logical-layers](../02-architecture/logical-layers.md) | XREF | The 14 layers match Appendix A in name, number and order, and each has a responsibility. |
| B-03 | R7.3, R7.4 | [logical-layers](../02-architecture/logical-layers.md) | TBL | The dependency table marks every ordered layer pair as allowed or forbidden, with outer layers depending toward the Domain_Core only. |
| B-04 | R7.5, R7.6 | [modular-monolith-evaluation](../02-architecture/modular-monolith-evaluation.md) | DOC | Modular monolith and microservices are compared on the same criteria, and the outcome links to [ADR-005](../11-decisions/ADR-005.md). |
| B-05 | R3.1, R3.2 | [subsystem-separation](../02-architecture/subsystem-separation.md) | TBL | The five subsystems are defined and a comparison table states which failures each protects against. |
| B-06 | R3.3, R3.4 | [subsystem-separation](../02-architecture/subsystem-separation.md) | DOC | Disk_Redundancy is stated as not a backup, and Erasure_Coding is excluded from the MVP with a link to [ADR-019](../11-decisions/ADR-019.md). |
| B-07 | R3.6, R3.7 | [subsystem-separation](../02-architecture/subsystem-separation.md) | TBL | Each component belongs to one subsystem, and the boundary-contract table lists every cross-boundary operation. |
| B-08 | R8.1, R8.2 | [deployment-topologies](../02-architecture/deployment-topologies.md) | XREF | Seven deployment topologies are documented and each maps to at least one storage topology of Appendix B. |
| B-09 | R8.3 | [deployment-topologies](../02-architecture/deployment-topologies.md) | TBL | Each topology states components, Failure_Domains, RPO, RTO, protected and unprotected failures, and a recovery procedure. |
| B-10 | R8.5, R8.6 | [deployment-topologies](../02-architecture/deployment-topologies.md) | TBL | Cloud enablement conditions and data classes that may leave the network are listed, and every capability has a no-cloud entry. |
| B-11 | R18.1, R18.3 | [ADR index](../11-decisions/README.md) | TBL | Every decision area required by R18.1 has an ADR, and each ADR has context, options, decision, consequences and status. |
| B-12 | R18.6 | [ADR index](../11-decisions/README.md) | XREF | Each ADR cites an Evaluation_Table or Research_Source, and each ADR link resolves. |

## 4. Group C: Domain

Scope: domain model, lifecycles, media model and Read_Models.

| Check | Requirement | Document path | Evidence | Pass condition |
|---|---|---|---|---|
| C-01 | R9.1, R9.2 | [domain-model](../02-architecture/domain-model.md) | TBL | Every aggregate and entity has a bounded context, an owner and its local Invariants. |
| C-02 | R9.3 to R9.8 | [domain-lifecycle](../02-architecture/domain-lifecycle.md) | DOC | The media model (Original, Media_Revision, derived content, RAW plus JPEG, Live and Motion Photo, sidecar, edited variant, duplicate) is defined with no ambiguity about identity. |
| C-03 | R9.7 | [scenario-catalog](./scenario-catalog.md) | SCN | A scenario exists for each media-model case of R31.2. |
| C-04 | R9.9, R9.10 | [domain-model](../02-architecture/domain-model.md) | DOC | Concerns of media, storage, sync, backup, security and AI do not leak across contexts. |
| C-05 | R9.12 | [domain-lifecycle](../02-architecture/domain-lifecycle.md) | TBL | The Recovery_Point lifecycle states (including VALIDATED) and their transition conditions are defined. |
| C-06 | R9.13, R9.14 | [domain-model](../02-architecture/domain-model.md) | TBL | Every Read_Model lists source of truth, rebuild procedure and staleness limit, and is not an authoritative writer. |
| C-07 | R28.7 | [catalog-replication](../06-storage/catalog-replication.md) | DOC | The Read_Model permission conditions of R28.7 are stated in the replication design and agree with C-06. |
| C-08 | R13.2 to R13.6 | [media-discovery-and-management](../04-media/media-discovery-and-management.md) | DOC | Metadata handling, sidecars and the immutability of Originals are defined, and a metadata-only change creates no new Original. |
| C-09 | R14.1 to R14.9 | [ai-architecture](../09-ai/ai-architecture.md) | DOC | AI is optional, local-first and auditable; AI proposes and deterministic components decide; results of a previous model version become stale. |
| C-10 | R26.4 | [device-sync-and-ingestion](../05-synchronization/device-sync-and-ingestion.md) | TBL | The four metadata conflict classes each have a resolution rule, and an AI-derived value does not overwrite a user-confirmed value. |

## 5. Group D: Governance

Scope: Governance_Kernel, Invariants, Fitness_Functions, Engineering_Rules, the normative baseline and its change control.

| Check | Requirement | Document path | Evidence | Pass condition |
|---|---|---|---|---|
| D-01 | R16.1, R16.2 | [governance-kernel](../03-governance/governance-kernel.md) | DOC | The Governance_Kernel and every Commit_Gate are defined with owner, inputs, checks and failure behavior. |
| D-02 | R16.3, R16.5 | [invariants.yaml](../03-governance/invariants.yaml) | XREF | The file conforms to [invariants-schema](../03-governance/invariants-schema.md), and each Invariant has the required fields. |
| D-03 | R16.4, R25.5 | [invariant-catalog](../03-governance/invariant-catalog.md) | XREF | INV-001 to INV-028 text is verbatim from Appendix C, and interpretations sit in separate notes. |
| D-04 | R25.6 | [invariant-catalog](../03-governance/invariant-catalog.md) | XREF | Added Invariants use identifiers from INV-029 onward, and no identifier is reused. At proposal time each is designated a design-phase candidate (R25.6). A candidate becomes an adopted Invariant only through an approved amendment (INV-029, INV-030, INV-033 and INV-034 by AM-08). A candidate merged into another Invariant is recorded as merged (INV-031 into INV-021 by AM-06, INV-032 into INV-014 by AM-07). An Invariant is not described as adopted without an approved amendment. Appendix C remains the historical proposal record. |
| D-05 | R16.6, R16.8 | [fitness-functions](../03-governance/fitness-functions.md) | TBL | Each Invariant has one Fitness_Function and an enforcement point; the retired entries are named. |
| D-06 | R16.9 | [governance-kernel](../03-governance/governance-kernel.md) | DOC | The Policy engine rejects a Policy that gives write authority for one Authority_Domain to more than one node, before activation (R2.5). |
| D-07 | R16.10 | [governance-kernel](../03-governance/governance-kernel.md) | DOC | The audit log is append-only and tamper-evident, with a retention rule, and does not require external anchoring. |
| D-08 | R22.1 | [engineering-rules](../02-architecture/engineering-rules.md) | XREF | ER-01 to ER-25 are present, each with statement, rationale and linked Invariant or ADR, and match Appendix D. |
| D-09 | R22.2, R22.3 | [engineering-rules](../02-architecture/engineering-rules.md) | DOC | AI proposes and deterministic components decide; Originals are immutable after ingest; exceptions need justification and Reviewer approval. |
| D-10 | R25.2, R25.3 | [amendment-log](./amendment-log.md) | TBL | Each entry records identifier, date, item, change, reason and approver, and this revision's amendments are logged. |
| D-11 | R25.4 | [amendment-log](./amendment-log.md) | XREF | Every document that deviates from Appendices A to E cites the authorizing amendment-log entry. |

## 6. Group E: Distributed Storage

Scope: storage architecture, replication, ingestion, deletion, catalog replication and node lifecycle.

| Check | Requirement | Document path | Evidence | Pass condition |
|---|---|---|---|---|
| E-01 | R10.1, R10.2 | [storage-architecture](../06-storage/storage-architecture.md) | XREF | Storage topologies A to F match Appendix B, and Protection_Tiers and minimum independent copies are defined. |
| E-02 | R10.3, R10.4 | [storage-architecture](../06-storage/storage-architecture.md) | DOC | Failure_Domain independence is defined, and a declared but unverified independence claim is not counted (R10.15). |
| E-03 | R10.5 to R10.11 | [replication-integrity-health](../06-storage/replication-integrity-health.md) | DOC | Replication, checksum verification, scrub, repair and health reporting are defined, with the owning subsystem of each step. |
| E-04 | R10.14, R10.15 | [node-device-lifecycle](../06-storage/node-device-lifecycle.md) | DOC | Node classes and capacity or trust prerequisites are defined. |
| E-05 | R26.1 to R26.3 | [device-sync-and-ingestion](../05-synchronization/device-sync-and-ingestion.md) | DOC | The sync manifest, Device state, checkpoint and session are defined; retries create no duplicate; incomplete transfers are never committed as a Replica. |
| E-06 | R26.7 to R26.12 | [device-sync-and-ingestion](../05-synchronization/device-sync-and-ingestion.md) | TBL | Ingest_Receipt and Protection_Receipt contents and issue conditions are defined, and the list of what does not count as an independent copy is complete. |
| E-07 | R26.11, R26.13 | [scenario-catalog](./scenario-catalog.md) | SCN | A scenario covers a Hub disk failure after an Ingest_Receipt and before a Protection_Receipt, and the Device copy stays intact. |
| E-08 | R27.1, R27.2 | [deletion-lifecycle-and-purge](../05-synchronization/deletion-lifecycle-and-purge.md) | TBL | Each lifecycle step (request, trash, Tombstone, Replica removal, backup retention, purge) names its owning subsystem, and the Tombstone fields are listed. |
| E-09 | R27.3 to R27.6 | [deletion-lifecycle-and-purge](../05-synchronization/deletion-lifecycle-and-purge.md) | DOC | Maximum_Offline_Period is configurable for Devices and Storage_Nodes, Tombstone retention exceeds it plus a margin, and reconciliation precedes any re-upload. |
| E-10 | R27.7 to R27.10 | [deletion-lifecycle-and-purge](../05-synchronization/deletion-lifecycle-and-purge.md) | DOC | The governed purge states crypto-erasure or retention expiry, handles shared keys safely, and a scenario covers an offline Device re-uploading a deleted asset. |
| E-11 | R28.1 to R28.3 | [catalog-replication](../06-storage/catalog-replication.md) | DOC | The Catalog has its own Authority_Epoch, transfers as a consistent revision with a maximum lag, and the post-transfer reconciliation policy exists. |
| E-12 | R28.4 to R28.6 | [catalog-replication](../06-storage/catalog-replication.md) | DOC | Media without a Catalog entry is quarantined, an entry without media is marked missing and repaired from a verified source, and Device-local entries move at ingest commit. |
| E-13 | R29.1 to R29.3 | [node-device-lifecycle](../06-storage/node-device-lifecycle.md) | TBL | Lifecycle states and commands cover enroll, drain, decommission, replace and revoke, and a command that lowers a Replica count below the tier minimum is refused without an exception. |
| E-14 | R29.4, R29.5 | [node-device-lifecycle](../06-storage/node-device-lifecycle.md) | DOC | Each mode transition and node replacement has a Data_Preservation_Guarantee, and hardware replacement restores the Replica count from verified sources. |

## 7. Group F: Failover

Scope: authority, epochs, fencing, promotion and split-brain prevention.

| Check | Requirement | Document path | Evidence | Pass condition |
|---|---|---|---|---|
| F-01 | R11.1, R11.2 | [failover](../06-storage/failover.md) | TBL | Authority_Domains are listed, each with exactly one writer at a time and an Authority_Epoch. |
| F-02 | R11.3, R11.4 | [failover](../06-storage/failover.md) | DOC | Promotion is manual in the MVP, and the promotion procedure checks health, catalog currency and fencing before it commits. |
| F-03 | R11.5 to R11.8 | [failover](../06-storage/failover.md) | DOC | Fencing is defined per Storage_Target class, and a non-fenceable cloud Storage_Target has a defined fallback. |
| F-04 | R11.8 | [cloud-storage](../01-research/cloud-storage.md) | DOC | The research on cloud conditional writes and fencing supports the failover design and its labels (Documented, Inferred or Unverified). |
| F-05 | R11.9 to R11.13 | [failover](../06-storage/failover.md) | DOC | Split-brain detection, write rejection by stale epoch, and rejoin of a former primary are defined. |
| F-06 | R11.14, R11.15 | [failover](../06-storage/failover.md) | DOC | Data written during an outage is reconciled, and conflicts are resolved by the stated rule for the domain. |
| F-07 | R11.16 | [scenario-catalog](./scenario-catalog.md) | SCN | The nine failover scenarios of R11 each have a scenario with expected outcome and linked Invariants. |
| F-08 | R11.17 | [failover](../06-storage/failover.md) | TBL | Each Authority_Domain states strong, eventual or conflict-resolved consistency. |
| F-09 | R28.3 | [catalog-replication](../06-storage/catalog-replication.md) | DOC | Promotion of a standby Catalog uses the reconciliation policy for entries newer than the last transfer. |
| F-10 | R12.25 | [runbooks overview](../07-backup-recovery/runbooks/00-overview.md) | DOC | Runbooks for primary PC failure and secondary node failure exist and reference the promotion procedure. |

## 8. Group G: Backup

Scope: Backup_Subsystem, Recovery_Point lifecycle, validation, restore, runbooks and the disaster recovery scenarios.

| Check | Requirement | Document path | Evidence | Pass condition |
|---|---|---|---|---|
| G-01 | R12.1 to R12.3 | [backup-architecture](../07-backup-recovery/backup-architecture.md) | DOC | The Backup_Repository model, versioning, retention and immutability or delete protection are defined and separate from replication. |
| G-02 | R12.4 to R12.7 | [backup-architecture](../07-backup-recovery/backup-architecture.md) | DOC | Backups survive deletion, ransomware and credential theft, with the credential and key separation stated. |
| G-03 | R12.8 to R12.11 | [domain-lifecycle](../02-architecture/domain-lifecycle.md) | TBL | The Recovery_Point states and transitions are defined, with the Commit_Gate that moves a point to VALIDATED. |
| G-04 | R12.12 to R12.17 | [validation-policy](../07-backup-recovery/validation-policy.md) | DOC | Validation levels and the proof required for each state are defined, and a Recovery_Point is not reported as recoverable before validation. |
| G-05 | R12.18 | [recovery-test-plan](./recovery-test-plan.md) | TBL | Each validation policy and restore drill has scope, cadence, environment and pass criteria. |
| G-06 | R12.19 to R12.24 | [restore-and-protection-policy](../07-backup-recovery/restore-and-protection-policy.md) | DOC | Restore, emergency restore from a COMMITTED Recovery_Point, Interim_Backup and Protection_Tier policy are defined, and an unversioned mirror is not counted as a backup. |
| G-07 | R12.21 to R12.23 | [reviewer-decisions](./reviewer-decisions.md) | DEC | The open Reviewer decisions that affect these criteria are listed with their status. |
| G-08 | R12.25 | [runbooks overview](../07-backup-recovery/runbooks/00-overview.md) | TBL | Thirteen runbooks exist, and each of the 13 disaster recovery scenarios of Appendix E maps to one runbook. |
| G-09 | R12.26 | [rpo-rto-matrix](./rpo-rto-matrix.md) | TBL | The matrix covers the 13 scenarios for each topology, each value tied to Capacity_Model inputs or an Assumption. |
| G-10 | R12.27 | [scenario-catalog](./scenario-catalog.md) | SCN | The three negative tests for the Recovery_Point lifecycle exist as scenarios. |
| G-11 | R30.3, R30.4 | [offline-versioning-migration](../05-synchronization/offline-versioning-migration.md) | DOC | Schema, protocol and backup-format versioning have compatibility rules, and a migration needs a VALIDATED Recovery_Point or an equivalent verified copy. |
| G-12 | R30.5 | [offline-versioning-migration](../05-synchronization/offline-versioning-migration.md) | DOC | Exported data stays readable without the Ecosystem software, with file layout and metadata format stated. |

## 9. Group H: Security

Scope: threat model, trust, identity, key management, Privacy_Class and the Vault.

| Check | Requirement | Document path | Evidence | Pass condition |
|---|---|---|---|---|
| H-01 | R15.1, R15.2 | [threat-model](../03-governance/threat-model.md) | TBL | Assets, actors, trust boundaries and threats are listed, with a mitigation or accepted risk for each. |
| H-02 | R15.2, R15.11 | [device-identity](../08-security/device-identity.md) | DOC | Device identity, enrollment and revocation are defined and consistent with the threat model. |
| H-03 | R15.3, R15.10, R15.12 | [node-trust](../08-security/node-trust.md) | DOC | Node classes receive trust through enrollment, and protection at rest and in transit is defined for every node class and network path. |
| H-04 | R15.4, R15.8 | [privacy-class-and-vault](../08-security/privacy-class-and-vault.md) | DOC | Privacy_Class values, their handling on every node and in every backup, and the Vault boundary are defined. |
| H-05 | R15.5 | [scenario-catalog](./scenario-catalog.md) | SCN | One Vault leakage scenario exists for each surface named in R15.5. |
| H-06 | R15.6, R15.7, R15.9 | [key-management](../08-security/key-management.md) | DOC | Key hierarchy, rotation, recovery, loss and backup of keys are defined, and the lost-key outcome is stated honestly. |
| H-07 | R15.6 | [lost-encryption-keys runbook](../07-backup-recovery/runbooks/09-lost-encryption-keys.md) | DOC | The lost-keys runbook agrees with the key-management document on what is and is not recoverable. |
| H-08 | R15.11 | [lost-or-stolen-device runbook](../07-backup-recovery/runbooks/11-lost-or-stolen-device.md) | DOC | The runbook revokes the Device and states the data exposure window. |
| H-09 | R27.8 | [key-management](../08-security/key-management.md) | DOC | Crypto-erasure is valid only where key destruction makes the target content unrecoverable without affecting other assets that share keys. |
| H-10 | R16.10 | [governance-kernel](../03-governance/governance-kernel.md) | DOC | Security-relevant commands are written to the tamper-evident audit log. |

## 10. Group I: Quantitative

Scope: Capacity_Model, performance targets, recovery objectives and their input traceability.

| Check | Requirement | Document path | Evidence | Pass condition |
|---|---|---|---|---|
| I-01 | R17.1, R17.2 | [capacity-performance-model](./capacity-performance-model.md) | TBL | Four Library_Scenarios each have low, base and high estimates for every figure type of R17.1. |
| I-02 | R17.3, R17.4, R17.9 | [capacity-performance-model](./capacity-performance-model.md) | XREF | Every input, formula and Assumption identifier is recorded, and each Assumption identifier exists in the [assumptions log](./assumptions-log.md). |
| I-03 | R17.5 | [capacity-performance-model](./capacity-performance-model.md) | TBL | Hardware tiers are listed with the scenarios each supports. |
| I-04 | R17.6, R23.1 | [capacity_model.py](./capacity_model.py) | CALC | The script uses only the standard library and, run twice, gives identical output. At least one result per scenario matches a hand recomputation. |
| I-05 | R17.7, R17.8 | [sensitivity-benchmark-slo](./sensitivity-benchmark-slo.md) | DOC | Sensitivity analysis is present, and estimated figures are kept apart from measured figures. |
| I-06 | R17.9 | [sensitivity-benchmark-slo](./sensitivity-benchmark-slo.md) | TBL | Each SLO has metric, percentile, reference dataset, hardware tier and benchmark method. |
| I-07 | R8.4, R17.10 | [rpo-rto-matrix](./rpo-rto-matrix.md) | XREF | Each RPO and RTO value links to Capacity_Model inputs or an Assumption, and a result that contradicts an objective led to a revised topology or objective. |
| I-08 | R8.3, R8.4 | [deployment-topologies](../02-architecture/deployment-topologies.md) | XREF | The RPO and RTO values equal those in the RPO and RTO matrix (check K-03 repeats this across all documents). |
| I-09 | R17.11 | [recovery-test-plan](./recovery-test-plan.md) | DOC | The plan covers the validation policies and restore drills of Requirement 12. |
| I-10 | R10.12 | [storage-architecture](../06-storage/storage-architecture.md) | XREF | Capacity assumptions used for replica placement agree with the Capacity_Model inputs. |

## 11. Group J: Execution Readiness

Scope: whether the Roadmap, risks and assumptions are complete enough to begin Roadmap_Phase 01, and whether this phase kept to its constraints.

| Check | Requirement | Document path | Evidence | Pass condition |
|---|---|---|---|---|
| J-01 | R19.1, R19.2 | [roadmap](../12-roadmap/roadmap.md) | TBL | Roadmap_Phases 00 to 08 are listed in dependency order with no calendar dates. |
| J-02 | R19.3 to R19.8 | [roadmap](../12-roadmap/roadmap.md) | TBL | Each phase has objective, dependencies, scope, exit criteria and the Invariants it enforces from first use. |
| J-03 | R19.11, R19.12 | [roadmap](../12-roadmap/roadmap.md) | TBL | Every phase acceptance criterion is measurable and names its evidence. |
| J-04 | R19.5 | [key-management](../08-security/key-management.md) | XREF | The key-management design is ready for the phase that first needs it, as the roadmap states. |
| J-05 | R19.9, R19.10 | [mvp-evaluation](../12-roadmap/mvp-evaluation.md) | DOC | MVP_A and MVP_B are compared, and no valuable media stays on a single copy in the chosen MVP path. |
| J-06 | R26.8, R26.11 | [roadmap](../12-roadmap/roadmap.md) | XREF | No device-side cleanup ships before Protection_Receipt enforcement exists (phase 02 exit criteria). |
| J-07 | R20.1, R20.5 | [risk-register](./risk-register.md) | TBL | The register covers technical, data-loss, security, platform-policy, licensing, scope and operational risks, each with severity, owner and mitigation. |
| J-08 | R24.6 | [risk-register](./risk-register.md) | DEC | Every open Critical or High risk has a recorded Reviewer acceptance, or the check fails. |
| J-09 | R20.2, R20.3 | [assumptions-log](./assumptions-log.md) | TBL | Each Assumption has an identifier, confidence level and a validation plan. |
| J-10 | R20.4, R23.5 | [unverified-claims-index](./unverified-claims-index.md) | TBL | Every Unverified claim in the Blueprint is listed with a validation action. |
| J-11 | R23.1, R23.2 | [capacity_model.py](./capacity_model.py) | DOC | The only executable artifact in the repository is the Capacity_Model, which uses only the standard library, and no migration or dependency manifest exists. |
| J-12 | R23.3, R23.4 | [CONVENTIONS](../CONVENTIONS.md) | DOC | Code-like content is limited to schemas, pseudocode, diagrams and calculation formulas. No destructive change to a pre-existing file is recorded. |
| J-13 | R12.21, R10.3, R9.11 | [reviewer-decisions](./reviewer-decisions.md) | DEC | DD-01 to DD-05 are answered by the Reviewer and applied in the amendment log (task 17.4), or the open items are carried as risks. |

## 12. Group K: Consistency

Scope: the consistency check of Requirement 24.3 and the documentation structure of Requirement 21. Task 17.5 runs these checks.

| Check | Requirement | Document path | Evidence | Pass condition |
|---|---|---|---|---|
| K-01 | R21.1 | [CONVENTIONS](../CONVENTIONS.md) | XREF | Every Blueprint document lives in the directory that R21.1 to R21.3 assign, and `10-validation` is the only validation directory (R21.4). |
| K-02 | R16.7, R16.8 | [traceability-matrix](./traceability-matrix.md) | TRACE | Every criterion of Requirements 1 to 31 has a row, and no row is marked GAP. |
| K-03 | R24.3 | all Blueprint documents | XREF | RPO and RTO values agree across [deployment-topologies](../02-architecture/deployment-topologies.md), [rpo-rto-matrix](./rpo-rto-matrix.md), [recovery-test-plan](./recovery-test-plan.md) and the runbooks. |
| K-04 | R24.3, R21.8 | [glossary](../02-architecture/glossary.md) | XREF | Each document uses the glossary term for a concept, and no second term is used. |
| K-05 | R24.3, R25.1 | all Blueprint documents | XREF | Invariant references (INV-nnn) resolve to an entry in [invariants.yaml](../03-governance/invariants.yaml), and retired identifiers are not used as live rules. |
| K-06 | R24.3, R18.3 | all Blueprint documents | XREF | ADR references (ADR-nnn) resolve to a file in [11-decisions](../11-decisions/README.md) and to the ADR's stated status. |
| K-07 | R24.3, R21.7 | all Blueprint documents | XREF | Every relative link resolves to an existing file, and no link is absolute (see [CONVENTIONS](../CONVENTIONS.md) section 4). |
| K-08 | R24.3, R19.1 | all Blueprint documents | XREF | Roadmap_Phase numbers 00 to 08 and their names agree with the [roadmap](../12-roadmap/roadmap.md). |
| K-09 | R24.3, R25.1 | all Blueprint documents | XREF | Layer names, storage topology letters A to F, Invariants, Engineering_Rules and disaster recovery scenarios agree with Appendices A to E, or cite an [amendment-log](./amendment-log.md) entry. |
| K-10 | R24.3, R21.6 | all Blueprint documents | TBL | Each document has the header of [CONVENTIONS](../CONVENTIONS.md) section 3 with title, status, version, last-updated date and linked requirements. |
| K-11 | R21.5, R21.8 | [index](../00-product/index.md) | TBL | The index lists every Blueprint document with its correct status, and no listed path is missing. |
| K-12 | R31.1 to R31.7 | [scenario-catalog](./scenario-catalog.md) | SCN | Each scenario has identifier, preconditions, actions, expected outcome, linked requirements and Invariants, and the required scenario set of R31 is complete. |
| K-13 | R25.1 to R25.4 | [amendment-log](./amendment-log.md) | XREF | Appendix F in requirements.md and the amendment log hold the same entries. |

## 13. Group coverage summary

| Group | Name | Main requirements | Checks |
|---|---|---|---|
| A | Product | R1, R2, R4, R5, R6, R13, R30.1 | A-01 to A-13 |
| B | Architecture | R3, R7, R8, R18 | B-01 to B-12 |
| C | Domain | R9, R13, R14, R26.4, R28.7 | C-01 to C-10 |
| D | Governance | R16, R22, R25, R2.5 | D-01 to D-11 |
| E | Distributed Storage | R10, R26, R27, R28, R29 | E-01 to E-14 |
| F | Failover | R11, R28.3 | F-01 to F-10 |
| G | Backup | R12, R30.3 to R30.5 | G-01 to G-12 |
| H | Security | R15, R27.8 | H-01 to H-10 |
| I | Quantitative | R17, R8.3 to R8.4 | I-01 to I-10 |
| J | Execution Readiness | R19, R20, R23, R24.6 | J-01 to J-13 |
| K | Consistency | R21, R24.3, R25, R31 | K-01 to K-13 |

Requirement 24 itself is covered by the three groups that carry its criteria: group K for 24.3, group J for 24.6, and the final report (task 17.6) for 24.4 and 24.5.

## 14. Maintenance

- Add a check when a Blueprint document or requirement is added, and remove or rewrite a check when its document is renamed, so that every document path above resolves (check K-07 covers this document too).
- When a check fails, the final report names the check ID, the affected documents and the remediation (Requirement 24.5). The check text here does not change to make a failing check pass.
- Update the version and last-updated date in the header on every edit.
