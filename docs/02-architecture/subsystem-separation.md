# Subsystem Separation and Boundary Contracts

| Field | Value |
|---|---|
| Title | Subsystem Separation and Boundary Contracts |
| Status | Draft |
| Version | 0.1.1 |
| Last updated | 2026-11-30 |
| Linked requirements | [R3](../../.kiro/specs/personal-media-ecosystem/requirements.md) (3.1, 3.2, 3.3, 3.4, 3.5, 3.6, 3.7, 3.8) |

Terms are defined in the [glossary](./glossary.md).

## 1. Purpose

Device synchronization, storage replication, backup, disk redundancy and erasure coding each protect against a different class of failure. Treating any one of them as a substitute for another leaves a failure unprotected without anyone noticing. This document defines the five subsystems separately, states what each does and does not protect against, assigns every feature and component to one owner, and lists the only operations allowed to cross a subsystem boundary.

## 2. The five subsystems (Requirement 3.1)

### 2.1 Device_Synchronization

| Aspect | Definition |
|---|---|
| Purpose | Move new and changed media and metadata between a Device and a Hub, and give the Device proof that the Hub holds the data. |
| Data model | Sync session, checkpoint, manifest, stable operation ID, `Ingest_Receipt`. |
| Failure modes | Interrupted transfer, duplicate upload, Device clock or storage change mid-session, Hub unreachable, mismatched manifest. |
| Protection guarantee | After an `Ingest_Receipt`, the Hub has staged the item and the retry of the same operation ID is idempotent. Sync does not by itself guarantee durability or a second copy. |
| Boundary | Sync is a transport and staging mechanism. Removing an item on one Device and propagating the change is a sync action only when authorized by a Governance `DeleteCommand` (X9). |

The ingestion path from a Device to a Hub is defined by Requirement 26 (Requirement 3.8).

### 2.2 Storage_Replication

| Aspect | Definition |
|---|---|
| Purpose | Keep the configured number of verified Replicas of each Stored_Object on independent Storage_Nodes, and repair them when they degrade. |
| Data model | Replica records, placement policy, Replica state machine, scrub schedule, health facts. |
| Failure modes | Lost or unreachable Storage_Node, bit rot found by scrubbing, partial copy, placement on a shared failure domain. |
| Protection guarantee | Survives the loss of nodes up to the replication tier, and detects and repairs corruption from a verified source. Replicas follow the live state, so they also copy a mistaken delete or overwrite once it propagates. |
| Includes | Scrubbing, corruption detection, quarantine and verified-source repair (module `integrity-repair`). These are Replica-health functions and belong to this subsystem. |

### 2.3 Backup_Subsystem

| Aspect | Definition |
|---|---|
| Purpose | Keep independent, point-in-time Recovery_Points that allow restoring earlier states. |
| Data model | Recovery_Point records, Consistent_Cut, validation samples, restore plans, `Protection_Receipt` inputs. |
| Failure modes | Backup target unreachable, incomplete or unvalidated Recovery_Point, key loss for encrypted backups, restore that conflicts with current state. |
| Protection guarantee | Recovers from accidental deletion, logical corruption, ransomware or loss of every live Replica, back to the time of a validated Recovery_Point. Data written after the latest Recovery_Point is not covered. |
| Boundary | Backup never writes to live Replicas directly. A restore is reconciled by Governance (X11). |

### 2.4 Disk_Redundancy

| Aspect | Definition |
|---|---|
| Purpose | Keep a single Storage_Node available when one of its local disks fails (for example RAID or a mirrored pool). |
| Data model | Disk array or pool configuration and its health, local to one Storage_Node. Reported to the Blueprint as a capability of the Storage Abstraction layer; the Blueprint does not manage it. |
| Failure modes | More disk failures than the array tolerates, controller or enclosure failure, array rebuild failure. |
| Protection guarantee | Continuity through a limited number of disk failures within one node. |
| Boundary | **Disk_Redundancy is not a backup** (Requirement 3.3). It copies deletions, overwrites, corruption and ransomware immediately, and it shares the node's power, controller, software and site. A Replica on a redundant array still counts as one Replica. |

### 2.5 Erasure_Coding

| Aspect | Definition |
|---|---|
| Purpose | Spread data and parity fragments across disks or nodes so that data survives a fixed number of fragment losses at lower space overhead than full copies. |
| Data model | Fragment layout, parity scheme, fragment health. |
| Failure modes | Losing more fragments than the scheme tolerates, expensive rebuilds, added complexity during repair and scrubbing. |
| Protection guarantee | Survives the loss of up to the scheme's parity count of fragments. Like replication, it follows live state and does not recover deleted or logically corrupted data. |
| MVP status | **Excluded from the MVP** (Requirement 3.4). It may be added only through an ADR that documents the justification, the cost and the measured benefit. [ADR-019](../11-decisions/ADR-019.md#4-decision) records the exclusion: placement uses full Replicas only, and no measured benefit is available. |

## 3. Protection comparison (Requirement 3.2)

| Subsystem | Protects against | Does not protect against |
|---|---|---|
| Device_Synchronization | Interrupted or repeated transfers; Device-side loss after the Hub staged the item and a `Protection_Receipt` was issued (see X7). | Hub or Storage_Node loss; accidental deletion that sync propagates; corruption on the Hub; ransomware; site loss. A staged item without a `Protection_Receipt` is not protected. |
| Storage_Replication | Loss of one or more Storage_Nodes up to the tier; detected corruption of a single Replica; bit rot. | Accidental or malicious deletion and overwrite that propagate to all Replicas; logical corruption written to every Replica; ransomware with write access; correlated failure of all nodes (fire, theft, shared credential). |
| Backup_Subsystem | Deletion, overwrite, ransomware, logical corruption and loss of all live Replicas, back to the last validated Recovery_Point. | Changes made after the last Recovery_Point; a Recovery_Point that failed validation; loss of the keys for encrypted backups; failure of the backup target together with the live data when both are in the same failure domain. |
| Disk_Redundancy | Failure of a tolerated number of disks in one Storage_Node. | Deletion, overwrite, corruption, ransomware, node, controller, power or site loss; any logical error. Not a backup. |
| Erasure_Coding (post-MVP, excluded by [ADR-019](../11-decisions/ADR-019.md#4-decision)) | Loss of fragments up to the parity count, at lower space overhead than full copies. | Deletion, overwrite, logical corruption, ransomware; loss beyond the parity count; correlated loss of the fragment locations. Not a backup. |

Consequence: no single subsystem satisfies the Data_Preservation_Guarantee. Live-copy protection (Replication, Disk_Redundancy, Erasure_Coding) and history protection (Backup) are both required, and Sync reports a Device item as protected only on a `Protection_Receipt`.

## 4. Single-owner rule (Requirements 3.5, 3.6)

### 4.1 Feature ownership

Every Blueprint document that describes a feature names exactly one owning subsystem. The only exceptions are the operations in section 5, where each step has one named owner and ownership passes through a named event, command or receipt.

| Feature | Owning subsystem |
|---|---|
| Device manifest exchange, upload sessions, resume, `Ingest_Receipt` issuance | Device_Synchronization |
| Replica placement, Replica verification, scrub scheduling, corruption quarantine, verified-source repair | Storage_Replication |
| Recovery_Point creation, validation sampling, restore orchestration | Backup_Subsystem |
| Local disk array configuration and health | Disk_Redundancy |
| Fragment layout and parity (post-MVP) | Erasure_Coding |

Cross-cutting decisions (Commit_Gates, Authority_Epoch, deletion, Privacy_Class, AI proposals) are made by the Governance_Kernel, Security or AI layers. These are not among the five subsystems, and they reach the subsystems only through the section 5 contracts.

### 4.2 Component assignment

Each component carries the responsibilities of at most one of the five subsystems.

| Component (module) | Layer | Subsystem |
|---|---|---|
| `sync-engine` | 7 | Device_Synchronization |
| `replication-engine` | 8 | Storage_Replication |
| `integrity-repair` | 10 | Storage_Replication |
| `backup-engine` | 9 | Backup_Subsystem |
| Disk array configuration inside a `storage-abstraction` driver | 6 | Disk_Redundancy |
| Fragment layout driver (post-MVP, ADR required) | 6 | Erasure_Coding |
| `catalog-core`, `governance-kernel`, `ai-scheduler`, `security-kernel`, `health-observability` | 4, 5, 11, 12, 14 | None of the five. They interact with subsystems only through section 5 contracts. |

`integrity-repair` is a separate module at layer 10 and a separate peer in the contract table, but it owns Replica health only, so it carries Storage_Replication responsibilities and no other.

Layers 7 to 10 are peers and do not call each other's internals. Interaction goes only through the contracts below.

## 5. Boundary-contract table (Requirement 3.7)

These are the only permitted interactions between Synchronization, Replication, Backup and Recovery, and Integrity and Repair. Every operation that crosses a subsystem boundary appears here. No module outside this table may call another peer subsystem's internals directly.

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

### 5.1 Coverage of Requirement 3.7

| Operation required by Requirement 3.7 | Contract |
|---|---|
| Ingest offer and Ingest_Receipt | X1 |
| Ingest command | X2 |
| Protection assignment | X3 |
| Replica verified or degraded | X4 |
| Backup eligibility and Consistent_Cut request | X5 |
| Recovery_Point committed or validated | X6 |
| Protection_Receipt | X7 |
| Authority_Epoch on writes | X8 |
| Deletion and Tombstone propagation | X9 |
| Repair using a backup as source | X10 |
| Restore reconciliation | X11 |
| Access revocation | X12 |
| AI annotation proposal | X13 |
| Privacy_Class change | X14 |

### 5.2 Rules

1. A step in a contract has one owner. Ownership passes only when the named event, command or receipt is emitted and accepted.
2. Contracts are idempotent on a stable operation ID, so a retry does not repeat the effect.
3. A write command without a current Authority_Epoch token (X8) is rejected by the receiving subsystem.
4. A new cross-boundary operation requires a new row in this table before any document or component uses it.
