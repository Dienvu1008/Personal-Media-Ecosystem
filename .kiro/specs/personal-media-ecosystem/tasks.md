# Implementation Plan: Personal Media Ecosystem Architecture Blueprint

## Overview

This plan produces the Blueprint documents under `docs/` (00-product through 12-roadmap) described in `design.md`. The current phase is Architecture Research and Engineering Planning (Requirement 23), so every task writes documentation, research, models or validation artifacts. No application code, database migration or dependency installation is part of this plan.

The only executable artifacts allowed are the Capacity_Model (a spreadsheet or a script that uses only a standard library, Requirement 17.6) and the optional document validation checks. The choice between spreadsheet and script is recorded as an Assumption with a confidence level.

Task order follows the design's Phase 00 document production order and the approved roadmap. Backup and disaster recovery (roadmap Phase 03) are specified before multi-node replication and failover hardening are relied on (Phase 04). Interim_Backup and Protection_Receipt gating (Phase 02) are specified before any Device cleanup capability. `requirements.md` and `design.md` are not modified, except in task 17.4 and only for items the Reviewer approves.

## Tasks

- [x] 1. Set up the Docs_Repository foundation
  - [x] 1.1 Create the `docs/` directory tree and the document header template
    - Create `00-product` through `12-roadmap` per AM-01, with `10-validation` as the validation directory
    - Define the header template (title, status, version, last-updated date, linked requirements) and the relative-link convention
    - Record that the Master Prompt used both `07-validation` and `10-validation`
    - _Requirements: 21.1, 21.2, 21.3, 21.4, 21.6, 21.7_
  - [x] 1.2 Create the documentation index and domain glossary seed
    - Create the index document from the design's Documentation Index Design table, with purpose, status and owner role per document
    - Seed `docs/02-architecture/glossary.md` from the requirements Glossary, with one defined term per concept
    - _Requirements: 21.5, 21.8, 9.1_
  - [x] 1.3 Create the amendment log, assumptions log and unverified-claims index skeletons
    - Create the Appendix F amendment log with AM-01 to AM-05 and the columns identifier, date, item, change, reason, approver
    - Create `docs/10-validation/assumptions-log.md` and `docs/10-validation/unverified-claims-index.md` with identifier, statement, confidence and dependent-document columns
    - _Requirements: 25.1, 25.2, 25.3, 25.4, 20.2, 20.3, 20.4_
  - [x] 1.4 Record the requirements defects DD-01 to DD-05 as a Reviewer decision request
    - Create `docs/10-validation/reviewer-decisions.md` listing each defect, the deviation the design takes and the decision the Reviewer must give
    - Do not edit `requirements.md`; mark each item as pending Reviewer decision
    - _Requirements: 25.2, 25.4, 10.3, 12.21, 12.22, 12.23, 9.11, 21.1_

- [x] 2. Write the product vision
  - Create `docs/00-product/vision.md` defining the Universal Photo and Video Manager and Distributed Personal Media Storage as two capabilities
  - State each principle with a one-paragraph rationale, the non-goals of this phase, the personas and the platforms Android, iOS, Windows, macOS, Linux and NAS
  - Define the rule that a design conflicting with a principle records the conflict in an ADR listing affected principles
  - _Requirements: 1.1, 1.2, 1.3, 1.4, 1.5_

- [x] 3. Produce the research documents
  - [x] 3.1 Define research conventions and the source register
    - Define the claim labels Documented, Observed, Inferred and Unverified, and the Research_Source format with URL and access date
    - Define the rule for unavailable sources and for closed-source products
    - Seed the unverified-claims index entries for research
    - _Requirements: 4.6, 4.7, 4.8, 4.10, 20.4_
  - [x] 3.2 Write research documents for Google Photos, Apple Photos, Immich, PhotoPrism, LibrePhotos, digiKam and Nextcloud Photos
    - Cover architecture, data model, storage, replication, backup, integrity, security and limitations, marking non-applicable dimensions with a reason
    - End each entry with adopted lessons, rejected lessons and the reason for each
    - _Requirements: 4.1, 4.2, 4.7, 4.8, 4.9_
  - [x] 3.3 Write research documents for Syncthing, TrueNAS, OpenMediaVault, Unraid, ZFS, Btrfs, Ceph and MinIO
    - Apply the same dimensions and lesson structure as task 3.2
    - _Requirements: 4.1, 4.2, 4.7, 4.9_
  - [x] 3.4 Write the backup and snapshot systems research
    - Select at least two systems, justify the selection and apply the dimensions of task 3.2
    - _Requirements: 4.3, 4.7, 4.9_
  - [x] 3.5 Write the storage-protection comparison
    - Compare RAID 1, 5, 6 and 10, ZFS, Storage Spaces and Btrfs profiles including rebuild risk, and compare Erasure_Coding with full copies
    - State that Disk_Redundancy is not a backup and that Erasure_Coding is excluded from the MVP unless an ADR justifies it
    - _Requirements: 4.4, 3.3, 3.4_
  - [x] 3.6 Write the cloud storage research document
    - Cover S3, GCS and Azure Blob: durability claims recorded as provider claims, availability, consistency, cost model, egress, immutability, API compatibility and conditional-write capability
    - Mark each provider capability unverified until a Research_Source confirms it
    - _Requirements: 4.5, 4.8, 10.1, 11.8_
  - [x] 3.7 Write the platform capability matrix
    - Cover Android (MediaStore, Storage Access Framework, WorkManager), iOS (PhotoKit, BackgroundTasks), Windows, macOS, Linux and NAS across media access, background execution, file system, networking, permissions, wake mechanisms and power
    - Give each cell a status and Research_Source, and record fallbacks for partial or unsupported cells
    - _Requirements: 5.1, 5.2, 5.3, 5.4, 5.5_
  - [x] 3.8 Write the technology Evaluation_Tables
    - Cover UI, shared core, database, networking, storage and AI runtime; define weighted criteria before scoring
    - Give each table a recommendation, confidence level with reason, cited sources and revisit conditions, and a link slot for the matching ADR
    - _Requirements: 6.1, 6.2, 6.3, 6.4, 6.5, 6.6_
  - [ ]* 3.9 Write a review check for research claim labelling
    - Check that every research claim has exactly one label, every Observed claim has a method, every Inferred claim has reasoning and every source has a URL and access date
    - _Requirements: 4.6, 4.7, 4.8_

- [x] 4. Checkpoint - Ensure foundation and research are complete
  - Ensure all tests pass, ask the user if questions arise.

- [x] 5. Write the architecture documents
  - [x] 5.1 Write the system context and 14-layer logical architecture
    - Create `context.md` and `logical-layers.md` with the context diagram, the 14 layers of Appendix A and the allowed and prohibited dependencies per layer
    - Include the ordered-pair layer dependency table, the dependency inversion rule for Storage Abstraction and the Domain_Core versus Governance_Kernel statement
    - _Requirements: 7.1, 7.2, 7.3, 7.4, 7.8_
  - [ ]* 5.2 Write a check of the layer dependency table
    - Check that every ordered pair of the 14 layers is marked allowed or prohibited and that peers 7 to 10 interact only through the X1 to X14 contracts
    - _Requirements: 7.3, 7.4_
  - [x] 5.3 Write the modular monolith evaluation and module catalog
    - Apply identical weighted criteria to both options, record the recommendation and confidence, and list each module with its boundary and public interface
    - _Requirements: 7.5, 7.6, 7.7_
  - [x] 5.4 Write the domain model and bounded context map
    - Create `domain-model.md` covering the media, storage, sync, backup, security and AI contexts with aggregates, roots, owned data, events, upstream and downstream relations and the Invariants each aggregate enforces
    - Define Media_Asset, Media_Revision, Media_Component, Stored_Object, Media_Source and Replica, the ownership versus write-authority distinction and the Read_Model register with source of truth, rebuild procedure and staleness limit
    - _Requirements: 9.1, 9.2, 9.9, 9.10, 9.13, 9.14, 28.7_
  - [ ]* 5.5 Write a check for Property 5, single ownership and Read_Model rules
    - **Property 5: Authoritative data has one owner; Read_Models never enforce Invariants independently**
    - Check that each authoritative data item has one owning context and one write-authority rule, and that each Read_Model lists its source, staleness limit and rebuild procedure
    - **Validates: Requirements 9.13, 9.14, 28.7**
  - [x] 5.6 Write provenance, pairing rules and state machines
    - Create `domain-lifecycle.md` with Original and Provenance_Status rules, the four pairing outcomes, deterministic pairing rules for RAW plus JPEG, Live Photos, Motion Photos and sidecars, and the no-merge rules for similarity and checksum equality
    - Define state machines for Media_Asset, Replica, sync session, backup run, Recovery_Point and AI job with states, guarded transitions and terminal states, reproducing the six Recovery_Point states once (DD-02)
    - _Requirements: 9.3, 9.4, 9.5, 9.6, 9.7, 9.8, 9.11, 9.12_
  - [x] 5.7 Write the operating modes and role assignment document
    - Define Modes A to D with participants, data flow, capabilities and limitations, the role list a Policy can assign, the rule that a NAS has no inherent authority, mode transitions with the Data_Preservation_Guarantee, and rejection of a Policy that assigns two writers to one Authority_Domain
    - _Requirements: 2.1, 2.2, 2.3, 2.4, 2.5, 29.4_
  - [x] 5.8 Write the subsystem separation document and boundary-contract table
    - Define the five subsystems, the comparison table of failures protected against and not protected against, single-owner rule per feature and component
    - Include the X1 to X14 boundary-contract table covering every operation listed in Requirement 3.7
    - _Requirements: 3.1, 3.2, 3.3, 3.4, 3.5, 3.6, 3.7, 3.8_
  - [x] 5.9 Write the engineering rules document
    - Reproduce ER-01 to ER-25 verbatim with rationale, linked Invariant or ADR and interpretation notes kept separate
    - Define the exception procedure with justification and Reviewer approval
    - _Requirements: 22.1, 22.2, 22.3, 25.5_

- [x] 6. Write the governance documents
  - [x] 6.1 Write the Governance_Kernel and Commit_Gate document
    - Define the seven pipeline stages with inputs, outputs and failure behavior, and the gates ingest, tier assignment, deletion and purge, promotion, restore, Recovery_Point state change and Privacy_Class change
    - Define the audit entry fields and the append-only, tamper-evident audit log with retention and no external anchoring in the MVP
    - _Requirements: 16.1, 16.2, 16.9, 16.10_
  - [x] 6.2 Write the Invariant catalog and candidate evaluation
    - Define INV-001 to INV-028 verbatim with all fields required by Requirement 16.3
    - Evaluate INV-029 to INV-034: keep INV-029, INV-030, INV-033 and INV-034, merge INV-031 into INV-021 and INV-032 into INV-014 as interpretation notes, retire the merged identifiers without reuse
    - Add the merge entries to the Appendix F amendment log
    - _Requirements: 16.3, 16.4, 25.2, 25.5, 25.6_
  - [x] 6.3 Define the `invariants.yaml` schema and file
    - Create `docs/03-governance/invariants.yaml` and the schema with required fields, allowed values and the validation procedure for field presence, identifier uniqueness and referential integrity to ADRs and requirements
    - _Requirements: 16.3, 16.5_
  - [ ]* 6.4 Write a validation check for `invariants.yaml`
    - Use a standard-library-only script or a manual checklist to check field presence, unique identifiers, and that every Invariant has an enforcement point and a Fitness_Function
    - _Requirements: 16.5, 16.8_
  - [x] 6.5 Write the Fitness_Functions document
    - Define each Fitness_Function with a pass criterion that can be reviewed now and automated later, and map each to its Invariant
    - _Requirements: 16.6, 16.8_
  - [x] 6.6 Write the threat model
    - Cover assets, actors, trust boundaries, threats, mitigations and residual risks
    - _Requirements: 15.1_

- [x] 7. Write the media and synchronization documents
  - [x] 7.1 Write the media discovery and management document
    - Cover per-platform discovery, the management model, handling of HEIC, RAW, Live Photos, Motion Photos, video containers and sidecars, deduplication with confirmation rules, Hidden and Archive visibility, unmodified Originals and unsupported-format handling
    - _Requirements: 13.1, 13.2, 13.3, 13.4, 13.5, 13.6, 13.7_
  - [x] 7.2 Write the device synchronization and controlled ingestion document
    - Define the sync manifest, Device state, checkpoint, session, stable operation identifiers, resumable chunked transfer, the four metadata conflict classes and their resolution rules, and Device-local caches
    - Define Ingest_Receipt, the ingest Commit_Gate outcome and Protection_Receipt content, issuance and the rule that no Device cleanup occurs without one
    - _Requirements: 26.1, 26.2, 26.3, 26.4, 26.5, 26.6, 26.7, 26.8, 26.9, 26.10, 26.11, 26.12, 26.13, 26.14_
  - [ ]* 7.3 Write a check for Property 23, receipt-gated Device cleanup
    - **Property 23: Device-side cleanup is gated by a valid Protection_Receipt**
    - Check that the document lists the non-countable copies and defines a scenario for the Hub failure between Ingest_Receipt and Protection_Receipt
    - **Validates: Requirements 26.11, 26.12**
  - [x] 7.4 Write the deletion lifecycle and purge document
    - Define request, trash, Tombstone, Replica removal, backup retention and purge with the owning subsystem of each step, the Tombstone fields, configurable Maximum_Offline_Period values for Devices and Storage_Nodes and the Tombstone retention rule
    - Define the reconciliation requirement, the purge command with crypto-erasure validity under shared objects or keys, and the retention-based fallback
    - _Requirements: 27.1, 27.2, 27.3, 27.4, 27.5, 27.6, 27.7, 27.8, 27.9, 27.10_
  - [ ]* 7.5 Write a check for Property 24, offline reconciliation
    - **Property 24: Offline-period reconciliation gates re-submission**
    - Check that the deletion document and the Scenario_Catalog entry for an offline Device re-uploading a deleted asset agree
    - **Validates: Requirements 27.5**
  - [x] 7.6 Write the offline operation, versioning and migration document
    - Classify capabilities of Mode A without network and of Mode B Devices without a Hub as available, reduced or unavailable
    - Define versioning for the Catalog schema, sync protocol and backup format, migration procedures that require a VALIDATED Recovery_Point or equivalent verified copy, and the export layout readable without the Ecosystem software
    - _Requirements: 30.1, 30.2, 30.3, 30.4, 30.5_

- [x] 8. Write the distributed storage documents
  - [x] 8.1 Write the storage architecture document
    - Define Storage_Node roles, Storage_Target types, Capability_Descriptors with unverified provider capabilities, topologies A to F with participants, Failure_Domains, advantages, limitations and suitable Library_Scenarios, and the storage abstraction boundary
    - Define the Protection_Tier table with all attributes of Requirement 10.3 as a single artifact, applying the DD-01 resolution pending Reviewer decision, and keep Privacy_Class separate from Protection_Tier
    - Define the failure-domain declaration with declared versus verified claims and the rule that unverified claims do not count toward a tier minimum
    - _Requirements: 10.1, 10.2, 10.3, 10.4, 10.12, 10.14, 10.15_
  - [x] 8.2 Write the replication, integrity and storage health document
    - Define replication modes with ordering, conflict and failure behavior, the Replica state machine, checksum choice, scrub schedule and limits, corruption quarantine and verified-source repair, the last-verified-Replica rule, under-replication alerting with Time_At_Risk, failure scenario handling and the storage health model with criteria per status
    - _Requirements: 10.5, 10.6, 10.7, 10.8, 10.9, 10.10, 10.11, 10.13_
  - [x] 8.3 Write the authority, failover and split-brain document
    - Define the authority model per Authority_Domain, failover modes, quorum, witness, fencing, leases and epochs per topology, epoch rejection of stale writes, non-fenceable Storage_Target rules, manual promotion rules, the clock-skew bound and lease expiry, rejoin quarantine, one writer lineage per Backup_Repository, Devices as clients and the consistency model per domain
    - Define the failover acceptance tests for each topology including the nine required scenarios
    - _Requirements: 11.1, 11.2, 11.3, 11.4, 11.5, 11.6, 11.7, 11.8, 11.9, 11.10, 11.11, 11.12, 11.13, 11.14, 11.15, 11.16, 11.17_
  - [ ]* 8.4 Write a check for Property 27, manual promotion
    - **Property 27: Manual promotion is epoch-monotonic and fencing-gated**
    - Check that the promotion rules require an increased epoch and an attestation or demotion confirmation, and that the refusal case is covered by a scenario
    - **Validates: Requirements 11.9, 11.10**
  - [ ]* 8.5 Write a check for Property 28, stale-epoch rejection
    - **Property 28: Stale-epoch writes are rejected**
    - Check that the document states the rejection rule and that the stale-epoch Device scenario exists
    - **Validates: Requirements 11.4**
  - [ ]* 8.6 Write a check for Property 30, non-fenceable targets
    - **Property 30: Non-fenceable targets cannot be sole authoritative destinations**
    - Check that each topology using a passive Storage_Target names its fencing gateway or marks the target non-authoritative
    - **Validates: Requirements 11.5, 11.6, 11.7**
  - [x] 8.7 Write the catalog replication and orphan handling document
    - Define the Catalog Authority_Domain and epoch, the consistent-revision replication mechanism with maximum lag (copying a live database file is excluded), reconciliation after promotion, orphan media quarantine, missing-entry repair and the move of Device-local entries at ingest commit
    - _Requirements: 28.1, 28.2, 28.3, 28.4, 28.5, 28.6, 28.7_
  - [ ]* 8.8 Write a check for Property 20, orphan reconciliation
    - **Property 20: Orphan reconciliation never deletes, always quarantines or repairs**
    - Check that both orphan directions are covered and that no step deletes automatically
    - **Validates: Requirements 28.4, 28.5**
  - [x] 8.9 Write the node and Device lifecycle document
    - Define states and Governance_Kernel commands for enrolling, draining, decommissioning and replacing a Storage_Node and for enrolling and revoking a Device, the refusal rule below the tier minimum, and the hardware replacement procedure with a new Failure_Domain declaration
    - _Requirements: 29.1, 29.2, 29.3, 29.4, 29.5_
  - [ ]* 8.10 Write a check for Property 8, verified Replica count floor
    - **Property 8: Verified Replica count floor**
    - Check that repair, tier change, drain and decommission each state the refusal rule and the exception path
    - **Validates: Requirements 10.9, 29.3**

- [x] 9. Checkpoint - Ensure architecture, governance, sync and storage documents are consistent
  - Ensure all tests pass, ask the user if questions arise.

- [x] 10. Write the backup and disaster recovery documents
  - [x] 10.1 Write the backup architecture document
    - Define the Backup_Subsystem independence, deletion retention, credential isolation and the not ransomware-resilient label, Consistent_Cut, orphan detection, tier retention and versioning, the six-state Recovery_Point lifecycle with evidence rules, emergency restore from COMMITTED and the three negative tests
    - _Requirements: 12.1, 12.2, 12.3, 12.4, 12.5, 12.6, 12.7, 12.8, 12.9, 12.10, 12.11, 12.14, 12.15, 12.16, 12.17, 12.27_
  - [ ]* 10.2 Write a check for Property 14, Recovery_Point evidence ordering
    - **Property 14: Recovery_Point evidence ordering**
    - Check each transition against its evidence and guard, and check that the three negative tests map to scenarios
    - **Validates: Requirements 12.9, 12.10, 12.11, 12.14, 12.27**
  - [x] 10.3 Write the validation policy, sampling plan and restore-drill policy
    - Define the three-part validation procedure, the sampling plan with stated assumptions, strata and parameters, the illustrative sample-size formula marked as an example only, and per-tier validation and restore-drill policies labelled as Assumptions
    - _Requirements: 12.12, 12.13, 12.18_
  - [x] 10.4 Write the restore, Interim_Backup and 3-2-1-1-0 policy document
    - Define the restore scopes and seven steps with the no-overwrite rule, the Interim_Backup definition, per-tier target and minimum values of each 3-2-1-1-0 element with justification and residual risk, and the asset compliance states
    - _Requirements: 12.19, 12.20, 12.21, 12.22, 12.23, 12.24_
  - [ ]* 10.5 Write a check for Property 16, compliance state derivation
    - **Property 16: Protection compliance state derivation**
    - Check that the compliance states are derived only from verified Replica count, backup state and validation facts, and that fully protected requires meeting the target
    - **Validates: Requirements 12.23**
  - [x] 10.6 Write the 13 disaster recovery runbooks
    - Create one runbook per scenario of Appendix E with trigger, prerequisites, ordered steps, validation steps, expected RPO and RTO labelled as Assumptions, and rollback
    - _Requirements: 12.25_

- [x] 11. Write the security, privacy and AI documents
  - [x] 11.1 Write the node trust and data protection document
    - Define what each node class may read, write and decrypt, and the at-rest and in-transit protection for every node class and network path
    - _Requirements: 15.3, 15.12_
  - [x] 11.2 Write the Privacy_Class and Vault document
    - Define Normal, Hidden and Vault with visibility, encryption scope, unlock policy and replication, the surface exclusions with one negative test per surface, encrypted-only Vault backup, key-recovery validation and explicit reporting when Vault backup is disabled or incomplete
    - _Requirements: 15.4, 15.5, 15.6, 15.7, 15.8_
  - [ ]* 11.3 Write a check for Property 13, Privacy_Class exclusion
    - **Property 13: Privacy_Class exclusion from ordinary surfaces**
    - Check that each of gallery, search, timeline, map view, AI pipeline and unencrypted backup has one negative test and one Scenario_Catalog entry
    - **Validates: Requirements 15.5**
  - [x] 11.4 Write the key management document
    - Define key generation, storage, rotation, backup, recovery and loss with the user outcome on loss, use of vetted standard cryptography only, and the roadmap placement before or within Phase 03
    - _Requirements: 15.9, 15.10, 19.5_
  - [x] 11.5 Write the Device identity, pairing and revocation document
    - Define pairing authentication, lost Device revocation including offline Devices, session invalidation and exclusion from synchronization and replication, and the new node authentication and trust grant
    - _Requirements: 15.2, 15.11, 29.1, 29.2_
  - [x] 11.6 Write the AI architecture document
    - Define AI use cases, models, runtimes and per-platform options, the distributed job scheduler, AI_Provenance fields, proposal handling through the Governance_Kernel with user-confirmed and stale-revision rejection, AI-disabled parity, model-version staleness and face and contact privacy rules
    - _Requirements: 14.1, 14.2, 14.3, 14.4, 14.5, 14.6, 14.7, 14.8, 14.9_

- [x] 12. Checkpoint - Ensure backup, security and AI documents are consistent
  - Ensure all tests pass, ask the user if questions arise.

- [x] 13. Build the validation and quantitative artifacts
  - [x] 13.1 Create the Capacity_Model artifact and document
    - Create `docs/10-validation/capacity-performance-model.md` and a spreadsheet or standard-library-only script computing storage, transfer, replication, rebuild, restore, scrub, database, AI and Time_At_Risk figures for the four Library_Scenarios with low, base and high estimates
    - Record every input, formula and Assumption identifier, and list hardware tiers with the scenarios each supports
    - _Requirements: 17.1, 17.2, 17.3, 17.4, 17.5, 17.6, 17.9, 23.1, 23.4_
  - [ ]* 13.2 Write a reproducibility check for the Capacity_Model
    - Run the artifact twice and compare outputs, and recompute at least one result per Library_Scenario by hand from the recorded formulas
    - _Requirements: 17.6_
  - [x] 13.3 Write the sensitivity analysis, benchmark plan and performance SLOs
    - Define the sensitivity analysis, separate estimated from measured figures, and define each SLO with metric, percentile, reference dataset, hardware tier and benchmark method
    - _Requirements: 17.7, 17.8, 17.9_
  - [x] 13.4 Write the deployment topologies document
    - Define the seven deployment topologies mapped to Appendix B topologies with components, Failure_Domains, RPO, RTO, protected and unprotected failures and recovery procedure
    - Define optional cloud enablement conditions, the data classes that may leave the network, and the no-cloud capability list
    - _Requirements: 8.1, 8.2, 8.3, 8.4, 8.5, 8.6, 17.10_
  - [x] 13.5 Write the RPO and RTO matrix
    - Fill the matrix for the 13 scenarios and each topology with values tied to Capacity_Model inputs or labelled Assumptions, and revise topology or objectives where a result contradicts them
    - _Requirements: 12.26, 17.10, 8.4_
  - [x] 13.6 Write the recovery test plan
    - Cover the validation policies and restore drills of Requirement 12, with scope, cadence, environment and pass criteria
    - _Requirements: 17.11, 12.18_
  - [x] 13.7 Write the Scenario_Catalog
    - Include every scenario required by Requirement 31, each with identifier, preconditions, actions, expected outcome and linked requirements and Invariants
    - _Requirements: 31.1, 31.2, 31.3, 31.4, 31.5, 31.6, 31.7, 9.7, 27.10_
  - [x] 13.8 Write the risk register and finalize the assumptions log and unverified-claims index
    - Create the risk register with all fields of Requirement 20.1 covering the seven risk categories
    - Consolidate every Assumption and every unverified claim with its document location
    - _Requirements: 20.1, 20.2, 20.3, 20.4, 20.5_

- [x] 14. Write the Architecture Decision Records
  - [x] 14.1 Create the ADR template and the ADR topic index
    - Define the template with all fields of Requirement 18.4, the supersession rule and the table mapping ADR-001 to ADR-025 to topics
    - _Requirements: 18.3, 18.4, 18.5_
  - [x] 14.2 Write ADR-001 to ADR-006
    - Cover UI, shared core, local-first versus cloud, hub versus peer-to-peer, modular monolith versus microservices and database, each referencing its Evaluation_Table or Research_Source
    - _Requirements: 18.1, 18.2, 18.4, 18.6, 6.5, 7.5_
  - [x] 14.3 Write ADR-007 to ADR-012
    - Cover asset versus replica, originals immutability, AI provenance, Vault and Privacy_Class, backup versus sync and sync protocol
    - _Requirements: 18.1, 18.2, 18.4, 18.6_
  - [x] 14.4 Write ADR-013 to ADR-018
    - Cover hub deployment, AI runtime, face and contact privacy, deduplication, Storage_Node model and replication mode
    - _Requirements: 18.1, 18.2, 18.4, 18.6_
  - [x] 14.5 Write ADR-019 to ADR-025
    - Cover placement and checksum algorithm, integrity and scrubbing, backup retention, failover and authority, split-brain and catalog replication, storage abstraction and disaster recovery and storage health
    - Include the Erasure_Coding ADR decision or its recorded exclusion
    - _Requirements: 18.1, 18.2, 18.4, 18.6, 3.4_

- [x] 15. Write the roadmap
  - [x] 15.1 Write the Roadmap_Phase 00 to 08 document
    - Define each phase with objective, scope, non-goals, dependencies, capabilities, Invariants, security implications, migration, risks, deliverables, deferred work, S, M, L or XL complexity labelled as an Assumption, and measurable acceptance and exit criteria with named evidence
    - Enforce that no phase depends on a later phase, that Phase 02 requires an Interim_Backup and Protection_Receipt enforcement before any Device cleanup, and that Phase 03 precedes Phase 04
    - _Requirements: 19.1, 19.2, 19.3, 19.4, 19.5, 19.6, 19.7, 19.8, 19.11, 19.12_
  - [x] 15.2 Write the MVP evaluation
    - Compare MVP_A and MVP_B on value, risk, data protection, complexity and cost with phase dependencies, and compare the two orderings of backup and multi-node replication with a recommendation and confidence
    - _Requirements: 19.9, 19.10_

- [x] 16. Checkpoint - Ensure validation, ADR and roadmap documents are consistent
  - Ensure all tests pass, ask the user if questions arise.

- [x] 17. Traceability, acceptance and final reporting
  - [x] 17.1 Write the Traceability_Matrix
    - Link every requirement criterion to Invariants, ADRs, Fitness_Functions and Roadmap_Phases
    - _Requirements: 16.7, 16.8_
  - [ ]* 17.2 Write a completeness check for the Traceability_Matrix
    - Check that every requirement criterion has a row, every Invariant has an enforcement point and Fitness_Function, and every ADR link resolves
    - _Requirements: 16.7, 16.8, 18.1_
  - [x] 17.3 Write the acceptance groups A to K
    - Define the checks of each group with requirement ID, document path and evidence type
    - _Requirements: 24.1, 24.2_
  - [x] 17.4 Apply the Reviewer decisions on DD-01 to DD-05
    - Run only after the Reviewer has answered `docs/10-validation/reviewer-decisions.md`
    - Record each approved decision as an Appendix F amendment, and edit `requirements.md` only for items the Reviewer explicitly approves editing
    - _Requirements: 25.2, 25.3, 25.4, 10.3, 12.21, 9.11, 21.1_
  - [x] 17.5 Run the consistency review
    - Check terminology against the glossary, identifiers, RPO and RTO values, Invariant and ADR references, directory paths, relative links and Roadmap_Phase numbers across all documents and Appendices A to F, and update the index status
    - _Requirements: 24.3, 21.7, 21.8, 25.4_
  - [x] 17.6 Produce the final report
    - Include the document inventory, acceptance group results, open risks, Assumptions, unverified claims, failing checks with remediation and next steps
    - State readiness for Roadmap_Phase 01 only when every group has passed and every open Critical or High risk has Reviewer acceptance
    - _Requirements: 24.4, 24.5, 24.6_

- [x] 18. Final checkpoint - Ensure all tests pass
  - Ensure all tests pass, ask the user if questions arise.

- [x] 19. Reviewer remediation and Blueprint readiness (authorized by the Reviewer on 2026-11-30; plan in `docs/10-validation/reviewer-remediation-plan.md`)
  - [x] 19.1 Record amendments AM-14 and AM-15, synchronize Appendix F and Appendix C, and update MVP_A text (RD-01, K-13, D-01a, D-07a)
    - Append AM-14 (MVP_A covers Phases 00 to 03; Phases 00 to 02 are the internal cut A-MVP01; AM-14 is the authoritative amendment) and AM-15 (adoption of Commit_Gates CG-08 node and Device lifecycle and CG-09 annotation governance; R16.2 says "at least") to `docs/10-validation/amendment-log.md`. Reserve AM-16 for RD-05 and do not create it yet
    - In `requirements.md` Appendix F append rows AM-06 to AM-15 in the existing five columns (ID, Item, Change, Reason, Approver). Put the date as a `Date:` prefix in the Approver cell, `Date: not recorded` for AM-06 to AM-08. Add the Appendix C disposition line under the candidates table (INV-029, INV-030, INV-033, INV-034 adopted by AM-08; INV-031 merged into INV-021 by AM-06; INV-032 merged into INV-014 by AM-07; the table records the proposals as made). Change no other line of `requirements.md`; prove it by diffing against the backup at `d:\Workspace\Personal Media Ecosystem-backups\20261130-152429\`
    - In `design.md` add a pointer beside the MVP_A entry of the MVP comparison table stating that AM-14 is the authoritative amendment and supersedes the Phase 00, 01, 02 dependency shown for MVP_A. Keep the original text visible. Change no other line; prove it by diff
    - Update `docs/12-roadmap/roadmap.md` and `docs/12-roadmap/mvp-evaluation.md` so MVP_A is Phases 00 to 03 and 00 to 02 is the internal cut (A-MVP01); keep the Phase 03 baseline dependency and the Phase 02 cleanup safety rules
    - _Requirements: 19.9, 19.8, 25.2, 25.3, 25.4_
  - [x] 19.2 Add Commit_Gates CG-08 and CG-09 (RD-03, D-03a)
    - Add CG-08 (Node and Device lifecycle, including Device revocation) and CG-09 (annotation governance, X13) to `docs/03-governance/governance-kernel.md` using the definitions in section 4 (RD-03) of `docs/10-validation/reviewer-remediation-plan.md`, keeping their triggers, preconditions, enforcement and failure behavior
    - Add a subsection that distinguishes Device revocation, Device decommissioning and Device replacement, states that revocation preserves identity and audit history and never reactivates the identity, and shows no overlap with CG-01 to CG-07. If the existing Device lifecycle defines no decommission or replacement for a Device, state that as a documented gap or add the minimal definition and flag it for Reviewer confirmation
    - Update `docs/06-storage/node-device-lifecycle.md`, `docs/08-security/device-identity.md` and `docs/09-ai/ai-architecture.md` (close OI-A01) to cite the real gates, and update Fitness_Function and Scenario_Catalog references where a gate is named. Do not change any Invariant
    - _Requirements: 16.2, 29.1, 15.11, 14.5, 25.4_
  - [x] 19.3 Research and write Proposed ADR-026 for the cryptographic library (RD-02, D-02a)
    - Research libsodium, RustCrypto, ring, aws-lc-rs, OpenSSL and BoringSSL, and platform keystores from primary documentation and authoritative security sources. Record research date, source, evaluation criteria with weights set before scoring, limitations and unresolved questions. Label every claim Documented, Observed, Inferred or Unverified, register Research_Sources and unverified claims
    - Write `docs/11-decisions/ADR-026.md` with Status Proposed and Confidence Low. Select no library and adopt nothing. Update the ADR index, the roadmap deliverable list and criterion 00-A3, `docs/08-security/key-management.md` open decision 1, the documentation index and the traceability matrix
    - _Requirements: 15.9, 15.10, 18.1, 18.4, 18.6, 19.5_
  - [x] 19.4 Declare the date convention and complete requirements-review (RD-04, D-04a, D-08a)
    - Add a date-conventions section to `docs/CONVENTIONS.md` distinguishing actual dates, placeholders, unknown historical dates (`date not recorded`) and unverified future dates, and separating document modification dates from approval dates
    - Produce `docs/10-validation/date-audit.md` classifying every document header date. For the 19 documents dated 2026-12-01 to 2026-12-04, identify the source (use file modification times and `tasks.meta.json` execution timestamps) and classify them as unverified future dates unless evidence establishes otherwise. Do not edit those headers and do not replace them with 2026-11-30
    - Add the standard five-field header to `docs/requirements-review.md` without changing its content, and add it to `docs/00-product/index.md`
    - _Requirements: 21.5, 21.6, 25.2_
  - [x] 19.5 Synchronize RD-06, acceptance check D-04 and the process-criteria rows (RD-06, RD-07, D-06a)
    - In `docs/02-architecture/domain-model.md` and `docs/02-architecture/domain-lifecycle.md` replace "candidate" with the current adopted status (AM-08) where the text describes current status and keep it where it describes the historical proposal. Do not edit definitions
    - Clarify the pass condition of check D-04 in `docs/10-validation/acceptance-groups.md` so it distinguishes designation as a candidate at proposal time from adoption through an approved amendment
    - In `docs/10-validation/traceability-matrix.md` mark rows 23.2 and 23.3 as process criteria with scoped evidence and status Pending, and row 24.5 as resolved only when the final report is accepted by the Reviewer. State exactly what was inspected and what cannot be established without version control
    - _Requirements: 16.4, 25.6, 23.2, 23.3, 24.5_
  - [x] 19.6 Prepare the RD-05 verification-deadline decision proposal (RD-05, D-05a)
    - Write `docs/10-validation/rd-05-deadline-proposal.md`. Do not edit any state machine and do not hardcode a deadline. Cover: the precise definition of the verification deadline, the event it is calculated from, whether it is configurable, whether media or object types need different deadlines, behavior when it expires with insufficient evidence, and the relationship between retry exhaustion, failed-object recording and invalidation. Give options, a recommendation with rationale and confidence, effects on NT-1, abandoned-run treatment, INV-028, CG-06 and the affected documents, and the exact proposed AM-16 text. Only the Backup_Subsystem through CG-06 may execute the transitions
    - _Requirements: 12.8, 12.9, 12.10, 12.11, 12.14, 12.15, 12.27_
- [x] 20. Reviewer remediation, part 2: RD-05 decision support, acceptance inspection, risk disposition and validation (authorized by the Reviewer on 2026-11-30)
  - [x] 20.1 Compare guard structures G1 and G2 for the RD-05 transitions
    - Write `docs/10-validation/rd-05-guard-comparison.md`. G1 is the Reviewer's baseline; G2 is not adopted. Show exact transition guards, and behavior after normal run completion, definitive verification failure, retry exhaustion, deadline expiration, and a crashed or unreachable run. State whether either can invalidate a Recovery_Point prematurely. Preserve the principle that a live run cannot be invalidated. Edit no state machine
    - _Requirements: 12.8, 12.9, 12.10, 12.11, 12.14, 12.15, 12.27_
  - [x] 20.2 Evaluate the verification-deadline parameters k, D_min and D_cap
    - Write `docs/10-validation/rd-05-parameter-evaluation.md`: alternatives with proposed values, rationale, Capacity_Model inputs, expected verification duration, behavior for Small, Medium, Large and Very Large libraries and for the Critical tier, and sensitivity to workload and throughput assumptions. Finalize no value
    - _Requirements: 12.12, 12.13, 17.1, 17.7_
  - [x] 20.3 Write the formal run-liveness proposal (O-1)
    - Write `docs/10-validation/rd-05-run-liveness-proposal.md` defining authoritative run termination, terminal events and audit records, writer lease or heartbeat semantics, lease expiration behavior, epoch or fencing behavior for stale workers, crash recovery, and behavior when termination cannot be established. A missing heartbeat alone is not evidence that a run ended. Analyze an authoritative terminal event combined with lease and epoch fencing against the existing architecture (failover, backup-architecture, governance kernel); adopt nothing
    - _Requirements: 11.1, 11.5, 11.9, 12.8, 12.14_
  - [x] 20.4 Assess the Critical RPO capacity gap (O-2)
    - Write `docs/10-validation/rd-05-capacity-gap.md`. Distinguish RPO from the Recovery_Point verification deadline. Use the Capacity_Model (read only) to test whether the full manifest re-read per run can meet the Critical 1 hour RPO for Large and Very Large libraries and report the gap honestly. Document incremental or chunk-level verification as alternatives with architectural implications and evidence requirements. Do not weaken the RPO and do not implement alternatives
    - _Requirements: 12.12, 12.26, 17.1, 17.10_
  - [x] 20.5 Write the risk disposition report for the 26 High-exposure risks
    - Write `docs/10-validation/risk-disposition.md`: for each High risk the required evidence, existing mitigation, gap, outstanding Reviewer decision and a recommended disposition (accept, mitigate further, defer to a named phase). Mark nothing accepted. Add the missing UC-800 to UC-816 reference to RK-L03 in the risk register and change nothing else there
    - _Requirements: 20.1, 20.5, 24.6_
  - [x] 20.6 Inspect acceptance groups A and B against their pass conditions
    - Write `docs/10-validation/acceptance-assessment/group-A-B.md`. For every check give ID, pass condition, evidence location, result PASS, FAIL, PENDING or BLOCKED-RD-05, and basis (agent inspection). Document existence, headings or keyword matches are not sufficient unless the pass condition requires only those
    - _Requirements: 24.1, 24.2, 24.4_
  - [x] 20.7 Inspect acceptance groups C and D
    - Same method and output format, `docs/10-validation/acceptance-assessment/group-C-D.md`. Mark checks that depend on the Recovery_Point state machine, NT-1 or the CG-06 evidence table as BLOCKED-RD-05
    - _Requirements: 24.1, 24.2, 24.4_
  - [x] 20.8 Inspect acceptance groups E and F
    - Same method and output format, `docs/10-validation/acceptance-assessment/group-E-F.md`
    - _Requirements: 24.1, 24.2, 24.4_
  - [x] 20.9 Inspect acceptance groups G and H
    - Same method and output format, `docs/10-validation/acceptance-assessment/group-G-H.md`. Mark checks that depend on the Recovery_Point state machine, NT-1 or abandoned-run treatment as BLOCKED-RD-05
    - _Requirements: 24.1, 24.2, 24.4_
  - [x] 20.10 Inspect acceptance groups I, J and K
    - Same method and output format, `docs/10-validation/acceptance-assessment/group-I-J-K.md`. Run the Capacity_Model script read only for I-04. J-08 stays FAIL while any High risk lacks Reviewer acceptance. Group K results depend on task 20.11 mechanical results where noted
    - _Requirements: 24.1, 24.2, 24.3, 24.4_
  - [x] 20.11 Run the mechanical validations
    - Write `docs/10-validation/mechanical-validation.md` with commands, outputs and results: full relative-link and anchor validation, YAML validation of `invariants.yaml` against its schema document, Capacity_Model reproducibility (two runs identical, `--check-doc`), traceability completeness (every criterion of Requirements 1 to 31 has a row), ADR reference checks (ADR-001 to ADR-026, statuses against the ADR index), Invariant reference checks, and document header checks. Report failures honestly and fix none outside the validation report
    - _Requirements: 24.3, 21.7, 16.5, 17.6_
  - [x] 20.12 Synchronize the reports and the decision register
    - Update `docs/10-validation/reviewer-remediation-plan.md` (decision register with every decision, status and open item; AM-16 reserved; RD-05 unresolved questions), `consistency-review.md` and `final-report.md` so they describe one repository state using the acceptance assessment, risk disposition and mechanical validation. Fix stale "ADR-001 to ADR-025" wording in those reports, `invariants-schema.md` and `invariant-catalog.md`. Overall status stays NOT READY with the evidence for it. Do not mark any risk accepted and do not convert Pending or Blocked into Pass
    - _Requirements: 24.4, 24.5, 24.6, 25.4_
- [x] 21. Reviewer remediation, part 3: RD-05 revisions, acceptance-failure fixes, risk disposition proposal, cleanup and re-assessment (authorized by the Reviewer on 2026-11-30)
  - [x] 21.1 Clarify the G1 guard for incomplete re-read evidence (Q-1)
    - Write `docs/10-validation/rd-05-g1-clarified-guard.md`: the clarified G1 guard, the resulting transition table and negative tests, shown before adoption. Incomplete re-read evidence may qualify as an invalidation cause but is not proof that the run ended; adopt nothing
    - _Requirements: 12.8, 12.9, 12.14, 12.15, 12.27_
  - [x] 21.2 Revise the verification-deadline parameter evaluation
    - Revise `docs/10-validation/rd-05-parameter-evaluation.md` with low-to-high variation, the cap-below-healthy-duration cases, infeasible deadline versus failed run, the effect of removing or changing the cap, and Critical-tier behavior separately. Select no set and finalize no value
    - _Requirements: 12.12, 12.13, 17.1, 17.7_
  - [x] 21.3 Revise the run-liveness proposal (LF-3, LF-5)
    - Revise `docs/10-validation/rd-05-run-liveness-proposal.md` to resolve LF-3 (fencing without breaking credential isolation, a worker that lost its lease or epoch cannot write even if it keeps running) and LF-5 (a run that terminates while VERIFIED), with a consistency review against the existing architecture. Adopt nothing
    - _Requirements: 11.1, 11.5, 12.3, 12.8, 12.14_
  - [x] 21.4 Evaluate the five Critical RPO alternatives (O-2)
    - Revise `docs/10-validation/rd-05-capacity-gap.md` to evaluate alternatives (a) to (e) against R12.10, COMMITTED and VALIDATED semantics, data integrity, recovery correctness, complexity, storage and network overhead, failure behavior and verifiability. Keep the gap open and weaken no RPO
    - _Requirements: 12.10, 12.12, 12.26, 17.10_
  - [x] 21.5 Prepare the complete risk disposition proposal for the 26 High risks
    - Rewrite `docs/10-validation/risk-disposition.md` with the required entry fields, the RK-O01 taxonomy inspection, evidence for the RK-T05 and RK-C01 rating proposals, and ADR-026 traceability for RK-S02. Accept nothing; create no Critical band
    - _Requirements: 20.1, 20.5, 24.6_
  - [x] 21.6 Fix the failover findings F-01 and F-02
    - Resolve the Authority_Domain epoch statement and the promotion health and catalog-currency checks in `docs/06-storage/failover.md` where the requirements determine the answer, and record design-choice items as proposals
    - _Requirements: 11.1, 11.2, 11.3, 11.4_
  - [x] 21.7 Fix file identity and Read_Model consistency (C-02, C-06)
    - Reconcile the file identity statements and the Read_Model register across the domain and media documents
    - _Requirements: 9.3, 9.5, 9.6, 9.7, 9.13, 9.14, 13.2_
  - [x] 21.8 Reconcile RPO and RTO definitions and values (I-07, I-08)
    - Reconcile the RPO and RTO definitions and values across deployment topologies, the RPO and RTO matrix, runbooks and the recovery test plan
    - _Requirements: 8.4, 12.26, 17.10_
  - [x] 21.9 Fix D-06 and E-03
    - Make the two-writer Policy prohibition discoverable in the governance kernel and state subsystem ownership per step in `replication-integrity-health.md`
    - _Requirements: 2.5, 16.9, 10.5, 10.11, 3.5_
  - [x] 21.10 Repair A-09, B-04, B-06, B-12 and G-07 evidence
    - Repair the platform matrix source cells, the ADR-005 and ADR-019 links, ADR basis citations without fabricating sources, the modular-monolith score arithmetic, and reviewer-decision traceability
    - _Requirements: 5.4, 7.6, 3.4, 18.6, 12.23_
  - [x] 21.11 Remove retired INV-031 and INV-032 from current normative use (K-05)
    - Replace live uses with INV-021 and INV-014 and preserve historical and retirement references
    - _Requirements: 25.5, 25.6, 16.4_
  - [x] 21.12 Reconcile Appendix F, the ADR range, glossary and the assumption count
    - Align Appendix F wording with the amendment log, fix ADR-001 to ADR-025 references including `glossary.md` (CR-27), and publish a single counting method for assumptions with the reason earlier counts differed
    - _Requirements: 25.2, 25.3, 18.3, 20.2_
  - [x] 21.13 Clean up index, statuses, template links and propose the file cleanup scope
    - Fix the ADR status vocabulary in `CONVENTIONS.md`, index and header Status mismatches, unindexed documents and ADR-TEMPLATE placeholder links, and write a proposal explaining the scope and impact of removing `__pycache__` and the 30 byte order marks without doing either
    - _Requirements: 21.5, 21.6, 21.7_
  - [x] 21.14 Re-assess acceptance groups A and B
    - Update `docs/10-validation/acceptance-assessment/group-A-B.md` against current text, keeping the task 20 result in a previous-result column
    - _Requirements: 24.1, 24.2, 24.4_
  - [x] 21.15 Re-assess acceptance groups C and D
    - Update `group-C-D.md` the same way
    - _Requirements: 24.1, 24.2, 24.4_
  - [x] 21.16 Re-assess acceptance groups E and F
    - Update `group-E-F.md` the same way
    - _Requirements: 24.1, 24.2, 24.4_
  - [x] 21.17 Re-assess acceptance groups G and H
    - Update `group-G-H.md` the same way
    - _Requirements: 24.1, 24.2, 24.4_
  - [x] 21.18 Re-assess acceptance groups I, J and K
    - Update `group-I-J-K.md` the same way
    - _Requirements: 24.1, 24.2, 24.3, 24.4_
  - [x] 21.19 Re-run the mechanical validations
    - Update `docs/10-validation/mechanical-validation.md` with the second run and the comparison with the first
    - _Requirements: 24.3, 21.7, 16.5, 17.6_
  - [x] 21.20 Synchronize the reports, change register and decision register
    - Update the remediation plan, the change register, `consistency-review.md` and `final-report.md` to one repository state. Overall status stays NOT READY unless every mandatory condition is met
    - _Requirements: 24.4, 24.5, 24.6, 25.4_
- [x] 22. Pragmatic Phase 01 readiness reassessment and transition plan (authorized by the Reviewer on 2026-11-30; produces docs/10-validation/phase-01-pragmatic-readiness.md; no normative changes without approval)
  - Reassess the Blueprint against the actual Phase 01 scope (roadmap section 5.2), build the dependency map, triage the open decisions, High risks, assumption families and acceptance checks into dispositions A to F, prepare the RD-05 and O-2 decision packet, define the minimum sufficient Phase 01 architecture, the four validation levels, a new narrow Phase 01 entry gate with traceability to the existing 128-check register, and the first implementation vertical slice with stop conditions. Do not resolve RD-05, accept risks, adopt ADRs or start implementation
    - _Requirements: 19.1, 19.2, 19.11, 24.1, 24.6, 25.4_

- [x] 23. Final consistency review of the pragmatic Phase 01 readiness proposal (authorized by the Reviewer on 2026-11-30; targeted corrections only)
  - Reconcile decision counts, risk terminology, J-08/R24.6 normative authority, the 41 non-PASS checks, the ADR-007/008 status ambiguity, repository state and document integrity of `docs/10-validation/phase-01-pragmatic-readiness.md`. Version 0.1.1 if corrected. No new remediation plan, no architecture expansion, no implementation
    - _Requirements: 24.1, 24.6, 25.2, 25.4_
- [ ] 25. Phase 01 Activation and First Vertical Slice (authorized by the Reviewer via Task 25 mission statement on 2026-11-30)
  - [x] 25.A Record Reviewer decisions (D-10, D-09/RK-T01..C03, ADR working-model constraints, hygiene D-20b/D-20)
  - [x] 25.B Hygiene cleanup (D-20b stray file removed, D-20 __pycache__ removed)
  - [x] 25.C Prepare ADR-002 Policy A vs B comparison and STOP for Reviewer decision (comparison written; Reviewer choice still outstanding)
  - [ ] 25.D Platform capability spike (filesystem and Rust binding parts done on Windows desktop, S1 to S5 pass; media-library access, background execution and non-Windows targets not tested)
  - [x] 25.E RK-S05 parser isolation design before import path is written (design written in phase-01-design.md; tests IS-1..IS-8 not yet run)
  - [x] 25.F Implement catalog core (Media_Asset, Media_Revision, Stored_Object, Replica; SQLite schema v1; single writer; schema_version constant). Implemented in core/pme_catalog; contract in docs/12-roadmap/catalog-schema-v1.md; 14 tests pass; awaiting Reviewer report before 25.G
  - [x] 25.G Implement local storage driver (content-addressed write-once object store behind ADR-024 port; derived-content separation). Implemented in core/pme_storage; design and results in docs/12-roadmap/storage-driver-v1.md; 18 tests pass; awaiting Reviewer review before 25.H
  - [x] 25.H Implement import pipeline (folder discovery, file type validation, metadata extraction, ingest gate, tier assignment, audit event). Implemented in core/pme_import, pme_sandbox, pme_mp4 and catalog schema 1.1; results in docs/12-roadmap/import-pipeline-v1.md; awaiting Reviewer review before 25.I
  - [x] 25.I Implement browse read models (timeline projection, thumbnail cache; non-writer; posture display). Implemented in core/pme_browse and catalog schema 1.2; thumbnail generation and UI await Reviewer decisions; results in docs/12-roadmap/browse-read-models-v1.md
  - [x] 25.J Execute tests 01-A1 to 01-A5 and document results. 01-A1, 01-A2, 01-A3, 01-A5 PASS; 01-A4 FAIL on 300-500 MB video ingest (p95 16.2 s vs 10 s); results in docs/12-roadmap/acceptance-phase-01.md
  - [x] 25.K Phase 01 exit assessment. Reviewer decision 2026-12-04: conditional PASS; conditions recorded and met (docs/12-roadmap/phase-01-exit-assessment.md sections 10 and 11)
    - [x] 25.K.1 Remove the AppContainer profile and the sandbox tool folder on uninstall (Reviewer request 2026-12-02). pme_import::remove_sandbox and the pme_remove_sandbox tool; tested
    - [x] 25.K.2 Collect every remaining Phase 01 limitation in one document (EXIF, sidecars, non-MP4 containers, thumbnails, UI and others) (Reviewer request 2026-12-02). docs/12-roadmap/phase-01-limitations.md
    - [x] 25.K.3 Record the Reviewer decisions at Phase 01 exit (conditional PASS; ADR-002 Accepted scoped; ADR-001 and ADR-006 Proposed; Phase 02 on Android and Linux) and schedule the open limitations
    - [x] 25.K.4 Close L-44 for the registry and named pipes (sandbox test with controls)
    - [x] 25.K.5 Coverage-guided fuzzing of pme_mp4 (RK-S05): one defect found and fixed (sub-millisecond duration reported as 0), then 173 million clean executions
- [ ] 26. Phase 02 prerequisites and items scheduled at the Phase 01 exit (Reviewer decisions 2026-12-04; Phase 02 assumes Android and Linux; not started)
  - [x] 26.A User interface, with the ADR-001 decision (Phase 02 prerequisite). Shell done in 27.0.4; ADR-001 decision pending
  - [x] 26.B Revision creation in the Catalog and its acceptance check (Phase 02 prerequisite; left 01-A4). Done in 27.0.3
  - [ ] 26.C Windows desktop installer that runs remove_sandbox on uninstall (L-06, L-50, L-51)
  - [ ] 26.D Power-loss test of the store and the Catalog in a virtual machine (L-34)
  - [ ] 26.E RD-M and Large-scenario Catalog runs and the Hub write-path benchmark (L-63, ADR-006, RK-T02)
  - [ ] 26.F Port the core to Linux and Android with a parser-isolation mechanism per platform and IS-1 to IS-9 tests before any parsing there (L-01, RK-S05, RK-T01)
  - [ ] 26.G Window-object and clipboard isolation tests with the Windows UI (rest of L-44)
- [ ] 27. Phase 02 increments (plan: docs/12-roadmap/phase-02-entry-plan.md; decisions E1 to E9 recorded 2026-12-05)
  - [ ] 27.0 Prerequisites: core on Linux, Linux parser isolation (spike of two options, then choice), revision creation (26.B), Flutter UI shell on Windows and Linux (26.A)
    - [x] 27.0.1 Core crates build and pass their tests on Linux (WSL and CI). 62 tests on WSL Ubuntu 24.04; CI job core-linux
    - [x] 27.0.2 Linux isolation spike: bubblewrap and Landlock plus seccomp, IS tests and measurements; stop for the E5 choice. Both pass; recommendation B in docs/12-roadmap/linux-isolation-spike.md
    - [x] 27.0.2b Linux sandbox product version (Landlock plus seccomp, E5 = B) and import pipeline on Linux; docs/12-roadmap/linux-sandbox-v1.md
    - [x] 27.0.3 Revision creation (26.B). docs/12-roadmap/revisions-v1.md
    - [x] 27.0.4 Flutter UI shell (26.A). Windows and Linux; docs/12-roadmap/ui-shell-v1.md
  - [x] 27.1 Hub and pairing (02-A1, 02-A6). Gate passed 2026-12-08 (limitations HL-01 to HL-12 accepted). Design and dependencies approved 2026-12-07 (docs/12-roadmap/phase-02-1-hub-pairing-proposal.md, Q1 to Q5). Implemented: docs/12-roadmap/hub-pairing-v1.md
    - [x] 27.1.1 pme_identity: Ed25519 key, fingerprint, self-signed certificate, key storage (DPAPI, 0600 file)
    - [x] 27.1.2 Catalog schema 1.3: Device registry, pairing tokens, revocation list version
    - [x] 27.1.3 pme_hub and pme_link: pinned mutual TLS 1.3, pairing ceremony, access tokens, revocation, Hub command-line tool
    - [x] 27.1.4 02-A1 and 02-A6 automated, with weakening checks; Hub on Linux and Device on Windows over the network
    - [x] 27.1.5 App: Pair with a Hub screen
    - [x] 27.1.6 cargo-deny in CI (N-CI)
  - [x] 27.2 Sync and Ingest_Receipt (02-A2, 02-A3, 02-A5, 02-A8). Gate passed 2026-12-08 (ADR-012 option a; SL-01 to SL-14 accepted). Design approved 2026-12-08 (docs/12-roadmap/phase-02-2-sync-proposal.md, Q1 to Q7). Implemented: docs/12-roadmap/sync-v1.md
    - [x] 27.2.1 Catalog schema 1.4: ingest operations, Tombstones, change log, offline periods, Device sync offers
    - [x] 27.2.2 Hub: offers, chunks, staging, Ingest_Receipt, commit gate into the Hub library; trash, restore, delete now, privacy; manifest, checkpoint, offline-period gate
    - [x] 27.2.3 Device sync engine in pme_link; privacy command on the local library
    - [x] 27.2.4 02-A2, 02-A3, 02-A5, 02-A8 automated with weakening checks; Hub on Linux, Device on Windows
    - [x] 27.2.5 App: send to Hub, per-asset state, Hide and Vault, conflict choices
    - [x] 27.2.6 Report, ADR-012 transport confirmed, gate
  - [ ] 27.3 K1, Interim_Backup and Protection_Receipt (02-A9 to 02-A12)
    - [x] 27.3.0 ADR-026 step 1 (criteria and weights, decided 2026-12-08) and step 2 (spike of K-A, K-B, K-C; docs/12-roadmap/phase-02-3-adr026-criteria.md) done: docs/12-roadmap/adr026-spike-report.md; step 3 2026-12-08: RustCrypto for K1, aws-lc-rs for TLS, ADR-026 Accepted
    - [x] 27.3.1 pme_keys: Recovery_Code, verifier, recovery KEK, KB, DEKs, wrapping, PMEOBJ1 object format (design approved 2026-12-10, docs/12-roadmap/phase-02-3-proposal.md)
    - [x] 27.3.2 S3 client with SigV4; Interim_Backup configure, check, run, verify, restore; schema 1.5
    - [x] 27.3.3 Ingest gate and signed Protection_Receipt; Device receipts
    - [x] 27.3.4 02-A9 to 02-A12 automated with weakening checks; Hub-loss drill on Linux
    - [x] 27.3.5 App: Protect my library flow, Protected state
  - [ ] 27.4 Cleanup gate and Android Device (02-A4, 02-A7, RK-T01)## Notes

- Tasks marked with `*` are optional document, schema or calculation checks and can be skipped for a faster first pass.
- Each task references requirement IDs for traceability. Property checks cite the property numbers of `design.md`.
- No task writes application code, a migration or installs a dependency. The Capacity_Model script, if chosen over a spreadsheet, uses only a standard library.
- Task 1.4 records the DD-01 to DD-05 questions for the Reviewer. Task 17.4 is the only task that may change `requirements.md`, and only for approved items.
- This workflow only creates the plan. To begin, open `tasks.md` and click "Start task" next to a task.

## Task Dependency Graph

```json
{
  "waves": [
    { "id": 0, "tasks": ["1.1"] },
    { "id": 1, "tasks": ["1.2", "1.3", "1.4", "2"] },
    { "id": 2, "tasks": ["3.1"] },
    { "id": 3, "tasks": ["3.2", "3.3", "3.4", "3.5", "3.6", "3.7", "3.8"] },
    { "id": 4, "tasks": ["3.9"] },
    { "id": 5, "tasks": ["4"] },
    { "id": 6, "tasks": ["5.1", "5.3", "5.4", "5.7", "5.8", "5.9"] },
    { "id": 7, "tasks": ["5.2", "5.5", "5.6"] },
    { "id": 8, "tasks": ["6.1"] },
    { "id": 9, "tasks": ["6.2", "6.6"] },
    { "id": 10, "tasks": ["6.3"] },
    { "id": 11, "tasks": ["6.4", "6.5"] },
    { "id": 12, "tasks": ["7.1", "7.2", "7.6"] },
    { "id": 13, "tasks": ["7.3", "7.4", "8.1"] },
    { "id": 14, "tasks": ["7.5", "8.2", "8.3"] },
    { "id": 15, "tasks": ["8.4", "8.5", "8.6", "8.7", "8.9"] },
    { "id": 16, "tasks": ["8.8", "8.10"] },
    { "id": 17, "tasks": ["9"] },
    { "id": 18, "tasks": ["10.1", "11.1"] },
    { "id": 19, "tasks": ["10.2", "10.3", "11.2", "11.4", "11.5"] },
    { "id": 20, "tasks": ["10.4", "11.3", "11.6"] },
    { "id": 21, "tasks": ["10.5", "10.6"] },
    { "id": 22, "tasks": ["12"] },
    { "id": 23, "tasks": ["13.1"] },
    { "id": 24, "tasks": ["13.2", "13.3", "13.4"] },
    { "id": 25, "tasks": ["13.5", "13.6", "13.7"] },
    { "id": 26, "tasks": ["13.8"] },
    { "id": 27, "tasks": ["14.1"] },
    { "id": 28, "tasks": ["14.2", "14.3", "14.4", "14.5"] },
    { "id": 29, "tasks": ["15.1"] },
    { "id": 30, "tasks": ["15.2"] },
    { "id": 31, "tasks": ["16"] },
    { "id": 32, "tasks": ["17.1"] },
    { "id": 33, "tasks": ["17.2", "17.3"] },
    { "id": 34, "tasks": ["17.4"] },
    { "id": 35, "tasks": ["17.5"] },
    { "id": 36, "tasks": ["17.6"] },
    { "id": 37, "tasks": ["18"] },
    { "id": 38, "tasks": ["19.1", "19.2", "19.6"] },
    { "id": 39, "tasks": ["19.3", "19.5"] },
    { "id": 40, "tasks": ["19.4"] },
    { "id": 41, "tasks": ["20.1", "20.2", "20.3", "20.4", "20.5"] },
    { "id": 42, "tasks": ["20.6", "20.7", "20.8", "20.9", "20.10"] },
    { "id": 43, "tasks": ["20.11"] },
    { "id": 44, "tasks": ["20.12"] },
    { "id": 45, "tasks": ["21.1", "21.2", "21.3", "21.4", "21.5"] },
    { "id": 46, "tasks": ["21.6", "21.7", "21.8", "21.9"] },
    { "id": 47, "tasks": ["21.10"] },
    { "id": 48, "tasks": ["21.11"] },
    { "id": 49, "tasks": ["21.12", "21.13"] },
    { "id": 50, "tasks": ["21.14", "21.15", "21.16", "21.17", "21.18"] },
    { "id": 51, "tasks": ["21.19"] },
    { "id": 52, "tasks": ["21.20"] },
    { "id": 53, "tasks": ["22"] },
    { "id": 54, "tasks": ["23"] },
    { "id": 55, "tasks": ["25.A","25.B","25.C"] },
    { "id": 56, "tasks": ["25.D","25.E"] },
    { "id": 57, "tasks": ["25.F","25.G"] },
    { "id": 58, "tasks": ["25.H","25.I"] },
    { "id": 59, "tasks": ["25.J","25.K"] }
  ]
}
```









