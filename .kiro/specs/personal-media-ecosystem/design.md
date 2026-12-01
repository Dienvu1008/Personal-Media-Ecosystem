# Design Document

## Title
Personal Media Ecosystem — Architecture Blueprint Design

## Status
Draft

## Version
0.1.0

## Last Updated
2026-12-01

## Linked Requirements
Requirements 1-31, Appendices A-G, Deferred Capabilities section (see `requirements.md`)

---

## Requirements Defects and Proposed Deviations

This section records concrete defects found in the approved `requirements.md` while producing this design, and the deviation this design takes to remain buildable. `requirements.md` is NOT modified. Each item is a deviation proposal for Reviewer action, not a silent correction.

| ID | Requirement(s) | Defect | Deviation taken in this design |
|---|---|---|---|
| DD-01 | 10.3, 12.21-12.23 | The tier table (10.3) and the 3-2-1-1-0 target/minimum rule (12.21-12.23) both govern per-tier numeric policy, but neither requirement states which one is authoritative for a value present in both (e.g. copy count). | This design treats 10.3 as the attribute list (what exists per tier) and 12.21-12.23 as the value-setting rule (target/minimum per element), and defines the tier table as a single artifact populated by both. Recorded as a candidate Appendix F amendment for Tech Design to confirm. |
| DD-02 | 9.11, 12.(Recovery_Point lifecycle) | Requirement 9.11 says the Recovery_Point state machine "uses the states of Requirement 12", but Requirement 12's six states (RUNNING, TRANSFERRED, VERIFIED, COMMITTED, VALIDATED, INVALID) are not listed inside Requirement 9 itself. | This design reproduces the six states once, in the Data Models section, and both Requirement 9's state-machine catalog and Requirement 12's lifecycle criteria reference that single definition. No semantic change. |
| DD-03 | Appendix C (INV-029 to INV-034), Requirement 16.4 | INV-032 ("Media without a Catalog entry must be quarantined and never deleted automatically") duplicates INV-014's protection intent at the replica level and overlaps semantically with Requirement 28.4. INV-030 and INV-029 both constrain a client's pre-write obligations (reconciliation, deletion-before-receipt) and can be read as two instances of one "no premature local action without server-confirmed state" rule. | Per Reviewer decision 4, this design merges candidates where a genuine duplicate exists and records the merge in the amendment log pattern (Appendix F style) inside the Governance section below, rather than preserving six independent candidates. INV-001..028 text is untouched. |
| DD-04 | 19.1, 19.5, Appendix F (AM-04) | Requirement 19.1 lists Phase 02 as "Protection_Receipt and Interim Independent Protection" and Phase 03 as "Versioned Backup, Recovery and Disaster Recovery Baseline" — consistent with AM-04 — but Requirement 19.8 ("...before the Ecosystem relies on advanced multi-node replication...") still reads naturally only if Phase 04 is replication, which 19.1 also states. No contradiction found; recorded here only because the original review (RF-14) discussed a possible swap. AM-04 is confirmed correct as written in `requirements.md` and no deviation is taken. |
| DD-05 | 21.1 vs 21.4 | 21.1 lists `04-media` and `05-synchronization` as top-level directories but no requirement explicitly places the Device Synchronization design (Requirement 26) or the Media discovery/management design (Requirement 13) into those directories the way 9.1 and 10.1 do for domain model and storage. | This design explicitly assigns Requirement 26 output to `docs/05-synchronization` and Requirement 13 output to `docs/04-media`, consistent with directory naming, and records this assignment in the Documentation Index design below. No change to `requirements.md`. |

No defect above blocks Tech Design; each has a stated, bounded resolution carried in this design document.

---

## Overview

The Personal Media Ecosystem Blueprint is a documentation-only deliverable (Requirement 23) that specifies, but does not implement, a local-first, privacy-by-design photo/video manager and distributed storage system. This design document is the bridge between the approved requirements and the Blueprint documents: it fixes the architectural style, the logical layering, the domain model, the governance and backup state machines, the storage and failover model, and the roadmap ordering, so that an implementer (human or agent) writing the actual Blueprint documents under `docs/` does not have to re-derive any load-bearing decision.

Everything in this document is itself a design artifact, not application code. Where a decision requires evidence not yet gathered (vendor API behavior, benchmark numbers, cost figures), this design states the decision framework and labels the open value as an **Assumption** with a confidence level, per Requirement 23.5 and Requirement 20.2. No vendor or API capability is asserted as verified fact (Requirement 4.8).

### Design goals

1. Give every future Blueprint document a single, non-contradictory source for cross-cutting decisions (subsystem boundaries, state machines, authority rules) so documents written independently stay consistent.
2. Resolve the architectural questions the requirements deliberately left open for design (Question 1-6 of the requirements review, now Requirements 9, 10, 11, 26, 28) with a specific, justified answer.
3. Keep the modular-monolith-first, deterministic-core, AI-proposes/kernel-decides principles (Requirement 1.2) visible in every structural decision.
4. Produce a document structure (Section "Documentation Index Design") that itself satisfies Requirement 21 so the Blueprint's own completeness is checkable.

### Out of scope for this design

- Any application code, schema migration, or installed dependency (Requirement 23).
- Final numeric values for RPO/RTO, capacity, SLOs, or 3-2-1-1-0 targets — these are Assumptions pending the Capacity_Model (Requirement 17) and benchmarks, not decided here.
- Vendor capability verification (e.g., which S3-compatible provider supports conditional writes) — flagged as research tasks for the Blueprint's `01-research` documents.

---

## Architecture

### Architectural style: modular monolith (recommended)

**Decision:** Recommend a modular monolith over a microservices decomposition for the shared core (Requirement 7.5-7.6).

**Evaluation criteria** (applied identically to both options, per Requirement 7.5):

| Criterion | Weight | Modular Monolith | Microservices |
|---|---|---|---|
| Deployability on constrained hardware (NAS, phone-adjacent Hub PC) | High | Single process, low overhead | Needs orchestration, higher baseline resource cost |
| Transactional consistency across Governance_Kernel stages | High | In-process transaction/call boundary | Distributed transaction or saga complexity |
| Operational complexity for a home user (no dedicated ops team) | High | One deployable artifact per node | Multiple services to version, monitor, network |
| Team/agent size producing and maintaining the system | Medium | Matches a small team | Pays coordination tax not needed at this scale |
| Independent scaling of subsystems | Low (not a stated requirement) | Not available | Available but unneeded |
| Enforcing module boundaries without network isolation | Medium | Requires discipline + static enforcement (ER-01 to ER-05) | Enforced by process boundary, at higher cost |
| Future extraction if a module proves genuinely independent | Medium | Possible later via ADR | Already available |

**Recommendation:** Modular monolith for each node's local process (Device app, Hub service, Storage_Node agent), communicating with other nodes over defined network contracts (the X1-X14 contracts below), not via internal microservice calls. This satisfies Requirement 7.6 ("WHERE the evaluation shows a modular monolith meets every documented requirement and quality target, recommend the modular monolith") because no requirement demands independent service scaling, and ER-05 explicitly discourages microservices where a monolith suffices.

**Confidence:** Medium. Revisit if a future module (e.g., AI job scheduling across many nodes) demonstrates scaling needs a monolith cannot meet — recorded as an ADR revisit condition (ADR-005, see ADR Plan).

### System context

```mermaid
C4Context
    title System Context - Personal Media Ecosystem
    Person(user, "Home User", "Owns Devices, configures Policy")
    System(device, "Device", "Phone/Tablet/PC client, Mode A/B/C/D participant")
    System(hub, "Hub", "Storage_Node coordinating sync and indexing")
    System(node, "Storage_Node", "PC/NAS running Ecosystem agent")
    System(target, "Storage_Target", "Passive endpoint: bucket, SMB share, external disk")
    System(backup, "Backup_Repository", "Role held by a Node or Target under isolated credentials")
    System_Ext(cloud, "Optional Cloud", "S3/GCS/Azure Blob, per Policy")
    System_Ext(extsvc, "External Services", "Push/notification, time sync")

    Rel(user, device, "Captures/views media, configures Policy")
    Rel(device, hub, "Sync, ingest offer")
    Rel(hub, node, "Replication, Governance commands")
    Rel(node, target, "Writes via gateway or direct, epoch-fenced where possible")
    Rel(node, backup, "Recovery_Point transfer under isolated credentials")
    Rel(backup, cloud, "Optional off-site copy")
    Rel(device, extsvc, "Push/wake")
```

### 14-layer logical architecture

Per Appendix A (Normative_Baseline) and Requirement 7.2-7.4.

| # | Layer | Responsibility | Owned data | May depend on | Must not depend on |
|---|---|---|---|---|---|
| 1 | Presentation | Render UI, accept user input | UI view state only | 2, 3 | 4-14 directly |
| 2 | Platform Integration | Adapt OS APIs (MediaStore, PhotoKit, BackgroundTasks) | Platform handles/tokens | 3 | 4-14 directly |
| 3 | Application | Orchestrate use cases, call Domain/Governance | Use-case session state | 4, 5, 6 | 7-14 directly (must go through 5) |
| 4 | Domain | Define aggregates, local Invariants | Aggregate state (in memory/via 6) | (none below) | 5, 7-14 |
| 5 | Governance and Policy | Run Commit_Gates, decide cross-aggregate changes | Policy, audit log | 4, 6 | 7-11 directly (issues commands routed through contracts) |
| 6 | Storage Abstraction | Hide disk/NAS/cloud details behind one interface | Storage driver config | (none below; dependency-inverted) | 4 (4 depends on 6's interface, not vice versa) |
| 7 | Synchronization | Device<->Hub transport, manifests, sessions | Sync session, checkpoint | 5, 6 | 8, 9, 10 (only via contracts X1-X14) |
| 8 | Replication | Multi-node Replica placement and repair | Replica records | 5, 6 | 7, 9, 10 (only via contracts) |
| 9 | Backup and Recovery | Recovery_Point lifecycle | Recovery_Point records | 5, 6 | 7, 8, 10 (only via contracts) |
| 10 | Integrity and Repair | Scrubbing, corruption detection | Scrub schedules, health facts | 5, 6, 8 | 7, 9 (only via contracts) |
| 11 | AI Intelligence | Propose annotations/suggestions | AI job state, AI_Provenance | 5, 6 | 4 directly (must propose via 5) |
| 12 | Security | Identity, keys, encryption, trust | Key material, trust records | 6 | 4, 5 call into 12; 12 does not call up |
| 13 | Infrastructure | Process/runtime plumbing, scheduling | Runtime config | (none) | all domain/governance layers |
| 14 | Observability | Metrics, health, logs | Health model facts | all layers (read-only) | must not mutate domain state |

**Dependency rule:** dependencies point from outer layers (1-3) toward the Domain_Core (4) and from 4 outward only through Governance (5); layers 7-10 (Synchronization, Replication, Backup and Recovery, Integrity and Repair) are peers and interact **only** through the cross-subsystem contracts X1-X14 (Requirement 3.7, 3.9). Layer 6 (Storage Abstraction) uses dependency inversion: Domain and Governance define the storage interface they need, and Layer 6 implements it, so Layer 6 depends on nothing above it while 4/5 depend on 6's interface, not its implementation (Requirement 7.4).

### Module catalog

| Module | Bounded context | Public interface (summary) | Layer(s) |
|---|---|---|---|
| `catalog-core` | Media | Asset/Revision/Component/Replica CRUD via commands, queries for Read_Models | 4, 5 |
| `governance-kernel` | Governance | `submit(Command) -> Decision`, Commit_Gate registry, audit append | 5 |
| `storage-abstraction` | Storage | `put/get/verify(StoredObject)`, capability descriptor query | 6 |
| `sync-engine` | Sync | Manifest exchange, session/checkpoint, Ingest_Receipt issuance | 7 |
| `replication-engine` | Storage | Placement policy, Replica state machine, scrub scheduler | 8 |
| `backup-engine` | Backup | Recovery_Point lifecycle, validation sampler, restore orchestrator | 9 |
| `integrity-repair` | Storage | Corruption detection, quarantine, verified-source repair | 10 |
| `ai-scheduler` | AI | Job assignment, AI_Provenance recording, proposal submission | 11 |
| `security-kernel` | Security | Device identity, key management, Privacy_Class enforcement | 12 |
| `health-observability` | Observability | Health model, alerts, Time_At_Risk reporting | 14 |

Each module's public interface is the only contract other modules may call; internal types are not shared across module boundaries (ER-01, ER-02, ER-04).

---

## Components and Interfaces

### Cross-subsystem contract table (X1-X14)

Per Requirement 3.7 and the review's Question 5 answer, these are the only permitted interactions between Synchronization, Replication, Backup and Recovery, and Integrity and Repair. Every operation crossing a subsystem boundary must appear here.

| ID | Operation | Initiating subsystem | Owning subsystem per step | Event/command/receipt |
|---|---|---|---|---|
| X1 | Ingest offer and acknowledgement | Device (via Sync) | Sync stages, Hub confirms | `IngestOffer` -> `Ingest_Receipt` (idempotent on stable operation ID) |
| X2 | Ingest commit | Sync -> Governance | Governance_Kernel | `IngestCommand` through ingest Commit_Gate |
| X3 | Protection assignment | Governance -> Replication | Replication | `ProtectionAssigned` (tier + first Replica record) |
| X4 | Replica state change | Replication -> Governance/Backup | Replication emits, consumers react | `ReplicaVerified`, `ReplicaDegraded` |
| X5 | Backup eligibility | Governance -> Backup | Backup | `BackupEligible`, Consistent_Cut request |
| X6 | Recovery_Point lifecycle events | Backup -> Governance | Backup | `RecoveryPointCommitted`, `RecoveryPointValidated` |
| X7 | Protection receipt to device | Governance/Hub -> Sync -> Device | Sync delivers, Governance issues | `Protection_Receipt` (gates device cleanup) |
| X8 | Authority epoch on writes | Governance -> all | Governance issues, all enforce | Epoch token attached to every write command |
| X9 | Deletion propagation | Governance -> Sync/Replication/Backup | Governance issues Tombstone | `DeleteCommand`, Tombstone propagation |
| X10 | Repair from backup source | Integrity/Repair -> Backup | Backup serves, Replication commits | `RepairFromBackupRequest`, verified-source rule |
| X11 | Restore reconciliation | Backup -> Governance -> Catalog | Governance | `RestoreReconcile` |
| X12 | Access revocation | Security -> Sync/Replication/Backup | Security issues, all enforce | `AccessRevoked` |
| X13 | AI annotation proposal | AI -> Governance | Governance decides | `AnnotationProposal` -> Commit_Gate |
| X14 | Privacy_Class change | Governance -> AI/Search/Backup | Governance issues, all enforce | `PrivacyClassChanged` |

No module outside this table may call another peer subsystem's internals directly (Requirement 3.5, 3.9).

### Governance Kernel pipeline

```mermaid
flowchart LR
    CMD[Command] --> POL[Policy Check]
    POL -->|reject| AUDIT1[Audit: Rejected]
    POL -->|accept| DEC[Decision]
    DEC --> EXE[Execution]
    EXE --> VER[Verification]
    VER -->|fail| AUDIT2[Audit: Failed]
    VER -->|pass| COMMIT[Commit]
    COMMIT --> AUDIT3[Audit: Committed]
```

| Stage | Input | Output | Failure behavior |
|---|---|---|---|
| Command | Caller intent + Authority_Epoch | Validated command envelope | Malformed command rejected before Policy |
| Policy | Command + current Policy | Allow/deny decision | Denied command audited, never reaches Execution |
| Decision | Allowed command + domain state | Planned state change | Conflicting decision (e.g. two writers for one Authority_Domain) rejected at Policy, not here |
| Execution | Planned state change | Applied change (not yet durable-confirmed) | Partial execution rolled back; nothing is reported committed |
| Verification | Applied change | Evidence the change is correct (checksum, referential check) | Failure halts before Commit; state remains pre-commit |
| Commit | Verified change | Durable state transition | Atomic; no partial commit visible to readers |
| Audit | Commit result | Append-only audit entry (command identity, actor, decision, verification result, timestamp) | Audit write failure blocks reporting success (fail-closed) |

**Commit_Gates** (Requirement 16.2): ingest, tier assignment, deletion and purge, promotion, restore, Recovery_Point state change, Privacy_Class change. Each gate is a named Verification-stage check with a documented pass condition, to be enumerated per-gate in `docs/03-governance/governance-kernel.md`.

### Ingestion and Protection_Receipt flow

```mermaid
sequenceDiagram
    participant D as Device
    participant H as Hub (Sync)
    participant G as Governance_Kernel
    participant R as Replication

    D->>H: IngestOffer (stable op ID, checksum)
    H->>H: Stage durably, verify checksum
    H->>D: Ingest_Receipt (transport ack only, not protection evidence)
    H->>G: IngestCommand
    G->>G: Ingest Commit_Gate
    G->>R: ProtectionAssigned (tier, first Replica)
    R->>R: Replicate to tier minimum, verify
    R->>G: ReplicaVerified (x N, until tier minimum met)
    G->>H: Protection_Receipt issued (tier, verified copies, destinations, evidence, revision, issue time)
    H->>D: Protection_Receipt
    D->>D: Local copy deletion permitted only now
```

**Rule:** a Device must not delete its local copy before holding a valid Protection_Receipt for that asset revision (Requirement 26.11). The Hub must not count the Device's own file, an unverified staging file, an incomplete transfer, or a deletion-propagating mirror as an independent protection copy (Requirement 26.12). If a Hub storage failure occurs between Ingest_Receipt and Protection_Receipt, the Device copy is left intact and the asset is not reported protected (Requirement 26.13).

### Domain model

```mermaid
classDiagram
    class Media_Asset {
        +asset_id
        +pairing_outcome
    }
    class Media_Revision {
        +revision_id
        +immutable_bytes_ref
        +provenance_status
        +is_original
    }
    class Media_Component {
        +component_id
        +role
    }
    class Stored_Object {
        +content_hash
        +bytes_location
    }
    class Media_Source {
        +device_or_path
        +discovery_event
    }
    class Replica {
        +node_or_target_ref
        +state
    }
    Media_Asset "1" --> "*" Media_Revision
    Media_Revision "1" --> "*" Media_Component
    Media_Component "1" --> "1" Stored_Object
    Stored_Object "1" --> "*" Replica
    Media_Revision --> Media_Source : discovered via
```

**Definitions** (from Glossary, applied without prescribing a single storage mapping per Requirement 9.2):

- **Media_Asset**: logical identity, independent of files.
- **Media_Revision**: immutable content version; the first is the **Original**, preserved byte-for-byte, immutable after ingest, carrying exactly one **Provenance_Status** (`camera-original`, `edited-or-exported-source`, `unknown`). `camera-original` is assigned only when ingest-time evidence establishes it (Requirement 9.3-9.4); absent such evidence, the status is `unknown` or `edited-or-exported-source`.
- **Media_Component**: a member file of a revision (e.g., Live Photo still + motion parts, RAW + sidecar).
- **Stored_Object**: immutable bytes identified by content hash.
- **Media_Source**: where a Stored_Object was discovered (device, path, import event).
- **Replica**: a copy of a Stored_Object on one Storage_Node or Storage_Target.

### Pairing outcomes

Four outcomes only (Requirement 9.5-9.8):

1. One Media_Asset, several Media_Components — reliable capture relationship established (e.g., Live Photo still+motion by platform metadata).
2. Two Media_Assets with a recorded relationship (e.g., RAW and JPEG from the same shutter event, kept as separate assets by design choice, linked).
3. User-confirmed pairing — promoted from outcome 4 by explicit user action.
4. Uncertain pairing awaiting review — default when evidence is weak.

**Rule:** similarity of filename, timestamp, or dimensions alone yields outcome 4 only; it must never cause a merge (Requirement 9.6). Checksum equality between two Stored_Objects must never by itself merge two Media_Assets; a merge requires a recorded deterministic rule or user confirmation (Requirement 9.8, INV-012). Deterministic pairing rules for RAW+JPEG, Live Photos, Motion Photos, and sidecars are each backed by one Scenario_Catalog entry (Requirement 9.7, 31.2).

### Ownership vs write authority, and Read_Models

- **Ownership**: which bounded context defines the rules for a data item. Exactly one owning context per item of authoritative data (Requirement 9.13).
- **Write authority**: which node may commit a change, governed by the current Authority_Epoch for that item's Authority_Domain. Exactly one write-authority rule per Authority_Domain (Requirement 9.13, 11.1).
- **Read_Model**: a projection, cache, index, snapshot, or dashboard. Every Read_Model declares its source of truth, is never an authoritative writer, has a defined staleness limit, can be rebuilt, and cannot enforce a domain Invariant independently of its source of truth (Requirement 9.14, 28.7).

| Authority_Domain | Owning context | Consistency model |
|---|---|---|
| Catalog | Media (catalog-core) | Strongly consistent at the current authority; eventually consistent to standby (Requirement 11.17, 28.1) |
| Media objects (Replicas) | Storage | Eventually consistent, converges via scrub/repair |
| Backup_Repository writer lineage | Backup | Strongly consistent (one lineage per repository, Requirement 11.14) |


---

## Data Models

### Media_Asset state machine

```mermaid
stateDiagram-v2
    [*] --> Ingesting
    Ingesting --> Active: ingest Commit_Gate passes
    Active --> Trashed: delete request
    Trashed --> Active: restore from trash (within retention)
    Trashed --> Purged: purge command (crypto-erasure or retention expiry)
    Active --> Quarantined: orphan detected (no catalog/media mismatch)
    Quarantined --> Active: repair/reconciliation resolves
    Purged --> [*]
```

### Replica state machine

Per Requirement 10.6 and R-14 (minimum state set):

```mermaid
stateDiagram-v2
    [*] --> MISSING
    MISSING --> PENDING: placement decided
    PENDING --> TRANSFERRING: transfer begins
    TRANSFERRING --> VERIFYING: transfer complete
    VERIFYING --> HEALTHY: checksum verified
    VERIFYING --> MISSING: verification fails, restart
    HEALTHY --> STALE: newer revision exists elsewhere
    HEALTHY --> SUSPECT: scrub anomaly detected
    SUSPECT --> CORRUPTED: corruption confirmed
    SUSPECT --> HEALTHY: false positive cleared
    CORRUPTED --> REPAIRING: verified matching source found
    REPAIRING --> HEALTHY: repair verified
    STALE --> TRANSFERRING: resync to current revision
```

**Guarantees:** a Replica becomes HEALTHY only after integrity verification succeeds (Requirement 10.6). On corruption, the corrupt copy is quarantined (moved to CORRUPTED, excluded from being a repair source), repaired only from a verified source whose revision matches, and retained until a verified replacement exists (Requirement 10.8). Repair, tier change, or node removal must never remove the last verified Replica of a Stored_Object (Requirement 10.9), except through an explicit user purge command (Requirement 27.6).

### Recovery_Point state machine

Per Requirement 12.8 (R-01 four-state model, extended with RUNNING and INVALID):

```mermaid
stateDiagram-v2
    [*] --> RUNNING
    RUNNING --> TRANSFERRED: all objects + catalog snapshot written
    TRANSFERRED --> VERIFIED: every object re-read, checksum matched, Consistent_Cut confirmed
    VERIFIED --> COMMITTED: manifest durably written as final atomic step
    COMMITTED --> VALIDATED: tier validation procedure succeeds
    COMMITTED --> INVALID: validation fails or deadline missed
    VERIFIED --> INVALID: manifest write fails
    VALIDATED --> [*]
    INVALID --> [*]
```

**Evidence rules** (Requirement 12.9-12.17):

- **TRANSFERRED**: all objects and the catalog snapshot are written to the Backup_Repository. A TRANSFERRED point is never counted as a backup of any asset.
- **VERIFIED**: every manifest object has been re-read from the repository and matched its checksum, and the manifest/catalog snapshot form a Consistent_Cut (same catalog revision, every referenced object present).
- **COMMITTED**: the manifest is written durably as the run's final atomic step. Reported as "backed up, not yet validated" — never as "recoverable."
- **VALIDATED**: the tier's validation procedure succeeds — restoring the catalog snapshot to an isolated location and passing integrity/referential checks against the manifest; restoring a stratified sample through the production restore path with checksum match; confirming every referenced object has a verify-read result younger than the tier's maximum verification age (reusable by content identity from earlier VALIDATED points).
- **INVALID**: validation fails or misses its deadline. The most recent VALIDATED point is never replaced or pruned because of this.
- Only a VALIDATED Recovery_Point is advertised as a validated recovery source (Requirement 12.17). A COMMITTED-but-not-VALIDATED point may be used for a best-effort **emergency restore**, labelled unvalidated, auditable, never replacing the latest VALIDATED point (Requirement 12.16, OQ-01 resolution).

### Sync session state machine

```mermaid
stateDiagram-v2
    [*] --> Idle
    Idle --> Negotiating: session start, manifest exchange
    Negotiating --> Transferring: checkpoint agreed
    Transferring --> Transferring: resumable chunk transfer, per-chunk checksum
    Transferring --> Reconciling: transfer complete or Maximum_Offline_Period exceeded
    Reconciling --> Idle: reconciled against Tombstones + authority state
    Transferring --> Idle: session aborted, no partial commit
```

An incomplete transfer is never committed as a valid Replica (Requirement 26.3, INV-008). Every sync operation carries a stable identifier so a retry creates no duplicate Media_Asset or Replica (Requirement 26.2, INV-006).

### Backup run state machine

The backup run drives the Recovery_Point lifecycle above; a run's own states (RUNNING, TRANSFERRED, VERIFIED, COMMITTED, VALIDATED/INVALID) are identical to the Recovery_Point states because a run produces exactly one Recovery_Point.

### AI job state machine

```mermaid
stateDiagram-v2
    [*] --> Queued
    Queued --> Assigned: scheduler picks Device/Hub by capability, power, thermal, Policy
    Assigned --> Running
    Running --> Completed: result + AI_Provenance recorded
    Running --> Failed
    Completed --> Proposed: submitted as Governance command
    Proposed --> Accepted: Commit_Gate passes, no user-confirmed conflict, revision current
    Proposed --> Rejected: targets user-confirmed metadata, or references stale revision
    Completed --> Stale: model version changed
    Stale --> Queued: recomputation scheduled under Policy
```

### Node/Device lifecycle

```mermaid
stateDiagram-v2
    [*] --> Enrolling
    Enrolling --> Active: authenticated, trust granted per node trust model
    Active --> Draining: decommission requested
    Draining --> Decommissioned: refused if Replica count would breach tier minimum, unless exception recorded
    Active --> Revoked: lost/stolen reported
    Revoked --> [*]
    Decommissioned --> [*]
```

### Authority_Epoch model

- Every write command carries the current Authority_Epoch for its Authority_Domain (Requirement 11.4, 11.9 / X8).
- A Storage_Node rejects a write whose epoch is lower than the highest it has seen for that domain.
- Manual promotion increments the epoch and requires either a recorded attestation that the previous authority is fenced/powered off, or the previous authority's confirmed demotion; it is refused if the previous authority is reachable and has not confirmed demotion (Requirement 11.9-11.10).
- A non-fenceable Storage_Target (default for passive cloud targets) cannot be the sole authoritative write destination unless a Storage_Node or trusted gateway enforces the epoch ahead of it (Requirement 11.5-11.7).
- A node rejoining with a lower epoch has its post-promotion writes quarantined for review and reconciled before it accepts new writes (Requirement 11.13).
- Devices present the current authority address and epoch; they are clients and are never lease holders (Requirement 11.15).

### Recovery_Point / Replica / Media_Asset data elements (descriptive only — no schema artifact)

| Entity | Key fields (descriptive) |
|---|---|
| Media_Asset | asset_id, pairing_outcome, privacy_class |
| Media_Revision | revision_id, provenance_status, is_original, created_at |
| Media_Component | component_id, role (still/motion/sidecar/raw/jpeg) |
| Stored_Object | content_hash, size, location_refs |
| Replica | object_ref, node_or_target_ref, state, last_verified_at |
| Protection_Tier assignment | asset_ref, tier, assigned_at, assigned_by_command |
| Recovery_Point | run_id, state, manifest_ref, catalog_revision_ref, validated_at |
| Tombstone | asset_ref, revision_ref, authority_epoch, deletion_time |
| Protection_Receipt | asset_ref, revision_ref, tier, verified_copies, destinations, evidence_ref, receipt_revision, issued_at |

These are descriptive data elements for the Blueprint's domain model narrative, not a database schema (Requirement 23.4 excludes schemas as code deliverables; this table is pseudocode-level description only).

---

## Correctness Properties

*A property is a characteristic or behavior that should hold true across all valid executions of a system — essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.*

These properties describe the deterministic Domain_Core and Governance_Kernel logic that Tech Design must implement and property-test. They do not cover AWS/vendor-specific infrastructure, UI rendering, or one-time configuration, which are addressed as integration/smoke tests in the Testing Strategy section. Properties are stated for future property-based testing against the eventual implementation; at this architecture stage they constrain the design so that implementation remains testable.

### Redundancy Reflection Before Property Enumeration

The prework identified several overlapping candidates, consolidated as follows before stating final properties:
- 14.5 (AI must not overwrite user-confirmed) and 26.4 (AI-derived never overwrites user-confirmed in conflict resolution) are the same rule from two requirements; merged into Property 11.
- 9.13/9.14 (ownership/write-authority) and 28.7 (Read_Model constraints) both describe the same authoritative-data-vs-read-model structural rule; merged into Property 5.
- 10.9 (repair never removes last verified Replica) and 29.3 (decommission/drain refused below tier minimum) are both instances of "verified Replica count never drops below the Protection_Tier minimum except through explicit purge/exception"; merged into Property 8.
- 28.4 and 28.5 (orphan handling in both directions: media-without-catalog and catalog-without-media) are two branches of one orphan-reconciliation property; merged into Property 20.
- 12.27's three negative tests are edge-case instances of Property 14 (Recovery_Point lifecycle evidence ordering), not separate properties.

### Property 1: Original immutability and single provenance status

*For any* Media_Revision marked as an Original, its underlying bytes never change after ingest commit, and it carries exactly one Provenance_Status drawn from `{camera-original, edited-or-exported-source, unknown}`.

**Validates: Requirements 9.3**

### Property 2: Camera-original requires evidence

*For any* ingested Media_Revision for which ingest-time evidence does not establish a camera-original capture chain, the recorded Provenance_Status is `unknown` or `edited-or-exported-source`, never `camera-original`.

**Validates: Requirements 9.4**

### Property 3: Weak similarity never merges assets

*For any* two files whose only relationship evidence is similar filename, timestamp, or dimensions, the system records an uncertain pairing awaiting review and does not merge them into one Media_Asset.

**Validates: Requirements 9.6**

### Property 4: Checksum equality alone never merges assets

*For any* two Stored_Objects with equal content checksum, the system merges their owning Media_Assets only when a recorded deterministic pairing rule applies or a user confirms the pairing — never from checksum equality alone.

**Validates: Requirements 9.8**

### Property 5: Authoritative data has one owner; Read_Models never enforce Invariants independently

*For any* item of authoritative data, exactly one bounded context owns it and exactly one write-authority rule governs its Authority_Domain. *For any* Read_Model derived from that data, it declares its source of truth, is never written to by a consumer, has a defined staleness limit, is rebuildable, and never enforces a domain Invariant without consulting its source of truth.

**Validates: Requirements 9.13, 9.14, 28.7**

### Property 6: Replica becomes healthy only after verification

*For any* Replica transition into the HEALTHY state, integrity verification against the recorded checksum has already succeeded.

**Validates: Requirements 10.6**

### Property 7: Corruption handling preserves recoverability

*For any* Replica detected as corrupted, the system quarantines it (excludes it as a repair source), repairs it only from a source Replica that is independently verified and whose revision matches, and retains the corrupt copy until a verified replacement exists.

**Validates: Requirements 10.8**

### Property 8: Verified Replica count floor

*For any* repair, tier change, node decommission, or drain operation, if the operation would reduce the verified Replica count of a Stored_Object below its Protection_Tier minimum, the operation is refused unless an explicit user purge command or a recorded exception authorizes it.

**Validates: Requirements 10.9, 29.3**

### Property 9: Under-replication triggers alert, queue, and Time_At_Risk

*For any* asset whose verified Replica count falls below its Protection_Tier minimum, the system raises an alert, places the asset in a priority repair queue, and reports its Time_At_Risk.

**Validates: Requirements 10.10**

### Property 10: Unverified independence never counts toward a tier minimum

*For any* Storage_Node or Storage_Target failure-domain independence claim that is declared but not verified, the system does not count it toward a Protection_Tier minimum unless a recorded exception exists.

**Validates: Requirements 10.15**

### Property 11: AI proposals never silently override confirmed or stale-referencing data

*For any* AI-produced result, it is submitted as a Governance command and passes Policy/Verification/Commit_Gate before any commit. *For any* AI result whose target metadata field has a user-confirmed value, the Governance_Kernel rejects the overwrite and retains the AI result only as a proposal. *For any* AI result referencing a Media_Revision older than the asset's current revision, the Governance_Kernel rejects the result.

**Validates: Requirements 14.4, 14.5, 14.6, 26.4**

### Property 12: Model version change marks prior results stale

*For any* AI model version change, results produced under the previous version are marked stale and recomputation is scheduled under Policy.

**Validates: Requirements 14.9**

### Property 13: Privacy_Class exclusion from ordinary surfaces

*For any* asset whose Privacy_Class is Hidden or Vault, and for each of the surfaces {gallery, search, timeline, map view, AI pipeline, unencrypted backup}, that asset does not appear on that surface.

**Validates: Requirements 15.5**

### Property 14: Recovery_Point evidence ordering

*For any* Recovery_Point, it enters VERIFIED only after every manifest object is re-read and checksum-matched and the manifest/catalog snapshot form a Consistent_Cut; it enters COMMITTED only after the manifest is durably written as the run's final atomic step; it enters VALIDATED only after its tier's validation procedure succeeds; a TRANSFERRED point is never counted as a backup of any asset; and a failed or overdue validation never replaces or prunes the most recent VALIDATED point.

**Validates: Requirements 12.9, 12.10, 12.11, 12.14, 12.27**

### Property 15: Emergency restore from an unvalidated point is labelled and non-destructive to trust

*For any* restore performed from a COMMITTED-but-not-VALIDATED Recovery_Point, the system labels the restore as unvalidated, preserves the latest VALIDATED Recovery_Point unreplaced, never reports the source as validated or proven recoverable, and records the restore in the audit log.

**Validates: Requirements 12.16**

### Property 16: Protection compliance state derivation

*For any* asset and its Protection_Tier, the compliance state (`meets target`, `meets minimum`, `below minimum`) is derived consistently from its current verified Replica count, backup state, and validation facts, and the system reports an asset as fully protected only when it meets its tier's target.

**Validates: Requirements 12.23**

### Property 17: Derived-content generation never modifies Originals

*For any* Original and any indexing, thumbnail-generation, or metadata-extraction operation performed on it, the Original's bytes are unchanged after the operation.

**Validates: Requirements 13.4**

### Property 18: Unsupported formats preserve the Original

*For any* ingested file whose format is not supported, the Original is preserved unmodified and the Media_Asset is marked unsupported for derived-content generation.

**Validates: Requirements 13.7**

### Property 19: Device revocation is immediate and offline-safe

*For any* Device reported lost, including one that is offline at the time of the report, its credentials are revoked, new sessions are refused, existing sessions are invalidated, and it is excluded from future synchronization and replication from the moment the revocation is recorded.

**Validates: Requirements 15.11**

### Property 20: Orphan reconciliation never deletes, always quarantines or repairs

*For any* post-rejoin or post-restore state in which media exists without a matching Catalog entry, the media is quarantined and never deleted automatically. *For any* state in which a Catalog entry exists without matching media, the entry is marked missing and repair is initiated from a verified source.

**Validates: Requirements 28.4, 28.5**

### Property 21: Sync retry idempotency

*For any* sync operation carrying a stable operation identifier, retrying that operation produces no duplicate Media_Asset and no duplicate Replica.

**Validates: Requirements 26.2**

### Property 22: Incomplete transfers are never committed as valid Replicas

*For any* transfer that does not complete verification of every chunk's checksum, the result is never committed as a valid Replica.

**Validates: Requirements 26.3**

### Property 23: Device-side cleanup is gated by a valid Protection_Receipt

*For any* Device and any asset revision, the Device does not delete its local copy before it holds a valid Protection_Receipt for that revision, and the Hub never counts the Device's own local file, an unverified staging file, an incomplete transfer, or a deletion-propagating mirror as an independent protection copy.

**Validates: Requirements 26.11, 26.12**

### Property 24: Offline-period reconciliation gates re-submission

*For any* Device or Storage_Node that has exceeded its configured Maximum_Offline_Period, it reconciles against current Tombstones and authority state before submitting changes, and the Ecosystem does not accept a re-upload of a deleted asset without that reconciliation having occurred.

**Validates: Requirements 27.5**

### Property 25: Replica removal follows Tombstone commitment and respects the minimum

*For any* Replica removal, the removal occurs only after the corresponding Tombstone is committed, and the removal does not reduce the verified Replica count below the Protection_Tier minimum except through an explicit user purge command.

**Validates: Requirements 27.6**

### Property 26: Crypto-erasure validity under shared objects or keys

*For any* Stored_Object or key shared between two or more assets, a crypto-erasure purge of one asset is treated as valid only if the key destruction renders the targeted content unrecoverable without also destroying the other assets sharing the object or key; otherwise the purge falls back to retention-based behavior, disclosed to the user.

**Validates: Requirements 27.8, 27.9**

### Property 27: Manual promotion is epoch-monotonic and fencing-gated

*For any* manual promotion command, the resulting Authority_Epoch for that Authority_Domain is strictly greater than the previous one, and the command is executed only when a recorded attestation confirms the previous authority is fenced or powered off, or the previous authority confirms demotion; otherwise it is refused.

**Validates: Requirements 11.9, 11.10**

### Property 28: Stale-epoch writes are rejected

*For any* write command presented to a Storage_Node, if its Authority_Epoch is lower than the highest epoch that node has seen for the target Authority_Domain, the node rejects the write.

**Validates: Requirements 11.4**

### Property 29: Rejoin with a lower epoch quarantines divergent writes

*For any* node that rejoins an Authority_Domain presenting an epoch lower than the domain's current epoch, the writes it made after the most recent promotion are quarantined for review and reconciled before the node is permitted to accept new writes.

**Validates: Requirements 11.13**

### Property 30: Non-fenceable targets cannot be sole authoritative destinations

*For any* Storage_Target that cannot enforce an Authority_Epoch check, the design never configures it as the sole authoritative write destination for an Authority_Domain unless a Storage_Node or trusted gateway enforces the epoch ahead of it.

**Validates: Requirements 11.5, 11.6, 11.7**

---

## Storage Architecture

### Storage_Node, Storage_Target, Backup_Repository model

| Concept | Runs Ecosystem software | Can hold Authority_Epoch/lease | Can verify/scrub locally | Can enforce stale-epoch rejection | Example |
|---|---|---|---|---|---|
| Storage_Node | Yes | Yes | Yes | Yes | PC or NAS running the Ecosystem agent |
| Storage_Target | No | No | Only if provider offers it (unverified by default) | Depends on provider conditional-write support (unverified by default) | S3-compatible bucket, SMB share, external disk |
| Backup_Repository | Role, not a device class | N/A (governed by writer-lineage rule, Requirement 11.14) | Via the Node/Target it is hosted on | Via the Node/Target it is hosted on | A Storage_Node or Storage_Target under isolated backup credentials |

Every Storage_Node and Storage_Target carries a **Capability_Descriptor** stating: server-side verification support, Authority_Epoch enforcement support, immutability support, versioning support. Provider capabilities are marked **unverified** until a Research_Source in `docs/01-research` confirms them (Requirement 10.1, 11.8). Passive cloud Storage_Targets are **non-fenceable by default**; they may receive authoritative writes only through a Storage_Node or trusted gateway that enforces the epoch ahead of them (Requirement 11.5-11.7).

### Storage topologies (Appendix B, Normative_Baseline)

| ID | Topology | Failure_Domains covered | Suitable Library_Scenario |
|---|---|---|---|
| A | Single Primary | None beyond disk redundancy | Small, as an entry point only |
| B | Primary + One Secondary | Disk, host (if on separate hardware) | Small, Medium |
| C | Primary + Multiple Replicas | Disk, host, partial power/site | Medium, Large |
| D | Primary + Replicas + Independent Backup | Disk, host, power/site, credential (via isolation) | Medium, Large, Very Large |
| E | Multi-site | Site-level | Large, Very Large |
| F | Optional Cloud | Provider account (if independent credentials) | Any, as an addition |

Topology attributes (participants, advantages, limitations) are detailed per-topology in `docs/06-storage/topologies.md`; this design fixes the ID-to-scenario suitability mapping above as the baseline for that document.

### Replication modes (recommendation)

| Mode | Ordering guarantee | Conflict handling | Failure behavior | Recommended for |
|---|---|---|---|---|
| Synchronous (within one Authority_Domain) | Strong, write acknowledged only after quorum/target ack | Rejected at Governance (single writer) | Write blocks until durable or times out | Catalog authority domain |
| Asynchronous, content-addressed | Eventual; converges via scrub | Last-writer-via-epoch wins; no silent merge | Replica lags, tracked via staleness/Replica state | Media object replication across nodes |
| Gateway-fenced to passive target | Eventual, epoch-checked at gateway | Gateway rejects stale-epoch writes | Gateway down blocks writes to that target only | Cloud/NAS passive targets |

**Recommendation:** synchronous commit only for the Catalog Authority_Domain (small, latency-tolerant metadata writes); asynchronous, content-addressed replication for media objects (large payloads, verify-then-converge is cheaper than synchronous replication at photo/video scale). Confidence: Medium, pending benchmark evidence (Requirement 17.3-17.4).

### Integrity, scrubbing, and repair

- Checksum algorithm: a cryptographic hash (e.g., SHA-256 family) chosen in the eventual ADR; content-addressing depends on collision resistance, so the specific algorithm choice is deferred to ADR-019 with a stated revisit condition if a faster, equally collision-resistant option becomes standard.
- Scrub cadence and resource limits are Protection_Tier attributes (10.3) — values are Assumptions pending the Capacity_Model.
- Detected corruption follows the Replica state machine (CORRUPTED -> REPAIRING -> HEALTHY), never skipping verification (Property 7).

### Failover, authority, and split-brain prevention

| Mechanism | Purpose | Required by |
|---|---|---|
| Authority_Epoch | Monotonic ordering of write authority per domain | All topologies with more than one node |
| Lease | Time-bounded exclusive write permission | Topologies with automatic failover |
| Fencing | Prevent a demoted/partitioned node from writing | Topologies B-F |
| Quorum/witness | Break ties in automatic promotion decisions | Only topologies with 3+ voters; 2-node topologies disable automatic promotion (Requirement 11.11) |

**Clock-skew bound:** a stated Assumption (e.g., NTP-synchronized nodes within a bounded skew) must be declared in `docs/06-storage/failover.md`; lease expiry is defined so the holder stops writing before any other node can acquire the lease, with margin exceeding the stated skew bound (Requirement 11.12).

#### Failover acceptance test matrix (nine scenarios, Requirement 11.16)

| # | Scenario | Precondition | Injected fault | Expected authority outcome | Expected data outcome |
|---|---|---|---|---|---|
| 1 | Partition with reachable old primary | Two-node topology, no witness | Network partition, old primary still up | Promotion refused (old primary reachable, not demoted) | No divergent writes accepted |
| 2 | Promotion while Devices keep old address | Promotion occurs | Devices retry against old primary | Old primary rejects writes (fenced) | Devices eventually redirect to new authority |
| 3 | Clock skew at stated bound | Lease-based topology | Clock drifts to the declared bound | Lease holder stops writing before expiry margin consumed | No two holders overlap |
| 4 | Rejoin with divergent writes | Node promoted while another was offline | Offline node rejoins with lower epoch | Rejoining node's writes quarantined | No silent merge; reconciliation required |
| 5 | Two nodes backing up to one repository | Shared Backup_Repository | Both nodes attempt a run | Only one writer lineage permitted | Second node's run rejected or queued |
| 6 | Restore onto a live system | Node live and serving | Restore attempted onto it | Treated as authority transition under promotion rules | No silent overwrite of live data |
| 7 | Non-fenceable Storage_Target | Target lacks epoch enforcement | Attempt to make it sole destination | Configuration rejected at design/Policy validation | Target only reachable via fencing gateway |
| 8 | Unreachable witness | 3-voter topology | Witness unreachable | Automatic promotion blocked (no quorum) | Manual intervention required |
| 9 | Device submits stale epoch | Device holds old epoch | Device attempts write | Write rejected by receiving node | No stale write accepted |

### Node and Device lifecycle

- Enrollment authenticates against the node trust model (Security section) before granting any read/write/decrypt scope.
- Decommission/drain is refused if it would reduce any asset's verified Replica count below its Protection_Tier minimum, unless a recorded exception exists (Property 8).
- Hardware replacement restores Replica count from verified sources and records the new node's Failure_Domain declaration (disk, host, power, site, administrative credential, provider account), with independence claims marked `declared` vs `verified` (Requirement 10.14, 29.5).

### Deletion, Tombstone, and purge design

```mermaid
flowchart LR
    REQ[Delete request] --> TRASH[Trash period]
    TRASH --> TOMB[Tombstone committed]
    TOMB --> REPLRM[Replica removal, only after Tombstone commit, never below tier minimum except explicit purge]
    TOMB --> BACKRET[Backup retains per tier retention]
    BACKRET --> PURGE{Governed purge command}
    PURGE -->|objects/keys not shared| CRYPTO[Crypto-erasure]
    PURGE -->|shared, cannot isolate| RETEXP[Retention-expiry fallback, disclosed to user]
```

Tombstone retention exceeds the supported Maximum_Offline_Period (configurable per Device class and per Storage_Node class) plus a documented safety margin (Requirement 27.3-27.4). A Device or Storage_Node that exceeds its offline period must reconcile against current Tombstones and authority state before submitting changes (Property 24); this prevents resurrection of deleted assets.

### Catalog replication design

- The Catalog is an Authority_Domain with its own Authority_Epoch (Requirement 28.1).
- Mechanism options evaluated: (a) streaming write-ahead-log shipping to a standby, (b) periodic consistent-snapshot transfer, (c) copying the live database file. Option (c) is explicitly disallowed as a correctness mechanism (Requirement 28.2) because it cannot guarantee a consistent catalog revision. Options (a) and (b) are retained as design candidates; the choice and its maximum-lag bound are deferred to ADR-023, informed by benchmarking (Requirement 17.3).
- A rejoin or restore leaving media without a Catalog entry quarantines the media without deleting it; a Catalog entry without matching media is marked missing and repair starts from a verified source (Property 20).
- Device-local Catalog entries for not-yet-ingested assets move into the Hub Catalog at ingest commit (X2); until then, the Device is authoritative for its own not-yet-ingested assets (Requirement 26.5, OQ-08).

---

## Backup Architecture

### Consistent cut and validation levels

A Recovery_Point is a **Consistent_Cut**: its catalog snapshot and media manifest refer to the same catalog revision, with every referenced object present in the Backup_Repository (Requirement 12.5, 12.10). Validation (entry to VALIDATED) requires three checks per the tier's policy:

1. Catalog-snapshot integrity and referential check against the manifest, performed in an isolated location.
2. End-to-end restore of a stratified sample of objects through the production restore path, each checked against its recorded checksum.
3. Confirmation that every referenced object has a verify-read result younger than the tier's maximum verification age (reused by content identity from earlier VALIDATED points to bound cost).

### Stratified sampling plan

Stated assumptions: independent corruption across objects, uniform random selection within each stratum. Detection probability and assumed corruption rate are tier parameters, not fixed constants. Strata: media type, object size, Storage_Target, storage volume/Failure_Domain, ingestion age, recent-change status. Deterministic checksum verification of all manifest objects and catalog-consistency checks run independently of, and in addition to, the end-to-end restore sample (Requirement 12.13).

**Illustrative-only formula:** `n = ln(1 - c) / ln(1 - p)`, giving ~299 objects at `c = 95%` confidence and `p = 1%` assumed corruption rate under the stated assumptions. This figure is explicitly non-binding; actual sample sizes are set per tier in Tech Design once corruption-rate evidence exists (Requirement 12.13, OQ-12).

### Emergency restore from COMMITTED

A COMMITTED-but-not-VALIDATED Recovery_Point may serve a best-effort emergency restore: labelled unvalidated, never reported as proven recoverable, never silently replacing the trusted VALIDATED source, and always recorded in the audit log (Property 15, Requirement 12.16, OQ-01).

### Retention, immutability, credential isolation

- Retention and versioning rules are tier-specific attributes (Requirement 12.7, 10.3).
- Credentials held by the Hub or any sync/replication component must not be able to delete data or shorten retention in a Backup_Repository; a retention change requires a separate administrative action (Requirement 12.3). A repository that cannot meet this isolation is labelled **not ransomware-resilient** in the health model (Requirement 12.4).
- The Interim_Backup required in Phase 02 is an independently recoverable copy that does not propagate deletions and meets the applicable minimum policy; an unversioned mirror is never described as ransomware-resistant or as a full backup (Requirement 12.24).

### 3-2-1-1-0 as a tier-specific target/minimum

| Element | Definition | Set per tier as |
|---|---|---|
| Copies | Total independent copies | Target value + minimum value |
| Media types | Distinct storage media/technology types | Target value + minimum value |
| Off-site copy | At least one copy outside the primary Failure_Domain | Target value + minimum value |
| Immutable or offline copy | At least one copy that cannot be altered/deleted by ordinary credentials | Target value + minimum value |
| Verification of errors ("0") | Verify-read cadence and tolerated undetected-error rate | Target value + minimum value |

Where a tier's minimum is below the full model, the reason and residual risk are recorded (Requirement 12.22). Numeric values are Assumptions pending the Capacity_Model and Reviewer approval (OQ-12) — this design fixes the *structure*, not the numbers.

### Vault encrypted backup and key-recovery validation

Vault media is backed up only through an explicitly configured encrypted backup policy: no plaintext Vault backup, no leakage into ordinary backup pipelines, independent protection of recovery keys (Requirement 15.6). A key-recovery validation procedure confirms the decryption material is recoverable before any Vault backup is claimed recoverable; if Vault backup is disabled or incomplete, that state is reported explicitly rather than implied (Requirement 15.7-15.8).

### 13 Disaster Recovery runbook outline

Each runbook (Appendix E scenarios) follows this outline, to be filled in `docs/07-backup-recovery/runbooks/`:

| Field | Content |
|---|---|
| Trigger | Observable event starting the runbook |
| Prerequisites | State/evidence required before starting (e.g., a VALIDATED Recovery_Point) |
| Ordered steps | Numbered, deterministic sequence |
| Validation steps | How success is confirmed before declaring recovery complete |
| Expected RPO | Labelled Assumption, tied to Capacity_Model inputs |
| Expected RTO | Labelled Assumption, tied to Capacity_Model inputs |
| Rollback | What happens if the runbook itself fails partway |

Scenarios: (1) primary disk failure, (2) primary PC failure, (3) secondary node failure, (4) backup repository failure, (5) ransomware infection, (6) accidental deletion, (7) database corruption, (8) complete site loss, (9) lost encryption keys, (10) cloud provider unavailable, (11) lost or stolen Device, (12) silent corruption, (13) NAS loss (Appendix E, AM-02, OQ-10 confirmed keep).

### RPO/RTO matrix structure

A matrix of 13 scenarios x each deployment topology, each cell holding a value or an explicit Assumption-with-confidence-level, to be populated in `docs/10-validation` once Capacity_Model inputs exist (Requirement 12.26, 17.10).

---

## Security, Privacy, and Key Management

### Node trust model (summary)

| Node class | May read | May write | May decrypt |
|---|---|---|---|
| Hub | Catalog, staged media | Catalog (as owning context, under epoch), staging area | Normal media only |
| Replica node | Replica bytes for verification | Its own Replica state | Normal media only |
| Backup node | Manifest, catalog snapshot | Recovery_Point data under isolated credentials | Normal media only (Vault requires separate key custody) |
| Passive Storage_Target | Nothing beyond stored bytes (no software) | N/A (receiver of writes only) | N/A (no decrypt capability by default) |
| Device | Its own local assets, current authority address/epoch | Its own not-yet-ingested assets | Its own local assets; Vault only if unlocked |

### Privacy_Class model

| Privacy_Class | Visibility | Encryption scope | Unlock policy | Replication behavior |
|---|---|---|---|---|
| Normal | Ordinary gallery/search/timeline/map/AI | At rest per node-class policy | N/A | Standard replication |
| Hidden | Excluded from ordinary surfaces, visible in a Hidden area | At rest per node-class policy | App-level access gate | Standard replication, excluded from unencrypted backup pipeline bleed-through |
| Vault | Excluded from all ordinary surfaces and the normal AI pipeline | Dedicated encryption, independent key custody | Explicit unlock (e.g., secondary credential) | Only via explicit encrypted backup policy; no plaintext backup |

Vault is a Privacy_Class layered on top of whatever Protection_Tier the asset also has (Requirement 15.4, OQ-03) — the two axes are independent and both apply.

### Key management

Key generation, storage, rotation, backup, recovery, and loss are defined before encrypted off-site backup becomes available in the roadmap (Phase 00 design, Phase 03 implementation per Requirement 19.5). Only vetted, standard cryptographic libraries and protocols are used; no custom cryptographic algorithm is defined (Requirement 15.10). The outcome for a user who loses all key material is stated explicitly in the key management document (expected: Vault and encrypted-backup data become unrecoverable; ordinary data is unaffected) — exact wording deferred to `docs/08-security/key-management.md`.

### Threat model scope

Covers assets (Originals, Catalog, keys, credentials), actors (legitimate user, malicious device holder, ransomware, compromised Hub, network attacker, insider with physical access to a node), trust boundaries (Device<->Hub, Hub<->Storage_Node, Node<->Target, local<->cloud), and residual risks after mitigation (Requirement 15.1).

---

## AI Architecture

- AI components **propose**; the Governance_Kernel **decides and enforces** (Requirement 1.2, ER-07). Every AI result carries full AI_Provenance: model identity, version, parameters, inputs, confidence, timestamp, source revision, processing node, review status (Requirement 14.3, extending the Glossary definition).
- The job scheduler assigns work to Devices or Hubs based on capability, power state, thermal state, and Policy (Requirement 14.2) — never based on which node is "convenient," to avoid draining a phone's battery under Policy violation.
- AI proposals flow through X13 to the Governance_Kernel; Property 11 governs acceptance/rejection.
- Disabling AI features must not change the non-AI test suite's results (Requirement 14.8) — this is a parity constraint on the Domain_Core, verified by running the same test suite with AI disabled.
- Face recognition and contact-linking: local-only processing by default, explicit opt-in required for any cloud transfer, defined consent/scope/revocation mechanism, and face data deletion on revocation (Requirement 14.7).

---

## Capacity Model Design

The Capacity_Model (Requirement 17) is a reproducible artifact — a spreadsheet or a standard-library-only script — not application code, satisfying Requirement 23.1's "documentation artifact" exception and resolving the 23.1-vs-17.6 tension noted in the original review (RF-28, now 17.6/23.1/23.4 in the approved requirements).

**Structure:**
- Inputs: Library_Scenarios (Small 10k photos/500 videos, Medium 50k/2k, Large 200k/10k, Very Large 1M/50k), average file sizes (Assumption), network throughput tiers (100 Mbps, 1 Gbps, 2.5 Gbps, 10 Gbps, typical Wi-Fi, typical WAN — all Assumptions pending measurement).
- Outputs: storage use (Originals, derived content, DB size, replication/backup/versioning overhead, usable-vs-raw capacity, repair-reserved capacity), transfer times, initial replication time, rebuild time after node loss, full restore time, scrub duration, AI processing time, Time_At_Risk after a node failure — each for every Library_Scenario, each with low/base/high estimates.
- Every input, formula, and assumption is recorded in the committed artifact so a Reviewer can recompute every result (Requirement 17.6).
- A sensitivity analysis varies key assumptions (corruption rate, network throughput, library growth rate) to show which inputs most affect RPO/RTO conclusions (Requirement 17.7).
- A benchmark plan separates estimated figures (pre-measurement) from measured figures (post-measurement), with a defined method per SLO (Requirement 17.8).
- If a calculated result contradicts a stated RPO/RTO, the topology or the RPO/RTO is revised and the change is recorded (Requirement 17.10).

---

## Technology Evaluation Framework

Preliminary recommendations below are **unverified until researched** in `docs/01-research`; confidence levels reflect that no benchmark or vendor documentation review has occurred yet.

| Decision area | Options | Preliminary recommendation | Confidence | Why |
|---|---|---|---|
| UI technology | Native, Flutter, hybrid | Flutter for cross-platform reach with native modules where platform APIs demand it | Low | Not yet benchmarked against platform API access needs (Requirement 5) |
| Shared core | Rust + FFI/UniFFI/flutter_rust_bridge | Rust core behind UniFFI | Low | Memory safety and single-core-logic goal fit the modular monolith; no prototype yet |
| Database | SQLite (FTS5, WAL), vector search, PostgreSQL | SQLite with FTS5/WAL for Device/Hub local store; PostgreSQL only if a Hub needs multi-client concurrent write at a scale SQLite cannot sustain | Low | Matches local-first principle; concurrency ceiling unverified |
| AI runtime | ONNX, Core ML, ML Kit, OpenCV, Tesseract | ONNX Runtime as the cross-platform baseline, with Core ML/ML Kit as platform-accelerated backends | Low | Portability goal; no on-device benchmark yet |
| Networking | TBD transport for sync/replication | Evaluate QUIC vs. TCP+TLS for resumable transfer | Low | Resumability and NAT traversal needs not yet validated |

Each Evaluation_Table in the Blueprint must define weighted criteria before scoring (Requirement 6.2), cite Research_Sources (6.4), and link its recommendation to the corresponding ADR (6.5), with revisit conditions recorded (6.6). This design only seeds the preliminary direction; it does not substitute for that research.

---

## Performance SLO Framework

Each SLO is defined with: metric, percentile, reference dataset (by Library_Scenario), hardware tier, and benchmark method (Requirement 17.8). Target SLO categories: ingest throughput, browse latency, search latency, sync latency, replication lag, restore throughput. No numeric target is fixed in this design; each is an Assumption pending benchmark evidence, recorded with a confidence level in `docs/10-validation`.

---

## Observability and Storage Health Model

Health status values are never reported without stated criteria behind them (Requirement 10.13). The health model tracks: Replica health (state-machine distribution), scrub status (last-run time, anomalies found), capacity (used/reserved/available), node availability (uptime, last-seen), and ransomware-resilience labelling per Backup_Repository (Requirement 12.4). A node must not advertise healthy storage capacity when its underlying storage health is unknown or critical (INV-026). Observability is read-only with respect to domain state (Layer 14 rule) — it never mutates Replica/Recovery_Point/Catalog state, only reports on it.

---

## ADR Plan

ADR-001 through ADR-025 map to the topics required by Requirement 18.2. Each ADR will contain problem, context, constraints, decision, rejected alternatives, trade-offs, consequences, status, confidence, revisit conditions, principles affected, and linked Invariants/requirements (Requirement 18.4).

| ADR | Topic | Primary requirement(s) | Seeded by this design |
|---|---|---|---|
| ADR-001 | UI technology | R6 | Preliminary Flutter direction |
| ADR-002 | Shared core technology | R6 | Preliminary Rust+UniFFI direction |
| ADR-003 | Local-first vs. cloud | R1, R8 | Optional-cloud gating rules |
| ADR-004 | Hub vs. peer-to-peer | R2, R7 | Hub-coordinated topology chosen in context diagram |
| ADR-005 | Modular monolith vs. microservices | R7 | This design's architectural-style decision; revisit condition stated |
| ADR-006 | Database choice | R6 | Preliminary SQLite/PostgreSQL direction |
| ADR-007 | Asset vs. Replica modeling | R9 | Domain model section |
| ADR-008 | Originals immutability mechanism | R9, R13 | Property 1, 17 |
| ADR-009 | AI provenance schema | R14 | AI_Provenance fields listed |
| ADR-010 | Vault and Privacy_Class design | R15 | Privacy_Class model table |
| ADR-011 | Backup vs. sync separation | R3, R12 | Subsystem separation, X1-X14 |
| ADR-012 | Sync protocol | R26 | Sync session state machine |
| ADR-013 | Hub deployment model | R2 | Context diagram |
| ADR-014 | AI runtime | R6, R14 | Preliminary ONNX direction |
| ADR-015 | Face/contact privacy | R14 | Consent/local-only rules |
| ADR-016 | Deduplication approach | R13 | Pairing outcomes |
| ADR-017 | Storage_Node model | R10 | Node/Target/Repository table |
| ADR-018 | Replication mode | R10 | Replication modes recommendation |
| ADR-019 | Placement policy / checksum algorithm | R10 | Integrity section |
| ADR-020 | Integrity and scrubbing | R10 | Replica state machine |
| ADR-021 | Backup retention | R12 | 3-2-1-1-0 target/minimum structure |
| ADR-022 | Failover and authority | R11 | Authority_Epoch model, test matrix |
| ADR-023 | Split-brain / catalog replication mechanism | R11, R28 | Catalog replication options |
| ADR-024 | Storage abstraction | R7, R10 | Layer 6 dependency inversion |
| ADR-025 | Disaster recovery / storage health | R12, R10 | Runbook outline, health model |

---

## Fitness Functions and Traceability Design

Each Invariant (INV-001..028, plus the merged candidate set below) requires an enforcement point and a Fitness_Function with a stated pass criterion (Requirement 16.3, 16.6, 16.8). The Traceability_Matrix (`docs/10-validation/traceability-matrix.md`) links requirement -> Invariant -> ADR -> Fitness_Function -> Roadmap_Phase, one row per requirement criterion.

### Invariant candidate merge (INV-029 to INV-034)

Per Reviewer decision 4, each candidate was checked for uniqueness, ownership, enforcement point, and negative test; duplicates were merged. This merge is recorded here in the same spirit as an Appendix F amendment, pending the Blueprint's own Appendix F update in Tech Design.

| Original candidate | Statement | Disposition | Rationale |
|---|---|---|---|
| INV-029 | Device must not delete local copy before valid Protection_Receipt | **Kept as INV-029** | Unique: governs Device-side action, no existing Invariant covers client-side deletion gating. Enforcement point: Device sync client. Negative test: Property 23. |
| INV-030 | Device/Node beyond Maximum_Offline_Period must reconcile before submitting changes | **Kept as INV-030** | Unique: governs stale-rejoin submission gating, distinct from INV-029's deletion gating even though both are "no premature action" rules — different trigger (offline duration vs. protection receipt) and different actor obligation. Enforcement point: sync reconciliation step. Negative test: Property 24. |
| INV-031 | Storage_Node must reject a write with a lower epoch than seen | **Merged into INV-021** | INV-021 ("Two nodes must not simultaneously hold conflicting authoritative write leases") already covers the authority-conflict family; INV-031 is the mechanical enforcement of that same guarantee at the write-receiver level. Recorded as an interpretation note on INV-021 rather than a new ID, to avoid two Invariants testing the same property (Property 28) from two IDs. |
| INV-032 | Media without a Catalog entry must be quarantined, never auto-deleted | **Merged into INV-014** | INV-014 ("Failure of one storage node must not cause deletion of verified replicas on other nodes") and INV-032 both express "the system does not delete data it cannot currently explain." Consolidated as an interpretation note on INV-014 covering both the node-failure case and the orphan-catalog case. Negative test: Property 20. |
| INV-033 | Vault media must never appear in plaintext in any backup | **Kept as INV-033** | Unique: INV-011 ("Vault media must never enter an unprotected normal AI pipeline") covers the AI-pipeline surface only; backup plaintext leakage is a distinct surface with its own enforcement point (backup-engine encryption gate) and negative test (Property 13 extended to the backup surface). |
| INV-034 | A Recovery_Point not VALIDATED must never be reported as validated or proven recoverable | **Kept as INV-034** | Unique: INV-024 ("A recovery point cannot be marked valid until restore validation succeeds") governs the state transition itself; INV-034 governs the *reporting* guarantee (never claim validated status externally), which is a separate failure mode (a correct internal state with an incorrect external claim). Negative test: Property 14/15. |

**Net result:** six candidates proposed, four retained as distinct (INV-029, INV-030, INV-033, INV-034), two merged into existing Invariants as interpretation notes (INV-031 -> INV-021, INV-032 -> INV-014). No identifier is reused; INV-031 and INV-032 are retired as separate IDs and must not be reassigned, consistent with Requirement 25.6's "do not reuse any identifier." This disposition is a design-time recommendation; Appendix F of the eventual Blueprint document records the final amendment once Tech Design confirms it.

---

## Roadmap Design

Phases 00-08, consistent with AM-04 (Phase 03 = Backup/Recovery/DR baseline, Phase 04 = Multi-Node Replication/Scrubbing/Repair/Failover).

| Phase | Objective | Key dependency | Exit criteria (summary) |
|---|---|---|---|
| 00 | Architecture, Governance, Security Foundations, Key-Management Design | None | Blueprint documents pass acceptance groups A-K |
| 01 | Local Media Foundation | Phase 00 | Local catalog, media discovery, import work on one device with no network |
| 02 | Device Synchronization, Controlled Ingestion, Protection_Receipt, Interim Independent Protection | Phase 01 | Interim_Backup exists for valuable ingested media; **no device-side cleanup ships before Protection_Receipt enforcement exists** |
| 03 | Versioned Backup, Recovery, DR Baseline | Phase 02 | Recovery_Point lifecycle implemented through VALIDATED; at least one DR runbook proven end-to-end |
| 04 | Multi-Node Replication, Integrity Scrubbing, Repair, Failover | Phase 03 | Replica state machine implemented; failover test matrix (9 scenarios) passes |
| 05 | Cross-platform Expansion | Phase 01-04 core stable | Additional platforms reach feature parity on core sync/backup |
| 06 | Media Organization | Phase 01 | Albums, tags, timeline, search, map, playback delivered |
| 07 | AI Intelligence | Phase 00 (governance), Phase 06 (media organization) | AI proposal pipeline live, provenance recorded, parity test passes with AI disabled |
| 08 | Vault UX and Advanced Security/Resilience | Phase 00 (key management design), Phase 03 (encryption groundwork) | Vault UI, advanced revocation, advanced split-brain hardening |

**Phase ordering rule:** no phase depends on a later phase, and no capability depends on a mechanism scheduled in a later phase (Requirement 19.4). Key-management *design* is in Phase 00; foundational key management and at-rest encryption are delivered before or within Phase 03, so Phase 04's multi-node replication and any off-site/encrypted backup have the key material they need; Vault's *user experience* and advanced security remain in Phase 08 (Requirement 19.5).

### MVP_A vs MVP_B comparison under the approved order

> **Superseded entry (AM-14):** the MVP_A phase dependency "00, 01, 02" in the table below is kept as originally written. Amendment AM-14 (Appendix F of `requirements.md`, [amendment-log](../../../docs/10-validation/amendment-log.md)) is authoritative: MVP_A is Phases 00 to 03, and Phases 00 to 02 are the internal cut A-MVP01.

| Dimension | MVP_A (Local Library + One Hub) | MVP_B (Local Library + Multi-Node Protection) |
|---|---|---|
| Phase dependencies | 00, 01, 02 | 00, 01, 02, 03, 04 |
| User value | Immediate: single-hub convenience | Higher: real multi-copy resilience |
| Risk if shipped alone | Medium — Interim_Backup mitigates single-Hub loss, but no multi-node redundancy yet | Lower long-term, higher short-term delivery risk (more phases before shipping) |
| Data-protection level | Interim_Backup only (independent, non-deletion-propagating copy) | Full tier-based replication + validated backup |
| Complexity | Lower | Higher (failover, epoch, scrubbing) |
| Cost | Lower (fewer nodes required) | Higher (multiple nodes/targets) |

**Ordering comparison:** "independent backup before advanced multi-node replication" (the approved order, Phase 03 before Phase 04) vs. the alternative "multi-node replication before backup." The approved order ships a verified, restorable, ransomware-resistant single backup path before taking on the higher coordination cost of multi-node consensus/epoch/fencing logic. The alternative order would let valuable media accumulate across multiple nodes without any validated restorable copy, so a coordination bug (e.g., a split-brain merge error) could corrupt all replicas simultaneously with no clean fallback. **Recommendation: the approved order (backup before advanced replication) is the safer incremental path.** Confidence: High — this follows directly from Requirement 19.7-19.8's binding exit criteria, not from new evidence.

### Phase 00 document production order (for the Blueprint)

1. `docs/00-product` (vision, principles, personas) — nothing else can be checked against principles until this exists.
2. `docs/01-research` (competitive, platform, technology, cloud research) — informs every later Evaluation_Table and ADR.
3. `docs/02-architecture` (context, 14 layers, domain model, deployment topologies) — this design's Architecture/Components/Data Models sections feed directly into these documents.
4. `docs/03-governance` (Governance_Kernel, Invariants, threat model) — depends on domain model existing.
5. `docs/04-media`, `docs/05-synchronization` (media discovery/management, sync design) — depend on domain model and governance.
6. `docs/06-storage` (storage, failover) — depends on governance (epoch/authority) and domain model.
7. `docs/07-backup-recovery` (backup, DR runbooks) — depends on storage and governance.
8. `docs/08-security` (node trust, keys, Vault) — depends on domain model and storage.
9. `docs/09-ai` — depends on governance (Commit_Gates) and domain model.
10. `docs/10-validation` (capacity, risk register, traceability, scenario catalog) — depends on everything above existing to cross-reference.
11. `docs/11-decisions` (ADRs) — written alongside 2-9 as decisions are made, finalized after 10.
12. `docs/12-roadmap` — depends on all of the above to state real dependencies.

---

## Documentation Index Design

Per AM-01 (approved) and Requirement 21.5, the Docs_Repository carries one index document (`docs/00-product/index.md` or `docs/README.md` — final location decided in Tech Design) listing every Blueprint document with path, purpose, status, owner role, and linked requirements. The table below is the seed content for that index, reflecting the AM-01 directory assignment and the DD-05 clarification above.

| Path | Purpose | Status | Owner role | Linked requirements |
|---|---|---|---|---|
| `docs/00-product/vision.md` | Product vision and principles | Planned | Author | R1 |
| `docs/01-research/products/*.md` | Per-product competitive research | Planned | Author | R4 |
| `docs/01-research/platform-matrix.md` | Platform capability matrix | Planned | Author | R5 |
| `docs/01-research/technology-evaluation.md` | Technology Evaluation_Tables | Planned | Author | R6 |
| `docs/01-research/cloud-storage.md` | Cloud provider research | Planned | Author | R4.5 |
| `docs/02-architecture/context.md` | System context diagram | Planned | Author | R7 |
| `docs/02-architecture/logical-layers.md` | 14-layer architecture, dependency table | Planned | Author | R7 |
| `docs/02-architecture/deployment-topologies.md` | Deployment topologies and RPO/RTO | Planned | Author | R8 |
| `docs/02-architecture/domain-model.md` | Domain glossary, bounded contexts, state machines | Planned | Author | R9 |
| `docs/02-architecture/engineering-rules.md` | ER-01..25 | Planned | Author | R22 |
| `docs/03-governance/governance-kernel.md` | Pipeline, Commit_Gates | Planned | Author | R16 |
| `docs/03-governance/invariants.yaml` + narrative | Invariant catalog and schema | Planned | Author | R16 |
| `docs/03-governance/threat-model.md` | Threat model | Planned | Author | R15.1 |
| `docs/04-media/discovery-and-management.md` | Media discovery, formats, pairing | Planned | Author | R13 |
| `docs/05-synchronization/device-sync.md` | Sync manifest, sessions, conflicts | Planned | Author | R26 |
| `docs/06-storage/storage-architecture.md` | Node/Target/Repository, topologies, replication | Planned | Author | R10 |
| `docs/06-storage/failover.md` | Authority, epoch, split-brain, test matrix | Planned | Author | R11 |
| `docs/06-storage/catalog-replication.md` | Catalog standby, orphan handling | Planned | Author | R28 |
| `docs/07-backup-recovery/backup-architecture.md` | Recovery_Point lifecycle, validation, sampling | Planned | Author | R12 |
| `docs/07-backup-recovery/runbooks/*.md` | 13 DR runbooks | Planned | Author | R12.25 |
| `docs/08-security/node-trust.md` | Node trust model | Planned | Author | R15.3 |
| `docs/08-security/key-management.md` | Key lifecycle | Planned | Author | R15.9 |
| `docs/08-security/privacy-classes.md` | Normal/Hidden/Vault design | Planned | Author | R15.4 |
| `docs/09-ai/ai-architecture.md` | AI domain, scheduler, provenance | Planned | Author | R14 |
| `docs/10-validation/capacity-performance-model.md` | Capacity_Model artifact | Planned | Author | R17 |
| `docs/10-validation/risk-register.md` | Risks and assumptions log | Planned | Author | R20 |
| `docs/10-validation/traceability-matrix.md` | Requirement-Invariant-ADR-Fitness-Phase links | Planned | Author | R16.7 |
| `docs/10-validation/scenario-catalog.md` | Named testable scenarios | Planned | Author | R31 |
| `docs/10-validation/recovery-test-plan.md` | Validation/drill test plan | Planned | Author | R17.11 |
| `docs/11-decisions/ADR-001..025.md` | Architecture Decision Records | Planned | Author | R18 |
| `docs/12-roadmap/phases-00-08.md` | Roadmap phases, MVP evaluation | Planned | Author | R19 |

### Cross-reference plan

Every document above links to: (a) the requirement(s) it satisfies, (b) this design document's relevant section, (c) any ADR it depends on. Relative links resolve within the Docs_Repository (Requirement 21.7). The index itself is validated by a manual glossary/link consistency check (Requirement 21.8, 24.3) rather than an automated linter, consistent with F-05 being deferred.

---

## Error Handling

Failure modes addressed at the architecture level, each with the design's mitigating structure:

| Failure mode | Where it can occur | Mitigating design element |
|---|---|---|
| Partial write / crash mid-commit | Governance_Kernel Execution/Commit stages | Atomic commit step; Verification must pass before Commit; no partial state visible to readers |
| Network partition during replication | Replication layer | Asynchronous replication with epoch-fenced convergence; Replica state machine never marks HEALTHY without verification |
| Two nodes claiming authority | Any multi-node topology | Authority_Epoch + fencing + manual-promotion attestation (Property 27, 28, 29) |
| Corrupted backup object discovered late | Backup validation | VERIFIED/VALIDATED gating prevents trusting an unverified Recovery_Point; INVALID state preserves the prior VALIDATED point |
| Device goes offline past its allowed period | Sync/reconciliation | Mandatory reconciliation against Tombstones and authority state before resubmission (Property 24) |
| Shared key/object purge request | Deletion/purge | Crypto-erasure validity check against sharing topology; retention-expiry fallback disclosed to user (Property 26) |
| AI result targets stale or user-confirmed data | Governance ingestion of AI proposals | Commit_Gate rejection rules (Property 11) |
| Cloud/passive target cannot enforce fencing | Authority/failover | Non-fenceable default; gateway-enforced fencing required before authoritative use (Property 30) |
| Orphaned media or catalog entries after rejoin/restore | Catalog replication | Quarantine-never-delete / mark-missing-and-repair (Property 20) |
| Capacity or validation deadline overrun | Backup validation | Alert raised; Recovery_Point remains COMMITTED or becomes INVALID, never silently promoted to VALIDATED |

In every case, the Governance_Kernel's audit stage records the failure (command identity, actor, decision, verification result, timestamp) so that no failure is silent (Requirement 16.9-16.10).

---

## Testing Strategy

### Why property-based testing applies here

Significant parts of this system are pure, input-varying domain logic: pairing-outcome determination, Provenance_Status assignment, Replica/Recovery_Point state transitions, Authority_Epoch comparison, compliance-state derivation, conflict-class resolution, and crypto-erasure validity checks. These are exactly the kind of deterministic, input-sensitive functions property-based testing targets well (round-trip, invariant-preservation, and metamorphic patterns), so the Correctness Properties above are written for implementation as property-based tests once Tech Design produces code.

Parts of the system that are **not** suited to PBT are called out explicitly so Tech Design does not force-fit them: cloud vendor behavior (conditional writes, durability) is integration-tested against the real or mocked provider with 1-3 representative cases, not 100+ iterations; UI rendering and layout use snapshot/visual-regression tests; one-time configuration (e.g., "CloudWatch-equivalent logging is enabled") uses a smoke test; infrastructure wiring is verified by integration test, not PBT.

### Dual testing approach

- **Unit tests**: specific examples (Live Photo pairing, RAW+JPEG pairing, a concrete Protection_Receipt issuance sequence, a concrete DR runbook dry run), edge cases (empty manifest, zero-byte Stored_Object, single-node topology), and integration points between modules (X1-X14 contracts).
- **Property tests**: the 30 properties above, each implemented as a single property-based test once Tech Design selects a language-appropriate PBT library (e.g., Hypothesis for Python, fast-check for TypeScript, proptest for Rust — the specific choice is an ADR, not fixed here). Minimum 100 iterations per property test. Each test is tagged:

  **Feature: personal-media-ecosystem, Property {number}: {property text}**

- **Integration tests**: vendor/cloud capability verification (conditional writes, durability claims), DR runbook execution against a test environment, failover test matrix scenarios 1-9.
- **Smoke tests**: one-time configuration checks (e.g., audit log append-only enforcement is active, encryption library version pinned).

### Negative and scenario tests

Every surface named in Requirement 15.5 (gallery, search, timeline, map, AI pipeline, unencrypted backup) gets one dedicated negative test proving Hidden/Vault exclusion (Property 13). The Recovery_Point lifecycle gets the three negative tests from Requirement 12.27, expressed as edge-case variants of Property 14. The Scenario_Catalog (Requirement 31) supplies the named, testable scenarios — including the nine failover scenarios and the pairing-outcome scenarios — that anchor both property tests (as generators' edge cases) and integration tests (as fixed examples).

### Documentation-phase verification (this phase only)

Because the current phase produces documentation only, "testing" at this phase means: (a) the acceptance groups A-K (Requirement 24.1) checked against this design and the eventual Blueprint documents, (b) the consistency check (terminology, RPO/RTO placeholders, Invariant references, ADR references, directory paths, Roadmap_Phase numbers) across all documents (Requirement 24.3), and (c) the Fitness_Functions defined in `docs/03-governance` evaluated by document review now, with automation deferred to the implementation phase (Requirement 16.6).
