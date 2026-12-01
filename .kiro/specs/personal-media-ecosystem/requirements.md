# Requirements Document

## Introduction

The Personal Media Ecosystem is a local-first universal photo and video manager combined with a distributed personal media storage system. It targets Android, iOS, Windows, macOS, Linux, NAS devices and optional cloud storage.

The current phase is Architecture Research and Engineering Planning. The output of this phase is a docs-first architecture blueprint. No application code, database migrations, dependency installation or destructive operation is part of this phase. The requirements below therefore describe the documentation artifacts, the research, the architectural decisions and the quality gates that the blueprint must contain. They also describe the behavior the future system must be designed to exhibit, so that each design decision can be traced to a requirement.

Product principles that every deliverable must respect: local-first, privacy-by-design, deterministic domain core, optional cloud, multi-device, multi-node storage, integrity and recoverability by design, "AI proposes; deterministic systems decide and enforce", modularity, docs-first, incremental delivery and avoidance of overengineering.

Normative sources: Requirement 25 and Appendices A to E fix the lists that this document refers to (14 logical layers, storage topologies A to F, 28 candidate Invariants, 25 engineering rules and 13 disaster recovery scenarios). Appendix F is the amendment log. Appendix G maps the approved review findings to requirement IDs. Items under "Deferred Capabilities and Future Considerations" do not bind the MVP.

## Glossary

- **Blueprint**: The complete set of architecture documents produced in this phase, stored under the Docs_Repository.
- **Docs_Repository**: The `docs/` directory tree containing the Blueprint, organized from `00-product` through `12-roadmap` as listed in Requirement 21.
- **Author**: The engineer or agent producing the Blueprint.
- **Reviewer**: The human who reviews and accepts Blueprint documents.
- **Ecosystem**: The Personal Media Ecosystem, comprising all clients, hubs, Storage_Nodes, Storage_Targets, Backup_Repositories and optional cloud components.
- **Media_Asset**: The logical representation of a photo or video, identified independently of any physical file.
- **Media_Revision**: An immutable content version of a Media_Asset, including each edited variant.
- **Media_Component**: A member file of a Media_Revision, such as the still and motion parts of a Live Photo, or a RAW file and its sidecar.
- **Stored_Object**: Immutable bytes identified by content.
- **Media_Source**: The place where a Stored_Object was discovered, such as a Device, a path or an import event.
- **Original**: The initial ingested Media_Revision of a Media_Asset, whose bytes are preserved as received and are immutable after ingest. An Original carries one Provenance_Status.
- **Provenance_Status**: One of camera-original, edited-or-exported-source or unknown. The value camera-original is assigned only when evidence establishes it.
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
- **Device_Synchronization**: The subsystem that propagates metadata and media state between Devices and Hubs.
- **Storage_Replication**: The subsystem that maintains the required number of verified Replicas across Storage_Nodes.
- **Backup_Subsystem**: The independent subsystem that creates versioned, restorable Recovery_Points. The Backup_Subsystem is distinct from Device_Synchronization and Storage_Replication.
- **Disk_Redundancy**: RAID or equivalent disk-level redundancy within one Storage_Node. Disk_Redundancy is not a backup.
- **Erasure_Coding**: Parity-based distribution of data across nodes, excluded from the MVP unless justified by an ADR.
- **Domain_Core**: The deterministic business-logic layer that defines aggregates and their local Invariants.
- **Governance_Kernel**: The pipeline of command, policy, decision, execution, verification, commit and audit that decides cross-aggregate and cross-subsystem state changes and operates the Commit_Gates.
- **Commit_Gate**: A verification checkpoint in the Governance_Kernel that must pass before a state change is committed.
- **Invariant**: A rule that the Ecosystem must never violate. The 28 candidate Invariants INV-001 to INV-028 are listed in Appendix C, together with proposed candidates from INV-029 onward.
- **Invariants_Spec**: The `invariants.yaml` file that expresses Invariants in a machine-readable schema.
- **Fitness_Function**: An automated or reviewable check that measures whether the architecture conforms to an Invariant or quality goal.
- **Traceability_Matrix**: A table linking requirements, Invariants, ADRs, Fitness_Functions and Roadmap_Phases.
- **ADR**: Architecture Decision Record, numbered ADR-001 through ADR-025.
- **Engineering_Rule**: One of the 25 rules ER-01 to ER-25 listed in Appendix D.
- **Protection_Tier**: One of Standard, Important or Critical, each with defined replica, backup, retention, validation and verification policies.
- **Privacy_Class**: One of Normal, Hidden or Vault. A Privacy_Class is independent of the Protection_Tier, and a Vault asset satisfies the rules of both.
- **Vault**: The Privacy_Class with its own encryption and access rules, distinct from Hidden and from the Archive area.
- **Failure_Domain**: A set of components that can fail together, such as a disk, a host, a power circuit, a site, an administrative credential or a provider account.
- **RPO**: Recovery Point Objective, the maximum tolerated data-loss window.
- **RTO**: Recovery Time Objective, the maximum tolerated time to restore service.
- **Split_Brain**: A condition in which two or more nodes each believe they are the sole authority for the same Authority_Domain.
- **Authority_Domain**: A named scope of writes with exactly one write authority at a time, such as the catalog, media objects or a Backup_Repository.
- **Authority_Epoch**: A monotonically increasing number that identifies the current holder of an Authority_Domain and is carried on every write command.
- **Catalog**: The authoritative metadata store describing Media_Assets, Media_Revisions, Replicas, policies and tombstones.
- **Read_Model**: A projection, cache, index, snapshot or dashboard derived from authoritative data. A Read_Model identifies its source of truth, is never an authoritative writer, has a defined staleness limit and can be rebuilt.
- **Consistent_Cut**: A catalog snapshot and a media manifest that refer to the same catalog revision, with every referenced object present in the Backup_Repository.
- **Recovery_Point**: A point-in-time backup state with the lifecycle RUNNING, TRANSFERRED, VERIFIED, COMMITTED, VALIDATED or INVALID defined in Requirement 12. Only a Recovery_Point in state VALIDATED is a validated recovery source.
- **Ingest_Receipt**: The acknowledgement that a Hub has durably staged and checksum-verified content received from a Device. An Ingest_Receipt is a transport acknowledgement and is not evidence of protection.
- **Protection_Receipt**: The Hub-issued record defined in Requirement 26 that states the Protection_Tier minimum is met for an asset revision.
- **Interim_Backup**: The independent, non-deletion-propagating copy required by Roadmap Phase 02 before the full Backup_Subsystem exists.
- **Tombstone**: The record of a deletion that carries the asset and revision identity, the Authority_Epoch and the deletion time.
- **Maximum_Offline_Period**: A configurable limit on how long a Device or Storage_Node may remain offline and still synchronize without reconciliation. Separate values exist for Devices and Storage_Nodes.
- **Time_At_Risk**: The period in which an asset has fewer verified Replicas than its Protection_Tier minimum.
- **Data_Preservation_Guarantee**: The statement that no Original and no committed metadata is lost or made unreachable by a transition.
- **Normative_Baseline**: Master Prompt V2.0 as approved, the source of the lists in Appendices A to E.
- **Scenario_Catalog**: The set of named, testable scenarios defined in Requirement 31.
- **AI_Provenance**: Recorded information identifying the model, version, parameters, inputs, confidence, timestamp, source revision, processing node and review status of an AI result.
- **Research_Source**: An external reference recorded with a URL and an access date.
- **Evaluation_Table**: A comparison table with criteria, scores, a recommendation and a confidence level.
- **Assumption**: A documented statement that substitutes for missing information, recorded with an identifier and a confidence level.
- **Capacity_Model**: The reproducible calculation artifact that estimates storage, network, time and compute needs.
- **Library_Scenario**: One of Small (10k photos, 500 videos), Medium (50k, 2k), Large (200k, 10k) or Very Large (1M, 50k).
- **Roadmap_Phase**: One of Phase 00 through Phase 08 of the dependency-aware roadmap defined in Requirement 19.
- **MVP_A**: Local Library plus One Hub.
- **MVP_B**: Local Library plus Multi-Node Protection.

## Requirements

### Requirement 1: Product Vision and Principles

**User Story:** As a Reviewer, I want a clear product vision and set of principles, so that every later decision can be checked against shared intent.

#### Acceptance Criteria

1. THE Blueprint SHALL include a product vision document in `docs/00-product` that defines the Universal Photo and Video Manager capability and the Distributed Personal Media Storage capability as two separate product capabilities.
2. THE product vision document SHALL state each of these principles with a one-paragraph rationale: local-first, privacy-by-design, deterministic Domain_Core, optional cloud, multi-device, multi-node storage, integrity and recoverability by design, "AI proposes; deterministic systems decide and enforce", modularity, docs-first, incremental delivery and avoidance of overengineering.
3. THE product vision document SHALL list non-goals for the current phase, including that no application code is written.
4. THE product vision document SHALL identify target user personas and the platforms Android, iOS, Windows, macOS, Linux and NAS.
5. WHEN a later Blueprint document proposes a design that conflicts with a stated principle, THE document SHALL record the conflict and the justification in an ADR that lists the affected principles.

### Requirement 2: Operating Models and Role Assignment

**User Story:** As a home user, I want to start with one device and grow into a multi-node setup, so that the system fits my current hardware.

#### Acceptance Criteria

1. THE Blueprint SHALL define Mode A Standalone Device, Mode B Primary Media Hub, Mode C Multi-Node Storage and Mode D NAS/Distributed Storage Ecosystem, each with its participants, data flow, supported capabilities and limitations.
2. THE Blueprint SHALL define every role and capability as the result of Policy and configuration, and SHALL list every role that a Policy can assign.
3. THE Blueprint SHALL state that a NAS has no inherent authority and receives authority only through Policy.
4. THE Blueprint SHALL define the permitted transitions between Operating_Modes and the Data_Preservation_Guarantee of each transition.
5. IF a Policy assigns write authority for the same Authority_Domain to more than one node, THEN THE Governance_Kernel design SHALL specify that the Policy is rejected before activation.

### Requirement 3: Subsystem Separation

**User Story:** As an architect, I want Device Synchronization, Storage Replication, Backup, Disk Redundancy and Erasure Coding kept distinct, so that failure of one concern does not silently weaken another.

#### Acceptance Criteria

1. THE Blueprint SHALL define Device_Synchronization, Storage_Replication, Backup_Subsystem, Disk_Redundancy and Erasure_Coding as separate subsystems, each with its own purpose, data model, failure modes and protection guarantees.
2. THE Blueprint SHALL include a comparison table that states, for each of the five subsystems, which failures the subsystem protects against and which failures the subsystem does not protect against.
3. THE Blueprint SHALL state that Disk_Redundancy is not a backup.
4. THE Blueprint SHALL exclude Erasure_Coding from the MVP unless an ADR documents the justification, the cost and the measured benefit.
5. WHEN a Blueprint document describes a feature, THE document SHALL name the single subsystem that owns the feature, except for operations listed in the boundary-contract table of criterion 7.
6. THE Blueprint SHALL assign to each component the responsibilities of at most one of the five subsystems.
7. THE Blueprint SHALL include a boundary-contract table that lists every operation crossing subsystem boundaries with its initiating subsystem, the owning subsystem of each step and the event, command or receipt that passes ownership, and SHALL cover at least these operations: ingest offer and Ingest_Receipt, ingest command, protection assignment, Replica verified or degraded, backup eligibility and Consistent_Cut request, Recovery_Point committed or validated, Protection_Receipt, Authority_Epoch on writes, deletion and Tombstone propagation, repair using a backup as source, restore reconciliation, access revocation, AI annotation proposal and Privacy_Class change.
8. THE Blueprint SHALL define the ingestion path from a Device to a Hub as specified in Requirement 26.

### Requirement 4: Competitive and Technology Research

**User Story:** As a Reviewer, I want sourced research on existing products and storage systems, so that design choices build on proven approaches.

#### Acceptance Criteria

1. THE Blueprint SHALL include a research document in `docs/01-research` for each of these products: Google Photos, Apple Photos, Immich, PhotoPrism, LibrePhotos, digiKam, Nextcloud Photos, Syncthing, TrueNAS, OpenMediaVault, Unraid, ZFS, Btrfs, Ceph and MinIO.
2. EACH product research document SHALL cover architecture, data model, storage, replication, backup, integrity, security, limitations, lessons and mistakes to avoid, and SHALL mark a dimension as not applicable with a reason where the product has no such feature.
3. THE Blueprint SHALL include a research document on at least two existing backup or snapshot systems selected and justified by the Author.
4. THE Blueprint SHALL include a storage-protection comparison that covers RAID 1, RAID 5, RAID 6 and RAID 10, ZFS, Storage Spaces and Btrfs profiles, including rebuild risk, and a comparison of Erasure_Coding against full copies.
5. THE Blueprint SHALL include a cloud storage research document covering S3, GCS and Azure Blob, including durability claims, availability, consistency, cost model, egress, immutability features, API compatibility and the conditional-write capabilities of each provider.
6. THE Blueprint SHALL record each Research_Source with its URL and access date.
7. THE Blueprint SHALL label every research claim as exactly one of Documented, Observed, Inferred or Unverified, and SHALL give the observation method for Observed claims and the reasoning for Inferred claims.
8. THE Blueprint SHALL NOT assert the internal architecture of a closed-source product as fact, and SHALL record provider durability figures as provider claims.
9. THE research documents SHALL end each product entry with lessons that the Ecosystem adopts, lessons that the Ecosystem rejects and the reason for each.
10. IF a Research_Source is unavailable at access time, THEN THE Author SHALL record the failure and the date, and mark dependent claims as Unverified.

### Requirement 5: Platform Capability Matrix

**User Story:** As a mobile and desktop engineer, I want a platform capability matrix, so that planned features are feasible on each operating system.

#### Acceptance Criteria

1. THE Blueprint SHALL include a platform capability matrix in `docs/01-research` covering Android, iOS, Windows, macOS, Linux and NAS.
2. THE platform capability matrix SHALL cover media access, background execution, file-system access, networking, storage-permission model, push or wake mechanisms and power constraints.
3. THE platform capability matrix SHALL cover Android MediaStore, Storage Access Framework and WorkManager, and iOS PhotoKit and BackgroundTasks, and SHALL state each documented limit as a quantity or a named restriction with a Research_Source.
4. THE platform capability matrix SHALL assign each cell a status of supported, partially supported, unsupported or unverified, with a Research_Source.
5. WHEN a planned capability is partially supported or unsupported on a platform, THE Blueprint SHALL record the fallback behavior or the platform-specific limitation.

### Requirement 6: Technology Evaluation

**User Story:** As a technical lead, I want evaluated technology options with recommendations, so that ADRs rest on evidence.

#### Acceptance Criteria

1. THE Blueprint SHALL include Evaluation_Tables in `docs/01-research` for UI technology (native, Flutter, hybrid), shared core technology (Rust, FFI, UniFFI, flutter_rust_bridge), database (SQLite, FTS5, WAL mode, vector search, PostgreSQL), networking, storage and AI runtime (ONNX, Core ML, ML Kit, OpenCV, Tesseract).
2. THE Author SHALL define the evaluation criteria and their weights in each Evaluation_Table before scoring the options.
3. EACH Evaluation_Table SHALL contain a recommendation and a confidence level of low, medium or high with the reason for that level.
4. EACH Evaluation_Table SHALL cite Research_Sources for every scored claim.
5. WHEN an Evaluation_Table recommendation selects a technology, THE Blueprint SHALL link the recommendation to the corresponding ADR.
6. THE Blueprint SHALL record the conditions under which each recommendation should be revisited.

### Requirement 7: System Context and Logical Architecture

**User Story:** As an architect, I want a system context and a layered logical architecture, so that responsibilities and dependencies are explicit.

#### Acceptance Criteria

1. THE Blueprint SHALL include a system context diagram in `docs/02-architecture` showing users, Devices, Hubs, Storage_Nodes, Storage_Targets, Backup_Repositories, optional cloud and external services.
2. THE Blueprint SHALL define the 14-layer logical architecture listed in Appendix A, with each layer having a responsibility statement, owned data, allowed dependencies and prohibited dependencies.
3. THE Blueprint SHALL include a layer dependency table that marks every ordered pair of layers as allowed or prohibited, so that a Reviewer can check each dependency mechanically.
4. THE logical architecture SHALL allow dependencies from outer layers toward the Domain_Core only, SHALL permit the Synchronization, Replication, Backup and Recovery, and Integrity and Repair layers to interact only through the contracts of Requirement 3 criterion 7, and SHALL apply dependency inversion for the Storage Abstraction layer.
5. THE Blueprint SHALL include an evaluation of modular monolith versus microservices that applies the same criteria to both options and records the recommendation and confidence.
6. WHERE the evaluation shows that a modular monolith meets every documented requirement and quality target, THE Blueprint SHALL recommend the modular monolith.
7. THE Blueprint SHALL document each module boundary and the public interface exposed by each module, and SHALL list the modules.
8. THE Blueprint SHALL state that the Domain_Core defines aggregates and their local Invariants and that the Governance_Kernel decides cross-aggregate and cross-subsystem changes and operates the Commit_Gates.

### Requirement 8: Deployment Topologies and Recovery Objectives

**User Story:** As a home user, I want deployment topologies with stated recovery targets, so that I can choose a setup that matches my tolerance for data loss and downtime.

#### Acceptance Criteria

1. THE Blueprint SHALL document these deployment topologies in `docs/02-architecture`: standalone, single hub, primary plus secondary PC, PC plus NAS, primary plus secondary plus backup, multi-site and optional cloud.
2. THE Blueprint SHALL map each deployment topology to one or more storage topologies of Appendix B.
3. EACH deployment topology SHALL state its components, Failure_Domains, RPO, RTO, protected failure scenarios, unprotected failure scenarios and recovery procedure.
4. EACH RPO and RTO value SHALL be linked to Capacity_Model inputs or marked as an Assumption with a confidence level.
5. THE Blueprint SHALL state the conditions under which the optional cloud component is enabled and SHALL list the data classes, among Originals, derived content, Catalog data, encrypted backups, AI data and telemetry, that may leave the local network.
6. WHERE the optional cloud component is disabled, THE Blueprint SHALL list every capability and show for each that the capability has no dependency on the cloud component.

### Requirement 9: Domain Model

**User Story:** As a domain engineer, I want a precise domain model, so that media, storage, sync, backup, security and AI concerns do not leak into one another and edits, pairs and duplicates are represented without ambiguity.

#### Acceptance Criteria

1. THE Blueprint SHALL include a domain glossary and bounded context map in `docs/02-architecture` covering the media, storage, sync, backup, security and AI domains.
2. THE Blueprint SHALL define Media_Asset, Media_Revision, Media_Component, Stored_Object, Media_Source and Replica, and the relationships among them, without prescribing one mapping in the requirements.
3. THE Blueprint SHALL define Original as the initial ingested Media_Revision, preserved byte for byte as received and immutable after ingest, and SHALL record for each Original its Media_Source and a Provenance_Status of camera-original, edited-or-exported-source or unknown.
4. IF the evidence available at ingest does not establish camera-original status, THEN THE Ecosystem design SHALL record the Provenance_Status as unknown or edited-or-exported-source and SHALL NOT claim camera-original.
5. THE Blueprint SHALL define these pairing outcomes: one Media_Asset with several Media_Components where a reliable capture relationship is established, two Media_Assets with a recorded relationship, a user-confirmed pairing, and an uncertain pairing awaiting review.
6. IF the only evidence for a relationship between files is similar filename, timestamp or dimensions, THEN THE Ecosystem design SHALL record an uncertain pairing awaiting review and SHALL NOT merge the files.
7. THE Blueprint SHALL define deterministic pairing rules, derived from available metadata and provenance, for RAW plus JPEG, Live Photos, Motion Photos and sidecar files, each rule with a scenario in the Scenario_Catalog.
8. THE Ecosystem design SHALL NOT merge two logically distinct Media_Assets solely because their content checksums match, and SHALL apply a recorded rule and, where the rule is not deterministic, a user confirmation.
9. EACH bounded context SHALL list its aggregates, aggregate roots, owned data, domain events and the upstream and downstream relationships to other contexts.
10. EACH aggregate SHALL list the Invariants that the aggregate enforces.
11. THE Blueprint SHALL define state machines for Media_Asset, Replica, sync session, backup run, Recovery_Point and AI job, with states, transitions, guards and terminal states, where the Recovery_Point state machine uses the states of Requirement 12.
12. IF a state machine contains a transition without a guard, THEN THE Reviewer SHALL record the state machine as incomplete.
13. THE Blueprint SHALL assign each item of authoritative data to exactly one owning bounded context and exactly one write-authority rule per Authority_Domain, and SHALL distinguish ownership (which context defines the rules) from write authority (which node may commit under an Authority_Epoch).
14. THE Blueprint SHALL list every Read_Model with its source of truth, rebuild procedure and staleness limit, and SHALL state that a Read_Model is not an authoritative writer and cannot enforce a domain Invariant independently of its source of truth.

### Requirement 10: Distributed Storage Architecture

**User Story:** As a user with multiple machines, I want a defined distributed storage design, so that my originals are held in the right number of verified copies.

#### Acceptance Criteria

1. THE Blueprint SHALL define Storage_Node roles, Storage_Target types and the Capability_Descriptor of each in `docs/06-storage`, and SHALL mark each provider capability as unverified until a Research_Source confirms it.
2. THE Blueprint SHALL define the storage topologies A through F of Appendix B, each with participants, Failure_Domains, advantages, limitations and suitable Library_Scenarios.
3. THE Blueprint SHALL define a replica placement Policy that maps each Protection_Tier (Standard, Important, Critical) to a minimum verified Replica count, a Failure_Domain spread, a backup requirement, retention, encryption at rest and between nodes, RPO and RTO targets, a validation policy, a scrub cadence, a restore-drill cadence, a default assignment and the exceptions allowed.
4. THE Blueprint SHALL treat tier assignment and tier change as Governance_Kernel commands that trigger a protection compliance re-evaluation, and SHALL keep Privacy_Class separate from Protection_Tier.
5. THE Blueprint SHALL define replication modes, including their ordering guarantees, conflict handling and failure behavior.
6. THE Blueprint SHALL define a Replica state machine with at least the states MISSING, PENDING, TRANSFERRING, VERIFYING, HEALTHY, STALE, SUSPECT, CORRUPTED and REPAIRING, in which a Replica becomes HEALTHY only after integrity verification succeeds.
7. THE Blueprint SHALL define integrity verification and scrubbing, including checksum algorithm choice, scrub schedule, scrub resource limits and handling of detected corruption.
8. WHEN corruption is detected in a Replica, THE Storage_Replication design SHALL quarantine the corrupt Replica, SHALL repair it only from a source Replica whose integrity has been verified and whose revision matches, and SHALL retain the corrupt copy until a verified replacement exists.
9. THE Storage_Replication design SHALL NOT remove the last verified Replica of a Stored_Object during repair, tier change or node removal.
10. WHEN the number of verified Replicas of an asset falls below its Protection_Tier minimum, THE Storage_Replication design SHALL raise an alert, move the asset to a priority repair queue and report the Time_At_Risk.
11. THE Blueprint SHALL define handling for these failure scenarios: disk failure, node loss, node offline beyond its Maximum_Offline_Period, silent corruption, full disk, network partition, accidental deletion and wrong-node reconnection, and SHALL reference Requirement 11 for the rejoin procedure.
12. THE Blueprint SHALL define a storage abstraction boundary that isolates the Domain_Core from local disk, NAS share and cloud object-store details.
13. THE Blueprint SHALL define a storage health model with the metrics, thresholds and alert conditions for Replica health, scrub status, capacity and node availability, and SHALL state the criteria behind each status value so that no status is reported without criteria.
14. THE Blueprint SHALL require a failure-domain declaration for every Storage_Node and Storage_Target covering disk, host, power, site, administrative credential and provider account, and SHALL record each independence claim as declared or verified.
15. THE Storage_Replication design SHALL NOT count a declared but unverified independence claim toward a Protection_Tier minimum unless a recorded exception exists.

### Requirement 11: Failover, Consistency and Split-Brain Prevention

**User Story:** As a user with a primary and a secondary node, I want predictable failover, so that two nodes never both accept conflicting writes.

#### Acceptance Criteria

1. THE Blueprint SHALL define an authority model that names the authoritative node for each Authority_Domain and each operation type in `docs/06-storage`.
2. THE Blueprint SHALL define manual, semi-automatic and automatic failover, each with trigger conditions, required confirmations and permitted Operating_Modes.
3. THE Blueprint SHALL define the use of quorum, witness, fencing, leases and Authority_Epochs, and SHALL state which of these mechanisms each topology requires and why.
4. THE Governance_Kernel design SHALL attach the current Authority_Epoch to every write command, and WHEN a Storage_Node receives a write whose Authority_Epoch is lower than the highest it has seen for that Authority_Domain, THE Storage_Node SHALL reject the write.
5. THE Blueprint SHALL treat every passive cloud object-storage Storage_Target as non-fenceable by default.
6. IF a Storage_Target is non-fenceable, THEN THE Blueprint SHALL NOT allow that Storage_Target to be the sole authoritative write destination.
7. WHERE a Storage_Node or trusted gateway enforces the Authority_Epoch before forwarding writes to a passive Storage_Target, THE Blueprint SHALL allow that Storage_Target to receive authoritative writes through that Storage_Node or gateway.
8. WHERE a cloud Storage_Target is proposed as a sole authoritative write destination, THE Blueprint SHALL require its conditional-write and fencing capabilities to be verified against authoritative provider documentation and the intended write protocol, and SHALL NOT assume identical conditional-write semantics across S3-compatible providers.
9. THE manual promotion command SHALL increment the Authority_Epoch and SHALL require a recorded attestation that the previous authority is fenced or powered off, or a confirmation of demotion by the previous authority.
10. IF the previous authority is reachable and has not confirmed demotion, THEN THE Governance_Kernel SHALL refuse the manual promotion command.
11. IF a deployment has two nodes and no witness, THEN THE Blueprint SHALL specify that automatic promotion is disabled.
12. THE Blueprint SHALL state the clock-skew bound assumed by lease rules and SHALL define lease expiry so that the holder stops writing before any other node can acquire the lease.
13. WHEN a node rejoins with a lower Authority_Epoch, THE Governance_Kernel SHALL quarantine the writes the node made after the promotion, SHALL present them for review and SHALL reconcile state before the node accepts writes.
14. THE Blueprint SHALL allow one writer lineage per Backup_Repository, and SHALL treat a restore onto a node as an authority transition that follows the manual promotion rules.
15. THE Blueprint SHALL define Devices as clients that present the current authority address and Authority_Epoch, and SHALL NOT assign leases to Devices.
16. THE Blueprint SHALL define failover acceptance tests for each topology, each with preconditions, injected fault, expected authority outcome and expected data outcome, and the test set SHALL include these nine scenarios: partition with a reachable old primary, promotion while Devices keep the old address, clock skew at the stated bound, rejoin with divergent writes, two nodes backing up to one Backup_Repository, restore onto a live system, a non-fenceable Storage_Target, an unreachable witness and a Device submitting a stale Authority_Epoch.
17. THE Blueprint SHALL define the consistency model for each Authority_Domain, stating whether the domain is strongly consistent, eventually consistent or conflict-resolved.

### Requirement 12: Backup, Versioning and Disaster Recovery

**User Story:** As a user, I want backups that survive deletion, ransomware and credential theft and that report honestly what is proven recoverable, so that I can recover my library after a serious failure.

#### Acceptance Criteria

1. THE Blueprint SHALL define the Backup_Subsystem as independent from Device_Synchronization and Storage_Replication in `docs/07-backup-recovery`.
2. WHEN a deletion occurs in a synchronized or replicated location, THE Backup_Subsystem design SHALL retain the deleted content in backup history for the retention period of the applicable Protection_Tier.
3. THE Blueprint SHALL define ransomware and credential isolation in which the credentials held by the Hub or by any synchronization or replication component cannot delete data or shorten retention in a Backup_Repository, and in which a retention change requires a separate administrative action.
4. IF a Backup_Repository cannot meet the credential isolation of criterion 3, THEN THE health model SHALL label the Backup_Repository as not ransomware-resilient.
5. THE Backup_Subsystem SHALL build each Recovery_Point as a Consistent_Cut.
6. THE Blueprint SHALL define continuous detection and repair of catalog entries without media and media without catalog entries, where repair quarantines orphaned media and never deletes it automatically.
7. THE Blueprint SHALL define retention and versioning rules for each Protection_Tier.
8. THE Backup_Subsystem SHALL record every Recovery_Point in exactly one of the states RUNNING, TRANSFERRED, VERIFIED, COMMITTED, VALIDATED or INVALID, and SHALL NOT report a state before the evidence for that state exists.
9. WHEN all objects and the catalog snapshot of a run are written to the Backup_Repository, THE Recovery_Point SHALL enter TRANSFERRED, and the Ecosystem SHALL NOT count a TRANSFERRED Recovery_Point as a backup of any asset.
10. THE Recovery_Point SHALL enter VERIFIED only after every object in its manifest has been re-read from the Backup_Repository and matched its recorded checksum, and the manifest and catalog snapshot form a Consistent_Cut.
11. THE Recovery_Point SHALL enter COMMITTED only after the manifest is written durably as the final atomic step of the run, and the Ecosystem SHALL report a COMMITTED Recovery_Point as backed up and not yet validated.
12. THE Recovery_Point SHALL enter VALIDATED only after the validation procedure of its Protection_Tier succeeds, where the procedure comprises: restoring the catalog snapshot to an isolated location and passing its integrity and referential checks against the manifest; restoring a stratified sample of objects through the production restore path with each restored object matching its checksum; and confirming that every referenced object has a verify-read result younger than the tier's maximum verification age, reusing results by content identity from earlier VALIDATED Recovery_Points.
13. THE Blueprint SHALL define the validation sampling plan with these properties: it states its assumptions of independent corruption and uniform random selection within each stratum; it treats detection probability and assumed corruption rate as parameters; it stratifies by media type, object size, Storage_Target, storage volume or Failure_Domain, ingestion age and recent changes; and it performs deterministic checksum verification of all manifest objects and catalog-consistency checks independently of the end-to-end restore sample. THE Blueprint MAY illustrate the sample size with the formula n = ln(1 - c) / ln(1 - p), which gives about 299 objects at c = 95% and p = 1% under the stated assumptions, and SHALL mark that figure as an illustrative example only.
14. IF validation fails or does not finish within the validation deadline of the tier, THEN THE Recovery_Point SHALL remain COMMITTED or become INVALID, THE Backup_Subsystem SHALL raise an alert and THE Backup_Subsystem SHALL keep the most recent VALIDATED Recovery_Point unreplaced and unpruned.
15. IF a Recovery_Point is damaged or incomplete, THEN THE Backup_Subsystem SHALL NOT let that Recovery_Point replace a previously verified Recovery_Point.
16. WHERE a COMMITTED Recovery_Point has not been validated and its objects and catalog snapshot reached VERIFIED, THE Backup_Subsystem SHALL allow a best-effort emergency restore from it, SHALL label the restore as unvalidated, SHALL NOT report the Recovery_Point as validated or proven recoverable, SHALL preserve the latest VALIDATED Recovery_Point, SHALL NOT silently replace the trusted recovery source and SHALL record the restore in the audit log.
17. THE Blueprint SHALL advertise only VALIDATED Recovery_Points as validated recovery sources.
18. THE Blueprint SHALL define, for each Protection_Tier, a validation policy (level, deadline, sampling parameters) and a restore-drill policy (scope, cadence, target environment, pass criteria) derived from the Capacity_Model, library size, change volume, recovery objectives, available hardware and benchmark results, and SHALL label each value as an Assumption with a confidence level until measured.
19. THE Blueprint SHALL define a restore architecture for the scopes file, asset, album, library, catalog, node, ecosystem and Vault, with these steps: source and target validation, free-space check, restore to a temporary location, checksum validation, catalog reconciliation, commit and audit.
20. THE Blueprint SHALL require that a restore never overwrites live data without a Governance_Kernel command and a prior snapshot of the live data.
21. THE Blueprint SHALL define, for each Protection_Tier, a target value and a minimum value for each element of the 3-2-1-1-0 model (copies, media types, off-site copy, immutable or offline copy, verification of errors), SHALL justify each numerical value by the Capacity_Model, storage cost, failure-domain design, risk tolerance and recovery objectives, and SHALL treat any illustrative values in review material as non-binding examples.
22. WHERE the minimum of a Protection_Tier is below the full 3-2-1-1-0 model, THE Blueprint SHALL record the reason and the residual risk.
23. THE Blueprint SHALL derive for each asset a compliance state of meets target, meets minimum or below minimum, and the Ecosystem SHALL NOT report an asset as fully protected unless the asset meets its Protection_Tier target.
24. THE Blueprint SHALL define the Interim_Backup as an independently recoverable copy that does not propagate deletions and that meets the applicable minimum policy, and SHALL NOT describe an unversioned mirror as ransomware-resistant or as a full backup.
25. THE Blueprint SHALL include at least 13 disaster recovery runbooks covering the scenarios of Appendix E, each with trigger, prerequisites, ordered steps, validation steps, expected RPO, expected RTO and rollback, in `docs/07-backup-recovery`.
26. THE Blueprint SHALL include an RPO and RTO matrix that lists values for each of the 13 scenarios of Appendix E and each topology.
27. THE Blueprint SHALL define these negative tests for the Recovery_Point lifecycle: a Backup_Repository with a deleted object listed in the manifest fails at VERIFIED, a catalog snapshot with a missing Replica reference fails at VALIDATED, and a failed run leaves the previous VALIDATED Recovery_Point untouched.

### Requirement 13: Media Discovery, Management and Format Support

**User Story:** As a photographer, I want robust discovery and format handling, so that my originals remain intact and my metadata stays usable.

#### Acceptance Criteria

1. THE Blueprint SHALL define media discovery per platform in `docs/04-media`, including initial scan, incremental change detection, removable media and watch-folder behavior.
2. THE Blueprint SHALL define the media management model covering import, deduplication, metadata extraction, albums, tags, favorites, timeline, search, playback, preview, map view, archive and deletion.
3. THE Blueprint SHALL define handling for HEIC, RAW, Live Photos, Motion Photos, video containers and sidecar files, including the pairing outcomes of Requirement 9.
4. WHEN indexing, thumbnail generation or metadata extraction runs, THE Ecosystem design SHALL leave Originals unmodified.
5. THE Blueprint SHALL define the deduplication approach, including exact-match and near-duplicate handling, and SHALL state which operations require user confirmation.
6. THE Blueprint SHALL define the visibility rules of the Hidden and Archive areas and SHALL refer to Requirement 15 for the security behavior of Privacy_Classes.
7. IF a file format is not supported, THEN THE Ecosystem design SHALL preserve the Original and mark the Media_Asset as unsupported for derived-content generation.

### Requirement 14: AI Intelligence

**User Story:** As a privacy-conscious user, I want AI features that are optional, local-first and auditable, so that AI suggestions never change my library without deterministic checks.

#### Acceptance Criteria

1. THE Blueprint SHALL define the AI domain with its use cases, models, runtimes and per-platform execution options in `docs/09-ai`.
2. THE Blueprint SHALL define a distributed AI job scheduler that assigns jobs to Devices or Hubs based on capability, power state, thermal state and Policy.
3. WHEN an AI component produces a result, THE Ecosystem design SHALL record AI_Provenance with that result.
4. WHEN an AI component proposes a change to library state, THE Governance_Kernel design SHALL submit the proposal as a command that passes Policy, verification and Commit_Gate checks before commit.
5. IF an AI result targets metadata that a user has confirmed, THEN THE Governance_Kernel SHALL reject the overwrite and SHALL keep the AI result as a proposal.
6. IF an AI result refers to a Media_Revision older than the current Media_Revision, THEN THE Governance_Kernel SHALL reject the result.
7. THE Blueprint SHALL define face recognition and contact-linking privacy rules, including the consent mechanism, scope and revocation, local-only processing by default, deletion of face data and exclusion from any cloud transfer without explicit user opt-in.
8. WHERE a user disables AI features, THE Ecosystem design SHALL produce the same results in the non-AI test suite as with AI features enabled.
9. WHEN a model version changes, THE Ecosystem design SHALL mark results of the previous model version as stale and SHALL schedule recomputation under Policy.

### Requirement 15: Security and Privacy

**User Story:** As a user, I want a documented threat model, Privacy_Class isolation and key management design, so that my private media stays protected on every node and in every backup.

#### Acceptance Criteria

1. THE Blueprint SHALL include a threat model in `docs/03-governance` covering assets, actors, trust boundaries, threats, mitigations and residual risks.
2. THE Blueprint SHALL define Device identity, pairing and revocation, including how a new Device is authenticated and how a lost Device is removed.
3. THE Blueprint SHALL define a node trust model in `docs/08-security` that states, for each node class (Hub, replica node, backup node, passive Storage_Target and Device), what the class may read, write and decrypt.
4. THE Blueprint SHALL define the Privacy_Classes Normal, Hidden and Vault, with visibility, encryption scope, unlock policy and replication behavior for each, and SHALL treat Vault as a Privacy_Class layered on a Protection_Tier.
5. THE Ecosystem design SHALL exclude Hidden and Vault media from the ordinary gallery, search, timeline, map view, AI pipeline and unencrypted backup, and THE Blueprint SHALL define one negative test for each of those surfaces.
6. THE Blueprint SHALL permit Vault media to be backed up only through an explicitly configured encrypted backup policy, with no plaintext Vault backup, no leakage into ordinary backup pipelines and independent protection of the recovery keys.
7. THE Blueprint SHALL define a key-recovery validation procedure for Vault backups, and the Ecosystem SHALL NOT claim recoverability of a Vault backup when the required decryption material cannot be recovered.
8. IF Vault backup is disabled or incomplete, THEN THE Ecosystem design SHALL report that state explicitly.
9. THE Blueprint SHALL define key management covering key generation, storage, rotation, backup, recovery and loss, including the outcome for the user when keys are lost.
10. THE Blueprint SHALL specify the use of vetted, standard cryptographic libraries and protocols, and SHALL NOT define custom cryptographic algorithms.
11. IF a Device is reported lost, THEN THE Ecosystem design SHALL revoke the Device credentials, refuse new sessions from the Device, invalidate its existing sessions, and exclude the Device from future synchronization and replication, including when the Device is offline at the time of revocation.
12. THE Blueprint SHALL define data-at-rest and data-in-transit protection for every node class and network path.

### Requirement 16: Governance Kernel and Invariants

**User Story:** As an architect, I want a Governance Kernel and enforceable invariants, so that critical rules are checked deterministically for every state change.

#### Acceptance Criteria

1. THE Blueprint SHALL define the Governance_Kernel pipeline stages command, policy, decision, execution, verification, commit and audit in `docs/03-governance`, with inputs, outputs and failure behavior for each stage.
2. THE Blueprint SHALL define Commit_Gates and the conditions that each gate verifies before commit, and SHALL cover at least these gates: ingest, tier assignment, deletion and purge, promotion, restore, Recovery_Point state change and Privacy_Class change.
3. THE Blueprint SHALL define the Invariants INV-001 through INV-028 of Appendix C, and each Invariant SHALL have an identifier, name, statement, rationale, domain, severity, owner module, enforcement point, validation method, negative test, recovery behavior, status, and related requirements and ADRs.
4. THE Blueprint SHALL evaluate the proposed candidates INV-029 onward of Appendix C during design and SHALL record each as adopted or rejected with a reason.
5. THE Blueprint SHALL define the `invariants.yaml` schema in `docs/03-governance` with required fields, allowed values and a validation procedure that checks field presence, identifier uniqueness and referential integrity to ADRs and requirements.
6. THE Blueprint SHALL define Fitness_Functions, each with a pass criterion, that can be evaluated by document review now and by automated checks in later phases.
7. THE Blueprint SHALL include a Traceability_Matrix in `docs/10-validation` linking each requirement to Invariants, ADRs, Fitness_Functions and Roadmap_Phases.
8. IF an Invariant has no enforcement point or no Fitness_Function, THEN THE Reviewer SHALL mark the Invariant as incomplete.
9. WHEN the Governance_Kernel records an audit entry, THE entry SHALL include command identity, actor, decision, verification result and timestamp.
10. THE Blueprint SHALL define the audit log as append-only and tamper-evident, with a retention rule, and SHALL NOT require external anchoring of the log in the MVP.

### Requirement 17: Quantitative Feasibility and Capacity Model

**User Story:** As a planner, I want calculated capacity, time and hardware estimates, so that topology and hardware recommendations rest on numbers.

#### Acceptance Criteria

1. THE Blueprint SHALL include a Capacity_Model in `docs/10-validation/capacity-performance-model.md` for the Library_Scenarios Small, Medium, Large and Very Large, each with low, base and high estimates.
2. THE Capacity_Model SHALL calculate storage use including Originals, derived content, database size, replication overhead, backup overhead, versioning overhead, usable versus raw capacity and capacity reserved for repair.
3. THE Capacity_Model SHALL calculate transfer times at 100 Mbps, 1 Gbps, 2.5 Gbps, 10 Gbps, typical Wi-Fi and typical WAN throughput.
4. THE Capacity_Model SHALL calculate initial replication time, rebuild time after node loss, full restore time, scrub duration, database size, AI processing time and Time_At_Risk after a node failure for each Library_Scenario.
5. THE Capacity_Model SHALL enumerate the hardware tiers and the Library_Scenarios that each tier supports.
6. THE Capacity_Model SHALL be reproducible, with every input, formula and assumption recorded in a committed artifact that is a spreadsheet or a script using only a standard library, so that a Reviewer can recompute each result.
7. THE Blueprint SHALL include a sensitivity analysis and a benchmark plan, and SHALL separate estimated figures from measured figures.
8. THE Blueprint SHALL define performance service level objectives for ingest, browse latency, search latency, sync latency, replication lag and restore throughput, each with a metric, a percentile, a reference dataset, a hardware tier and a benchmark method.
9. THE Blueprint SHALL label every figure derived from an Assumption with the Assumption identifier and confidence level.
10. IF a calculated result contradicts an RPO or RTO stated for a topology, THEN THE Author SHALL revise the topology or the RPO or RTO and record the change.
11. THE Blueprint SHALL include a recovery test plan in `docs/10-validation` that covers the validation policies and restore drills of Requirement 12.

### Requirement 18: Architecture Decision Records

**User Story:** As a maintainer, I want ADRs for every major decision, so that the reasons behind the architecture remain discoverable.

#### Acceptance Criteria

1. THE Blueprint SHALL include ADR-001 through ADR-025 in `docs/11-decisions`.
2. THE ADR set SHALL cover these decisions: UI, shared core, local-first versus cloud, hub versus peer-to-peer, database, asset versus replica, originals immutability, AI provenance, Vault and Privacy_Class, backup versus sync, sync protocol, hub deployment, AI runtime, face and contact privacy, deduplication, Storage_Node, replication, placement, integrity and scrubbing, backup retention, failover and authority, split-brain, storage abstraction, disaster recovery and storage health.
3. THE Blueprint SHALL include a table that maps each ADR number to its topic.
4. EACH ADR SHALL contain problem, context, constraints, decision, alternatives considered and rejected, trade-offs, consequences, status, confidence, revisit conditions, principles affected and linked Invariants and requirements.
5. WHEN an ADR supersedes another ADR, THE superseding ADR SHALL reference the superseded ADR and THE superseded ADR SHALL change status to superseded.
6. EACH ADR SHALL reference the Evaluation_Table or Research_Source on which the decision relies.

### Requirement 19: Dependency-Aware Roadmap and MVP Evaluation

**User Story:** As a project owner, I want a dependency-ordered roadmap without invented dates, so that I can plan incremental delivery and never leave valuable media on a single copy.

#### Acceptance Criteria

1. THE Blueprint SHALL define Roadmap_Phases 00 through 08 in `docs/12-roadmap`: Phase 00 Architecture, Governance, Security Foundations and Key-Management Design; Phase 01 Local Media Foundation; Phase 02 Device Synchronization, Controlled Ingestion, Protection_Receipt and Interim Independent Protection; Phase 03 Versioned Backup, Recovery and Disaster Recovery Baseline; Phase 04 Multi-Node Replication, Integrity Scrubbing, Repair and Failover; Phase 05 Cross-platform Expansion; Phase 06 Media Organization; Phase 07 AI Intelligence; Phase 08 Vault User Experience and Advanced Security and Resilience.
2. EACH Roadmap_Phase SHALL state its objective, scope, non-goals, dependencies on phases and modules, domain capabilities, Invariants, security implications, data migration, risks, deliverables, deferred work, relative complexity, acceptance criteria and exit criteria.
3. THE roadmap SHALL express relative complexity on a rubric S, M, L or XL, SHALL label each rating as an Assumption with a confidence level and SHALL contain no calendar dates or durations that lack a Research_Source or Capacity_Model basis.
4. THE roadmap SHALL ensure that no Roadmap_Phase depends on a later Roadmap_Phase, and no capability depends on a mechanism scheduled in a later phase.
5. THE roadmap SHALL schedule key-management design in Phase 00 and foundational key management and encryption before or within Phase 03, and SHALL keep the Vault user experience and advanced security features in Phase 08.
6. THE Phase 02 exit criteria SHALL require an Interim_Backup for valuable media ingested into a Hub and SHALL require that no Device cleanup feature ships before Protection_Receipt enforcement exists.
7. THE roadmap SHALL ensure that valuable media never accumulates on one Hub without an independent protection path.
8. THE roadmap SHALL ensure that full versioned backup, restore validation and the disaster recovery baseline of Phase 03 are established before the Ecosystem relies on advanced multi-node replication as its primary resilience mechanism.
9. THE Blueprint SHALL include an MVP evaluation comparing MVP_A and MVP_B on user value, risk, data-protection level, complexity and cost, and SHALL state the phase dependencies of each under the ordering of criterion 1.
10. THE MVP evaluation SHALL compare the ordering "independent backup before advanced multi-node replication" with the ordering "multi-node replication before backup" on cost and dependency, and SHALL recommend the safer incremental approach with a confidence level.
11. WHEN a Roadmap_Phase delivers a capability that depends on an Invariant, THE Roadmap_Phase exit criteria SHALL include verification of that Invariant.
12. EACH Roadmap_Phase acceptance criterion SHALL be measurable and SHALL name the evidence that demonstrates it.

### Requirement 20: Risk Register and Assumptions

**User Story:** As a Reviewer, I want a risk register and an assumptions log, so that uncertainty is visible and managed.

#### Acceptance Criteria

1. THE Blueprint SHALL include a risk register in `docs/10-validation` with, for each risk, an identifier, description, likelihood, impact, detectability, mitigation, contingency, owner role, affected Roadmap_Phase, validation method and linked ADRs or Invariants.
2. THE Blueprint SHALL include an assumptions log listing each Assumption with an identifier, statement, confidence level and the documents that depend on the Assumption.
3. WHEN information required by a deliverable is neither in the Normative_Baseline nor in a Research_Source, THE Author SHALL record an Assumption instead of leaving the gap or inventing a fact.
4. THE Blueprint SHALL disclose every unverified claim in a single index with the document location of each claim.
5. THE risk register SHALL include technical, data-loss, security, platform-policy, licensing, scope and operational risks.

### Requirement 21: Documentation Repository Structure

**User Story:** As a contributor, I want a predictable documentation layout, so that I can find and review each artifact.

#### Acceptance Criteria

1. THE Docs_Repository SHALL contain these top-level directories under `docs/`: 00-product, 01-research, 02-architecture, 03-governance, 04-media, 05-synchronization, 06-storage, 07-backup-recovery, 08-security, 09-ai, 10-validation, 11-decisions and 12-roadmap.
2. THE Docs_Repository SHALL place the Invariants_Spec, Governance_Kernel documents, Fitness_Functions and the threat model in `03-governance`, and SHALL place the Capacity_Model, performance targets, benchmark plan, risk register, Traceability_Matrix and recovery test plan in `10-validation`.
3. THE Docs_Repository SHALL place the domain model and deployment topologies in `02-architecture`, and the authority and failover documents in `06-storage`.
4. THE Blueprint SHALL record that the Master Prompt used both `07-validation` and `10-validation`, and that `10-validation` is the chosen directory.
5. THE Docs_Repository SHALL contain an index document that lists every Blueprint document with its purpose, status and owner role.
6. EACH Blueprint document SHALL contain a title, status, version, last-updated date and list of linked requirements.
7. WHEN a Blueprint document references another document, THE reference SHALL use a relative link that resolves within the Docs_Repository.
8. THE Blueprint SHALL use one defined term per concept, as defined in the domain glossary, and the consistency check of Requirement 24 SHALL review each document's terms against the glossary.

### Requirement 22: Engineering Rules

**User Story:** As a future implementer, I want explicit engineering rules, so that implementation follows the architecture and avoids known anti-patterns.

#### Acceptance Criteria

1. THE Blueprint SHALL include the 25 Engineering_Rules ER-01 through ER-25 of Appendix D in `docs/02-architecture`, each with an identifier, statement, rationale and linked Invariant or ADR.
2. THE Engineering_Rules SHALL state that AI components propose and deterministic components decide and enforce, and that Original files are immutable after ingest.
3. WHEN an ADR or design proposal violates an Engineering_Rule, THE proposal SHALL record an explicit exception with justification and Reviewer approval.

### Requirement 23: Execution Constraints for This Phase

**User Story:** As a project owner, I want strict constraints on this phase, so that research and planning cause no unintended change.

#### Acceptance Criteria

1. WHILE the project is in the Architecture Research and Engineering Planning phase, THE Author SHALL produce documentation artifacts only, where a spreadsheet or a standard-library script that implements the Capacity_Model counts as a documentation artifact.
2. WHILE the project is in the Architecture Research and Engineering Planning phase, THE Author SHALL write no application code, create no database migration and install no dependency.
3. WHILE the project is in the Architecture Research and Engineering Planning phase, THE Author SHALL perform no destructive operation on existing files.
4. WHERE a Blueprint document includes code-like content, THE content SHALL be limited to schemas, pseudocode, diagrams, calculation formulas and the calculation artifact of Requirement 17.
5. IF a deliverable requires information that is unavailable, THEN THE Author SHALL document an Assumption with a confidence level and continue.

### Requirement 24: Final Acceptance and Reporting

**User Story:** As a Reviewer, I want grouped acceptance criteria and a final report, so that I can judge completeness of the Blueprint.

#### Acceptance Criteria

1. THE Blueprint SHALL define acceptance groups A through K: A Product, B Architecture, C Domain, D Governance, E Distributed Storage, F Failover, G Backup, H Security, I Quantitative, J Execution Readiness and K Consistency.
2. EACH acceptance group SHALL list checks, and each check SHALL name a requirement ID, a Blueprint document path and the evidence type.
3. THE Blueprint SHALL include a consistency check confirming that terminology, identifiers, RPO and RTO values, Invariant references, ADR references, directory paths and Roadmap_Phase numbers agree across all documents and with Appendices A to F.
4. WHEN the Author completes the Blueprint, THE Author SHALL produce a final report containing the document inventory, acceptance group results, open risks, Assumptions, unverified claims and recommended next steps.
5. IF an acceptance check fails, THEN THE final report SHALL list the failing check, the affected documents and the remediation.
6. THE final report SHALL state that the Blueprint is ready to begin Roadmap_Phase 01 only when every acceptance group has passed and every open Critical or High risk has a recorded Reviewer acceptance.

### Requirement 25: Normative Baseline

**User Story:** As a Reviewer, I want the normative lists and their change control stated inside this document, so that compliance can be checked without external files.

#### Acceptance Criteria

1. THE Blueprint SHALL treat Master Prompt V2.0 as approved as the Normative_Baseline for the 14 logical layers, storage topologies A to F, 28 candidate Invariants, 25 Engineering_Rules and the disaster recovery scenarios, reproduced in Appendices A to E.
2. THE Blueprint SHALL permit a change to an item of Appendices A to E only through an entry in the amendment log of Appendix F that records identifier, date, item, change, reason and approver.
3. THE Blueprint SHALL record the amendments made by this revision in the amendment log.
4. WHEN a Blueprint document deviates from an item of Appendices A to E, THE document SHALL reference the amendment log entry that authorizes the deviation.
5. THE Blueprint SHALL keep the verbatim text of INV-001 to INV-028 and ER-01 to ER-25 unchanged and SHALL state interpretations only in separate notes.
6. THE Blueprint SHALL list proposed additional Invariants with identifiers from INV-029 onward, flagged as candidates for the design phase, and SHALL NOT reuse any identifier.

### Requirement 26: Device Synchronization and Controlled Ingestion

**User Story:** As a phone user, I want my photos moved to the Hub safely and my phone storage freed only when copies are protected, so that no photo exists only once.

#### Acceptance Criteria

1. THE Blueprint SHALL define the sync manifest, Device state, checkpoint and sync session in `docs/05-synchronization`, including the data each Device may hold and the revision identifier used to detect change.
2. THE Blueprint SHALL require every sync operation to carry a stable identifier so that a retried operation creates no duplicate Media_Asset and no duplicate Replica.
3. THE Blueprint SHALL define resumable transfer with a per-chunk checksum, and SHALL NOT allow an incomplete transfer to be committed as a Replica.
4. THE Blueprint SHALL classify metadata into user-confirmed, user-edited, AI-derived and system-derived conflict classes and SHALL state the resolution rule for each class, where an AI-derived value does not overwrite a user-confirmed value.
5. THE Blueprint SHALL define the Device as authoritative for its own not-yet-ingested assets, and WHEN an ingest commit succeeds, THE Hub SHALL own the canonical shared Catalog entry under the authority model of Requirement 11.
6. THE Blueprint SHALL allow Device-local caches and projections with an explicit write authority and data scope.
7. WHEN a Hub has durably staged and checksum-verified content received from a Device, THE Hub SHALL issue an Ingest_Receipt, and the Ecosystem SHALL NOT treat an Ingest_Receipt as evidence of protection.
8. WHEN the ingest Commit_Gate passes, THE Governance_Kernel SHALL create the Media_Revision, assign the Protection_Tier and record the first Replica, and THE Storage_Replication subsystem SHALL own every Replica from that point.
9. THE Protection_Receipt SHALL contain the asset and revision identity, the Protection_Tier, the verified independent copies, the storage destinations, the integrity evidence, the receipt revision and the issue time.
10. WHEN the Hub verifies that the Protection_Tier minimum is met by independent copies, THE Hub SHALL issue a Protection_Receipt to the Device.
11. THE Device SHALL NOT delete its local copy of an asset before it holds a valid Protection_Receipt for that asset revision.
12. THE Hub SHALL NOT count the Device's own local file, an unverified staging file, an incomplete transfer or a deletion-propagating mirror as an independent protection copy.
13. IF a Hub storage failure occurs after an Ingest_Receipt and before a Protection_Receipt, THEN THE Ecosystem design SHALL leave the Device copy intact and SHALL NOT report the asset as protected.
14. THE Blueprint SHALL define the behavior of a Device that remains offline longer than its Maximum_Offline_Period as the reconciliation required by Requirement 27.

### Requirement 27: Deletion Lifecycle and Purge

**User Story:** As a user, I want deletions to propagate correctly and to be able to purge sensitive media permanently, so that deleted photos neither reappear nor linger without my knowing.

#### Acceptance Criteria

1. THE Blueprint SHALL define the deletion lifecycle of request, trash, Tombstone, Replica removal, backup retention and purge, with the owning subsystem of each step.
2. THE Tombstone SHALL carry the asset and revision identity, the Authority_Epoch and the deletion time.
3. THE Blueprint SHALL define a configurable Maximum_Offline_Period for Devices and a configurable Maximum_Offline_Period for Storage_Nodes, and SHALL NOT hard-code a single value.
4. THE Blueprint SHALL require Tombstone retention to exceed the supported Maximum_Offline_Period plus a documented safety margin.
5. WHEN a Device or Storage_Node has exceeded its Maximum_Offline_Period, THE Device or Storage_Node SHALL reconcile against current Tombstones and authority state before submitting changes, and THE Ecosystem SHALL NOT accept a re-upload of a deleted asset without that reconciliation.
6. THE Storage_Replication design SHALL remove a Replica only after the Tombstone is committed, and SHALL NOT remove a Replica where the removal reduces the verified Replica count below the Protection_Tier minimum, except through an explicit user purge command.
7. THE Blueprint SHALL define a governed purge command that tells the user whether the purge uses crypto-erasure or retention expiry and what remains in backups until then.
8. WHERE Stored_Objects or key material are shared between assets, THE Blueprint SHALL treat crypto-erasure as valid only if the key destruction makes the targeted content unrecoverable without destroying other assets that share the objects or keys.
9. IF safe selective crypto-erasure cannot be demonstrated, THEN THE purge command SHALL explain retention-based purge behavior to the user.
10. THE Blueprint SHALL include a scenario in the Scenario_Catalog in which an offline Device re-uploads a deleted asset.

### Requirement 28: Catalog Replication and Read Models

**User Story:** As an architect, I want a defined way to keep a standby Catalog current and to keep derived views honest, so that failover does not lose or orphan media.

#### Acceptance Criteria

1. THE Blueprint SHALL define the Catalog as an Authority_Domain with its own Authority_Epoch.
2. THE Blueprint SHALL define a replication mechanism that transfers the Catalog as a consistent catalog revision, with a maximum lag, and SHALL NOT assume that copying a live database file is a correct mechanism.
3. THE Blueprint SHALL define a recovery and reconciliation policy for Catalog entries committed after the last Catalog transfer when a standby is promoted.
4. IF a rejoin or restore leaves media without a Catalog entry, THEN THE Ecosystem design SHALL quarantine the media and SHALL NOT delete it automatically.
5. IF a rejoin or restore leaves a Catalog entry without media, THEN THE Ecosystem design SHALL mark the entry as missing and SHALL start repair from a verified source.
6. THE Blueprint SHALL define how Device-local Catalog entries for not-yet-ingested assets move into the Hub Catalog at ingest commit.
7. THE Blueprint SHALL permit Read_Models, including projections, caches, indexes, snapshots and dashboards, WHERE each Read_Model identifies its source of truth, is not an authoritative writer, has a defined staleness limit, can be rebuilt and cannot enforce a domain Invariant independently of its source of truth.

### Requirement 29: Node and Device Lifecycle

**User Story:** As a home user, I want to add, replace and retire devices and nodes safely, so that changing hardware never reduces my data protection.

#### Acceptance Criteria

1. THE Blueprint SHALL define lifecycle states and Governance_Kernel commands for enrolling, draining, decommissioning and replacing a Storage_Node, and for enrolling and revoking a Device.
2. THE Blueprint SHALL define how a new node is authenticated and what trust it receives, using the node trust model of Requirement 15.
3. IF a decommission or drain would reduce the verified Replica count of any asset below its Protection_Tier minimum, THEN THE Governance_Kernel SHALL refuse the command unless a recorded exception exists.
4. THE Blueprint SHALL define the Data_Preservation_Guarantee for each Operating_Mode transition and each node replacement.
5. THE Blueprint SHALL define the replacement of failed hardware as a procedure that restores the Replica count from verified sources and records the new node's Failure_Domain declaration.

### Requirement 30: Offline Operation, Versioning and Migration

**User Story:** As a user who is often offline, I want the Ecosystem to work without a network or Hub, and to keep my data readable across upgrades.

#### Acceptance Criteria

1. THE Blueprint SHALL define the capabilities of Mode A with no network and of Mode B Devices with no reachable Hub, and SHALL list each capability as available, reduced or unavailable in those conditions.
2. THE Blueprint SHALL NOT assume that Devices are always online or that all media resides on a local filesystem.
3. THE Blueprint SHALL define a versioning scheme for the Catalog schema, the synchronization protocol and the backup format, with compatibility rules between versions.
4. THE Blueprint SHALL define upgrade and data migration procedures that require a VALIDATED Recovery_Point or an equivalent verified copy before a migration starts.
5. THE Blueprint SHALL define how exported data remains readable without the Ecosystem software, including the file layout and metadata format.

### Requirement 31: Scenario Catalog

**User Story:** As a Reviewer, I want named, testable scenarios, so that each criterion can be judged by an observable outcome.

#### Acceptance Criteria

1. THE Blueprint SHALL include a Scenario_Catalog in `docs/10-validation` in which each scenario has an identifier, preconditions, actions, expected outcome, linked requirements and linked Invariants.
2. THE Scenario_Catalog SHALL include a media-model scenario for each of: RAW plus JPEG with a reliable capture relationship, RAW plus JPEG with an uncertain relationship, Live Photo, Motion Photo, sidecar file, edited variant, re-encoded video, duplicate ingest from two Devices and metadata-only change.
3. THE Scenario_Catalog SHALL include a scenario in which a Hub disk fails after an Ingest_Receipt and before a Protection_Receipt, and a scenario in which an Interim_Backup that is an unversioned mirror is not counted as a backup.
4. THE Scenario_Catalog SHALL include a scenario in which an offline Device re-uploads a deleted asset and a scenario in which orphaned media is quarantined and not deleted.
5. THE Scenario_Catalog SHALL include one Vault leakage scenario for each surface named in Requirement 15 criterion 5.
6. THE Scenario_Catalog SHALL include the nine failover scenarios of Requirement 11 and the three negative tests of Requirement 12.
7. THE Scenario_Catalog SHALL include a scenario for emergency restore from a COMMITTED but not VALIDATED Recovery_Point and a scenario for a non-fenceable cloud Storage_Target.

## Deferred Capabilities and Future Considerations

The items below do not bind the MVP and are not acceptance criteria. Each may be proposed later through an ADR.

- **F-01 Automatic failover with three voters**: Revisit after manual promotion (Requirement 11) is proven.
- **F-02 Erasure coding**: Excluded from the MVP by Requirement 3 criterion 4. Revisit when the Capacity_Model shows a benefit.
- **F-03 Multi-user and shared libraries**: Not in scope.
- **F-04 Externally anchored, hash-chained audit logs**: The MVP requires only the tamper-evident audit log of Requirement 16 criterion 10.
- **F-05 Automated documentation linting**: Glossary and link checks remain manual reviews under Requirement 21.

## Appendix A: Logical Layers (Normative_Baseline)

| No. | Layer |
|---|---|
| 1 | Presentation |
| 2 | Platform Integration |
| 3 | Application |
| 4 | Domain |
| 5 | Governance and Policy |
| 6 | Storage Abstraction |
| 7 | Synchronization |
| 8 | Replication |
| 9 | Backup and Recovery |
| 10 | Integrity and Repair |
| 11 | AI Intelligence |
| 12 | Security |
| 13 | Infrastructure |
| 14 | Observability |

## Appendix B: Storage Topologies (Normative_Baseline)

| ID | Topology | Description |
|---|---|---|
| A | Single Primary | One primary node. |
| B | Primary + One Secondary | Two independent copies, on PC A and PC B. |
| C | Primary + Multiple Replicas | One primary and several replicas. |
| D | Primary + Replicas + Independent Backup | Topology C plus an independent Backup_Repository. |
| E | Multi-site | Nodes in more than one site. |
| F | Optional Cloud | Off-site backup or replication to cloud per Policy. |

## Appendix C: Invariants (Normative_Baseline)

The statements of INV-001 to INV-028 are verbatim. Interpretation notes apply the revised model and do not alter the statements.

| ID | Statement | Interpretation note |
|---|---|---|
| INV-001 | Indexing must never modify original media. | |
| INV-002 | An asset cannot be marked backed up before integrity verification succeeds. | An asset counts as backed up only from Recovery_Point state VERIFIED and reported as backed up from state COMMITTED. |
| INV-003 | AI-generated metadata must never silently override user-confirmed metadata. | |
| INV-004 | An unauthorized device must never access protected Hub resources. | |
| INV-005 | Hidden and Vault media must not leak into ordinary gallery indexes. | Hidden and Vault are Privacy_Classes. |
| INV-006 | A synchronization retry must not create duplicate replicas. | |
| INV-007 | Backup must preserve recoverable versions independently from sync deletion. | |
| INV-008 | An incomplete transfer must never be committed as a valid replica. | |
| INV-009 | A stale AI inference result must not overwrite a newer asset revision. | |
| INV-010 | A revoked device must not establish new authorized sessions. | |
| INV-011 | Vault media must never enter an unprotected normal AI pipeline. | |
| INV-012 | The system must not merge logically distinct assets solely because content hashes match. | |
| INV-013 | A replica cannot be marked healthy before integrity verification. | |
| INV-014 | Failure of one storage node must not cause deletion of verified replicas on other nodes. | |
| INV-015 | Replication must not silently propagate deletion into independent backup repositories. | |
| INV-016 | Every committed asset must have a defined protection policy. | The policy is the Protection_Tier assigned at the ingest Commit_Gate. |
| INV-017 | A backup recovery point must preserve consistent relationships between media objects and catalog metadata. | Satisfied by the Consistent_Cut. |
| INV-018 | A corrupted replica must not be used as a trusted recovery source. | |
| INV-019 | A storage node must not gain write authority without an explicit authority transition. | |
| INV-020 | Backup retention must be independent from ordinary synchronization operations. | |
| INV-021 | Two nodes must not simultaneously hold conflicting authoritative write leases. | |
| INV-022 | A stale primary node must not overwrite a newer promoted node during rejoin. | |
| INV-023 | Replica repair must use a verified source. | |
| INV-024 | A recovery point cannot be marked valid until restore validation succeeds. | "Valid" means state VALIDATED. |
| INV-025 | A protected asset must meet the configured protection policy before the system reports it as fully protected. | Meeting the Protection_Tier target, per Requirement 12. |
| INV-026 | A node must not advertise healthy storage capacity when its underlying storage health is unknown or critical. | |
| INV-027 | A backup repository must not be deletable through ordinary synchronization permissions. | |
| INV-028 | A damaged or incomplete backup snapshot must not replace a previously verified recovery point. | |

Proposed candidates from this revision, to be evaluated in the design phase (Requirement 16 criterion 4):

| ID | Proposed statement | Source |
|---|---|---|
| INV-029 | A Device must not delete its local copy of an asset before it holds a valid Protection_Receipt for that revision. | Requirement 26 |
| INV-030 | A Device or Storage_Node beyond its Maximum_Offline_Period must reconcile against current Tombstones before submitting changes. | Requirement 27 |
| INV-031 | A Storage_Node must reject a write whose Authority_Epoch is lower than the highest it has seen for the Authority_Domain. | Requirement 11 |
| INV-032 | Media without a Catalog entry must be quarantined and never deleted automatically. | Requirement 28 |
| INV-033 | Vault media must never appear in plaintext in any backup. | Requirement 15 |
| INV-034 | A Recovery_Point that is not VALIDATED must never be reported as validated or proven recoverable. | Requirement 12 |

Disposition of the proposed candidates (the table above records the proposals as made): INV-029, INV-030, INV-033 and INV-034 were adopted by AM-08. INV-031 was merged into INV-021 by AM-06. INV-032 was merged into INV-014 by AM-07. See Appendix F.

## Appendix D: Engineering Rules (Normative_Baseline)

The statements are verbatim. Notes apply the revised model.

| ID | Statement | Interpretation note |
|---|---|---|
| ER-01 | No single module owns all system authority. | |
| ER-02 | No God Object or God Service. | |
| ER-03 | No abstraction without a practical reason. | |
| ER-04 | Not too many bounded contexts. | |
| ER-05 | No microservices where a modular monolith serves better. | |
| ER-06 | Infrastructure must not decide domain policy. | |
| ER-07 | AI has no authority. | |
| ER-08 | Platform logic must not leak into the shared domain core. | |
| ER-09 | Do not modify original media when indexing. | |
| ER-10 | Do not merge Asset with Physical File. | |
| ER-11 | Do not merge Sync with Replication. | |
| ER-12 | Do not merge Replication with Backup. | |
| ER-13 | RAID is not Backup. | |
| ER-14 | Multiple folders on one disk are not independent copies. | |
| ER-15 | Two PCs in one location do not give full disaster protection. | |
| ER-16 | An unverified replica must not become healthy. | |
| ER-17 | Do not automatically propagate deletion into independent backup. | |
| ER-18 | No automatic promotion in a two-node model without split-brain prevention. | |
| ER-19 | A stale node must not overwrite newer state. | |
| ER-20 | Do not mark a backup successful merely because the copy succeeded. | A run is successful only from state VERIFIED and reported COMMITTED. TRANSFERRED is not success. |
| ER-21 | Do not treat a backup as trustworthy without restore validation. | A Recovery_Point is trustworthy only in state VALIDATED. A COMMITTED point is usable only for labelled emergency restore. |
| ER-22 | Do not design custom cryptography. | |
| ER-23 | Do not assume devices are always online. | |
| ER-24 | Do not assume all media is on a local filesystem. | |
| ER-25 | Do not claim self-healing without tests that prove it. | |

## Appendix E: Disaster Recovery Scenarios

| No. | Scenario | Origin |
|---|---|---|
| 1 | Primary disk failure | Approved |
| 2 | Primary PC failure | Approved |
| 3 | Secondary node failure | Approved |
| 4 | Backup repository failure | Approved |
| 5 | Ransomware infection | Approved |
| 6 | Accidental deletion | Approved |
| 7 | Database corruption | Approved |
| 8 | Complete site loss | Approved |
| 9 | Lost encryption keys | Approved |
| 10 | Cloud provider unavailable | Approved |
| 11 | Lost or stolen Device | Additional |
| 12 | Silent corruption | Additional |
| 13 | NAS loss | Additional |

## Appendix F: Amendment Log

| ID | Item | Change | Reason | Approver |
|---|---|---|---|---|
| AM-01 | Directory layout | Master Prompt section 20 layout adopted. `10-validation` chosen over `07-validation`. Domain model and deployment topologies in `02-architecture`, failover in `06-storage`, threat model in `03-governance`. | The Master Prompt used both names and has no folder for these documents. | Approved review |
| AM-02 | Disaster recovery scenarios | 13 scenarios: the 10 approved plus lost or stolen Device, silent corruption and NAS loss. | Reviewer decision OQ-10. | Approved review |
| AM-03 | Vault | Vault changed from Protection_Tier to Privacy_Class. | Reviewer decision OQ-03. | Approved review |
| AM-04 | Roadmap | Phases renumbered: backup baseline is Phase 03 and multi-node replication is Phase 04. | Reviewer decision OQ-09. | Approved review |
| AM-05 | Invariants | INV-029 to INV-034 proposed as candidates. INV-001 to INV-028 are unchanged. | Review findings RF-03, RF-10, RF-02, RF-11, RF-22, RF-01. | Approved review |
| AM-06 | Invariants, candidate INV-031 | Candidate INV-031 merged into INV-021 as an interpretation note: a Storage_Node rejects a write with an Authority_Epoch lower than the highest it has seen for the Authority_Domain. The text of INV-021 is unchanged. Identifier INV-031 is retired and never reused. See `docs/03-governance/invariant-catalog.md`. | INV-031 is the write-receiver enforcement of INV-021 and would test the same property (Property 28) under two identifiers. Design item DD-03. | Date: not recorded. Design phase recommendation (DD-03); approved by the Reviewer via chat, 2026-12-01 (AM-11). |
| AM-07 | Invariants, candidate INV-032 | Candidate INV-032 merged into INV-014 as an interpretation note: media without a Catalog entry is quarantined and never deleted automatically. The text of INV-014 is unchanged. Identifier INV-032 is retired and never reused. See `docs/03-governance/invariant-catalog.md`. | INV-032 and INV-014 both state that the system does not delete data it cannot explain. Negative test is Property 20. Design item DD-03. | Date: not recorded. Design phase recommendation (DD-03); approved by the Reviewer via chat, 2026-12-01 (AM-11). |
| AM-08 | Invariants, candidates INV-029, INV-030, INV-033, INV-034 | Candidates adopted as distinct Invariants with their proposed statements and all fields of Requirement 16.3. No identifier changed. INV-001 to INV-028 are unchanged. | Each is unique: no baseline Invariant covers Device-side deletion gating (INV-029), offline reconciliation (INV-030), plaintext Vault in backup (INV-033) or the external claim of validation (INV-034). Design item DD-03. | Date: not recorded. Design phase recommendation (DD-03); approved by the Reviewer via chat, 2026-12-01 (AM-11). |
| AM-09 | Requirements 10.3 and 12.21 to 12.23 (DD-01) | The tier table has one artifact. 10.3 is the attribute list. 12.21 to 12.23 set the target and minimum values. Where both describe one quantity the table has one row and one value. `requirements.md` is unchanged. | Neither requirement states which governs a value present in both. | Date: 2026-12-01. Reviewer, via chat. |
| AM-10 | Requirement 9.11 (DD-02) | The six Recovery_Point states (RUNNING, TRANSFERRED, VERIFIED, COMMITTED, VALIDATED, INVALID) are defined once in the design Data Models section. Requirements 9 and 12 reference that definition. No semantic change. | 9.11 refers to Requirement 12 states that Requirement 9 does not list. | Date: 2026-12-01. Reviewer, via chat. |
| AM-11 | Invariants (DD-03) | Reviewer confirms the merges and adoptions recorded in AM-06, AM-07 and AM-08. | Reviewer decision on DD-03. | Date: 2026-12-01. Reviewer, via chat. |
| AM-12 | Roadmap (DD-04) | Confirms AM-04 and the Requirement 19.1 phase ordering. No change. RF-14 is closed. | Reviewer decision on DD-04. | Date: 2026-12-01. Reviewer, via chat. |
| AM-13 | Requirement 21.1 (DD-05) | Requirement 26 output is placed in `docs/05-synchronization`. Requirement 13 output is placed in `docs/04-media`. | No requirement assigns these directories. | Date: 2026-12-01. Reviewer, via chat. |
| AM-14 | MVP_A definition (RD-01, D-01a) | MVP_A is Phases 00 to 03. Phases 00 to 02 are an internal cut (A-MVP01) and not a release of MVP_A. AM-14 is the authoritative amendment. It supersedes the Phase 00, 01, 02 dependency shown for MVP_A in the MVP comparison table of `design.md`. The original table text is kept and carries a pointer to this entry. | Requirement 19.8 and the Phase 02 cleanup rule: Important and Critical Device cleanup waits for the Phase 03 baseline. Requirement 19.7 still holds for the internal cut. | Date: 2026-11-30. Reviewer, via chat. |
| AM-15 | Commit_Gates CG-08 and CG-09 (RD-03, D-03a) | Adopts Commit_Gate CG-08 (Node and Device lifecycle, including Device revocation) and CG-09 (annotation governance, contract X13) in addition to CG-01 to CG-07. Requirement 16.2 lists the minimum gates and says "at least", so the addition does not conflict with it. | Node and Device lifecycle changes and AI annotation proposals changed state without a gate that verifies them before commit. | Date: 2026-11-30. Reviewer, via chat. |

## Appendix G: Review Traceability

| Review item | Requirement IDs |
|---|---|
| RF-01 | 12 (criteria 8 to 18, 27), 16.3 |
| RF-02 | 11 (criteria 4 to 16), 31.6 |
| RF-03 | 3.7, 3.8, 26 |
| RF-04 | 26, 30 |
| RF-05 | 9 (criteria 2 to 8), 13.3, 31.2 |
| RF-06 | Glossary, 10.1, 11.5 to 11.8 |
| RF-07 | 9.13, 9.14, 28.7 |
| RF-08 | 12.21 to 12.23 |
| RF-09 | 10.3, 10.4, 15.4 |
| RF-10 | 27 |
| RF-11 | 28 |
| RF-12 | 12.5, 12.10 |
| RF-13 | 25, Appendices A to F, 21, 7.2, 10.2, 22.1 |
| RF-14 | 19 |
| RF-15 | 10.6, 10.8 to 10.10 |
| RF-16 | 10.14, 10.15 |
| RF-17 | 12.3, 12.4 |
| RF-18 | 12.19, 12.20 |
| RF-19 | 2.4, 29 |
| RF-20 | 4.7, 4.8 |
| RF-21 | 4.2 to 4.5, 3.4 |
| RF-22 | 14.3 to 14.6, 15.5, 16.10 |
| RF-23 | 10.10, 10.13, 17 |
| RF-24 | 19.2, 19.3 |
| RF-25 | 16.3, 16.5, 18.4, 20.1 |
| RF-26 | 7.3, 7.4, 7.8 |
| RF-27 | 13.2, 30 |
| RF-28 | 17.6, 23.1, 23.4 |
| RF-29 | 3.6, 8.6, 14.8, 18.3, 21.8, 1.5 |
| OQ-01 | 12.16, 12.17, 31.7 |
| OQ-02 | 12.18 |
| OQ-03 | 10.3, 10.4, 15.4, 12.21, Glossary, AM-03 |
| OQ-04 | 9.3, 9.4 |
| OQ-05 | 9.5 to 9.7, 31.2 |
| OQ-06 | 11.5 to 11.8, 4.5 |
| OQ-07 | 27.3 to 27.5 |
| OQ-08 | 26.5, 26.6, 28.6 |
| OQ-09 | 19.6 to 19.10 |
| OQ-10 | 12.25, 12.26, Appendix E |
| OQ-11 | 15.5 to 15.8 |
| OQ-12 | 12.21, 12.22 |
| P-15 | 31 |
