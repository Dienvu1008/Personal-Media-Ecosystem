# Traceability_Matrix

| Field | Value |
|---|---|
| Title | Traceability_Matrix |
| Status | Draft |
| Version | 0.1.3 |
| Last updated | 2026-11-30 |
| Linked requirements | [R16](../../.kiro/specs/personal-media-ecosystem/requirements.md) (16.7, 16.8) |

## 1. Purpose and how to read it

This matrix links every numbered acceptance criterion of Requirements 1 to 31 to the Invariants, ADRs, Fitness_Functions and Roadmap_Phases that apply to it, and to the Blueprint documents that satisfy it (Requirement 16.7). One row exists for each criterion. A criterion with no Invariant, ADR or Fitness_Function says `n/a`, and the reason is stated once for each requirement in section 4. A criterion that no document satisfies is marked **GAP** and listed in section 3 (Requirement 16.8 asks for a complete chain, so a missing link is reported and not hidden).

Sources, in order of authority:

| Column | Derived from |
|---|---|
| Invariants | `related_requirements` of each entry in [invariants.yaml](../03-governance/invariants.yaml). Retired entries (INV-031, INV-032) are not listed. Their rules are carried by INV-021 and INV-014. |
| Fitness_Functions | The `fitness_function` of each listed Invariant, as defined in [fitness-functions.md](../03-governance/fitness-functions.md). A Fitness_Function exists only for an Invariant (rule 1 of that document), so a criterion without an Invariant has no Fitness_Function. |
| ADRs | The `Linked requirements` header row of each ADR in the [ADR index](../11-decisions/README.md), plus the `related_adrs` of each listed Invariant. For Requirement 18 every ADR is in scope, so the cell says so. |
| Roadmap_Phases | The first phase that enforces the listed Invariants (roadmap section 7), plus the phases whose scope rows in the [roadmap](../12-roadmap/roadmap.md) deliver the capability. `00` means the criterion is met by the Blueprint documents alone. A list such as `01,04` means the capability is delivered or verified in each listed phase. Phase placement for criteria that the roadmap does not cite by number is the Author's reading of the roadmap scope rows (see 3.3). |
| Satisfying documents | The `Linked requirements` header row of each Blueprint document (the document says it addresses the criterion). `(ref)` marks a criterion that no header lists and that a document mentions in its body only. The thirteen runbooks are shown as one entry. |

Rows are written from the documents as they stand. Re-run the checks of section 3 whenever an Invariant, ADR, roadmap phase or document header changes.

## 2. Matrix

Phase legend: 00 Architecture and Governance, 01 Local Media Foundation, 02 Device Sync and Controlled Ingestion, 03 Versioned Backup and Recovery, 04 Multi-Node Replication and Failover, 05 Cross-platform, 06 Media Organization, 07 AI Intelligence, 08 Vault UX and Advanced Security.

### R1 Product Vision and Principles

_Requirement-level ADRs: [ADR-003](../11-decisions/ADR-003.md)._

| Criterion | Summary | Invariants | ADRs | Fitness_Functions | Phases | Satisfying documents |
|---|---|---|---|---|---|---|
| 1.1 | include a product vision document in docs/00-product that defines the Universal Photo and ... | n/a | n/a | n/a | 00 | [vision](../00-product/vision.md) |
| 1.2 | state each of these principles with a one-paragraph rationale: local-first, privacy-by-design, ... | n/a | [ADR-003](../11-decisions/ADR-003.md) | n/a | 00 | [vision](../00-product/vision.md) |
| 1.3 | list non-goals for the current phase, including that no application code is written. | n/a | n/a | n/a | 00 | [vision](../00-product/vision.md) |
| 1.4 | identify target user personas and the platforms Android, iOS, Windows, macOS, Linux and NAS. | n/a | n/a | n/a | 00 | [vision](../00-product/vision.md) |
| 1.5 | WHEN a later Blueprint document proposes a design that conflicts with a stated principle, THE ... | n/a | [ADR-003](../11-decisions/ADR-003.md) | n/a | 00 | [vision](../00-product/vision.md) |

n/a reasons: Invariants and Fitness_Functions `n/a`: no Invariant applies: documentation, research or planning deliverable, with no runtime state change to protect. ADRs `n/a`: no ADR records a decision specific to this criterion, and the requirement-level ADRs above (if any) cover the topic as a whole.

### R2 Operating Models and Role Assignment

_Requirement-level ADRs: [ADR-004](../11-decisions/ADR-004.md), [ADR-013](../11-decisions/ADR-013.md)._

| Criterion | Summary | Invariants | ADRs | Fitness_Functions | Phases | Satisfying documents |
|---|---|---|---|---|---|---|
| 2.1 | define Mode A Standalone Device, Mode B Primary Media Hub, Mode C Multi-Node Storage and Mode ... | n/a | [ADR-004](../11-decisions/ADR-004.md), [ADR-013](../11-decisions/ADR-013.md) | n/a | 01,02,04 | [operating-modes](../02-architecture/operating-modes.md) |
| 2.2 | define every role and capability as the result of Policy and configuration, and SHALL list ... | n/a | [ADR-004](../11-decisions/ADR-004.md), [ADR-013](../11-decisions/ADR-013.md) | n/a | 02,04 | [operating-modes](../02-architecture/operating-modes.md) |
| 2.3 | state that a NAS has no inherent authority and receives authority only through Policy. | n/a | [ADR-004](../11-decisions/ADR-004.md), [ADR-013](../11-decisions/ADR-013.md) | n/a | 04 | [operating-modes](../02-architecture/operating-modes.md) |
| 2.4 | define the permitted transitions between Operating_Modes and the Data_Preservation_Guarantee ... | n/a | n/a | n/a | 02,04 | [operating-modes](../02-architecture/operating-modes.md) |
| 2.5 | IF a Policy assigns write authority for the same Authority_Domain to more than one node, THEN ... | INV-019 | [ADR-004](../11-decisions/ADR-004.md), [ADR-013](../11-decisions/ADR-013.md), [ADR-022](../11-decisions/ADR-022.md) | FF-019 | 04 | [operating-modes](../02-architecture/operating-modes.md) |

n/a reasons: Invariants and Fitness_Functions `n/a`: no Invariant statement covers this criterion: it defines structure, scope or procedure, and the protective rules sit on neighbouring criteria of the same requirement. ADRs `n/a`: no ADR records a decision specific to this criterion, and the requirement-level ADRs above (if any) cover the topic as a whole.

### R3 Subsystem Separation

_Requirement-level Invariants: INV-007 (FF-007); Requirement-level ADRs: [ADR-011](../11-decisions/ADR-011.md)._

| Criterion | Summary | Invariants | ADRs | Fitness_Functions | Phases | Satisfying documents |
|---|---|---|---|---|---|---|
| 3.1 | define Device_Synchronization, Storage_Replication, Backup_Subsystem, Disk_Redundancy and ... | n/a | n/a | n/a | 00 | [subsystem-separation](../02-architecture/subsystem-separation.md) |
| 3.2 | include a comparison table that states, for each of the five subsystems, which failures the ... | n/a | n/a | n/a | 00 | [subsystem-separation](../02-architecture/subsystem-separation.md) |
| 3.3 | state that Disk_Redundancy is not a backup. | n/a | n/a | n/a | 00 | [storage-protection-comparison](../01-research/storage-protection-comparison.md); [subsystem-separation](../02-architecture/subsystem-separation.md) |
| 3.4 | exclude Erasure_Coding from the MVP unless an ADR documents the justification, the cost and ... | n/a | [ADR-019](../11-decisions/ADR-019.md) | n/a | 00 | [storage-protection-comparison](../01-research/storage-protection-comparison.md); [subsystem-separation](../02-architecture/subsystem-separation.md) |
| 3.5 | WHEN a Blueprint document describes a feature, THE document SHALL name the single subsystem ... | n/a | [ADR-011](../11-decisions/ADR-011.md) | n/a | 00 | [subsystem-separation](../02-architecture/subsystem-separation.md) |
| 3.6 | assign to each component the responsibilities of at most one of the five subsystems. | n/a | n/a | n/a | 00 | [subsystem-separation](../02-architecture/subsystem-separation.md) |
| 3.7 | include a boundary-contract table that lists every operation crossing subsystem boundaries ... | n/a | [ADR-011](../11-decisions/ADR-011.md) | n/a | 02,03,04 | [subsystem-separation](../02-architecture/subsystem-separation.md) |
| 3.8 | define the ingestion path from a Device to a Hub as specified in Requirement 26. | n/a | n/a | n/a | 02 | [subsystem-separation](../02-architecture/subsystem-separation.md) |

n/a reasons: Invariants and Fitness_Functions `n/a`: no Invariant statement covers this criterion: it defines structure, scope or procedure, and the protective rules sit on neighbouring criteria of the same requirement. ADRs `n/a`: no ADR records a decision specific to this criterion, and the requirement-level ADRs above (if any) cover the topic as a whole.

### R4 Competitive and Technology Research

| Criterion | Summary | Invariants | ADRs | Fitness_Functions | Phases | Satisfying documents |
|---|---|---|---|---|---|---|
| 4.1 | include a research document in docs/01-research for each of these products: Google Photos, ... | n/a | n/a | n/a | 00 | [apple-photos](../01-research/apple-photos.md); [btrfs](../01-research/btrfs.md); [ceph](../01-research/ceph.md); [digikam](../01-research/digikam.md); [google-photos](../01-research/google-photos.md); [immich](../01-research/immich.md); [librephotos](../01-research/librephotos.md); [minio](../01-research/minio.md); [nextcloud-photos](../01-research/nextcloud-photos.md); [openmediavault](../01-research/openmediavault.md); [photoprism](../01-research/photoprism.md); [syncthing](../01-research/syncthing.md); [truenas](../01-research/truenas.md); [unraid](../01-research/unraid.md); [zfs](../01-research/zfs.md) |
| 4.2 | EACH product research document SHALL cover architecture, data model, storage, replication, ... | n/a | n/a | n/a | 00 | [apple-photos](../01-research/apple-photos.md); [btrfs](../01-research/btrfs.md); [ceph](../01-research/ceph.md); [digikam](../01-research/digikam.md); [google-photos](../01-research/google-photos.md); [immich](../01-research/immich.md); [librephotos](../01-research/librephotos.md); [minio](../01-research/minio.md); [nextcloud-photos](../01-research/nextcloud-photos.md); [openmediavault](../01-research/openmediavault.md); [photoprism](../01-research/photoprism.md); [syncthing](../01-research/syncthing.md); [truenas](../01-research/truenas.md); [unraid](../01-research/unraid.md); [zfs](../01-research/zfs.md) |
| 4.3 | include a research document on at least two existing backup or snapshot systems selected and ... | n/a | n/a | n/a | 00 | [backup-snapshot-systems](../01-research/backup-snapshot-systems.md) |
| 4.4 | include a storage-protection comparison that covers RAID 1, RAID 5, RAID 6 and RAID 10, ZFS, ... | n/a | n/a | n/a | 00 | [storage-protection-comparison](../01-research/storage-protection-comparison.md) |
| 4.5 | include a cloud storage research document covering S3, GCS and Azure Blob, including ... | n/a | n/a | n/a | 00 | [cloud-storage](../01-research/cloud-storage.md) |
| 4.6 | record each Research_Source with its URL and access date. | n/a | n/a | n/a | 00 | [platform-capability-matrix](../01-research/platform-capability-matrix.md); [research-conventions](../01-research/research-conventions.md); [storage-protection-comparison](../01-research/storage-protection-comparison.md); [technology-evaluation](../01-research/technology-evaluation.md) |
| 4.7 | label every research claim as exactly one of Documented, Observed, Inferred or Unverified, and ... | n/a | n/a | n/a | 00 | [apple-photos](../01-research/apple-photos.md); [backup-snapshot-systems](../01-research/backup-snapshot-systems.md); [btrfs](../01-research/btrfs.md); [ceph](../01-research/ceph.md); [digikam](../01-research/digikam.md); [google-photos](../01-research/google-photos.md); [immich](../01-research/immich.md); [librephotos](../01-research/librephotos.md); [minio](../01-research/minio.md); [nextcloud-photos](../01-research/nextcloud-photos.md); [openmediavault](../01-research/openmediavault.md); [photoprism](../01-research/photoprism.md); [platform-capability-matrix](../01-research/platform-capability-matrix.md); [research-conventions](../01-research/research-conventions.md); [storage-protection-comparison](../01-research/storage-protection-comparison.md); [syncthing](../01-research/syncthing.md); [technology-evaluation](../01-research/technology-evaluation.md); [truenas](../01-research/truenas.md); [unraid](../01-research/unraid.md); [zfs](../01-research/zfs.md); [unverified-claims-index](../10-validation/unverified-claims-index.md) |
| 4.8 | NOT: assert the internal architecture of a closed-source product as fact, and SHALL record ... | n/a | n/a | n/a | 00 | [apple-photos](../01-research/apple-photos.md); [cloud-storage](../01-research/cloud-storage.md); [google-photos](../01-research/google-photos.md); [research-conventions](../01-research/research-conventions.md); [storage-protection-comparison](../01-research/storage-protection-comparison.md); [unraid](../01-research/unraid.md); [unverified-claims-index](../10-validation/unverified-claims-index.md) |
| 4.9 | end each product entry with lessons that the Ecosystem adopts, lessons that the Ecosystem ... | n/a | n/a | n/a | 00 | [apple-photos](../01-research/apple-photos.md); [backup-snapshot-systems](../01-research/backup-snapshot-systems.md); [btrfs](../01-research/btrfs.md); [ceph](../01-research/ceph.md); [digikam](../01-research/digikam.md); [google-photos](../01-research/google-photos.md); [immich](../01-research/immich.md); [librephotos](../01-research/librephotos.md); [minio](../01-research/minio.md); [nextcloud-photos](../01-research/nextcloud-photos.md); [openmediavault](../01-research/openmediavault.md); [photoprism](../01-research/photoprism.md); [syncthing](../01-research/syncthing.md); [truenas](../01-research/truenas.md); [unraid](../01-research/unraid.md); [zfs](../01-research/zfs.md) |
| 4.10 | IF a Research_Source is unavailable at access time, THEN THE Author SHALL record the failure ... | n/a | n/a | n/a | 00 | [librephotos](../01-research/librephotos.md); [platform-capability-matrix](../01-research/platform-capability-matrix.md); [research-conventions](../01-research/research-conventions.md); [truenas](../01-research/truenas.md); [unraid](../01-research/unraid.md); [zfs](../01-research/zfs.md) |

n/a reasons: Invariants and Fitness_Functions `n/a`: no Invariant applies: documentation, research or planning deliverable, with no runtime state change to protect. ADRs `n/a`: no ADR records a decision specific to this criterion.

### R5 Platform Capability Matrix

_Requirement-level ADRs: [ADR-001](../11-decisions/ADR-001.md)._

| Criterion | Summary | Invariants | ADRs | Fitness_Functions | Phases | Satisfying documents |
|---|---|---|---|---|---|---|
| 5.1 | include a platform capability matrix in docs/01-research covering Android, iOS, Windows, ... | n/a | n/a | n/a | 00,05 | [platform-capability-matrix](../01-research/platform-capability-matrix.md) |
| 5.2 | cover media access, background execution, file-system access, networking, storage-permission ... | n/a | n/a | n/a | 00,05 | [platform-capability-matrix](../01-research/platform-capability-matrix.md) |
| 5.3 | cover Android MediaStore, Storage Access Framework and WorkManager, and iOS PhotoKit and ... | n/a | n/a | n/a | 00,05 | [platform-capability-matrix](../01-research/platform-capability-matrix.md) |
| 5.4 | assign each cell a status of supported, partially supported, unsupported or unverified, with a ... | n/a | n/a | n/a | 00,05 | [platform-capability-matrix](../01-research/platform-capability-matrix.md) |
| 5.5 | WHEN a planned capability is partially supported or unsupported on a platform, THE Blueprint ... | n/a | n/a | n/a | 00,05 | [platform-capability-matrix](../01-research/platform-capability-matrix.md) |

n/a reasons: Invariants and Fitness_Functions `n/a`: no Invariant applies: documentation, research or planning deliverable, with no runtime state change to protect. ADRs `n/a`: no ADR records a decision specific to this criterion, and the requirement-level ADRs above (if any) cover the topic as a whole.

### R6 Technology Evaluation

_Requirement-level ADRs: [ADR-001](../11-decisions/ADR-001.md), [ADR-002](../11-decisions/ADR-002.md), [ADR-006](../11-decisions/ADR-006.md), [ADR-014](../11-decisions/ADR-014.md)._

| Criterion | Summary | Invariants | ADRs | Fitness_Functions | Phases | Satisfying documents |
|---|---|---|---|---|---|---|
| 6.1 | include Evaluation_Tables in docs/01-research for UI technology (native, Flutter, hybrid), ... | n/a | [ADR-014](../11-decisions/ADR-014.md) | n/a | 00,01 | [technology-evaluation](../01-research/technology-evaluation.md) |
| 6.2 | define the evaluation criteria and their weights in each Evaluation_Table before scoring the ... | n/a | [ADR-014](../11-decisions/ADR-014.md) | n/a | 00,01 | [technology-evaluation](../01-research/technology-evaluation.md) |
| 6.3 | EACH Evaluation_Table SHALL contain a recommendation and a confidence level of low, medium or ... | n/a | [ADR-001](../11-decisions/ADR-001.md), [ADR-002](../11-decisions/ADR-002.md), [ADR-006](../11-decisions/ADR-006.md), [ADR-014](../11-decisions/ADR-014.md) | n/a | 00,01 | [technology-evaluation](../01-research/technology-evaluation.md) |
| 6.4 | EACH Evaluation_Table SHALL cite Research_Sources for every scored claim. | n/a | n/a | n/a | 00,01 | [technology-evaluation](../01-research/technology-evaluation.md) |
| 6.5 | WHEN an Evaluation_Table recommendation selects a technology, THE Blueprint SHALL link the ... | n/a | [ADR-001](../11-decisions/ADR-001.md), [ADR-002](../11-decisions/ADR-002.md), [ADR-006](../11-decisions/ADR-006.md) | n/a | 00,01 | [technology-evaluation](../01-research/technology-evaluation.md) |
| 6.6 | record the conditions under which each recommendation should be revisited. | n/a | [ADR-001](../11-decisions/ADR-001.md), [ADR-002](../11-decisions/ADR-002.md), [ADR-006](../11-decisions/ADR-006.md) | n/a | 00 | [technology-evaluation](../01-research/technology-evaluation.md) |

n/a reasons: Invariants and Fitness_Functions `n/a`: no Invariant applies: documentation, research or planning deliverable, with no runtime state change to protect. ADRs `n/a`: no ADR records a decision specific to this criterion, and the requirement-level ADRs above (if any) cover the topic as a whole.

### R7 System Context and Logical Architecture

_Requirement-level ADRs: [ADR-002](../11-decisions/ADR-002.md), [ADR-004](../11-decisions/ADR-004.md), [ADR-005](../11-decisions/ADR-005.md), [ADR-024](../11-decisions/ADR-024.md)._

| Criterion | Summary | Invariants | ADRs | Fitness_Functions | Phases | Satisfying documents |
|---|---|---|---|---|---|---|
| 7.1 | include a system context diagram in docs/02-architecture showing users, Devices, Hubs, ... | n/a | [ADR-004](../11-decisions/ADR-004.md) | n/a | 00 | [context](../02-architecture/context.md) |
| 7.2 | define the 14-layer logical architecture listed in Appendix A, with each layer having a ... | n/a | n/a | n/a | 00,01 | [logical-layers](../02-architecture/logical-layers.md) |
| 7.3 | include a layer dependency table that marks every ordered pair of layers as allowed or ... | n/a | n/a | n/a | 00,01 | [logical-layers](../02-architecture/logical-layers.md) |
| 7.4 | allow dependencies from outer layers toward the Domain_Core only, SHALL permit the ... | n/a | [ADR-024](../11-decisions/ADR-024.md) | n/a | 00,01 | [logical-layers](../02-architecture/logical-layers.md) |
| 7.5 | include an evaluation of modular monolith versus microservices that applies the same criteria ... | n/a | [ADR-005](../11-decisions/ADR-005.md) | n/a | 00 | [modular-monolith-evaluation](../02-architecture/modular-monolith-evaluation.md) |
| 7.6 | WHERE the evaluation shows that a modular monolith meets every documented requirement and ... | n/a | [ADR-005](../11-decisions/ADR-005.md) | n/a | 00 | [modular-monolith-evaluation](../02-architecture/modular-monolith-evaluation.md) |
| 7.7 | document each module boundary and the public interface exposed by each module, and SHALL list ... | n/a | [ADR-005](../11-decisions/ADR-005.md) | n/a | 00,01 | [modular-monolith-evaluation](../02-architecture/modular-monolith-evaluation.md) |
| 7.8 | state that the Domain_Core defines aggregates and their local Invariants and that the ... | n/a | n/a | n/a | 00,01 | [logical-layers](../02-architecture/logical-layers.md) |

n/a reasons: Invariants and Fitness_Functions `n/a`: no Invariant statement covers this criterion: it defines structure, scope or procedure, and the protective rules sit on neighbouring criteria of the same requirement. ADRs `n/a`: no ADR records a decision specific to this criterion, and the requirement-level ADRs above (if any) cover the topic as a whole.

### R8 Deployment Topologies and Recovery Objectives

_Requirement-level ADRs: [ADR-003](../11-decisions/ADR-003.md)._

| Criterion | Summary | Invariants | ADRs | Fitness_Functions | Phases | Satisfying documents |
|---|---|---|---|---|---|---|
| 8.1 | document these deployment topologies in docs/02-architecture: standalone, single hub, primary ... | n/a | [ADR-003](../11-decisions/ADR-003.md) | n/a | 00,02,03,04 | [deployment-topologies](../02-architecture/deployment-topologies.md) |
| 8.2 | map each deployment topology to one or more storage topologies of Appendix B. | n/a | n/a | n/a | 00,02,03,04 | [deployment-topologies](../02-architecture/deployment-topologies.md) |
| 8.3 | EACH deployment topology SHALL state its components, Failure_Domains, RPO, RTO, protected ... | n/a | n/a | n/a | 00,02,03,04 | [deployment-topologies](../02-architecture/deployment-topologies.md) |
| 8.4 | EACH RPO and RTO value SHALL be linked to Capacity_Model inputs or marked as an Assumption ... | n/a | n/a | n/a | 00 | [deployment-topologies](../02-architecture/deployment-topologies.md); [rpo-rto-matrix](../10-validation/rpo-rto-matrix.md) |
| 8.5 | state the conditions under which the optional cloud component is enabled and SHALL list the ... | n/a | [ADR-003](../11-decisions/ADR-003.md) | n/a | 00,03 | [deployment-topologies](../02-architecture/deployment-topologies.md) |
| 8.6 | WHERE the optional cloud component is disabled, THE Blueprint SHALL list every capability and ... | n/a | n/a | n/a | 00,01 | [deployment-topologies](../02-architecture/deployment-topologies.md) |

n/a reasons: Invariants and Fitness_Functions `n/a`: no Invariant statement covers this criterion: it defines structure, scope or procedure, and the protective rules sit on neighbouring criteria of the same requirement. ADRs `n/a`: no ADR records a decision specific to this criterion, and the requirement-level ADRs above (if any) cover the topic as a whole.

### R9 Domain Model

_Requirement-level ADRs: [ADR-007](../11-decisions/ADR-007.md), [ADR-008](../11-decisions/ADR-008.md)._

| Criterion | Summary | Invariants | ADRs | Fitness_Functions | Phases | Satisfying documents |
|---|---|---|---|---|---|---|
| 9.1 | include a domain glossary and bounded context map in docs/02-architecture covering the media, ... | n/a | n/a | n/a | 00 | [domain-model](../02-architecture/domain-model.md); [glossary](../02-architecture/glossary.md) |
| 9.2 | define Media_Asset, Media_Revision, Media_Component, Stored_Object, Media_Source and Replica, ... | n/a | [ADR-007](../11-decisions/ADR-007.md) | n/a | 01 | [domain-model](../02-architecture/domain-model.md) |
| 9.3 | define Original as the initial ingested Media_Revision, preserved byte for byte as received ... | INV-001 | [ADR-007](../11-decisions/ADR-007.md), [ADR-008](../11-decisions/ADR-008.md) | FF-001 | 01 | [domain-lifecycle](../02-architecture/domain-lifecycle.md); [media-discovery-and-management](../04-media/media-discovery-and-management.md) |
| 9.4 | IF the evidence available at ingest does not establish camera-original status, THEN THE ... | n/a | [ADR-007](../11-decisions/ADR-007.md), [ADR-008](../11-decisions/ADR-008.md) | n/a | 01 | [domain-lifecycle](../02-architecture/domain-lifecycle.md) |
| 9.5 | define these pairing outcomes: one Media_Asset with several Media_Components where a reliable ... | n/a | [ADR-007](../11-decisions/ADR-007.md) | n/a | 01 | [domain-lifecycle](../02-architecture/domain-lifecycle.md); [media-discovery-and-management](../04-media/media-discovery-and-management.md) |
| 9.6 | IF the only evidence for a relationship between files is similar filename, timestamp or ... | INV-012 | [ADR-007](../11-decisions/ADR-007.md), [ADR-016](../11-decisions/ADR-016.md) | FF-012 | 01 | [domain-lifecycle](../02-architecture/domain-lifecycle.md); [media-discovery-and-management](../04-media/media-discovery-and-management.md) |
| 9.7 | define deterministic pairing rules, derived from available metadata and provenance, for RAW ... | n/a | n/a | n/a | 01 | [domain-lifecycle](../02-architecture/domain-lifecycle.md); [media-discovery-and-management](../04-media/media-discovery-and-management.md); [scenario-catalog](../10-validation/scenario-catalog.md) |
| 9.8 | NOT: merge two logically distinct Media_Assets solely because their content checksums match, ... | INV-012 | [ADR-007](../11-decisions/ADR-007.md), [ADR-016](../11-decisions/ADR-016.md) | FF-012 | 01 | [domain-lifecycle](../02-architecture/domain-lifecycle.md); [media-discovery-and-management](../04-media/media-discovery-and-management.md) |
| 9.9 | EACH bounded context SHALL list its aggregates, aggregate roots, owned data, domain events and ... | n/a | n/a | n/a | 01 | [domain-model](../02-architecture/domain-model.md) |
| 9.10 | EACH aggregate SHALL list the Invariants that the aggregate enforces. | n/a | n/a | n/a | 01 | [domain-model](../02-architecture/domain-model.md) |
| 9.11 | define state machines for Media_Asset, Replica, sync session, backup run, Recovery_Point and ... | n/a | n/a | n/a | 01,02,03,04,07 | [domain-lifecycle](../02-architecture/domain-lifecycle.md); [reviewer-decisions](../10-validation/reviewer-decisions.md) |
| 9.12 | IF a state machine contains a transition without a guard, THEN THE Reviewer SHALL record the ... | n/a | n/a | n/a | 00 | [domain-lifecycle](../02-architecture/domain-lifecycle.md) |
| 9.13 | assign each item of authoritative data to exactly one owning bounded context and exactly one ... | n/a | n/a | n/a | 01 | [domain-model](../02-architecture/domain-model.md) |
| 9.14 | list every Read_Model with its source of truth, rebuild procedure and staleness limit, and ... | n/a | n/a | n/a | 01,06 | [domain-model](../02-architecture/domain-model.md) |

n/a reasons: Invariants and Fitness_Functions `n/a`: no Invariant statement covers this criterion: it defines structure, scope or procedure, and the protective rules sit on neighbouring criteria of the same requirement. ADRs `n/a`: no ADR records a decision specific to this criterion, and the requirement-level ADRs above (if any) cover the topic as a whole.

### R10 Distributed Storage Architecture

_Requirement-level ADRs: [ADR-017](../11-decisions/ADR-017.md), [ADR-018](../11-decisions/ADR-018.md), [ADR-019](../11-decisions/ADR-019.md), [ADR-020](../11-decisions/ADR-020.md), [ADR-024](../11-decisions/ADR-024.md), [ADR-025](../11-decisions/ADR-025.md)._

| Criterion | Summary | Invariants | ADRs | Fitness_Functions | Phases | Satisfying documents |
|---|---|---|---|---|---|---|
| 10.1 | define Storage_Node roles, Storage_Target types and the Capability_Descriptor of each in ... | n/a | [ADR-017](../11-decisions/ADR-017.md), [ADR-024](../11-decisions/ADR-024.md) | n/a | 03,04 | [cloud-storage](../01-research/cloud-storage.md); [storage-architecture](../06-storage/storage-architecture.md) |
| 10.2 | define the storage topologies A through F of Appendix B, each with participants, ... | n/a | n/a | n/a | 04 | [storage-architecture](../06-storage/storage-architecture.md) |
| 10.3 | define a replica placement Policy that maps each Protection_Tier (Standard, Important, ... | INV-016 | [ADR-019](../11-decisions/ADR-019.md), [ADR-021](../11-decisions/ADR-021.md) | FF-016 | 01,04 | [storage-architecture](../06-storage/storage-architecture.md); [reviewer-decisions](../10-validation/reviewer-decisions.md) |
| 10.4 | treat tier assignment and tier change as Governance_Kernel commands that trigger a protection ... | INV-016 | [ADR-019](../11-decisions/ADR-019.md), [ADR-021](../11-decisions/ADR-021.md) | FF-016 | 01,04 | [storage-architecture](../06-storage/storage-architecture.md) |
| 10.5 | define replication modes, including their ordering guarantees, conflict handling and failure ... | n/a | [ADR-018](../11-decisions/ADR-018.md) | n/a | 04 | [replication-integrity-health](../06-storage/replication-integrity-health.md) |
| 10.6 | define a Replica state machine with at least the states MISSING, PENDING, TRANSFERRING, ... | INV-013 | [ADR-018](../11-decisions/ADR-018.md), [ADR-020](../11-decisions/ADR-020.md) | FF-013 | 04 | [replication-integrity-health](../06-storage/replication-integrity-health.md) |
| 10.7 | define integrity verification and scrubbing, including checksum algorithm choice, scrub ... | n/a | [ADR-019](../11-decisions/ADR-019.md), [ADR-020](../11-decisions/ADR-020.md) | n/a | 04 | [replication-integrity-health](../06-storage/replication-integrity-health.md) |
| 10.8 | WHEN corruption is detected in a Replica, THE Storage_Replication design SHALL quarantine the ... | INV-018, INV-023 | [ADR-018](../11-decisions/ADR-018.md), [ADR-020](../11-decisions/ADR-020.md) | FF-018, FF-023 | 04 | [replication-integrity-health](../06-storage/replication-integrity-health.md); [runbooks 01-13](../07-backup-recovery/runbooks/00-overview.md) |
| 10.9 | NOT: remove the last verified Replica of a Stored_Object during repair, tier change or node ... | INV-014 | [ADR-017](../11-decisions/ADR-017.md), [ADR-018](../11-decisions/ADR-018.md), [ADR-020](../11-decisions/ADR-020.md) | FF-014 | 04 | [node-device-lifecycle](../06-storage/node-device-lifecycle.md); [replication-integrity-health](../06-storage/replication-integrity-health.md); [runbooks 01-13](../07-backup-recovery/runbooks/00-overview.md) |
| 10.10 | WHEN the number of verified Replicas of an asset falls below its Protection_Tier minimum, THE ... | INV-025 | [ADR-020](../11-decisions/ADR-020.md), [ADR-021](../11-decisions/ADR-021.md) | FF-025 | 04 | [replication-integrity-health](../06-storage/replication-integrity-health.md) |
| 10.11 | define handling for these failure scenarios: disk failure, node loss, node offline beyond its ... | n/a | n/a | n/a | 04 | [replication-integrity-health](../06-storage/replication-integrity-health.md) |
| 10.12 | define a storage abstraction boundary that isolates the Domain_Core from local disk, NAS share ... | n/a | [ADR-024](../11-decisions/ADR-024.md) | n/a | 01 | [storage-architecture](../06-storage/storage-architecture.md) |
| 10.13 | define a storage health model with the metrics, thresholds and alert conditions for Replica ... | INV-026 | [ADR-025](../11-decisions/ADR-025.md) | FF-026 | 04 | [replication-integrity-health](../06-storage/replication-integrity-health.md) |
| 10.14 | require a failure-domain declaration for every Storage_Node and Storage_Target covering disk, ... | n/a | [ADR-017](../11-decisions/ADR-017.md), [ADR-019](../11-decisions/ADR-019.md) | n/a | 04 | [node-device-lifecycle](../06-storage/node-device-lifecycle.md); [storage-architecture](../06-storage/storage-architecture.md) |
| 10.15 | NOT: count a declared but unverified independence claim toward a Protection_Tier minimum ... | n/a | [ADR-017](../11-decisions/ADR-017.md), [ADR-019](../11-decisions/ADR-019.md) | n/a | 04 | [node-device-lifecycle](../06-storage/node-device-lifecycle.md); [storage-architecture](../06-storage/storage-architecture.md) |

n/a reasons: Invariants and Fitness_Functions `n/a`: no Invariant statement covers this criterion: it defines structure, scope or procedure, and the protective rules sit on neighbouring criteria of the same requirement. ADRs `n/a`: no ADR records a decision specific to this criterion, and the requirement-level ADRs above (if any) cover the topic as a whole.

### R11 Failover, Consistency and Split-Brain Prevention

_Requirement-level ADRs: [ADR-022](../11-decisions/ADR-022.md), [ADR-023](../11-decisions/ADR-023.md)._

| Criterion | Summary | Invariants | ADRs | Fitness_Functions | Phases | Satisfying documents |
|---|---|---|---|---|---|---|
| 11.1 | define an authority model that names the authoritative node for each Authority_Domain and each ... | INV-019 | [ADR-022](../11-decisions/ADR-022.md) | FF-019 | 04 | [failover](../06-storage/failover.md) |
| 11.2 | define manual, semi-automatic and automatic failover, each with trigger conditions, required ... | n/a | [ADR-022](../11-decisions/ADR-022.md) | n/a | 04 | [failover](../06-storage/failover.md) |
| 11.3 | define the use of quorum, witness, fencing, leases and Authority_Epochs, and SHALL state which ... | INV-021 | [ADR-022](../11-decisions/ADR-022.md), [ADR-023](../11-decisions/ADR-023.md) | FF-021 | 04 | [failover](../06-storage/failover.md) |
| 11.4 | attach the current Authority_Epoch to every write command, and WHEN a Storage_Node receives a ... | INV-021 | [ADR-018](../11-decisions/ADR-018.md), [ADR-022](../11-decisions/ADR-022.md), [ADR-023](../11-decisions/ADR-023.md) | FF-021 | 04 | [failover](../06-storage/failover.md) |
| 11.5 | treat every passive cloud object-storage Storage_Target as non-fenceable by default. | n/a | [ADR-017](../11-decisions/ADR-017.md), [ADR-023](../11-decisions/ADR-023.md), [ADR-024](../11-decisions/ADR-024.md) | n/a | 03,04 | [failover](../06-storage/failover.md) |
| 11.6 | IF a Storage_Target is non-fenceable, THEN THE Blueprint SHALL NOT allow that Storage_Target ... | n/a | [ADR-017](../11-decisions/ADR-017.md), [ADR-023](../11-decisions/ADR-023.md), [ADR-024](../11-decisions/ADR-024.md) | n/a | 03,04 | [failover](../06-storage/failover.md) |
| 11.7 | WHERE a Storage_Node or trusted gateway enforces the Authority_Epoch before forwarding writes ... | n/a | [ADR-017](../11-decisions/ADR-017.md), [ADR-023](../11-decisions/ADR-023.md), [ADR-024](../11-decisions/ADR-024.md) | n/a | 03,04 | [failover](../06-storage/failover.md) |
| 11.8 | WHERE a cloud Storage_Target is proposed as a sole authoritative write destination, THE ... | n/a | [ADR-024](../11-decisions/ADR-024.md) | n/a | 03,04 | [cloud-storage](../01-research/cloud-storage.md); [failover](../06-storage/failover.md) |
| 11.9 | increment the Authority_Epoch and SHALL require a recorded attestation that the previous ... | INV-019, INV-021, INV-026 | [ADR-022](../11-decisions/ADR-022.md), [ADR-023](../11-decisions/ADR-023.md), [ADR-025](../11-decisions/ADR-025.md) | FF-019, FF-021, FF-026 | 04 | [failover](../06-storage/failover.md) |
| 11.10 | IF the previous authority is reachable and has not confirmed demotion, THEN THE ... | INV-021 | [ADR-022](../11-decisions/ADR-022.md), [ADR-023](../11-decisions/ADR-023.md) | FF-021 | 04 | [failover](../06-storage/failover.md) |
| 11.11 | IF a deployment has two nodes and no witness, THEN THE Blueprint SHALL specify that automatic ... | n/a | [ADR-022](../11-decisions/ADR-022.md), [ADR-023](../11-decisions/ADR-023.md) | n/a | 04 | [failover](../06-storage/failover.md) |
| 11.12 | state the clock-skew bound assumed by lease rules and SHALL define lease expiry so that the ... | INV-021 | [ADR-022](../11-decisions/ADR-022.md), [ADR-023](../11-decisions/ADR-023.md) | FF-021 | 04 | [failover](../06-storage/failover.md) |
| 11.13 | WHEN a node rejoins with a lower Authority_Epoch, THE Governance_Kernel SHALL quarantine the ... | INV-022 | [ADR-022](../11-decisions/ADR-022.md), [ADR-023](../11-decisions/ADR-023.md) | FF-022 | 04 | [failover](../06-storage/failover.md) |
| 11.14 | allow one writer lineage per Backup_Repository, and SHALL treat a restore onto a node as an ... | n/a | n/a | n/a | 03,04 | [failover](../06-storage/failover.md) |
| 11.15 | define Devices as clients that present the current authority address and Authority_Epoch, and ... | n/a | n/a | n/a | 02,04 | [failover](../06-storage/failover.md) |
| 11.16 | define failover acceptance tests for each topology, each with preconditions, injected fault, ... | n/a | n/a | n/a | 04 | [failover](../06-storage/failover.md); [scenario-catalog](../10-validation/scenario-catalog.md) |
| 11.17 | define the consistency model for each Authority_Domain, stating whether the domain is strongly ... | n/a | [ADR-022](../11-decisions/ADR-022.md) | n/a | 04 | [failover](../06-storage/failover.md) |

n/a reasons: Invariants and Fitness_Functions `n/a`: no Invariant statement covers this criterion: it defines structure, scope or procedure, and the protective rules sit on neighbouring criteria of the same requirement. ADRs `n/a`: no ADR records a decision specific to this criterion, and the requirement-level ADRs above (if any) cover the topic as a whole.

### R12 Backup, Versioning and Disaster Recovery

_Requirement-level ADRs: [ADR-011](../11-decisions/ADR-011.md), [ADR-021](../11-decisions/ADR-021.md), [ADR-025](../11-decisions/ADR-025.md)._

| Criterion | Summary | Invariants | ADRs | Fitness_Functions | Phases | Satisfying documents |
|---|---|---|---|---|---|---|
| 12.1 | define the Backup_Subsystem as independent from Device_Synchronization and Storage_Replication ... | n/a | n/a | n/a | 03 | [backup-architecture](../07-backup-recovery/backup-architecture.md) |
| 12.2 | WHEN a deletion occurs in a synchronized or replicated location, THE Backup_Subsystem design ... | INV-007, INV-015, INV-020 | [ADR-011](../11-decisions/ADR-011.md), [ADR-018](../11-decisions/ADR-018.md), [ADR-021](../11-decisions/ADR-021.md) | FF-007, FF-015, FF-020 | 03 | [backup-architecture](../07-backup-recovery/backup-architecture.md); [runbooks 01-13](../07-backup-recovery/runbooks/00-overview.md) |
| 12.3 | define ransomware and credential isolation in which the credentials held by the Hub or by any ... | INV-015, INV-020, INV-027 | [ADR-011](../11-decisions/ADR-011.md), [ADR-018](../11-decisions/ADR-018.md), [ADR-021](../11-decisions/ADR-021.md) | FF-015, FF-020, FF-027 | 03 | [backup-architecture](../07-backup-recovery/backup-architecture.md); [runbooks 01-13](../07-backup-recovery/runbooks/00-overview.md) |
| 12.4 | IF a Backup_Repository cannot meet the credential isolation of criterion 3, THEN THE health ... | INV-027 | [ADR-011](../11-decisions/ADR-011.md), [ADR-021](../11-decisions/ADR-021.md) | FF-027 | 03 | [backup-architecture](../07-backup-recovery/backup-architecture.md); [runbooks 01-13](../07-backup-recovery/runbooks/00-overview.md) |
| 12.5 | build each Recovery_Point as a Consistent_Cut. | INV-017 | [ADR-021](../11-decisions/ADR-021.md), [ADR-023](../11-decisions/ADR-023.md) | FF-017 | 03 | [backup-architecture](../07-backup-recovery/backup-architecture.md) |
| 12.6 | define continuous detection and repair of catalog entries without media and media without ... | INV-014 | [ADR-017](../11-decisions/ADR-017.md), [ADR-018](../11-decisions/ADR-018.md) | FF-014 | 04 | [backup-architecture](../07-backup-recovery/backup-architecture.md) |
| 12.7 | define retention and versioning rules for each Protection_Tier. | n/a | [ADR-021](../11-decisions/ADR-021.md) | n/a | 03 | [backup-architecture](../07-backup-recovery/backup-architecture.md) |
| 12.8 | record every Recovery_Point in exactly one of the states RUNNING, TRANSFERRED, VERIFIED, ... | INV-002 | [ADR-011](../11-decisions/ADR-011.md), [ADR-021](../11-decisions/ADR-021.md), [ADR-025](../11-decisions/ADR-025.md) | FF-002 | 03 | [domain-lifecycle](../02-architecture/domain-lifecycle.md); [backup-architecture](../07-backup-recovery/backup-architecture.md) |
| 12.9 | WHEN all objects and the catalog snapshot of a run are written to the Backup_Repository, THE ... | INV-002 | [ADR-011](../11-decisions/ADR-011.md), [ADR-021](../11-decisions/ADR-021.md), [ADR-025](../11-decisions/ADR-025.md) | FF-002 | 03 | [domain-lifecycle](../02-architecture/domain-lifecycle.md); [backup-architecture](../07-backup-recovery/backup-architecture.md) |
| 12.10 | enter VERIFIED only after every object in its manifest has been re-read from the ... | INV-002, INV-017 | [ADR-011](../11-decisions/ADR-011.md), [ADR-021](../11-decisions/ADR-021.md), [ADR-023](../11-decisions/ADR-023.md) | FF-002, FF-017 | 03 | [domain-lifecycle](../02-architecture/domain-lifecycle.md); [backup-architecture](../07-backup-recovery/backup-architecture.md) |
| 12.11 | enter COMMITTED only after the manifest is written durably as the final atomic step of the ... | INV-002, INV-034 | [ADR-011](../11-decisions/ADR-011.md), [ADR-021](../11-decisions/ADR-021.md) | FF-002, FF-034 | 03 | [domain-lifecycle](../02-architecture/domain-lifecycle.md); [backup-architecture](../07-backup-recovery/backup-architecture.md) |
| 12.12 | enter VALIDATED only after the validation procedure of its Protection_Tier succeeds, where the ... | INV-024 | [ADR-011](../11-decisions/ADR-011.md), [ADR-021](../11-decisions/ADR-021.md) | FF-024 | 03 | [domain-lifecycle](../02-architecture/domain-lifecycle.md); [validation-policy](../07-backup-recovery/validation-policy.md); [recovery-test-plan](../10-validation/recovery-test-plan.md); [runbooks 01-13](../07-backup-recovery/runbooks/00-overview.md) |
| 12.13 | define the validation sampling plan with these properties: it states its assumptions of ... | n/a | [ADR-011](../11-decisions/ADR-011.md) | n/a | 03 | [domain-lifecycle](../02-architecture/domain-lifecycle.md); [validation-policy](../07-backup-recovery/validation-policy.md); [recovery-test-plan](../10-validation/recovery-test-plan.md) |
| 12.14 | IF validation fails or does not finish within the validation deadline of the tier, THEN THE ... | INV-024, INV-028 | [ADR-011](../11-decisions/ADR-011.md), [ADR-021](../11-decisions/ADR-021.md) | FF-024, FF-028 | 03 | [domain-lifecycle](../02-architecture/domain-lifecycle.md); [backup-architecture](../07-backup-recovery/backup-architecture.md); [validation-policy](../07-backup-recovery/validation-policy.md) |
| 12.15 | IF a Recovery_Point is damaged or incomplete, THEN THE Backup_Subsystem SHALL NOT let that ... | INV-028 | [ADR-011](../11-decisions/ADR-011.md), [ADR-021](../11-decisions/ADR-021.md) | FF-028 | 03 | [domain-lifecycle](../02-architecture/domain-lifecycle.md); [backup-architecture](../07-backup-recovery/backup-architecture.md); [validation-policy](../07-backup-recovery/validation-policy.md) |
| 12.16 | WHERE a COMMITTED Recovery_Point has not been validated and its objects and catalog snapshot ... | INV-034 | [ADR-011](../11-decisions/ADR-011.md), [ADR-021](../11-decisions/ADR-021.md) | FF-034 | 03 | [domain-lifecycle](../02-architecture/domain-lifecycle.md); [backup-architecture](../07-backup-recovery/backup-architecture.md); [scenario-catalog](../10-validation/scenario-catalog.md) |
| 12.17 | advertise only VALIDATED Recovery_Points as validated recovery sources. | INV-024, INV-034 | [ADR-011](../11-decisions/ADR-011.md), [ADR-021](../11-decisions/ADR-021.md) | FF-024, FF-034 | 03 | [domain-lifecycle](../02-architecture/domain-lifecycle.md); [backup-architecture](../07-backup-recovery/backup-architecture.md); [validation-policy](../07-backup-recovery/validation-policy.md) |
| 12.18 | define, for each Protection_Tier, a validation policy (level, deadline, sampling parameters) ... | n/a | [ADR-025](../11-decisions/ADR-025.md) | n/a | 03 | [validation-policy](../07-backup-recovery/validation-policy.md); [recovery-test-plan](../10-validation/recovery-test-plan.md) |
| 12.19 | define a restore architecture for the scopes file, asset, album, library, catalog, node, ... | n/a | [ADR-025](../11-decisions/ADR-025.md) | n/a | 03 | [restore-and-protection-policy](../07-backup-recovery/restore-and-protection-policy.md); [00-overview](../07-backup-recovery/runbooks/00-overview.md); [recovery-test-plan](../10-validation/recovery-test-plan.md); [runbooks 01-13](../07-backup-recovery/runbooks/00-overview.md) |
| 12.20 | require that a restore never overwrites live data without a Governance_Kernel command and a ... | n/a | [ADR-025](../11-decisions/ADR-025.md) | n/a | 03 | [restore-and-protection-policy](../07-backup-recovery/restore-and-protection-policy.md); [00-overview](../07-backup-recovery/runbooks/00-overview.md); [recovery-test-plan](../10-validation/recovery-test-plan.md); [runbooks 01-13](../07-backup-recovery/runbooks/00-overview.md) |
| 12.21 | define, for each Protection_Tier, a target value and a minimum value for each element of the ... | n/a | n/a | n/a | 02,03 | [storage-architecture](../06-storage/storage-architecture.md); [restore-and-protection-policy](../07-backup-recovery/restore-and-protection-policy.md); [reviewer-decisions](../10-validation/reviewer-decisions.md); [runbooks 01-13](../07-backup-recovery/runbooks/00-overview.md) |
| 12.22 | WHERE the minimum of a Protection_Tier is below the full 3-2-1-1-0 model, THE Blueprint SHALL ... | n/a | n/a | n/a | 02,03 | [storage-architecture](../06-storage/storage-architecture.md); [restore-and-protection-policy](../07-backup-recovery/restore-and-protection-policy.md); [reviewer-decisions](../10-validation/reviewer-decisions.md) |
| 12.23 | derive for each asset a compliance state of meets target, meets minimum or below minimum, and ... | INV-025 | [ADR-021](../11-decisions/ADR-021.md) | FF-025 | 02,03,04 | [storage-architecture](../06-storage/storage-architecture.md); [restore-and-protection-policy](../07-backup-recovery/restore-and-protection-policy.md); [reviewer-decisions](../10-validation/reviewer-decisions.md) |
| 12.24 | define the Interim_Backup as an independently recoverable copy that does not propagate ... | n/a | n/a | n/a | 02,03 | [restore-and-protection-policy](../07-backup-recovery/restore-and-protection-policy.md); [scenario-catalog](../10-validation/scenario-catalog.md); [runbooks 01-13](../07-backup-recovery/runbooks/00-overview.md) |
| 12.25 | include at least 13 disaster recovery runbooks covering the scenarios of Appendix E, each with ... | n/a | [ADR-025](../11-decisions/ADR-025.md) | n/a | 03 | [00-overview](../07-backup-recovery/runbooks/00-overview.md); [recovery-test-plan](../10-validation/recovery-test-plan.md); [runbooks 01-13](../07-backup-recovery/runbooks/00-overview.md) |
| 12.26 | include an RPO and RTO matrix that lists values for each of the 13 scenarios of Appendix E and ... | n/a | [ADR-025](../11-decisions/ADR-025.md) | n/a | 03 | [00-overview](../07-backup-recovery/runbooks/00-overview.md); [rpo-rto-matrix](../10-validation/rpo-rto-matrix.md) |
| 12.27 | define these negative tests for the Recovery_Point lifecycle: a Backup_Repository with a ... | INV-017, INV-024, INV-028 | [ADR-021](../11-decisions/ADR-021.md), [ADR-023](../11-decisions/ADR-023.md) | FF-017, FF-024, FF-028 | 03 | [backup-architecture](../07-backup-recovery/backup-architecture.md); [recovery-test-plan](../10-validation/recovery-test-plan.md); [scenario-catalog](../10-validation/scenario-catalog.md) |

n/a reasons: Invariants and Fitness_Functions `n/a`: no Invariant statement covers this criterion: it defines structure, scope or procedure, and the protective rules sit on neighbouring criteria of the same requirement. ADRs `n/a`: no ADR records a decision specific to this criterion, and the requirement-level ADRs above (if any) cover the topic as a whole.

### R13 Media Discovery, Management and Format Support

_Requirement-level ADRs: [ADR-008](../11-decisions/ADR-008.md), [ADR-016](../11-decisions/ADR-016.md)._

| Criterion | Summary | Invariants | ADRs | Fitness_Functions | Phases | Satisfying documents |
|---|---|---|---|---|---|---|
| 13.1 | define media discovery per platform in docs/04-media, including initial scan, incremental ... | n/a | n/a | n/a | 01 | [media-discovery-and-management](../04-media/media-discovery-and-management.md) |
| 13.2 | define the media management model covering import, deduplication, metadata extraction, albums, ... | n/a | [ADR-016](../11-decisions/ADR-016.md) | n/a | 01,06 | [media-discovery-and-management](../04-media/media-discovery-and-management.md) |
| 13.3 | define handling for HEIC, RAW, Live Photos, Motion Photos, video containers and sidecar files, ... | n/a | n/a | n/a | 01 | [media-discovery-and-management](../04-media/media-discovery-and-management.md) |
| 13.4 | WHEN indexing, thumbnail generation or metadata extraction runs, THE Ecosystem design SHALL ... | INV-001 | [ADR-008](../11-decisions/ADR-008.md) | FF-001 | 01 | [media-discovery-and-management](../04-media/media-discovery-and-management.md) |
| 13.5 | define the deduplication approach, including exact-match and near-duplicate handling, and ... | INV-012 | [ADR-007](../11-decisions/ADR-007.md), [ADR-016](../11-decisions/ADR-016.md) | FF-012 | 01,06 | [media-discovery-and-management](../04-media/media-discovery-and-management.md) |
| 13.6 | define the visibility rules of the Hidden and Archive areas and SHALL refer to Requirement 15 ... | n/a | n/a | n/a | 02,06 | [media-discovery-and-management](../04-media/media-discovery-and-management.md) |
| 13.7 | IF a file format is not supported, THEN THE Ecosystem design SHALL preserve the Original and ... | n/a | [ADR-008](../11-decisions/ADR-008.md) | n/a | 01 | [media-discovery-and-management](../04-media/media-discovery-and-management.md) |

n/a reasons: Invariants and Fitness_Functions `n/a`: no Invariant statement covers this criterion: it defines structure, scope or procedure, and the protective rules sit on neighbouring criteria of the same requirement. ADRs `n/a`: no ADR records a decision specific to this criterion, and the requirement-level ADRs above (if any) cover the topic as a whole.

### R14 AI Intelligence

_Requirement-level ADRs: [ADR-009](../11-decisions/ADR-009.md), [ADR-014](../11-decisions/ADR-014.md), [ADR-015](../11-decisions/ADR-015.md)._

| Criterion | Summary | Invariants | ADRs | Fitness_Functions | Phases | Satisfying documents |
|---|---|---|---|---|---|---|
| 14.1 | define the AI domain with its use cases, models, runtimes and per-platform execution options ... | n/a | [ADR-014](../11-decisions/ADR-014.md) | n/a | 07 | [ai-architecture](../09-ai/ai-architecture.md) |
| 14.2 | define a distributed AI job scheduler that assigns jobs to Devices or Hubs based on ... | n/a | [ADR-014](../11-decisions/ADR-014.md) | n/a | 07 | [ai-architecture](../09-ai/ai-architecture.md) |
| 14.3 | WHEN an AI component produces a result, THE Ecosystem design SHALL record AI_Provenance with ... | n/a | [ADR-009](../11-decisions/ADR-009.md) | n/a | 07 | [ai-architecture](../09-ai/ai-architecture.md) |
| 14.4 | WHEN an AI component proposes a change to library state, THE Governance_Kernel design SHALL ... | INV-003 | [ADR-009](../11-decisions/ADR-009.md) | FF-003 | 02,07 | [ai-architecture](../09-ai/ai-architecture.md) |
| 14.5 | IF an AI result targets metadata that a user has confirmed, THEN THE Governance_Kernel SHALL ... | INV-003 | [ADR-009](../11-decisions/ADR-009.md) | FF-003 | 02,07 | [ai-architecture](../09-ai/ai-architecture.md) |
| 14.6 | IF an AI result refers to a Media_Revision older than the current Media_Revision, THEN THE ... | INV-009 | [ADR-009](../11-decisions/ADR-009.md), [ADR-014](../11-decisions/ADR-014.md) | FF-009 | 02,07 | [ai-architecture](../09-ai/ai-architecture.md) |
| 14.7 | define face recognition and contact-linking privacy rules, including the consent mechanism, ... | INV-011 | [ADR-010](../11-decisions/ADR-010.md), [ADR-014](../11-decisions/ADR-014.md), [ADR-015](../11-decisions/ADR-015.md) | FF-011 | 02,07 | [ai-architecture](../09-ai/ai-architecture.md) |
| 14.8 | WHERE a user disables AI features, THE Ecosystem design SHALL produce the same results in the ... | n/a | [ADR-014](../11-decisions/ADR-014.md) | n/a | 07 | [ai-architecture](../09-ai/ai-architecture.md) |
| 14.9 | WHEN a model version changes, THE Ecosystem design SHALL mark results of the previous model ... | INV-009 | [ADR-009](../11-decisions/ADR-009.md), [ADR-014](../11-decisions/ADR-014.md) | FF-009 | 02,07 | [ai-architecture](../09-ai/ai-architecture.md) |

n/a reasons: Invariants and Fitness_Functions `n/a`: no Invariant statement covers this criterion: it defines structure, scope or procedure, and the protective rules sit on neighbouring criteria of the same requirement.

### R15 Security and Privacy

_Requirement-level ADRs: [ADR-010](../11-decisions/ADR-010.md). [ADR-026](../11-decisions/ADR-026.md) (cryptographic library, Proposed) applies to 15.9 and 15.10 only._

| Criterion | Summary | Invariants | ADRs | Fitness_Functions | Phases | Satisfying documents |
|---|---|---|---|---|---|---|
| 15.1 | include a threat model in docs/03-governance covering assets, actors, trust boundaries, ... | n/a | n/a | n/a | 00 | [threat-model](../03-governance/threat-model.md) |
| 15.2 | define Device identity, pairing and revocation, including how a new Device is authenticated ... | INV-004 | [ADR-013](../11-decisions/ADR-013.md) | FF-004 | 02,08 | [threat-model](../03-governance/threat-model.md); [device-identity](../08-security/device-identity.md); [node-trust](../08-security/node-trust.md) |
| 15.3 | define a node trust model in docs/08-security that states, for each node class (Hub, replica ... | INV-004 | [ADR-013](../11-decisions/ADR-013.md) | FF-004 | 02,04 | [threat-model](../03-governance/threat-model.md); [node-trust](../08-security/node-trust.md) |
| 15.4 | define the Privacy_Classes Normal, Hidden and Vault, with visibility, encryption scope, unlock ... | INV-005 | [ADR-010](../11-decisions/ADR-010.md) | FF-005 | 02,08 | [privacy-class-and-vault](../08-security/privacy-class-and-vault.md) |
| 15.5 | exclude Hidden and Vault media from the ordinary gallery, search, timeline, map view, AI ... | INV-005, INV-011, INV-033 | [ADR-010](../11-decisions/ADR-010.md), [ADR-014](../11-decisions/ADR-014.md), [ADR-015](../11-decisions/ADR-015.md), [ADR-021](../11-decisions/ADR-021.md) | FF-005, FF-011, FF-033 | 02,03,06,08 | [threat-model](../03-governance/threat-model.md); [privacy-class-and-vault](../08-security/privacy-class-and-vault.md); [scenario-catalog](../10-validation/scenario-catalog.md) |
| 15.6 | permit Vault media to be backed up only through an explicitly configured encrypted backup ... | INV-011, INV-033 | [ADR-010](../11-decisions/ADR-010.md), [ADR-014](../11-decisions/ADR-014.md), [ADR-021](../11-decisions/ADR-021.md) | FF-011, FF-033 | 02,03,08 | [threat-model](../03-governance/threat-model.md); [key-management](../08-security/key-management.md); [node-trust](../08-security/node-trust.md); [privacy-class-and-vault](../08-security/privacy-class-and-vault.md); [runbooks 01-13](../07-backup-recovery/runbooks/00-overview.md) |
| 15.7 | define a key-recovery validation procedure for Vault backups, and the Ecosystem SHALL NOT ... | INV-033 | [ADR-010](../11-decisions/ADR-010.md), [ADR-021](../11-decisions/ADR-021.md) | FF-033 | 03,08 | [key-management](../08-security/key-management.md); [privacy-class-and-vault](../08-security/privacy-class-and-vault.md); [recovery-test-plan](../10-validation/recovery-test-plan.md); [runbooks 01-13](../07-backup-recovery/runbooks/00-overview.md) |
| 15.8 | IF Vault backup is disabled or incomplete, THEN THE Ecosystem design SHALL report that state ... | INV-033 | [ADR-010](../11-decisions/ADR-010.md), [ADR-021](../11-decisions/ADR-021.md) | FF-033 | 03,08 | [privacy-class-and-vault](../08-security/privacy-class-and-vault.md) |
| 15.9 | define key management covering key generation, storage, rotation, backup, recovery and loss, ... | n/a | [ADR-010](../11-decisions/ADR-010.md), [ADR-026](../11-decisions/ADR-026.md) | n/a | 00,02,03,04,08 | [threat-model](../03-governance/threat-model.md); [key-management](../08-security/key-management.md); [ADR-026](../11-decisions/ADR-026.md); [runbooks 01-13](../07-backup-recovery/runbooks/00-overview.md) |
| 15.10 | specify the use of vetted, standard cryptographic libraries and protocols, and SHALL NOT ... | n/a | [ADR-026](../11-decisions/ADR-026.md) | n/a | 02 | [key-management](../08-security/key-management.md); [node-trust](../08-security/node-trust.md); [ADR-026](../11-decisions/ADR-026.md) |
| 15.11 | IF a Device is reported lost, THEN THE Ecosystem design SHALL revoke the Device credentials, ... | INV-010 | [ADR-013](../11-decisions/ADR-013.md) | FF-010 | 02,08 | [threat-model](../03-governance/threat-model.md); [device-identity](../08-security/device-identity.md); [node-trust](../08-security/node-trust.md); [runbooks 01-13](../07-backup-recovery/runbooks/00-overview.md) |
| 15.12 | define data-at-rest and data-in-transit protection for every node class and network path. | n/a | n/a | n/a | 02,03,04 | [threat-model](../03-governance/threat-model.md); [node-trust](../08-security/node-trust.md) |

n/a reasons: Invariants and Fitness_Functions `n/a`: no Invariant statement covers this criterion: it defines structure, scope or procedure, and the protective rules sit on neighbouring criteria of the same requirement. ADRs `n/a`: no ADR records a decision specific to this criterion, and the requirement-level ADRs above (if any) cover the topic as a whole.

### R16 Governance Kernel and Invariants

| Criterion | Summary | Invariants | ADRs | Fitness_Functions | Phases | Satisfying documents |
|---|---|---|---|---|---|---|
| 16.1 | define the Governance_Kernel pipeline stages command, policy, decision, execution, ... | n/a | n/a | n/a | 00,01 | [governance-kernel](../03-governance/governance-kernel.md) |
| 16.2 | define Commit_Gates and the conditions that each gate verifies before commit, and SHALL cover ... | n/a | n/a | n/a | 01,02,03,04 | [governance-kernel](../03-governance/governance-kernel.md) |
| 16.3 | define the Invariants INV-001 through INV-028 of Appendix C, and each Invariant SHALL have an ... | n/a | n/a | n/a | 00 | [invariant-catalog](../03-governance/invariant-catalog.md); [invariants-schema](../03-governance/invariants-schema.md) |
| 16.4 | evaluate the proposed candidates INV-029 onward of Appendix C during design and SHALL record ... | n/a | n/a | n/a | 00 | [invariant-catalog](../03-governance/invariant-catalog.md) |
| 16.5 | define the invariants.yaml schema in docs/03-governance with required fields, allowed values ... | n/a | n/a | n/a | 00 | [invariants-schema](../03-governance/invariants-schema.md) |
| 16.6 | define Fitness_Functions, each with a pass criterion, that can be evaluated by document review ... | n/a | n/a | n/a | 00 | [fitness-functions](../03-governance/fitness-functions.md) |
| 16.7 | include a Traceability_Matrix in docs/10-validation linking each requirement to Invariants, ... | n/a | n/a | n/a | 00 | [traceability-matrix](./traceability-matrix.md) |
| 16.8 | IF an Invariant has no enforcement point or no Fitness_Function, THEN THE Reviewer SHALL mark ... | n/a | n/a | n/a | 00 | [fitness-functions](../03-governance/fitness-functions.md) |
| 16.9 | WHEN the Governance_Kernel records an audit entry, THE entry SHALL include command identity, ... | n/a | n/a | n/a | 01 | [governance-kernel](../03-governance/governance-kernel.md) |
| 16.10 | define the audit log as append-only and tamper-evident, with a retention rule, and SHALL NOT ... | n/a | n/a | n/a | 01 | [governance-kernel](../03-governance/governance-kernel.md) |

n/a reasons: Invariants and Fitness_Functions `n/a`: no Invariant statement covers this criterion: it defines structure, scope or procedure, and the protective rules sit on neighbouring criteria of the same requirement. ADRs `n/a`: no ADR records a decision specific to this criterion.

### R17 Quantitative Feasibility and Capacity Model

| Criterion | Summary | Invariants | ADRs | Fitness_Functions | Phases | Satisfying documents |
|---|---|---|---|---|---|---|
| 17.1 | include a Capacity_Model in docs/10-validation/capacity-performance-model.md for the ... | n/a | n/a | n/a | 00 | [capacity-performance-model](../10-validation/capacity-performance-model.md) |
| 17.2 | calculate storage use including Originals, derived content, database size, replication ... | n/a | n/a | n/a | 00 | [capacity-performance-model](../10-validation/capacity-performance-model.md) |
| 17.3 | calculate transfer times at 100 Mbps, 1 Gbps, 2.5 Gbps, 10 Gbps, typical Wi-Fi and typical WAN ... | n/a | n/a | n/a | 00 | [capacity-performance-model](../10-validation/capacity-performance-model.md) |
| 17.4 | calculate initial replication time, rebuild time after node loss, full restore time, scrub ... | n/a | n/a | n/a | 00 | [capacity-performance-model](../10-validation/capacity-performance-model.md) |
| 17.5 | enumerate the hardware tiers and the Library_Scenarios that each tier supports. | n/a | n/a | n/a | 00 | [capacity-performance-model](../10-validation/capacity-performance-model.md) |
| 17.6 | be reproducible, with every input, formula and assumption recorded in a committed artifact ... | n/a | n/a | n/a | 00 | [capacity-performance-model](../10-validation/capacity-performance-model.md) |
| 17.7 | include a sensitivity analysis and a benchmark plan, and SHALL separate estimated figures from ... | n/a | n/a | n/a | 00,01,02,03,04 | [sensitivity-benchmark-slo](../10-validation/sensitivity-benchmark-slo.md) |
| 17.8 | define performance service level objectives for ingest, browse latency, search latency, sync ... | n/a | n/a | n/a | 00,01,02,03,04 | [sensitivity-benchmark-slo](../10-validation/sensitivity-benchmark-slo.md) |
| 17.9 | label every figure derived from an Assumption with the Assumption identifier and confidence ... | n/a | n/a | n/a | 00 | [capacity-performance-model](../10-validation/capacity-performance-model.md); [sensitivity-benchmark-slo](../10-validation/sensitivity-benchmark-slo.md) |
| 17.10 | IF a calculated result contradicts an RPO or RTO stated for a topology, THEN THE Author SHALL ... | n/a | n/a | n/a | 00 | [deployment-topologies](../02-architecture/deployment-topologies.md); [capacity-performance-model](../10-validation/capacity-performance-model.md); [rpo-rto-matrix](../10-validation/rpo-rto-matrix.md) |
| 17.11 | include a recovery test plan in docs/10-validation that covers the validation policies and ... | n/a | n/a | n/a | 03 | [recovery-test-plan](../10-validation/recovery-test-plan.md) |

n/a reasons: Invariants and Fitness_Functions `n/a`: no Invariant applies: documentation, research or planning deliverable, with no runtime state change to protect. ADRs `n/a`: no ADR records a decision specific to this criterion.

### R18 Architecture Decision Records

| Criterion | Summary | Invariants | ADRs | Fitness_Functions | Phases | Satisfying documents |
|---|---|---|---|---|---|---|
| 18.1 | include ADR-001 through ADR-025 in docs/11-decisions. | n/a | ADR-001 to ADR-025 (all), ADR-026 (added under RD-02) | n/a | 00 | [README](../11-decisions/README.md); [ADR-001 to ADR-025](../11-decisions/README.md); [ADR-026](../11-decisions/ADR-026.md) |
| 18.2 | cover these decisions: UI, shared core, local-first versus cloud, hub versus peer-to-peer, ... | n/a | ADR-001 to ADR-025 (all) | n/a | 00 | [README](../11-decisions/README.md); [ADR-001 to ADR-025](../11-decisions/README.md) |
| 18.3 | include a table that maps each ADR number to its topic. | n/a | ADR-001 to ADR-025 (all), ADR-026 (row added under RD-02) | n/a | 00 | [README](../11-decisions/README.md) |
| 18.4 | EACH ADR SHALL contain problem, context, constraints, decision, alternatives considered and ... | n/a | ADR-001 to ADR-025 (all), ADR-026 | n/a | 00 | [README](../11-decisions/README.md); [ADR-001 to ADR-025](../11-decisions/README.md); [ADR-026](../11-decisions/ADR-026.md) |
| 18.5 | WHEN an ADR supersedes another ADR, THE superseding ADR SHALL reference the superseded ADR and ... | n/a | ADR-001 to ADR-025 (all), ADR-026 | n/a | 00 | [README](../11-decisions/README.md); [ADR-026](../11-decisions/ADR-026.md) |
| 18.6 | EACH ADR SHALL reference the Evaluation_Table or Research_Source on which the decision relies. | n/a | ADR-001 to ADR-025 (all), ADR-026 | n/a | 00 | [README](../11-decisions/README.md); [ADR-001 to ADR-025](../11-decisions/README.md); [ADR-026](../11-decisions/ADR-026.md) |

n/a reasons: Invariants and Fitness_Functions `n/a`: no Invariant applies: documentation, research or planning deliverable, with no runtime state change to protect.

### R19 Dependency-Aware Roadmap and MVP Evaluation

| Criterion | Summary | Invariants | ADRs | Fitness_Functions | Phases | Satisfying documents |
|---|---|---|---|---|---|---|
| 19.1 | define Roadmap_Phases 00 through 08 in docs/12-roadmap: Phase 00 Architecture, Governance, ... | n/a | n/a | n/a | 00 | [roadmap](../12-roadmap/roadmap.md) |
| 19.2 | EACH Roadmap_Phase SHALL state its objective, scope, non-goals, dependencies on phases and ... | n/a | n/a | n/a | 00 | [roadmap](../12-roadmap/roadmap.md) |
| 19.3 | express relative complexity on a rubric S, M, L or XL, SHALL label each rating as an ... | n/a | n/a | n/a | 00 | [roadmap](../12-roadmap/roadmap.md) |
| 19.4 | ensure that no Roadmap_Phase depends on a later Roadmap_Phase, and no capability depends on a ... | n/a | n/a | n/a | 00 | [roadmap](../12-roadmap/roadmap.md) |
| 19.5 | schedule key-management design in Phase 00 and foundational key management and encryption ... | n/a | [ADR-026](../11-decisions/ADR-026.md) | n/a | 00 | [key-management](../08-security/key-management.md); [roadmap](../12-roadmap/roadmap.md); [ADR-026](../11-decisions/ADR-026.md) |
| 19.6 | THE Phase 02 exit criteria SHALL require an Interim_Backup for valuable media ingested into a ... | n/a | n/a | n/a | 00 | [roadmap](../12-roadmap/roadmap.md) |
| 19.7 | ensure that valuable media never accumulates on one Hub without an independent protection path. | n/a | n/a | n/a | 00 | [roadmap](../12-roadmap/roadmap.md) |
| 19.8 | ensure that full versioned backup, restore validation and the disaster recovery baseline of ... | n/a | n/a | n/a | 00 | [roadmap](../12-roadmap/roadmap.md) |
| 19.9 | include an MVP evaluation comparing MVP_A and MVP_B on user value, risk, data-protection ... | n/a | n/a | n/a | 00 | [mvp-evaluation](../12-roadmap/mvp-evaluation.md) |
| 19.10 | compare the ordering "independent backup before advanced multi-node replication" with the ... | n/a | n/a | n/a | 00 | [mvp-evaluation](../12-roadmap/mvp-evaluation.md) |
| 19.11 | WHEN a Roadmap_Phase delivers a capability that depends on an Invariant, THE Roadmap_Phase ... | n/a | n/a | n/a | 00 | [roadmap](../12-roadmap/roadmap.md) |
| 19.12 | EACH Roadmap_Phase acceptance criterion SHALL be measurable and SHALL name the evidence that ... | n/a | n/a | n/a | 00 | [roadmap](../12-roadmap/roadmap.md) |

n/a reasons: Invariants and Fitness_Functions `n/a`: no Invariant applies: documentation, research or planning deliverable, with no runtime state change to protect. ADRs `n/a`: no ADR records a decision specific to this criterion.

### R20 Risk Register and Assumptions

| Criterion | Summary | Invariants | ADRs | Fitness_Functions | Phases | Satisfying documents |
|---|---|---|---|---|---|---|
| 20.1 | include a risk register in docs/10-validation with, for each risk, an identifier, description, ... | n/a | n/a | n/a | 00 | [risk-register](../10-validation/risk-register.md) |
| 20.2 | include an assumptions log listing each Assumption with an identifier, statement, confidence ... | n/a | n/a | n/a | 00 | [assumptions-log](../10-validation/assumptions-log.md) |
| 20.3 | WHEN information required by a deliverable is neither in the Normative_Baseline nor in a ... | n/a | n/a | n/a | 00 | [assumptions-log](../10-validation/assumptions-log.md) |
| 20.4 | disclose every unverified claim in a single index with the document location of each claim. | n/a | n/a | n/a | 00 | [research-conventions](../01-research/research-conventions.md); [unverified-claims-index](../10-validation/unverified-claims-index.md) |
| 20.5 | include technical, data-loss, security, platform-policy, licensing, scope and operational ... | n/a | n/a | n/a | 00 | [risk-register](../10-validation/risk-register.md) |

n/a reasons: Invariants and Fitness_Functions `n/a`: no Invariant applies: documentation, research or planning deliverable, with no runtime state change to protect. ADRs `n/a`: no ADR records a decision specific to this criterion.

### R21 Documentation Repository Structure

| Criterion | Summary | Invariants | ADRs | Fitness_Functions | Phases | Satisfying documents |
|---|---|---|---|---|---|---|
| 21.1 | contain these top-level directories under docs/: 00-product, 01-research, 02-architecture, ... | n/a | n/a | n/a | 00 | [CONVENTIONS](../CONVENTIONS.md); [reviewer-decisions](../10-validation/reviewer-decisions.md) |
| 21.2 | place the Invariants_Spec, Governance_Kernel documents, Fitness_Functions and the threat model ... | n/a | n/a | n/a | 00 | [CONVENTIONS](../CONVENTIONS.md) |
| 21.3 | place the domain model and deployment topologies in 02-architecture, and the authority and ... | n/a | n/a | n/a | 00 | [CONVENTIONS](../CONVENTIONS.md) |
| 21.4 | record that the Master Prompt used both 07-validation and 10-validation, and that ... | n/a | n/a | n/a | 00 | [CONVENTIONS](../CONVENTIONS.md) |
| 21.5 | contain an index document that lists every Blueprint document with its purpose, status and ... | n/a | n/a | n/a | 00 | [index](../00-product/index.md) |
| 21.6 | EACH Blueprint document SHALL contain a title, status, version, last-updated date and list of ... | n/a | n/a | n/a | 00 | [CONVENTIONS](../CONVENTIONS.md) |
| 21.7 | WHEN a Blueprint document references another document, THE reference SHALL use a relative link ... | n/a | n/a | n/a | 00 | [CONVENTIONS](../CONVENTIONS.md) |
| 21.8 | use one defined term per concept, as defined in the domain glossary, and the consistency check ... | n/a | n/a | n/a | 00 | [index](../00-product/index.md); [glossary](../02-architecture/glossary.md) |

n/a reasons: Invariants and Fitness_Functions `n/a`: no Invariant applies: documentation, research or planning deliverable, with no runtime state change to protect. ADRs `n/a`: no ADR records a decision specific to this criterion.

### R22 Engineering Rules

| Criterion | Summary | Invariants | ADRs | Fitness_Functions | Phases | Satisfying documents |
|---|---|---|---|---|---|---|
| 22.1 | include the 25 Engineering_Rules ER-01 through ER-25 of Appendix D in docs/02-architecture, ... | n/a | n/a | n/a | 00 | [engineering-rules](../02-architecture/engineering-rules.md) |
| 22.2 | state that AI components propose and deterministic components decide and enforce, and that ... | n/a | n/a | n/a | 00 | [engineering-rules](../02-architecture/engineering-rules.md) |
| 22.3 | WHEN an ADR or design proposal violates an Engineering_Rule, THE proposal SHALL record an ... | n/a | n/a | n/a | 00 | [engineering-rules](../02-architecture/engineering-rules.md) |

n/a reasons: Invariants and Fitness_Functions `n/a`: no Invariant applies: documentation, research or planning deliverable, with no runtime state change to protect. ADRs `n/a`: no ADR records a decision specific to this criterion.

### R23 Execution Constraints for This Phase

| Criterion | Summary | Invariants | ADRs | Fitness_Functions | Phases | Satisfying documents |
|---|---|---|---|---|---|---|
| 23.1 | WHILE the project is in the Architecture Research and Engineering Planning phase, THE Author ... | n/a | n/a | n/a | 00 | [capacity-performance-model](../10-validation/capacity-performance-model.md) |
| 23.2 | WHILE the project is in the Architecture Research and Engineering Planning phase, THE Author ... | n/a | n/a | n/a | 00 | **Process criterion, Pending.** Scoped evidence: current repository contents only. The only executable artifact is [capacity_model.py](./capacity_model.py), which imports only `re` and `sys`. No package manifest, lockfile or migration file exists in the workspace (scan of 2026-11-30, excluding the backups folder). History before the verified backup of 2026-11-30 cannot be reconstructed. |
| 23.3 | WHILE the project is in the Architecture Research and Engineering Planning phase, THE Author ... | n/a | n/a | n/a | 00 | **Process criterion, Pending.** Cannot be established: there is no version control. Agent statements that requirements.md and design.md were not modified are self-reports, not evidence. Since the verified backup of 2026-11-30, changes are auditable by diff against it. |
| 23.4 | WHERE a Blueprint document includes code-like content, THE content SHALL be limited to ... | n/a | n/a | n/a | 00 | [capacity-performance-model](../10-validation/capacity-performance-model.md) |
| 23.5 | IF a deliverable requires information that is unavailable, THEN THE Author SHALL document an ... | n/a | n/a | n/a | 00 | [assumptions-log](../10-validation/assumptions-log.md) |

n/a reasons: Invariants and Fitness_Functions `n/a`: no Invariant applies: documentation, research or planning deliverable, with no runtime state change to protect. ADRs `n/a`: no ADR records a decision specific to this criterion.

### R24 Final Acceptance and Reporting

| Criterion | Summary | Invariants | ADRs | Fitness_Functions | Phases | Satisfying documents |
|---|---|---|---|---|---|---|
| 24.1 | define acceptance groups A through K: A Product, B Architecture, C Domain, D Governance, E ... | n/a | n/a | n/a | 00 | [acceptance-groups](./acceptance-groups.md) |
| 24.2 | EACH acceptance group SHALL list checks, and each check SHALL name a requirement ID, a ... | n/a | n/a | n/a | 00 | [acceptance-groups](./acceptance-groups.md) |
| 24.3 | include a consistency check confirming that terminology, identifiers, RPO and RTO values, ... | n/a | n/a | n/a | 00 | [acceptance-groups](./acceptance-groups.md) (group K); [consistency-review](./consistency-review.md) |
| 24.4 | WHEN the Author completes the Blueprint, THE Author SHALL produce a final report containing ... | n/a | n/a | n/a | 00 | [final-report](./final-report.md); [risk-register](../10-validation/risk-register.md) |
| 24.5 | IF an acceptance check fails, THEN THE final report SHALL list the failing check, the affected ... | n/a | n/a | n/a | 00 | [final-report](./final-report.md) Process criterion. Resolved only when the Reviewer accepts the final report; status Pending until then. |
| 24.6 | state that the Blueprint is ready to begin Roadmap_Phase 01 only when every acceptance group ... | n/a | n/a | n/a | 00 | [final-report](./final-report.md); [risk-register](../10-validation/risk-register.md) |

n/a reasons: Invariants and Fitness_Functions `n/a`: no Invariant applies: documentation, research or planning deliverable, with no runtime state change to protect. ADRs `n/a`: no ADR records a decision specific to this criterion.

### R25 Normative Baseline

| Criterion | Summary | Invariants | ADRs | Fitness_Functions | Phases | Satisfying documents |
|---|---|---|---|---|---|---|
| 25.1 | treat Master Prompt V2.0 as approved as the Normative_Baseline for the 14 logical layers, ... | n/a | n/a | n/a | 00 | [amendment-log](../10-validation/amendment-log.md) |
| 25.2 | permit a change to an item of Appendices A to E only through an entry in the amendment log of ... | n/a | n/a | n/a | 00 | [invariant-catalog](../03-governance/invariant-catalog.md); [amendment-log](../10-validation/amendment-log.md); [reviewer-decisions](../10-validation/reviewer-decisions.md) |
| 25.3 | record the amendments made by this revision in the amendment log. | n/a | n/a | n/a | 00 | [amendment-log](../10-validation/amendment-log.md) |
| 25.4 | WHEN a Blueprint document deviates from an item of Appendices A to E, THE document SHALL ... | n/a | n/a | n/a | 00 | [amendment-log](../10-validation/amendment-log.md); [reviewer-decisions](../10-validation/reviewer-decisions.md) |
| 25.5 | keep the verbatim text of INV-001 to INV-028 and ER-01 to ER-25 unchanged and SHALL state ... | n/a | n/a | n/a | 00 | [engineering-rules](../02-architecture/engineering-rules.md); [invariant-catalog](../03-governance/invariant-catalog.md) |
| 25.6 | list proposed additional Invariants with identifiers from INV-029 onward, flagged as ... | n/a | n/a | n/a | 00 | [invariant-catalog](../03-governance/invariant-catalog.md) |

n/a reasons: Invariants and Fitness_Functions `n/a`: no Invariant applies: documentation, research or planning deliverable, with no runtime state change to protect. ADRs `n/a`: no ADR records a decision specific to this criterion.

### R26 Device Synchronization and Controlled Ingestion

_Requirement-level ADRs: [ADR-012](../11-decisions/ADR-012.md)._

| Criterion | Summary | Invariants | ADRs | Fitness_Functions | Phases | Satisfying documents |
|---|---|---|---|---|---|---|
| 26.1 | define the sync manifest, Device state, checkpoint and sync session in ... | n/a | [ADR-012](../11-decisions/ADR-012.md) | n/a | 02 | [device-sync-and-ingestion](../05-synchronization/device-sync-and-ingestion.md) |
| 26.2 | require every sync operation to carry a stable identifier so that a retried operation creates ... | INV-006 | [ADR-012](../11-decisions/ADR-012.md) | FF-006 | 02 | [device-sync-and-ingestion](../05-synchronization/device-sync-and-ingestion.md) |
| 26.3 | define resumable transfer with a per-chunk checksum, and SHALL NOT allow an incomplete ... | INV-008 | [ADR-012](../11-decisions/ADR-012.md) | FF-008 | 02 | [device-sync-and-ingestion](../05-synchronization/device-sync-and-ingestion.md) |
| 26.4 | classify metadata into user-confirmed, user-edited, AI-derived and system-derived conflict ... | INV-003 | [ADR-009](../11-decisions/ADR-009.md), [ADR-012](../11-decisions/ADR-012.md) | FF-003 | 02 | [device-sync-and-ingestion](../05-synchronization/device-sync-and-ingestion.md) |
| 26.5 | define the Device as authoritative for its own not-yet-ingested assets, and WHEN an ingest ... | n/a | [ADR-012](../11-decisions/ADR-012.md) | n/a | 02 | [device-sync-and-ingestion](../05-synchronization/device-sync-and-ingestion.md) |
| 26.6 | allow Device-local caches and projections with an explicit write authority and data scope. | n/a | [ADR-012](../11-decisions/ADR-012.md) | n/a | 02 | [device-sync-and-ingestion](../05-synchronization/device-sync-and-ingestion.md) |
| 26.7 | WHEN a Hub has durably staged and checksum-verified content received from a Device, THE Hub ... | INV-029 | [ADR-012](../11-decisions/ADR-012.md) | FF-029 | 02 | [device-sync-and-ingestion](../05-synchronization/device-sync-and-ingestion.md) |
| 26.8 | WHEN the ingest Commit_Gate passes, THE Governance_Kernel SHALL create the Media_Revision, ... | n/a | [ADR-012](../11-decisions/ADR-012.md) | n/a | 02 | [device-sync-and-ingestion](../05-synchronization/device-sync-and-ingestion.md) |
| 26.9 | contain the asset and revision identity, the Protection_Tier, the verified independent copies, ... | n/a | [ADR-012](../11-decisions/ADR-012.md) | n/a | 02 | [device-sync-and-ingestion](../05-synchronization/device-sync-and-ingestion.md) |
| 26.10 | WHEN the Hub verifies that the Protection_Tier minimum is met by independent copies, THE Hub ... | INV-029 | [ADR-012](../11-decisions/ADR-012.md) | FF-029 | 02 | [device-sync-and-ingestion](../05-synchronization/device-sync-and-ingestion.md) |
| 26.11 | NOT: delete its local copy of an asset before it holds a valid Protection_Receipt for that ... | INV-029 | [ADR-012](../11-decisions/ADR-012.md) | FF-029 | 02 | [device-sync-and-ingestion](../05-synchronization/device-sync-and-ingestion.md) |
| 26.12 | NOT: count the Device's own local file, an unverified staging file, an incomplete transfer or ... | INV-029 | [ADR-012](../11-decisions/ADR-012.md) | FF-029 | 02 | [device-sync-and-ingestion](../05-synchronization/device-sync-and-ingestion.md) |
| 26.13 | IF a Hub storage failure occurs after an Ingest_Receipt and before a Protection_Receipt, THEN ... | INV-029 | [ADR-012](../11-decisions/ADR-012.md) | FF-029 | 02 | [device-sync-and-ingestion](../05-synchronization/device-sync-and-ingestion.md); [scenario-catalog](../10-validation/scenario-catalog.md) |
| 26.14 | define the behavior of a Device that remains offline longer than its Maximum_Offline_Period as ... | INV-030 | [ADR-012](../11-decisions/ADR-012.md), [ADR-022](../11-decisions/ADR-022.md) | FF-030 | 02 | [device-sync-and-ingestion](../05-synchronization/device-sync-and-ingestion.md) |

n/a reasons: Invariants and Fitness_Functions `n/a`: no Invariant statement covers this criterion: it defines structure, scope or procedure, and the protective rules sit on neighbouring criteria of the same requirement.

### R27 Deletion Lifecycle and Purge

_Requirement-level ADRs: [ADR-012](../11-decisions/ADR-012.md)._

| Criterion | Summary | Invariants | ADRs | Fitness_Functions | Phases | Satisfying documents |
|---|---|---|---|---|---|---|
| 27.1 | define the deletion lifecycle of request, trash, Tombstone, Replica removal, backup retention ... | n/a | n/a | n/a | 02,04 | [deletion-lifecycle-and-purge](../05-synchronization/deletion-lifecycle-and-purge.md) |
| 27.2 | carry the asset and revision identity, the Authority_Epoch and the deletion time. | n/a | n/a | n/a | 02,04 | [deletion-lifecycle-and-purge](../05-synchronization/deletion-lifecycle-and-purge.md) |
| 27.3 | define a configurable Maximum_Offline_Period for Devices and a configurable ... | INV-030 | [ADR-012](../11-decisions/ADR-012.md), [ADR-022](../11-decisions/ADR-022.md) | FF-030 | 02,04 | [deletion-lifecycle-and-purge](../05-synchronization/deletion-lifecycle-and-purge.md) |
| 27.4 | require Tombstone retention to exceed the supported Maximum_Offline_Period plus a documented ... | INV-030 | [ADR-012](../11-decisions/ADR-012.md), [ADR-022](../11-decisions/ADR-022.md) | FF-030 | 02,04 | [deletion-lifecycle-and-purge](../05-synchronization/deletion-lifecycle-and-purge.md) |
| 27.5 | WHEN a Device or Storage_Node has exceeded its Maximum_Offline_Period, THE Device or ... | INV-030 | [ADR-012](../11-decisions/ADR-012.md), [ADR-022](../11-decisions/ADR-022.md) | FF-030 | 02,04 | [deletion-lifecycle-and-purge](../05-synchronization/deletion-lifecycle-and-purge.md) |
| 27.6 | remove a Replica only after the Tombstone is committed, and SHALL NOT remove a Replica where ... | INV-014, INV-015 | [ADR-011](../11-decisions/ADR-011.md), [ADR-017](../11-decisions/ADR-017.md), [ADR-018](../11-decisions/ADR-018.md) | FF-014, FF-015 | 03,04 | [deletion-lifecycle-and-purge](../05-synchronization/deletion-lifecycle-and-purge.md) |
| 27.7 | define a governed purge command that tells the user whether the purge uses crypto-erasure or ... | n/a | n/a | n/a | 02,03 | [deletion-lifecycle-and-purge](../05-synchronization/deletion-lifecycle-and-purge.md) |
| 27.8 | WHERE Stored_Objects or key material are shared between assets, THE Blueprint SHALL treat ... | n/a | n/a | n/a | 02,03 | [deletion-lifecycle-and-purge](../05-synchronization/deletion-lifecycle-and-purge.md); [key-management](../08-security/key-management.md) |
| 27.9 | IF safe selective crypto-erasure cannot be demonstrated, THEN THE purge command SHALL explain ... | n/a | n/a | n/a | 02,03 | [deletion-lifecycle-and-purge](../05-synchronization/deletion-lifecycle-and-purge.md) |
| 27.10 | include a scenario in the Scenario_Catalog in which an offline Device re-uploads a deleted ... | n/a | n/a | n/a | 02 | [deletion-lifecycle-and-purge](../05-synchronization/deletion-lifecycle-and-purge.md); [scenario-catalog](../10-validation/scenario-catalog.md) |

n/a reasons: Invariants and Fitness_Functions `n/a`: no Invariant statement covers this criterion: it defines structure, scope or procedure, and the protective rules sit on neighbouring criteria of the same requirement. ADRs `n/a`: no ADR records a decision specific to this criterion, and the requirement-level ADRs above (if any) cover the topic as a whole.

### R28 Catalog Replication and Read Models

_Requirement-level ADRs: [ADR-006](../11-decisions/ADR-006.md), [ADR-023](../11-decisions/ADR-023.md)._

| Criterion | Summary | Invariants | ADRs | Fitness_Functions | Phases | Satisfying documents |
|---|---|---|---|---|---|---|
| 28.1 | define the Catalog as an Authority_Domain with its own Authority_Epoch. | n/a | [ADR-023](../11-decisions/ADR-023.md) | n/a | 04 | [catalog-replication](../06-storage/catalog-replication.md) |
| 28.2 | define a replication mechanism that transfers the Catalog as a consistent catalog revision, ... | n/a | [ADR-023](../11-decisions/ADR-023.md) | n/a | 04 | [catalog-replication](../06-storage/catalog-replication.md); [runbooks 01-13](../07-backup-recovery/runbooks/00-overview.md) |
| 28.3 | define a recovery and reconciliation policy for Catalog entries committed after the last ... | n/a | [ADR-023](../11-decisions/ADR-023.md) | n/a | 04 | [catalog-replication](../06-storage/catalog-replication.md); [runbooks 01-13](../07-backup-recovery/runbooks/00-overview.md) |
| 28.4 | IF a rejoin or restore leaves media without a Catalog entry, THEN THE Ecosystem design SHALL ... | INV-014 | [ADR-017](../11-decisions/ADR-017.md), [ADR-018](../11-decisions/ADR-018.md), [ADR-023](../11-decisions/ADR-023.md) | FF-014 | 04 | [catalog-replication](../06-storage/catalog-replication.md); [scenario-catalog](../10-validation/scenario-catalog.md) |
| 28.5 | IF a rejoin or restore leaves a Catalog entry without media, THEN THE Ecosystem design SHALL ... | n/a | [ADR-023](../11-decisions/ADR-023.md) | n/a | 04 | [catalog-replication](../06-storage/catalog-replication.md) |
| 28.6 | define how Device-local Catalog entries for not-yet-ingested assets move into the Hub Catalog ... | n/a | n/a | n/a | 02 | [catalog-replication](../06-storage/catalog-replication.md) |
| 28.7 | permit Read_Models, including projections, caches, indexes, snapshots and dashboards, WHERE ... | n/a | n/a | n/a | 01,06 | [domain-model](../02-architecture/domain-model.md); [catalog-replication](../06-storage/catalog-replication.md) |

n/a reasons: Invariants and Fitness_Functions `n/a`: no Invariant statement covers this criterion: it defines structure, scope or procedure, and the protective rules sit on neighbouring criteria of the same requirement. ADRs `n/a`: no ADR records a decision specific to this criterion, and the requirement-level ADRs above (if any) cover the topic as a whole.

### R29 Node and Device Lifecycle

| Criterion | Summary | Invariants | ADRs | Fitness_Functions | Phases | Satisfying documents |
|---|---|---|---|---|---|---|
| 29.1 | define lifecycle states and Governance_Kernel commands for enrolling, draining, ... | INV-010 | [ADR-013](../11-decisions/ADR-013.md) | FF-010 | 02,04 | [node-device-lifecycle](../06-storage/node-device-lifecycle.md); [device-identity](../08-security/device-identity.md); [runbooks 01-13](../07-backup-recovery/runbooks/00-overview.md) |
| 29.2 | define how a new node is authenticated and what trust it receives, using the node trust model ... | n/a | n/a | n/a | 02,04 | [node-device-lifecycle](../06-storage/node-device-lifecycle.md); [device-identity](../08-security/device-identity.md) |
| 29.3 | IF a decommission or drain would reduce the verified Replica count of any asset below its ... | n/a | n/a | n/a | 04 | [node-device-lifecycle](../06-storage/node-device-lifecycle.md) |
| 29.4 | define the Data_Preservation_Guarantee for each Operating_Mode transition and each node ... | n/a | n/a | n/a | 04 | [operating-modes](../02-architecture/operating-modes.md); [node-device-lifecycle](../06-storage/node-device-lifecycle.md) |
| 29.5 | define the replacement of failed hardware as a procedure that restores the Replica count from ... | n/a | n/a | n/a | 04 | [node-device-lifecycle](../06-storage/node-device-lifecycle.md) |

n/a reasons: Invariants and Fitness_Functions `n/a`: no Invariant statement covers this criterion: it defines structure, scope or procedure, and the protective rules sit on neighbouring criteria of the same requirement. ADRs `n/a`: no ADR records a decision specific to this criterion.

### R30 Offline Operation, Versioning and Migration

_Requirement-level ADRs: [ADR-006](../11-decisions/ADR-006.md)._

| Criterion | Summary | Invariants | ADRs | Fitness_Functions | Phases | Satisfying documents |
|---|---|---|---|---|---|---|
| 30.1 | define the capabilities of Mode A with no network and of Mode B Devices with no reachable Hub, ... | n/a | n/a | n/a | 01,02 | [offline-versioning-migration](../05-synchronization/offline-versioning-migration.md) |
| 30.2 | NOT: assume that Devices are always online or that all media resides on a local filesystem. | n/a | n/a | n/a | 01 | [offline-versioning-migration](../05-synchronization/offline-versioning-migration.md) |
| 30.3 | define a versioning scheme for the Catalog schema, the synchronization protocol and the backup ... | n/a | n/a | n/a | 01,02,03 | [offline-versioning-migration](../05-synchronization/offline-versioning-migration.md) |
| 30.4 | define upgrade and data migration procedures that require a VALIDATED Recovery_Point or an ... | n/a | n/a | n/a | 03 | [offline-versioning-migration](../05-synchronization/offline-versioning-migration.md) |
| 30.5 | define how exported data remains readable without the Ecosystem software, including the file ... | n/a | n/a | n/a | 03 | [offline-versioning-migration](../05-synchronization/offline-versioning-migration.md) |

n/a reasons: Invariants and Fitness_Functions `n/a`: no Invariant statement covers this criterion: it defines structure, scope or procedure, and the protective rules sit on neighbouring criteria of the same requirement. ADRs `n/a`: no ADR records a decision specific to this criterion, and the requirement-level ADRs above (if any) cover the topic as a whole.

### R31 Scenario Catalog

| Criterion | Summary | Invariants | ADRs | Fitness_Functions | Phases | Satisfying documents |
|---|---|---|---|---|---|---|
| 31.1 | include a Scenario_Catalog in docs/10-validation in which each scenario has an identifier, ... | n/a | n/a | n/a | 00 | [scenario-catalog](../10-validation/scenario-catalog.md) |
| 31.2 | include a media-model scenario for each of: RAW plus JPEG with a reliable capture ... | n/a | n/a | n/a | 00 | [scenario-catalog](../10-validation/scenario-catalog.md) |
| 31.3 | include a scenario in which a Hub disk fails after an Ingest_Receipt and before a ... | n/a | n/a | n/a | 00 | [scenario-catalog](../10-validation/scenario-catalog.md) |
| 31.4 | include a scenario in which an offline Device re-uploads a deleted asset and a scenario in ... | n/a | n/a | n/a | 00 | [scenario-catalog](../10-validation/scenario-catalog.md) |
| 31.5 | include one Vault leakage scenario for each surface named in Requirement 15 criterion 5. | n/a | n/a | n/a | 00 | [scenario-catalog](../10-validation/scenario-catalog.md) |
| 31.6 | include the nine failover scenarios of Requirement 11 and the three negative tests of ... | n/a | n/a | n/a | 00 | [scenario-catalog](../10-validation/scenario-catalog.md) |
| 31.7 | include a scenario for emergency restore from a COMMITTED but not VALIDATED Recovery_Point and ... | n/a | n/a | n/a | 00 | [scenario-catalog](../10-validation/scenario-catalog.md) |

n/a reasons: Invariants and Fitness_Functions `n/a`: no Invariant applies: documentation, research or planning deliverable, with no runtime state change to protect. ADRs `n/a`: no ADR records a decision specific to this criterion.

## 3. Checks and findings

### 3.1 Row coverage

| Check | Result |
|---|---|
| Requirements covered | 31 (R1 to R31) |
| Criteria with a row | 274 of 274 |
| Criteria with at least one Invariant | 64 |
| Criteria with at least one Fitness_Function | 64 |
| Criteria with at least one ADR | 129 |
| Criteria with a Roadmap_Phase | 274 |
| Criteria with a satisfying document (header listing) | 272 |
| Criteria satisfied by body reference only (`(ref)`) | 0 |
| Criteria with no satisfying document (GAP) | 0. Rows 23.2 and 23.3 are process criteria with scoped evidence, status Pending (see F-01, F-02 and RD-07). Row 24.5 is Pending until the Reviewer accepts the final report. |

### 3.2 Invariant chain (Requirement 16.8)

Every Active or Adopted Invariant needs an enforcement point and a Fitness_Function, or the Reviewer marks it incomplete. The enforcement point is a non-empty `enforcement_point` field in [invariants.yaml](../03-governance/invariants.yaml). The task 17.2 consistency check verifies the field contents. This table shows the Fitness_Function, first-enforcement phase and criteria of each Invariant.

| Invariant | Status | Fitness_Function | First enforced in phase | ADRs | Criteria |
|---|---|---|---|---|---|
| INV-001 | Active | FF-001 | 01 | ADR-008 | 9.3, 13.4 |
| INV-012 | Active | FF-012 | 01 | ADR-007, ADR-016 | 9.6, 9.8, 13.5 |
| INV-003 | Active | FF-003 | 02 | ADR-009 | 14.4, 14.5, 26.4 |
| INV-009 | Active | FF-009 | 02 | ADR-009, ADR-014 | 14.6, 14.9 |
| INV-006 | Active | FF-006 | 02 | ADR-012 | 26.2 |
| INV-008 | Active | FF-008 | 02 | ADR-012 | 26.3 |
| INV-004 | Active | FF-004 | 02 | ADR-013 | 15.2, 15.3 |
| INV-005 | Active | FF-005 | 02 | ADR-010 | 15.4, 15.5 |
| INV-010 | Active | FF-010 | 02 | ADR-013 | 15.11, 29.1 |
| INV-011 | Active | FF-011 | 02 | ADR-010, ADR-014 | 14.7, 15.5, 15.6 |
| INV-013 | Active | FF-013 | 04 | ADR-020 | 10.6 |
| INV-014 | Active | FF-014 | 04 | ADR-017, ADR-018 | 10.9, 12.6, 27.6, 28.4 |
| INV-018 | Active | FF-018 | 04 | ADR-020 | 10.8 |
| INV-023 | Active | FF-023 | 04 | ADR-020 | 10.8 |
| INV-026 | Active | FF-026 | 04 | ADR-025 | 10.13, 11.9 |
| INV-002 | Active | FF-002 | 03 | ADR-011, ADR-021 | 12.8, 12.9, 12.10, 12.11 |
| INV-007 | Active | FF-007 | 03 | ADR-011, ADR-021 | 12.2 (also requirement-level: R3) |
| INV-015 | Active | FF-015 | 03 | ADR-011, ADR-018 | 12.2, 12.3, 27.6 |
| INV-017 | Active | FF-017 | 03 | ADR-021, ADR-023 | 12.5, 12.10, 12.27 |
| INV-020 | Active | FF-020 | 03 | ADR-011, ADR-021 | 12.2, 12.3 |
| INV-024 | Active | FF-024 | 03 | ADR-021 | 12.12, 12.14, 12.17, 12.27 |
| INV-027 | Active | FF-027 | 03 | ADR-011, ADR-021 | 12.3, 12.4 |
| INV-028 | Active | FF-028 | 03 | ADR-021 | 12.14, 12.15, 12.27 |
| INV-016 | Active | FF-016 | 01 | ADR-019, ADR-021 | 10.3, 10.4 |
| INV-019 | Active | FF-019 | 04 | ADR-022 | 2.5, 11.1, 11.9 |
| INV-021 | Active | FF-021 | 04 | ADR-022, ADR-023 | 11.3, 11.4, 11.9, 11.10, 11.12 |
| INV-022 | Active | FF-022 | 04 | ADR-022 | 11.13 |
| INV-025 | Active | FF-025 | 04 | ADR-021 | 10.10, 12.23 |
| INV-029 | Adopted | FF-029 | 02 | ADR-012 | 26.7, 26.10, 26.11, 26.12, 26.13 |
| INV-030 | Adopted | FF-030 | 02 | ADR-012, ADR-022 | 26.14, 27.3, 27.4, 27.5 |
| INV-031 | Retired (merged into INV-021) | n/a, checked by FF-021 | n/a | n/a | n/a (retired) |
| INV-032 | Retired (merged into INV-014) | n/a, checked by FF-014 | n/a | n/a | n/a (retired) |
| INV-033 | Adopted | FF-033 | 03 | ADR-010, ADR-021 | 15.5, 15.6, 15.7, 15.8 |
| INV-034 | Adopted | FF-034 | 03 | ADR-021 | 12.11, 12.16, 12.17 |

Result: 32 Active or Adopted Invariants, 0 without a Fitness_Function, 0 without a first-enforcement phase.

Enforcement point check: 0 Active or Adopted Invariants have an empty or missing `enforcement_point` field.

INV-001 to INV-028 plus the adopted INV-029, INV-030, INV-033 and INV-034 are in scope. INV-001 to INV-028 are in Appendix C. INV-029 onward are the candidates adopted under Requirement 16.4 and recorded in the [Invariant catalog](../03-governance/invariant-catalog.md).

### 3.3 Gaps and findings

These are reported to the Reviewer and are not corrected here, because this task changes no other document.

| # | Kind | Criterion or item | Finding | Suggested remedy |
|---|---|---|---|---|
| F-01 | Process constraint | 23.2 | A constraint on the Author (no application code, migration or dependency). No document lists it. | Attest in the final report (task 17.6). The repository holds only Markdown, YAML and the standard-library script capacity_model.py. |
| F-02 | Process constraint | 23.3 | A constraint on the Author (no destructive operation on existing files). No document lists it. | Attest in the final report (task 17.6). |
| F-03 to F-08 | Closed | 24.1 to 24.6 | Resolved by acceptance-groups, consistency-review and final-report (tasks 17.3, 17.5, 17.6). Rows 24.1 to 24.6 now point to those documents. | None. |
| F-09 | Dangling reference | 11-decisions/ADR-011.md cites 3.9 | The cited criterion does not exist in requirements.md. | Correct the header or body of that document. |

### 3.4 Open items

- Requirement 24 criteria: see the findings above. The documents for acceptance groups, the consistency review and the final report belong to tasks 17.3, 17.5 and 17.6. Re-run this matrix after they exist so that the rows resolve.
- Phase placement of criteria that the roadmap does not cite by number is derived from roadmap scope rows. The Reviewer confirms it when the roadmap is next revised.

## 4. Traceability

| Requirement | Where addressed |
|---|---|
| 16.7 | Section 2 (one row for each of the 274 criteria of R1 to R31, with Invariants, ADRs, Fitness_Functions, Roadmap_Phases and satisfying documents) |
| 16.8 | Section 3.2 (each Invariant has a Fitness_Function and a first-enforcement phase), section 3.3 (gaps reported) |

