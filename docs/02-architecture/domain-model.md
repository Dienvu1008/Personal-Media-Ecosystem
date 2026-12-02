# Domain Model and Bounded Context Map

| Field | Value |
|---|---|
| Title | Domain Model and Bounded Context Map |
| Status | Draft |
| Version | 0.1.2 |
| Last updated | 2026-11-30 |
| Linked requirements | [R9](../../.kiro/specs/personal-media-ecosystem/requirements.md) (9.1, 9.2, 9.9, 9.10, 9.13, 9.14), [R28](../../.kiro/specs/personal-media-ecosystem/requirements.md) (28.7) |

This document defines the domain entities, the six bounded contexts (media, storage, sync, backup, security, AI), the ownership and write-authority rules, and the Read_Model register. Invariant identifiers (INV-nnn) refer to Appendix C of the requirements. Pairing rules (9.3 to 9.8) and state machines (9.11) are specified in other documents and are only referenced here.

The Governance_Kernel is a cross-cutting pipeline (command, policy, decision, execution, verification, commit, audit). It decides cross-aggregate state changes and is not one of the six contexts. It appears in the context map as the mediator that every cross-context write passes through.

## 1. Domain entities (Requirement 9.2)

The requirements do not prescribe one mapping. This document adopts the following mapping.

| Entity | Definition | Identity | Mutability |
|---|---|---|---|
| Media_Asset | The logical identity of one captured item, independent of any file. Carries the pairing outcome and the Privacy_Class. | `asset_id` | Mutable metadata; identity never changes. |
| Media_Revision | One content version of a Media_Asset. The first revision is the Original: preserved byte for byte as received and immutable after ingest. Each revision carries one Provenance_Status (`camera-original`, `edited-or-exported-source`, `unknown`). | `revision_id` | Immutable once committed. An edit made by the Ecosystem creates a new revision of the same asset. A file produced outside the Ecosystem is a new ingest and the Original of its own asset, related to an existing asset only by a pairing outcome ([domain-lifecycle.md](./domain-lifecycle.md) section 1.3). A metadata-only change is a Catalog record, not a revision. |
| Media_Component | A member file of one Media_Revision, with a role (still, motion, sidecar, raw, jpeg, video). A standalone video file has the role `video`; `motion` stays the role of the video part of a still-and-motion pair (Reviewer decision, 2026-12-02). | `component_id` within its revision | Immutable with its revision. |
| Stored_Object | Immutable bytes identified by content hash. | `content_hash` | Immutable. |
| Media_Source | Where a revision was discovered: device or path and the discovery event. Recorded for every Original. | `source_id` | Append-only. |
| Replica | One copy of a Stored_Object on one Storage_Node or Storage_Target, with a state and a last-verified time. | (`object_ref`, `node_or_target_ref`) | State changes through the Replica state machine only. |

Relationships:

```mermaid
classDiagram
    Media_Asset "1" --> "1..*" Media_Revision
    Media_Revision "1" --> "1..*" Media_Component
    Media_Component "*" --> "1" Stored_Object
    Stored_Object "1" --> "*" Replica
    Media_Revision "1" --> "1..*" Media_Source : discovered via
    Media_Asset "*" --> "*" Media_Asset : recorded relationship
```

Notes:

- A Media_Asset is not a file. Two Stored_Objects with equal hashes do not make two Media_Assets one (INV-012). A merge needs a recorded deterministic rule or a user confirmation.
- A Media_Component refers to a Stored_Object by hash. Several components may refer to one Stored_Object. Replicas belong to the Stored_Object, not to the asset.
- The recorded relationship between two Media_Assets (for example RAW and JPEG kept as two assets) is an association owned by the Media context. It does not merge their revisions or replicas.
- An uncertain pairing awaiting review never merges anything (9.6).

## 2. Bounded contexts and aggregates (Requirement 9.9, 9.10)

Each context below lists aggregates, aggregate roots, owned data, domain events and the Invariants each aggregate enforces. "Enforces" means the aggregate rejects the violating command or transition itself. Where an Invariant needs a Commit_Gate, the aggregate enforces its local part and the gate enforces the cross-aggregate part.

### 2.1 Media context (module `catalog-core`)

Purpose: the identity, history, privacy and protection assignment of media. Owns the Catalog.

| Aggregate | Root | Owned data | Invariants enforced |
|---|---|---|---|
| Media_Asset | Media_Asset | asset_id, pairing outcome, Privacy_Class, lifecycle state (Ingesting, Active, Trashed, Quarantined, Purged), asset relationships, user-confirmed metadata, assigned Protection_Tier | INV-012 (no merge on hash equality), INV-016 (committed asset has a Protection_Tier), INV-005 (Hidden and Vault excluded from ordinary gallery indexes, as an attribute the projections must honor), INV-003 (AI proposals do not override user-confirmed metadata) |
| Media_Revision | Media_Revision (inside the Media_Asset aggregate boundary for lifecycle; separately addressable by `revision_id`) | revision_id, is_original, Provenance_Status, creation time, Media_Source references, component list | INV-001 (indexing never modifies an Original), INV-009 (a stale AI result cannot overwrite a newer revision; the revision number is the staleness check) |
| Catalog_Entry_Set (catalog revision) | Catalog_Revision | consistent catalog revision used for replication and for the Recovery_Point catalog snapshot | INV-017 (consistent relationship between media objects and catalog metadata, with the Consistent_Cut) |

Domain events: `AssetIngested`, `RevisionCommitted`, `PairingProposed`, `PairingConfirmed`, `AssetTrashed`, `AssetRestored`, `AssetPurged`, `AssetQuarantined`, `PrivacyClassChanged`, `ProtectionTierAssigned`, `CatalogRevisionPublished`.

Relationships:

- Upstream of Storage (assigns tier and requests placement), Backup (defines eligibility and what the catalog snapshot contains) and AI (supplies assets and privacy class).
- Downstream of Sync (receives ingest commands through the ingest Commit_Gate), Security (authorization, Privacy_Class rules) and AI (annotation proposals, accepted only through the Governance_Kernel).

### 2.2 Storage context (modules `storage-abstraction`, `replication-engine`, `integrity-repair`)

Purpose: holding verified bytes in the right number of places.

| Aggregate | Root | Owned data | Invariants enforced |
|---|---|---|---|
| Stored_Object | Stored_Object | content_hash, size, location references | INV-008 (an incomplete transfer is never committed as a valid object or replica) |
| Replica | Replica | state (MISSING, PENDING, TRANSFERRING, VERIFYING, HEALTHY, STALE, SUSPECT, CORRUPTED, REPAIRING), last_verified_at, node or target reference | INV-006 (retry does not create a duplicate replica; Replica identity is object plus node), INV-008, INV-013 (not HEALTHY before verification), INV-018 (CORRUPTED replica is not a trusted source), INV-023 (repair from a verified source) |
| Storage_Node | Storage_Node | node identity, capability descriptor, advertised capacity, storage health, Authority_Epoch seen per Authority_Domain | INV-014 (one node failure does not delete verified replicas elsewhere), INV-019 (no write authority without an explicit authority transition), INV-021 (no two conflicting write leases), INV-022 (a stale primary cannot overwrite a newer promoted node), INV-026 (no healthy capacity advertised when health is unknown or critical). INV-031 (reject a lower Authority_Epoch) was proposed as a candidate and is merged into INV-021 as an interpretation note (AM-06). |

Domain events: `ReplicaPlaced`, `ReplicaVerified`, `ReplicaDegraded`, `ReplicaCorrupted`, `ReplicaRepaired`, `NodeHealthChanged`, `AuthorityTransitioned`, `OrphanMediaQuarantined`.

Relationships:

- Downstream of Media (tier and placement requests, deletions through Tombstones).
- Upstream of Backup (serves verified objects for backup reads) and of Sync (stores staged and committed objects).
- Customer-supplier with Backup for repair from a backup source (X10): Backup serves, Storage commits.

### 2.3 Sync context (module `sync-engine`)

Purpose: moving media from Devices to the Hub without losing, duplicating or prematurely deleting anything.

| Aggregate | Root | Owned data | Invariants enforced |
|---|---|---|---|
| Sync_Session | Sync_Session | session identity, per-device manifest, checkpoints, operation IDs, staged transfers | INV-006 (an idempotent operation ID makes retry safe), INV-008 (an incomplete transfer is not offered for commit), INV-030 (reconcile against current Tombstones before submitting, adopted by AM-08 for sessions) |
| Device_Sync_State | Device_Sync_State | last-seen Tombstone cursor, Maximum_Offline_Period tracking, Ingest_Receipt and Protection_Receipt records held for a Device | INV-029 (no local deletion before a valid Protection_Receipt, adopted by AM-08), INV-002 (the receipt is issued only after verified protection) |

Domain events: `SessionStarted`, `ManifestReceived`, `TransferStaged`, `IngestOffered`, `IngestReceiptIssued`, `ProtectionReceiptDelivered`, `TombstoneApplied`, `DeviceReconciliationRequired`.

Relationships:

- Downstream of Security (device identity and session authorization) and of Media (tombstones, receipts).
- Upstream of Media for ingest commands (X1, X2). Sync stages bytes and offers them. It never commits to the Catalog directly.
- Sync owns no authoritative media data. Its session state is operational and is lost without data loss.

### 2.4 Backup context (module `backup-engine`)

Purpose: independent, versioned recoverability whose retention does not depend on synchronization.

| Aggregate | Root | Owned data | Invariants enforced |
|---|---|---|---|
| Backup_Repository | Backup_Repository | repository identity, writer lineage, retention policy, snapshot list | INV-007 (versions survive sync deletion), INV-015 (replication does not propagate deletion into independent repositories), INV-020 (retention independent of sync), INV-027 (repository not deletable through sync permissions) |
| Recovery_Point | Recovery_Point | state (RUNNING, TRANSFERRED, VERIFIED, COMMITTED, VALIDATED, INVALID), manifest, Consistent_Cut reference, validation evidence | INV-002 (backed up only from VERIFIED, reported from COMMITTED), INV-017 (Consistent_Cut), INV-024 (valid means VALIDATED after restore validation), INV-028 (a damaged or incomplete snapshot never replaces a verified recovery point), INV-034 (non-VALIDATED never reported as validated, adopted by AM-08) |
| Backup_Run | Backup_Run | run identity, scope, progress, outcome | INV-002 (run completion alone never marks assets backed up) |

Domain events: `BackupRunStarted`, `RecoveryPointTransferred`, `RecoveryPointVerified`, `RecoveryPointCommitted` (X6), `RecoveryPointValidated` (X6), `RecoveryPointInvalidated`, `RestoreStarted`, `RestoreReconciled` (X11).

Relationships:

- Downstream of Media (eligibility and catalog snapshot, X5) and Storage (verified source objects).
- Upstream of Media for restore reconciliation (X11) and of Storage for repair from backup (X10).
- Also protects Protection_Tier reporting: INV-025 is enforced at the Governance_Kernel from Recovery_Point and Replica facts, not inside one backup aggregate.
- INV-033 (Vault media never in plaintext in any backup) was proposed as a candidate and is adopted by AM-08. Backup enforces it at write time by refusing unencrypted Vault content.

### 2.5 Security context (module `security-kernel`)

Purpose: who is allowed to do what, and which data may be seen by whom.

| Aggregate | Root | Owned data | Invariants enforced |
|---|---|---|---|
| Device_Identity | Device_Identity | device identity, credentials, enrollment and revocation state | INV-004 (unauthorized device has no access to protected Hub resources), INV-010 (revoked device cannot open new sessions) |
| Key_Hierarchy | Key_Hierarchy | key material references, wrapping keys, Vault keys, crypto-erasure state | INV-011 (Vault media never enters an unprotected AI pipeline, by withholding keys), INV-033 (no Vault plaintext in backups, adopted by AM-08) |
| Privacy_Policy | Privacy_Policy | Privacy_Class definitions and the rules per class | INV-005 (Hidden and Vault must not leak into ordinary indexes; Security defines the rule, Media and the Read_Models apply it) |

Domain events: `DeviceEnrolled`, `AccessRevoked` (X12), `KeyRotated`, `VaultUnlocked`, `PrivacyPolicyChanged`.

Relationships:

- Upstream of every other context (conformist relationship: the other contexts conform to Security's authorization and class rules).
- Downstream of nothing. It receives commands only from the user or an administrator through the Governance_Kernel.

### 2.6 AI context (module `ai-scheduler`)

Purpose: machine-derived metadata, always proposed and never silently applied.

| Aggregate | Root | Owned data | Invariants enforced |
|---|---|---|---|
| AI_Job | AI_Job | job identity, input revision reference, assignment, model and version, lifecycle state | INV-009 (a result for a stale revision is discarded), INV-011 (a job on Vault input is refused unless the pipeline is protected) |
| Annotation_Proposal | Annotation_Proposal | derived tags, embeddings reference, AI_Provenance, confidence | INV-003 (a proposal never overrides user-confirmed metadata; it goes to the Governance_Kernel, X13) |

Domain events: `AIJobScheduled`, `AIJobCompleted`, `AIJobDiscardedStale`, `AnnotationProposed` (X13).

Relationships:

- Downstream of Media (assets and revisions as input, X14 for privacy changes) and Security (Vault and key access).
- Upstream of Media only through the Governance_Kernel proposal path. It has no write path into the Catalog.

## 3. Context map

```mermaid
flowchart LR
    SEC[Security]
    SYN[Sync]
    MED[Media / Catalog]
    STO[Storage]
    BAK[Backup]
    AI[AI]
    GOV{{Governance_Kernel}}

    SEC -->|authorization, class rules| SYN
    SEC -->|authorization, keys| STO
    SEC -->|authorization, keys| BAK
    SEC -->|class rules, keys| AI
    SEC -->|class rules| MED
    SYN -->|X1 offer, X2 ingest command| GOV
    AI -->|X13 annotation proposal| GOV
    GOV -->|commit| MED
    MED -->|X3 protection assignment| STO
    MED -->|X5 backup eligibility| BAK
    STO -->|X4 replica events| GOV
    STO -->|verified objects| BAK
    BAK -->|X10 repair source| STO
    BAK -->|X6 recovery point events, X11 reconcile| GOV
    MED -->|X7 receipt, X9 tombstones| SYN
    MED -->|X14 privacy change| AI
```

Relationship summary (upstream to downstream):

| Upstream | Downstream | Pattern | Contract |
|---|---|---|---|
| Security | Sync, Storage, Backup, AI, Media | Conformist: downstream contexts accept Security's rules | X12, X8 |
| Sync | Media | Through the Governance_Kernel: Sync proposes, Media decides | X1, X2 |
| Media | Storage | Customer-supplier: Media assigns tier, Storage places and verifies | X3, X4 |
| Media | Backup | Customer-supplier: Media defines eligibility and the catalog snapshot | X5, X6 |
| Storage | Backup | Supplier of verified objects | X10 |
| Backup | Media | Restore reconciliation through Governance | X11 |
| Media | Sync | Receipts and Tombstones | X7, X9 |
| Media | AI | Input and privacy changes | X14 |
| AI | Media | Proposal only, through Governance | X13 |

Rule: contexts interact only through the X1 to X14 contracts and the Governance_Kernel. No context reads another context's internal types or writes its data.

## 4. Ownership versus write authority (Requirement 9.13)

**Ownership** answers: which bounded context defines the rules for a data item. Each item of authoritative data has exactly one owning context.

**Write authority** answers: which node may commit a change to that item right now. It is granted per Authority_Domain under an Authority_Epoch. Each Authority_Domain has exactly one write-authority rule. A node that does not hold the current epoch cannot commit, even though the owning context's rules still apply to the data.

The two are independent. Ownership does not move when a node is promoted. Only write authority moves, and only through an explicit authority transition (INV-019) that increments the epoch. A write carries the Authority_Epoch for its domain, and a Storage_Node rejects a write whose epoch is lower than the highest it has seen (INV-021, INV-022).

### 4.1 Authoritative data assignment

| Data item | Owning context | Authority_Domain | Write-authority rule |
|---|---|---|---|
| Catalog (assets, revisions, components, relationships, Privacy_Class, tier, Tombstones) | Media | Catalog | The single current Catalog authority node, identified by the Catalog Authority_Epoch. The standby receives consistent catalog revisions and has no write authority until promoted. |
| Stored_Object bytes and Replica records | Storage | Media objects (Replicas) | Each Storage_Node writes only its own local replicas under a placement decision from the Governance_Kernel. Replicas converge by scrub and repair. |
| Recovery_Point manifests, snapshots and retention | Backup | Backup_Repository writer lineage | One writer lineage per repository. A second writer is rejected. |
| Device identities, credentials, revocation list | Security | Security (identity) | The Hub holding the current Authority_Epoch for the identity store. Assumption: identity shares the Catalog authority node in single-Hub topologies. Confidence: medium. |
| Key hierarchy and Vault keys | Security | Security (keys) | The key custodian defined in the key-management document. Not replicated to Backup in plaintext. |
| AI_Provenance and Annotation_Proposals | AI | Catalog (accepted values) / AI job store (pending) | Pending proposals are written by the AI context on any assigned node. Accepted values are written to the Catalog only by the Catalog authority through the Governance_Kernel. |
| Sync_Session and Device_Sync_State | Sync | None (operational) | The node running the session. Loss of this state costs time, not data. |
| Audit log | Governance_Kernel | Catalog | Append-only, written by the Catalog authority. |

### 4.2 Reading the table

- Catalog data about a Replica (its state) is owned by Storage and written by the node that holds the replica. The Catalog holds a reference to it. This keeps one owner per fact.
- A standby Catalog is a replication target of the Catalog Authority_Domain. It is not a Read_Model, because a promoted standby becomes the authoritative writer.
- AI output in the Catalog belongs to the Media context once accepted. AI continues to own the proposal that produced it.

## 5. Read_Model register (Requirement 9.14, 28.7)

A Read_Model is a projection, cache, index, snapshot or dashboard. Every Read_Model in this register:

- names its source of truth,
- is not an authoritative writer, so no command is ever accepted through it,
- has a staleness limit,
- can be rebuilt from its source of truth by a defined procedure,
- cannot enforce a domain Invariant independently of its source of truth. A decision that depends on an Invariant (for example a delete, a purge, a Vault exposure, a protection claim) reads the source of truth, not the Read_Model.

Staleness limits below are design targets. They are Assumptions to be validated by the benchmark plan and have confidence **medium** unless stated otherwise.

The one-minute limit for the timeline, search index and map view is Assumption MA-05 ([media-discovery-and-management.md](../04-media/media-discovery-and-management.md#11-assumptions)), which is the document that carries it. An earlier 5-second value for the timeline had no Assumption id and is withdrawn. The other limits in this table have no Assumption id in the [assumptions log](../10-validation/assumptions-log.md) and are noted for task 21.12. The Device-side Read_Models also appear in [device-sync-and-ingestion.md](../05-synchronization/device-sync-and-ingestion.md) section 7, which defines their write authority and scope. The pending-edit buffer in that section is not a Read_Model, because it holds Device edits not yet acknowledged.

| Read_Model | Owning context | Source of truth | Rebuild procedure | Staleness limit | Invariant it must not enforce alone |
|---|---|---|---|---|---|
| Gallery and timeline index | Media | Catalog (assets, revisions, Privacy_Class, capture times, visibility states) | Drop and re-project from the Catalog at a consistent catalog revision. Skips Hidden and Vault per Privacy_Class. | 60 seconds after a Catalog commit (MA-05) | INV-005 (Privacy_Class is checked against the Catalog at query time for any non-ordinary access) |
| Search index | Media | Catalog and accepted annotations | Re-index from the Catalog. Never reads the Original bytes to modify them. | 60 seconds (MA-05) |
| Map view | Media | Catalog location fields | Re-run the location query over the Catalog. Assets without a location are absent and are not placed at a guessed position. | 60 seconds (MA-05) | INV-005 (same exclusions as the timeline) | INV-005, INV-001 |
| Thumbnail and preview cache | Media | Originals in Storage (Stored_Objects) | Regenerate from the Original. Cache entries are discarded when the revision changes. | Unbounded in time. Valid only for the same content hash, so it is never stale for a given hash. | INV-001 |
| Embedding and similarity index | AI | Accepted annotations and Original bytes of non-Vault assets | Rebuild by re-running AI jobs on current revisions. Vault assets are excluded. | 24 hours | INV-011, INV-003 |
| Protection status view (per-asset protection state) | Media | Replica records (Storage) and Recovery_Point states (Backup) | Recompute from Replica states and Recovery_Point states. | 60 seconds. A claim of "fully protected" is re-derived from sources before it is shown as a guarantee. | INV-002, INV-013, INV-025, INV-034 |
| Health and Time_At_Risk dashboard | Observability | Replica states, Node health, Recovery_Point states, Protection_Tier targets | Recompute from the facts. | 60 seconds | INV-026, INV-025 |
| Device manifest cache | Sync | Catalog and Tombstone set | Rebuild from the Catalog and the current Tombstone set at the start of each session. | One session. Beyond Maximum_Offline_Period the cache is discarded and a full reconcile runs. | INV-030 (adopted, AM-08), INV-029 (adopted, AM-08) |
| Device catalog projection | Sync | Catalog (read-only subset limited to the Device's Privacy_Class scope, held by the Hub) | Re-fetch the subset from the Hub Catalog at the next session. The Device never edits it. Edits go as operations with stable identifiers. | One session. Beyond Maximum_Offline_Period it is discarded and a full reconcile runs, as for the Device manifest cache. | INV-005, INV-030 |
| Device search-index slice | Sync | The Device catalog projection | Rebuild from the Device catalog projection. Excludes Hidden and Vault media unless the Device is authorized (INV-005). | Same as the Device catalog projection. A rebuild follows each projection refresh. | INV-005 |
| Device thumbnail and preview cache | Sync | Hub or local Original (Stored_Objects) | Regenerate from the Original or the Hub. Never counted as a copy of the asset. | Valid only for the same content hash, as for the Media thumbnail cache. | INV-001 |
| Backup snapshot index | Backup | Recovery_Point manifests in the Backup_Repository | Re-scan repository manifests. | 1 hour or at the next backup run, whichever is earlier | INV-024, INV-028 |
| Restore preview (what a restore would contain) | Backup | Recovery_Point manifest and catalog snapshot | Recompute from the selected Recovery_Point. | Valid for the selected Recovery_Point only | INV-017 |
| Audit query index | Governance_Kernel | Audit log | Rebuild by replaying the audit log. | 60 seconds | None (read only) |

Notes:

- Staleness is measured from the time the source of truth changes to the time the Read_Model reflects it. A Read_Model whose staleness exceeds its limit is shown as stale and not relied on. It is not silently served as current.
- If a Read_Model and its source of truth disagree, the source of truth wins and the Read_Model is rebuilt.
- A Catalog standby copy and Recovery_Point manifests are not Read_Models. They are authoritative data in a different Authority_Domain.

## 6. Invariant coverage by aggregate

Every Invariant of Appendix C that names a domain aggregate is listed once above. INV-025 and the cross-context parts of INV-002, INV-016 and INV-017 are enforced at the Governance_Kernel Commit_Gates, which read facts from the aggregates listed here. INV-029 to INV-034 were proposed as candidates at design time. INV-029, INV-030, INV-033 and INV-034 are adopted by AM-08. INV-031 is merged into INV-021 (AM-06) and INV-032 is merged into INV-014 (AM-07). Where a candidate was merged into another Invariant, this document uses the surviving identifier.

## 7. Open points

- Whether Media_Revision is a separate aggregate or part of Media_Asset in the implementation is a design choice. This document keeps lifecycle in the Media_Asset aggregate and addresses revisions by `revision_id`.
- Staleness limits in section 5 are unverified Assumptions pending the benchmark plan.
