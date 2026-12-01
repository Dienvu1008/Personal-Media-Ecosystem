# Domain Glossary

| Field | Value |
|---|---|
| Title | Domain Glossary |
| Status | Draft |
| Version | 0.1.2 |
| Last updated | 2026-11-30 |
| Linked requirements | [R9](../../.kiro/specs/personal-media-ecosystem/requirements.md) (9.1), [R21](../../.kiro/specs/personal-media-ecosystem/requirements.md) (21.8) |

This glossary is the seed of the domain glossary required by Requirement 9.1. It uses one defined term per concept (Requirement 21.8): every Blueprint document uses these terms, spelled as shown, and does not introduce synonyms. It is seeded from the Glossary of the requirements document. Later tasks extend it with bounded-context terms; the bounded context map will live in `domain-model.md` (see the [documentation index](../00-product/index.md)).

Terms are grouped by topic. Within a group, terms keep the order of the requirements Glossary.

## Blueprint and documentation

- **Blueprint**: The complete set of architecture documents produced in this phase, stored under the Docs_Repository.
- **Docs_Repository**: The `docs/` directory tree containing the Blueprint, organized from `00-product` through `12-roadmap` as listed in Requirement 21.
- **Author**: The engineer or agent producing the Blueprint.
- **Reviewer**: The human who reviews and accepts Blueprint documents.
- **Normative_Baseline**: Master Prompt V2.0 as approved, the source of the lists in Appendices A to E.
- **Research_Source**: An external reference recorded with a URL and an access date.
- **Evaluation_Table**: A comparison table with criteria, scores, a recommendation and a confidence level.
- **Assumption**: A documented statement that substitutes for missing information, recorded with an identifier and a confidence level.
- **Scenario_Catalog**: The set of named, testable scenarios defined in Requirement 31.
- **Traceability_Matrix**: A table linking requirements, Invariants, ADRs, Fitness_Functions and Roadmap_Phases.
- **ADR**: Architecture Decision Record, numbered ADR-001 through ADR-026. ADR-001 to ADR-025 are the plan of the design document. ADR-026 was added by Reviewer decision RD-02.

## Ecosystem and media model

- **Ecosystem**: The Personal Media Ecosystem, comprising all clients, hubs, Storage_Nodes, Storage_Targets, Backup_Repositories and optional cloud components.
- **Media_Asset**: The logical representation of a photo or video, identified independently of any physical file.
- **Media_Revision**: An immutable content version of a Media_Asset, including each edited variant.
- **Media_Component**: A member file of a Media_Revision, such as the still and motion parts of a Live Photo, or a RAW file and its sidecar.
- **Stored_Object**: Immutable bytes identified by content.
- **Media_Source**: The place where a Stored_Object was discovered, such as a Device, a path or an import event.
- **Original**: The initial ingested Media_Revision of a Media_Asset, whose bytes are preserved as received and are immutable after ingest. An Original carries one Provenance_Status.
- **Provenance_Status**: One of camera-original, edited-or-exported-source or unknown. The value camera-original is assigned only when evidence establishes it.
- **Catalog**: The authoritative metadata store describing Media_Assets, Media_Revisions, Replicas, policies and tombstones.
- **Tombstone**: The record of a deletion that carries the asset and revision identity, the Authority_Epoch and the deletion time.
- **AI_Provenance**: Recorded information identifying the model, version, parameters, inputs, confidence, timestamp, source revision, processing node and review status of an AI result.

## Nodes, storage and roles

- **Replica**: A copy of a Stored_Object on one Storage_Node or Storage_Target.
- **Device**: A phone, tablet or computer running an Ecosystem client. A Device is a client and holds no authority lease.
- **Storage_Node**: A participant that runs Ecosystem software and can take part in verification, scrubbing and authority handling, such as a PC or a NAS running the Ecosystem agent.
- **Storage_Target**: A passive endpoint without Ecosystem software, such as an object-store bucket, a file share or an external disk, described by a Capability_Descriptor.
- **Capability_Descriptor**: The record of what a Storage_Node or Storage_Target can do: server-side verification, Authority_Epoch enforcement, immutability and versioning.
- **Backup_Repository**: A role played by a Storage_Node or Storage_Target that holds Recovery_Points under its own credentials and write rules.
- **Fenceable**: A property of a Storage_Node or Storage_Target that can reject a write carrying an outdated Authority_Epoch. A Storage_Target is non-fenceable unless its Capability_Descriptor states otherwise.
- **Hub**: A Storage_Node that a Policy configures to coordinate indexing and synchronization for other Devices.
- **NAS**: Network-attached storage device. A NAS has no inherent authority in the Ecosystem.
- **Policy**: Configuration that assigns roles and capabilities to Devices and Storage_Nodes.
- **Operating_Mode**: One of Mode A Standalone Device, Mode B Primary Media Hub, Mode C Multi-Node Storage or Mode D NAS/Distributed Storage Ecosystem.
- **Failure_Domain**: A set of components that can fail together, such as a disk, a host, a power circuit, a site, an administrative credential or a provider account.
- **Disk_Redundancy**: RAID or equivalent disk-level redundancy within one Storage_Node. Disk_Redundancy is not a backup.
- **Erasure_Coding**: Parity-based distribution of data across nodes, excluded from the MVP unless justified by an ADR.

## Subsystems and processing

- **Device_Synchronization**: The subsystem that propagates metadata and media state between Devices and Hubs.
- **Storage_Replication**: The subsystem that maintains the required number of verified Replicas across Storage_Nodes.
- **Backup_Subsystem**: The independent subsystem that creates versioned, restorable Recovery_Points. The Backup_Subsystem is distinct from Device_Synchronization and Storage_Replication.
- **Domain_Core**: The deterministic business-logic layer that defines aggregates and their local Invariants.
- **Governance_Kernel**: The pipeline of command, policy, decision, execution, verification, commit and audit that decides cross-aggregate and cross-subsystem state changes and operates the Commit_Gates.
- **Commit_Gate**: A verification checkpoint in the Governance_Kernel that must pass before a state change is committed.
- **Read_Model**: A projection, cache, index, snapshot or dashboard derived from authoritative data. A Read_Model identifies its source of truth, is never an authoritative writer, has a defined staleness limit and can be rebuilt.

## Governance and engineering rules

- **Invariant**: A rule that the Ecosystem must never violate. The 28 candidate Invariants INV-001 to INV-028 are listed in Appendix C, together with proposed candidates from INV-029 onward. Of these, INV-029, INV-030, INV-033 and INV-034 are adopted (AM-08). INV-031 and INV-032 are retired and merged into INV-021 and INV-014 (AM-06, AM-07).
- **Invariants_Spec**: The `invariants.yaml` file that expresses Invariants in a machine-readable schema.
- **Fitness_Function**: An automated or reviewable check that measures whether the architecture conforms to an Invariant or quality goal.
- **Engineering_Rule**: One of the 25 rules ER-01 to ER-25 listed in Appendix D.

## Protection, privacy and recovery

- **Protection_Tier**: One of Standard, Important or Critical, each with defined replica, backup, retention, validation and verification policies.
- **Privacy_Class**: One of Normal, Hidden or Vault. A Privacy_Class is independent of the Protection_Tier, and a Vault asset satisfies the rules of both.
- **Vault**: The Privacy_Class with its own encryption and access rules, distinct from Hidden and from the Archive area.
- **RPO**: Recovery Point Objective, the maximum tolerated data-loss window.
- **RTO**: Recovery Time Objective, the maximum tolerated time to restore service.
- **Consistent_Cut**: A catalog snapshot and a media manifest that refer to the same catalog revision, with every referenced object present in the Backup_Repository.
- **Recovery_Point**: A point-in-time backup state with the lifecycle RUNNING, TRANSFERRED, VERIFIED, COMMITTED, VALIDATED or INVALID defined in Requirement 12. Only a Recovery_Point in state VALIDATED is a validated recovery source.
- **Ingest_Receipt**: The acknowledgement that a Hub has durably staged and checksum-verified content received from a Device. An Ingest_Receipt is a transport acknowledgement and is not evidence of protection.
- **Protection_Receipt**: The Hub-issued record defined in Requirement 26 that states the Protection_Tier minimum is met for an asset revision.
- **Interim_Backup**: The independent, non-deletion-propagating copy required by Roadmap Phase 02 before the full Backup_Subsystem exists.
- **Time_At_Risk**: The period in which an asset has fewer verified Replicas than its Protection_Tier minimum.
- **Data_Preservation_Guarantee**: The statement that no Original and no committed metadata is lost or made unreachable by a transition.

## Authority and synchronization

- **Split_Brain**: A condition in which two or more nodes each believe they are the sole authority for the same Authority_Domain.
- **Authority_Domain**: A named scope of writes with exactly one write authority at a time, such as the catalog, media objects or a Backup_Repository.
- **Authority_Epoch**: A monotonically increasing number that identifies the current holder of an Authority_Domain and is carried on every write command.
- **Maximum_Offline_Period**: A configurable limit on how long a Device or Storage_Node may remain offline and still synchronize without reconciliation. Separate values exist for Devices and Storage_Nodes.

## Capacity, planning and roadmap

- **Capacity_Model**: The reproducible calculation artifact that estimates storage, network, time and compute needs.
- **Library_Scenario**: One of Small (10k photos, 500 videos), Medium (50k, 2k), Large (200k, 10k) or Very Large (1M, 50k).
- **Roadmap_Phase**: One of Phase 00 through Phase 08 of the dependency-aware roadmap defined in Requirement 19.
- **MVP_A**: Local Library plus One Hub.
- **MVP_B**: Local Library plus Multi-Node Protection.
