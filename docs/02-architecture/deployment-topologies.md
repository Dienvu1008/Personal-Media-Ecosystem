# Deployment Topologies and Recovery Objectives

| Field | Value |
|---|---|
| Title | Deployment Topologies and Recovery Objectives |
| Status | Draft |
| Version | 0.1.2 |
| Last updated | 2026-11-30 |
| Linked requirements | [R8](../../.kiro/specs/personal-media-ecosystem/requirements.md) (8.1, 8.2, 8.3, 8.4, 8.5, 8.6), [R17](../../.kiro/specs/personal-media-ecosystem/requirements.md) (17.10) |

Terms are defined in the [glossary](./glossary.md).

## 1. Purpose and reading rules

This document defines the seven deployment topologies a home user can choose, the recovery objectives of each, and the rules for the optional cloud component. A deployment topology is a user-facing setup (what hardware the user owns and how it is used). A storage topology is one of A to F of Appendix B, defined in the [storage architecture](../06-storage/storage-architecture.md#4-storage-topologies-a-to-f). Each deployment topology maps to one or more storage topologies (Requirement 8.2).

Reading rules:

- **Nothing here is measured.** Every RPO and RTO value is either a figure of the [Capacity_Model](../10-validation/capacity-performance-model.md), which is itself an estimate, or an Assumption of section 10 with a confidence level (Requirement 8.4). The Basis column of each table names the source.
- **Tier objectives are inherited.** The tier RPO and RTO targets are rows 15 and 16 of the [tier table](../06-storage/storage-architecture.md): Standard 24 hours and 7 days, Important 4 hours and 48 hours, Critical 1 hour and 24 hours (A-115, A-116). This document states what each topology can achieve against them and does not define a second set.
- **One definition of RPO and RTO.** [Section 3.1](#31-terms-used-in-the-topology-tables) defines RPO and RTO once for each copy class (Replica copies and backups). The [RPO and RTO matrix](../10-validation/rpo-rto-matrix.md), the [runbook overview](../07-backup-recovery/runbooks/00-overview.md#51-definitions-used-in-the-runbooks) and the [recovery test plan](../10-validation/recovery-test-plan.md) use these definitions and do not restate them. The measurement basis of the Backup RPO (COMMITTED or VALIDATED) is **Proposed, pending Reviewer decision** (section 3.1).
- **Cases.** "Base" and "high" are the planning and pessimistic cases of the Capacity_Model, on its reference hardware tier for each Library_Scenario (Small, Medium, Large, Very Large). A range such as "1.7 h to 14.0 h" runs from Small to the scenario with the largest value. The figure for each scenario is in the Capacity_Model section named in the Basis.
- **Failure_Domain claims.** A domain counts as covered only when its independence claim is Verified. A claim that is only Declared does not count ([storage architecture, section 7](../06-storage/storage-architecture.md)).
- **Excluded time.** The time to obtain replacement hardware and a working network is excluded from every RTO (A-D10 in the [runbook overview](../07-backup-recovery/runbooks/00-overview.md)), as is the containment time of a ransomware infection (A-D08).
- **No recovery.** Where the design cannot deliver an outcome, the table says "No recovery" and gives no number.
- **Not executed.** No recovery procedure has been run on hardware (UC-D02). The recovery test plan in `docs/10-validation` defines the drills.

## 2. Overview and mapping to storage topologies (Requirements 8.1, 8.2)

| ID | Deployment topology | Operating_Mode | Storage topologies (Appendix B) | Failure_Domains covered when Verified | Highest Protection_Tier minimum reachable ([storage architecture 4.8](../06-storage/storage-architecture.md)) |
|---|---|---|---|---|---|
| DT-1 | Standalone | Mode A | A (with an Interim_Backup) | Disk, if a backup disk exists | Standard |
| DT-2 | Single hub | Mode B | A (with an Interim_Backup or repository on the Hub) | Disk | Standard |
| DT-3 | Primary plus secondary PC | Mode C with two nodes | B | Disk, host | Standard |
| DT-4 | PC plus NAS | Mode C or D | B or C when the NAS runs the node software. D when the NAS holds an isolated Backup_Repository | Disk, host. Credential, if the repository credentials are isolated | Standard. Important only with an off-site element (DT-6 or DT-7) |
| DT-5 | Primary plus secondary plus backup | Mode C or D | D | Disk, host, credential. Power and site only if the repository is placed apart | Standard. Important with an off-site element |
| DT-6 | Multi-site | Mode D | E (with D at each site) | Site, plus those of DT-5 at each site | Critical, with verified spread claims and an immutable copy |
| DT-7 | Optional cloud | Any mode | F, as an addition to any of A to E | Provider account, if its credentials are independent | Adds the off-site and, if Verified, the immutable element to the topology below it |

DT-7 is not a stand-alone setup. It adds a cloud Storage_Target to DT-1 to DT-6 and never replaces a local topology (Requirement 8.1 lists it as a topology of its own because it changes the Failure_Domains, the recovery objectives and the data that leaves the network).

## 3. Common model figures used in the topology tables

Every topology table cites these figures by identifier. All are estimates from the Capacity_Model on its reference tier. They assume the reference topology of three nodes (four for Very Large) and a Backup_Repository on a separate local device (A-CM13). Restore times depend on library size, disk rate and link rate, not on the node count, so they apply to every topology. Rebuild times for a node count that differs from the reference are an extension, labelled A-DT05.

| ID | Figure | Base | High | Capacity_Model source |
|---|---|---|---|---|
| M1 | Import burst: time until the second Replica exists (Wi-Fi leg plus copy) | 9.5 min to 11.5 min | 2.7 h to 3.1 h | Section 7.3, F-20; findings F3 |
| M2 | Full restore from a local repository | 1.7 h (Small) to 14.0 h (Large); Medium 7.3 h; Very Large 11.5 h | 6.5 h (Small) to 2.2 d (Large); Medium 26.8 h; Very Large 37.5 h | Section 7.3, F-17 |
| M3 | Restore of Critical assets and Catalog | 5.4 min to 43.2 min | 59.0 min to 7.9 h | Section 7.3, F-18 |
| M4 | Restore of Critical and Important assets and Catalog | 21.1 min to 2.8 h | 2.6 h to 20.9 h | Section 7.3, F-18 |
| M5 | Full restore from a cloud repository over the WAN downlink | 3.7 h (Small), 15.4 h (Medium), 2.6 d (Large), 11.8 d (Very Large) | 29.1 h (Small), 5.0 d (Medium), 22.6 d (Large), 108.4 d (Very Large) | Section 7.3, F-17 |
| M6 | Time_At_Risk of Critical assets after the loss of one node (3 nodes, 4 for Very Large) | 3.0 d (Small to Large), 4.4 h (Very Large) | 14.0 d to 14.3 d (Small to Large), 8.6 h (Very Large) | Section 7.3, F-14; finding F1 |
| M7 | Initial replication of the library to the other nodes | 62.7 min (Small) to 8.4 h (Large) | 4.5 h (Small) to 36.2 h (Large) | Section 7.3, F-12 |
| M8 | Transfer of Originals and Catalog over the WAN uplink, one copy | 13.9 h (Small), 2.4 d (Medium), 11.6 d (Large), 58.0 d (Very Large) | 5.4 d (Small), 22.3 d (Medium), 107.7 d (Large), 538.3 d (Very Large) | Section 7.2; finding F5 |
| M9 | Catalog write gap during failover | Automatic or semi-automatic: 65 s. Manual: 8.0 h | Manual: 24.0 h | Section 7.7, F-21 |
| M10 | Rebuild to full target after loss of one node, reference tier | 4.2 h (Small, 4 h grace plus copy) to 3.3 d (Large) | 14.2 d (Small) to 15.7 d (Large) | Section 7.3, F-14 |
| M11 | Restore from a cloud repository over the WAN downlink, priority subsets: Critical and Catalog (a), Critical, Important and Catalog (b). Derived with F-17 and F-18 (A-RM01 of the [RPO and RTO matrix](../10-validation/rpo-rto-matrix.md)) | (a) 11.3 min (Small), 47.5 min (Medium), 3.2 h (Large), 14.5 h (Very Large). (b) 44.1 min, 3.1 h, 12.6 h, 57.0 h | (a) 4.4 h, 18.3 h, 82.5 h, 16.5 d. (b) 11.7 h, 48.3 h, 9.1 d, 43.5 d | Section 7.3, F-17, F-18 (WAN branch) |
| M12 | Transfer of Critical assets and Catalog over the WAN uplink, one copy (seeding of the first priority subset) | 42.9 min (Small), 3.0 h (Medium), 14.3 h (Large), 3.0 d (Very Large) | 19.6 h, 3.4 d, 16.4 d, 81.8 d | Section 7.2, F-11 (A-RM01) |
| M13 | Transfer of Critical, Important assets and Catalog over the WAN uplink, one copy | 2.8 h (Small), 11.8 h (Medium), 2.3 d (Large), 11.7 d (Very Large) | 2.2 d, 8.9 d, 43.2 d, 216.1 d | Section 7.2, F-11 (A-RM01) |

The Capacity_Model also records, in its [findings F1 to F5](../10-validation/capacity-performance-model.md#9-findings-and-required-changes-requirement-1710), where its results contradict a stated RPO or RTO. Section 13 of this document lists how each finding affects the topologies.

### 3.1 Terms used in the topology tables

This section is the single definition of RPO and RTO for each copy class (Requirements 8.3, 8.4, 12.26). The tier values are rows 15 and 16 of the [tier table](../06-storage/storage-architecture.md#62-the-tier-table) (RPO 24 h, 4 h, 1 h and RTO 7 d, 48 h, 24 h for Standard, Important, Critical). The tier table is the only source of those values. This section defines what is measured against them and changes none of them.

The tier table gives one RPO value per tier and does not split it by copy class (Requirement 10.3 lists RPO as an attribute of the tier Policy, and Requirements 12.21 to 12.23 give no RPO value). The documents apply the tier RPO to Replica copies and to backups. That reading is recorded as a reading and not as a decision in the [capacity-gap document, section 4.2](../10-validation/rd-05-capacity-gap.md). It is **Proposed, pending Reviewer decision**, together with the measurement basis below.

**Replica class (live copies).**

| Term | Definition | Evidence state | Status |
|---|---|---|---|
| Catalog RPO | The most recent Catalog write that can be lost when the Catalog authority is lost and a standby is promoted. | Standby lag, at most 5 minutes (A-C01) | As before |
| Media RPO | The most recent acknowledged Original that can be lost. An Original that has a `Protection_Receipt` counts as protected, and its Media RPO is 0. Before the receipt exists, the burst lag of M1 applies. Content that has not yet been ingested stays on the Device and is not lost by a Hub failure. | `Protection_Receipt`: a verified second Replica in state HEALTHY | As before |
| Replica RPO | The name for Catalog RPO and Media RPO together. | As above | As before |
| Service RTO | Time from the confirmed trigger until the Ecosystem serves reads and writes again. | Promotion committed and the new Authority_Epoch published | As before |
| Redundancy RTO | Time from the failure until the Replica counts return to target (Time_At_Risk ends for the minimum and the target). It **includes the replacement lead time** of A-CM22 (4 h with a spare, 72 h base, 336 h high), because the Capacity_Model counts it and a Critical asset cannot be re-placed before a replacement node exists. | Replica counts of the health model at target | **Proposed, pending Reviewer decision.** A-D10 excludes hardware lead time from every other RTO. If the Reviewer excludes it here too, the A-D03 gap of RM-F2 would shrink by definition and not by design, so this document does not adopt that reading |

**Backup class (Recovery_Points and the Interim_Backup).**

| Term | Definition | Evidence state | Status |
|---|---|---|---|
| Backup RPO | The age, at the moment of failure, of the cut (the catalog revision pinned at step 2 of the run) of the newest Recovery_Point in state **COMMITTED**. Before the Backup_Subsystem exists, it is the age of the start of the newest completed Interim_Backup run, which has no Recovery_Point state and is labelled interim. The window between two runs is the RPO of the tier ([backup architecture, section 3](../07-backup-recovery/backup-architecture.md)). | COMMITTED supports "backed up" (INV-002, Requirement 12.11). TRANSFERRED and VERIFIED support no RPO statement | **Proposed, pending Reviewer decision** (decision 2 of the [capacity-gap document, section 9](../10-validation/rd-05-capacity-gap.md); finding F-CG3) |
| Validated-source age | The age of the cut of the newest Recovery_Point in state **VALIDATED**. It is a separate figure and never the Backup RPO unless the Reviewer decides so. It is older than the Backup RPO by at least the validation latency (up to 14 days, 7 days and 72 hours for Standard, Important and Critical, tier row 11). | VALIDATED is the only state that supports "validated recovery source" (Requirement 12.17) | **Proposed, pending Reviewer decision**, as above |
| RPO of a restore | The age of the cut of the Recovery_Point that the restore uses, counted back from the failure. A VALIDATED source gives the validated-source age. A COMMITTED source (an unvalidated emergency restore, CB-2 step 4) gives the Backup RPO and carries its label. | The state of the source used | Follows the two rows above |
| Restore RTO | Time from the moment the restore target and network exist (A-D10) until the validation steps of the restore pass. It is the restore part only: the handling time of blocks CB-1 and CB-2 is not in the Capacity_Model figures (A-RM07). | Restore checksum validation passed (not the VALIDATED state of a Recovery_Point) | As before |
| Backup-chain RTO | Time from the availability of a new repository until a new Recovery_Point reaches VALIDATED (A-D04). The figure M14 is the initial full copy only. It excludes the verification re-read and the validation latency, so it is a lower bound. | VALIDATED | As before |

**Which target applies to which term.** The tier RPO is read against Media RPO and Catalog RPO for Replica copies, and against Backup RPO for backups. The tier RTO is read against Restore RTO. The A-D03 and A-D04 working targets use the same three values for Redundancy RTO and Backup-chain RTO. A-D01 (A-DT02) is the Service RTO and has one value for every tier. The Critical 1-hour Backup RPO has a capacity gap that is open ([capacity-gap document, finding F-CG1](../10-validation/rd-05-capacity-gap.md)): the model does not show it reachable for Medium, Large and Very Large libraries with a full re-read per run, and no value here is adjusted.

## 4. DT-1: Standalone

**Description.** One Device (a PC or phone) holds the Library and is its own authority (Mode A). It has no Hub and no Storage_Node. Protection depends on an Interim_Backup to an external disk, a share or, if enabled under section 8, a cloud target.

**Components.** One Device with local storage. One Interim_Backup target. No standby, no Witness.

**Failure_Domains.** The Device disk, the Device, its power circuit, its site and its administrative credential are one set each. The Interim_Backup disk adds a second disk domain only. If the backup disk stays in the same room, power and site stay shared. Disk_Redundancy is not a backup.

| Aspect | Value | Basis |
|---|---|---|
| Media RPO, with an Interim_Backup | The Backup RPO of section 3.1: the age of the newest completed Interim_Backup run (interim, no Recovery_Point state). 24 hours, at best, with a daily run | A-DT01 (Low) |
| Media RPO, without an Interim_Backup | No recovery for anything stored only on the Device | Storage architecture, topology A |
| Catalog RPO | Same as the Media RPO. The Catalog is in the backup | A-DT01 |
| Service RTO | Restore RTO. No standby exists | Storage architecture, 4.2 |
| Restore RTO, Small, local backup | Base 1.7 h, high 6.5 h. Hardware time excluded | M2; A-D10 |
| Restore RTO, Small, cloud backup | Base 3.7 h, high 29.1 h | M5 |
| Tier targets reached | Standard RPO (24 h) only if the daily cadence holds. Important and Critical RPO are not reachable | A-DT01; A-115 |

| Failure | Protected | Result | Runbook |
|---|---|---|---|
| Device disk failure | Yes, if an Interim_Backup exists | Restore from backup. RPO and RTO as above | [1](../07-backup-recovery/runbooks/01-primary-disk-failure.md) |
| Device loss, theft or failure | Yes, if the backup is on another device and its key is held | Same | [2](../07-backup-recovery/runbooks/02-primary-pc-failure.md), [11](../07-backup-recovery/runbooks/11-lost-or-stolen-device.md) |
| Accidental deletion | Yes, if the Interim_Backup is non-deletion-propagating and keeps versions | Restore of the scope | [6](../07-backup-recovery/runbooks/06-accidental-deletion.md) |
| Ransomware | Only if the backup credential is not reachable from the Device | Restore from a clean point. Containment time unbounded | [5](../07-backup-recovery/runbooks/05-ransomware-infection.md) |
| Site loss (fire, theft of Device and backup together) | No, unless the backup is off-site or in the cloud | No recovery of data that existed only at the site | [8](../07-backup-recovery/runbooks/08-complete-site-loss.md) |
| Silent corruption of an Original | Detected by local verification. Repaired only from the backup | Repair source is the backup, which has no scrub of its own until the Backup_Subsystem exists | [12](../07-backup-recovery/runbooks/12-silent-corruption.md) |
| Loss of all key material (Vault or encrypted backup) | No | Unrecoverable (INV-025) | [9](../07-backup-recovery/runbooks/09-lost-encryption-keys.md) |

**Unprotected scenarios.** Site loss without an off-site copy. Any failure between two backup runs, up to the backup age. Silent corruption that reaches the backup before it is detected. Loss of keys.

**Recovery procedure.**

1. Run block CB-1 of the runbook overview (stabilize, freeze, hold the Recovery_Points).
2. Prepare replacement hardware (excluded from the RTO).
3. Choose the source by CB-2: the newest VALIDATED Recovery_Point, else a qualifying Interim_Backup, labelled as interim.
4. Restore to a new location by the seven steps (CB-3) and validate by checksum.
5. Close the recovery by CB-4: scrub of the restored scope, orphan scan, new backup run.

**Suitable Library_Scenarios.** Small. The reference tier HT-1 supports Small and Medium in the Capacity_Model (section 7.5), but a single node with one backup copy is an entry point only (storage architecture, 4.2).

## 5. DT-2: Single hub

**Description.** One Hub (a Storage_Node on a PC, mini PC or NAS running the node software) ingests from many Devices and holds the Catalog (Mode B). Devices keep their local copies until a `Protection_Receipt` exists.

**Components.** One Hub. Two or more Devices. One Backup_Repository or Interim_Backup on a disk attached to the Hub or on another device. No standby.

**Failure_Domains.** One Hub host, disk set, power circuit, site and administrative credential. The backup target adds a second disk and, if its credentials differ, a second credential domain. Devices are separate hosts, but they are clients and do not count as Replicas of ingested media.

| Aspect | Value | Basis |
|---|---|---|
| Media RPO, content not yet ingested | 0. The content is still on the Device | Operating modes 3.2 |
| Media RPO, content ingested, backup exists | The Backup RPO of section 3.1 (COMMITTED basis, Proposed): the age of the newest Interim_Backup run, or of the cut of the newest COMMITTED Recovery_Point. Tier target 24 h, 4 h, 1 h. Achieved only if the backup cadence matches. 24 h with a daily run, so the Important and Critical targets are not reachable | A-D02; A-DT01 |
| Burst import: time to the second copy | Not applicable. Only one node exists, so the Critical RPO of 1 hour is not reachable. For Standard, the Interim_Backup time bounds it | A-DT01 |
| Catalog RPO | Same as the Media RPO | Storage architecture, 4.2 |
| Service RTO, no standby | Restore RTO: the Hub is rebuilt from the backup | Failover 5.1 and runbook 2 |
| Restore RTO, local repository | Small: base 1.7 h, high 6.5 h. Critical assets and Catalog first: base 5.4 min, high 59.0 min | M2, M3 (Small only, as the matrix section 4.2) |
| Restore RTO, cloud repository only | Small: base 3.7 h, high 29.1 h. Larger libraries are not DT-2 scenarios (the 7-day Standard RTO is exceeded for Large in the high case, see DT-7) | M5; finding F4 |
| Tier RTO met by the local restore | Yes for every tier in every scenario and case on the reference tier | Capacity_Model section 9 |

| Failure | Protected | Result | Runbook |
|---|---|---|---|
| Hub disk failure | With a backup | Restore. Devices re-send content that has no `Protection_Receipt` | [1](../07-backup-recovery/runbooks/01-primary-disk-failure.md) |
| Hub host failure | With a backup | Rebuild the Hub on new hardware from the backup. Hardware time excluded | [2](../07-backup-recovery/runbooks/02-primary-pc-failure.md) |
| Backup target failure | The live data is intact, but unprotected until a new repository is validated | Rebuild the backup. Time_At_Risk applies to every asset | [4](../07-backup-recovery/runbooks/04-backup-repository-failure.md) |
| Catalog corruption | With a snapshot in a Recovery_Point | Restore the Catalog scope | [7](../07-backup-recovery/runbooks/07-database-corruption.md) |
| Ransomware on the Hub | Only with isolated repository credentials | Restore from a clean point | [5](../07-backup-recovery/runbooks/05-ransomware-infection.md) |
| Lost or stolen Device | Library is protected. The Device is revoked | Revocation | [11](../07-backup-recovery/runbooks/11-lost-or-stolen-device.md) |
| Site loss | No, without an off-site backup | No recovery for data that was not on a Device | [8](../07-backup-recovery/runbooks/08-complete-site-loss.md) |

**Unprotected scenarios.** The Hub is a single point of failure for authority. While it is down, Devices read their local data and queue changes (operating modes, 3.2). A corrupt Original has no Replica to repair it. Site loss, power loss to a shared circuit, and a repository that shares credentials with the Hub (labelled not ransomware-resilient, Requirement 12.4).

**Recovery procedure.** As DT-1, with two additions. First, after the Hub is rebuilt, Devices re-establish sessions and re-send queued content whose `Protection_Receipt` is missing. Second, the Hub's tier compliance is recomputed, and assets without a verified copy are reported as lost rather than protected (block CB-5).

**Suitable Library_Scenarios.** Small. Medium needs a second node (storage architecture, 4.2 and 4.3).

## 6. DT-3: Primary plus secondary PC

**Description.** Two Storage_Nodes on two PCs. PC A is the primary and Hub. PC B holds a Replica of the library and a Catalog standby (Mode C with two nodes).

**Components.** Two Storage_Nodes, Devices, an Interim_Backup target (required before the Backup_Subsystem exists). An optional Witness is a third voter that stores no media. Without a Witness, automatic promotion is disabled (failover 5.2, rule 5).

**Failure_Domains.** Two disk sets and two hosts. Power, site and administrative credential are shared unless Verified otherwise (storage architecture, 4.3).

| Aspect | Value | Basis |
|---|---|---|
| Catalog RPO | At most 5 minutes (maximum standby lag) | A-C01, A-F02 (Low) |
| Media RPO, content with a `Protection_Receipt` | 0. A verified Replica exists on PC B | Storage architecture, 4.3 |
| Media RPO, burst import to the second Replica | Base 9.5 min to 11.5 min, high 2.7 h to 3.1 h. The Critical RPO of 1 hour is exceeded in the high case | M1 (F3) |
| Service RTO, manual promotion | Base 8 h, high 24 h. The write gap is the operator response time. Low case 1 h | M9; A-DT02 |
| Service RTO, Witness variant (semi-automatic) | The system proposes. An operator confirms. The write gap is the operator response time | Failover 5.1; M9 |
| Redundancy RTO after loss of one node | Standard minimum (1 Replica) holds, so Time_At_Risk is 0. Target is restored after a replacement node is ready (4 h, 72 h or 336 h) plus a copy of the library (Small and Medium): base 62.7 min to 4.4 h, high 4.5 h to 18.7 h. The A-D03 working targets are not met without a ready spare ([matrix section 7](../10-validation/rpo-rto-matrix.md#7-redundancy-rto-after-the-loss-of-a-node-or-disk-rm-f2), RM-F2) | A-CM22; M7 (extended by A-DT05) |
| Restore RTO from the Interim_Backup | M2. Local restore. Small and Medium: base 1.7 h to 7.3 h, high 6.5 h to 26.8 h | M2 |
| Tier targets reached | Standard. Important and Critical need three Replicas, which two nodes cannot hold | A-101; storage architecture 4.8 |

| Failure | Protected | Result | Runbook |
|---|---|---|---|
| Primary disk or host failure | Yes | Promote PC B. Rebuild PC A or its replacement | [1](../07-backup-recovery/runbooks/01-primary-disk-failure.md), [2](../07-backup-recovery/runbooks/02-primary-pc-failure.md) |
| Secondary node failure | Yes | The primary continues. The Replica count drops to 1, which equals the Standard minimum | [3](../07-backup-recovery/runbooks/03-secondary-node-failure.md) |
| Silent corruption on one node | Yes | Repair from the other node's verified Replica | [12](../07-backup-recovery/runbooks/12-silent-corruption.md) |
| Catalog corruption on the primary | Yes, with the standby or a snapshot | Promote or restore | [7](../07-backup-recovery/runbooks/07-database-corruption.md) |
| Accidental deletion or ransomware on the primary | No from the Replica, because replication is not backup. Yes only through the Interim_Backup | Restore from backup | [5](../07-backup-recovery/runbooks/05-ransomware-infection.md), [6](../07-backup-recovery/runbooks/06-accidental-deletion.md) |
| Both PCs lost at the same time (fire, theft, power surge, shared credential) | No, unless an off-site backup exists | As DT-1 | [8](../07-backup-recovery/runbooks/08-complete-site-loss.md) |

**Unprotected scenarios.** Site and power loss. Deletion and ransomware that propagate to the secondary. A false attestation at manual promotion (the epoch check and rejoin quarantine reduce the harm). Two-node split-brain without a Witness, which is why automatic promotion is disabled.

**Recovery procedure.**

1. Confirm the failure and run CB-1.
2. For a primary loss: record the attestation that PC A is powered off or isolated, run the manual promotion command (failover 5.3), and publish the new epoch. The standby serves after the step 6 of that command.
3. Devices reconnect to PC B. Content with an Ingest_Receipt only, and no Protection_Receipt, is re-sent if it is missing.
4. Enrol a replacement node, copy verified Replicas to it and recompute compliance. When PC A returns, it rejoins in quarantine (failover section 9) and its unreplicated commits are reviewed.
5. Run CB-4 on the rebuilt scope.

**Suitable Library_Scenarios.** Small, Medium (storage architecture, 4.3).

## 7. DT-4: PC plus NAS

**Description.** A PC acts as the Hub. A NAS is added for capacity and redundancy. The role of the NAS decides the storage topology. A NAS has no inherent role and holds only the roles a Policy gives it (operating modes, section 2).

**Variants.**

| Variant | NAS role | Storage topology | Consequence |
|---|---|---|---|
| 4a | Storage_Node: it runs the Ecosystem agent | B (two nodes) or C (with a third node) | Behaves as DT-3, or as a three-node setup. It can hold a Replica, enforce an Authority_Epoch and serve as a Catalog standby |
| 4b | Passive Storage_Target: an SMB or NFS share | B, with limits | Non-fenceable. It cannot be a Catalog standby, cannot enforce an epoch and is never the sole authoritative destination. Capability claims are Unverified (storage architecture 3.2) |
| 4c | Isolated Backup_Repository on the NAS | D | Needs credentials that the PC cannot use to delete or rewrite the repository. Otherwise it is labelled not ransomware-resilient |

**Components.** The PC (Hub), the NAS, Devices, and for 4c a repository with its own credentials.

**Failure_Domains.** Two hosts and two sets of disks, with Disk_Redundancy inside the NAS (a disk failure inside the NAS is covered, but that is availability and not a backup). Power and site are normally shared, because both devices stand in one home.

| Aspect | 4a (NAS is a node) | 4b (NAS is a share) | 4c (repository) | Basis |
|---|---|---|---|---|
| Catalog RPO | At most 5 min | Same as DT-2, because the share cannot host a standby. The share can hold the Interim_Backup | Backup RPO plus the standby, if any | A-C01; A-DT01 |
| Media RPO (4c: Backup RPO) | 0 for content with a `Protection_Receipt` | Counted only after the share's checksum-read capability is Verified. Interim: the Backup RPO of section 3.1 for the last backup copy, 24 h with a daily run | Backup RPO of section 3.1 (COMMITTED basis, Proposed): the age of the cut of the newest COMMITTED Recovery_Point. The validated-source age is a separate, older figure. Tier target 24 h, 4 h, 1 h. The Critical 1 h is not shown reachable (F-CG1, open) | Storage architecture 3.3; A-D02 |
| Service RTO after PC loss | Manual promotion: base 8 h, high 24 h | Rebuild the Hub on new hardware and attach the NAS: M2 | As 4a or 4b | M9; M2; A-DT02 |
| Service RTO after NAS loss | The PC continues. Replica count falls to 1 | The PC continues. Backup is lost: unprotected until rebuilt | The PC continues. Backup is lost | Runbook 13 |
| Redundancy RTO after NAS loss | As DT-3: replacement lead time (4 h, 72 h, 336 h) plus M7 | Same | Backup chain: A-D04 (Low), the tier RTO as a working target | A-CM22; M7; A-D04 |
| Restore RTO | M2, M3, M4. Local | M2. Local share | M2, M3, M4 | Capacity_Model 7.3 |

| Failure | Protected | Result | Runbook |
|---|---|---|---|
| One NAS disk | Yes, if Disk_Redundancy exists inside the NAS | The NAS continues degraded. This is availability only | [13](../07-backup-recovery/runbooks/13-nas-loss.md) |
| NAS loss (controller, power supply, fire) | 4a: yes. 4b: the copy is lost. 4c: backup is lost | Per variant | [13](../07-backup-recovery/runbooks/13-nas-loss.md), [4](../07-backup-recovery/runbooks/04-backup-repository-failure.md) |
| PC loss | 4a: yes, via promotion. 4b and 4c: restore from the NAS | Per variant | [2](../07-backup-recovery/runbooks/02-primary-pc-failure.md) |
| Ransomware that reaches a mounted share | 4a, 4b: no. A share mounted writable by the PC is reachable. 4c with isolated credentials: yes | Restore from a clean point | [5](../07-backup-recovery/runbooks/05-ransomware-infection.md) |
| Site loss | No | As DT-3 | [8](../07-backup-recovery/runbooks/08-complete-site-loss.md) |

**Unprotected scenarios.** Everything of DT-3 for 4a. For 4b, failure of the NAS removes the only second copy, and the share cannot enforce an epoch or a checksum. For 4c on the same circuit: site and power loss. A shared administrative credential between the PC and the NAS in any variant.

**Recovery procedure.** For 4a, the procedure of DT-3. For 4b and 4c: (1) run CB-1. (2) Rebuild the PC on new hardware. (3) Restore the Catalog and Critical assets first from the NAS by CB-3 (M3), then the Important assets (M4), then the rest (M2). (4) Re-establish a second copy and a validated backup chain. (5) Run CB-4. When the NAS is lost, run runbook 13 and rebuild either a Replica or a repository, never both on the same new device with shared credentials.

**Suitable Library_Scenarios.** Small, Medium and Large. The Capacity_Model finds that a consumer NAS (HT-3) supports Large in both cases, and Very Large only in the base case (section 8 of the model).

## 8. DT-5: Primary plus secondary plus backup

**Description.** Topology D: a primary and two or more Replica nodes, plus an independent Backup_Repository with its own credentials. This is the smallest topology that survives deletion and ransomware (Requirements 12.2, 12.3). It is the Capacity_Model's reference topology (three nodes, one separate repository device, A-CM13), so its figures apply directly.

**Components.** Hub (primary), two or more Replica nodes (one holds the Catalog standby), a Witness or third voter for quorum, a Backup_Repository with isolated credentials, Devices.

**Failure_Domains.** Disk, host and administrative credential (through isolation). Power and site only where the repository or a node is placed apart and Verified (storage architecture 4.5). With everything in one home, site and shared power stay open.

| Aspect | Value | Basis |
|---|---|---|
| Catalog RPO | At most 5 minutes | A-C01 (Low) |
| Media RPO, content with a `Protection_Receipt` | 0 | Storage architecture, 4.4 |
| Media RPO, burst to the second Replica | Base 9.5 min to 11.5 min. High 2.7 h to 3.1 h | M1 (F3) |
| Backup RPO | Section 3.1 (COMMITTED basis, Proposed, pending Reviewer decision): the age of the cut of the newest COMMITTED Recovery_Point. The age of the newest VALIDATED point is the validated-source age, a separate and older figure. Tier target 24 h, 4 h, 1 h. The Critical 1 h is not shown reachable with a full re-read per run for Medium, Large and Very Large (F-CG1, open) | A-D02, A-115; A-RM06 |
| Service RTO, automatic promotion (3 or more voters) | 65 s write gap | M9 |
| Service RTO, manual promotion | Base 8 h. High 24 h | M9; A-DT02 |
| Redundancy RTO, loss of one node | Standard and Important stay at or above their minimum, so Time_At_Risk is 0. Critical Time_At_Risk: base 3.0 d, high 14.2 d to 14.3 d (3 nodes: Medium, Large), because the offline grace is 4 h and a Critical asset has 3 Replicas on 3 nodes, so it waits for a replacement. Very Large (4 nodes): base 4.4 h, high 8.6 h. Rebuild to full target (Redundancy RTO of section 3.1, with the replacement lead time): base 3.2 d to 3.3 d (3 nodes) and 9.1 h (Very Large, 4 nodes), high 14.9 d to 15.7 d and 27.9 h. The A-D03 working targets (7 d, 48 h, 24 h) are not met in the 3-node reference without a ready spare (matrix section 7, RM-F2) | M6, M10 (F1) |
| Restore RTO, local repository | Medium to Very Large. Critical and Catalog: base 22.6 min to 43.2 min, high 4.1 h to 7.9 h. Critical and Important: base 88.5 min to 2.8 h, high 10.8 h to 20.9 h. Everything: base 7.3 h to 14.0 h, high 26.8 h to 2.2 d | M3, M4, M2 (matrix section 4.2) |
| Tier targets reached | Restore RTO met for every tier in every scenario and case with a local repository. Replica RPO: Media RPO 0 after the receipt, and the burst lag exceeds the Critical 1 h in the high case (F3). Critical Time_At_Risk exceeds the Critical RPO of 1 hour (finding F1). Backup RPO: the Critical 1 h is not shown reachable (F-CG1, open). The Important 4 h was not assessed there, and the same full re-read times (Large base 6.95 h, Very Large base 4.35 h) exceed 4 h | Capacity_Model sections 7.6 and 9; capacity-gap sections 6.1 and 6.5 |

| Failure | Protected | Result | Runbook |
|---|---|---|---|
| Disk or host failure on any node | Yes | Repair or promote. Rebuild the node | [1](../07-backup-recovery/runbooks/01-primary-disk-failure.md), [2](../07-backup-recovery/runbooks/02-primary-pc-failure.md), [3](../07-backup-recovery/runbooks/03-secondary-node-failure.md) |
| Backup repository failure | Live data is intact. The backup chain is lost | Rebuild the repository. Unprotected against deletion until validated | [4](../07-backup-recovery/runbooks/04-backup-repository-failure.md) |
| Accidental deletion | Yes, with a Recovery_Point inside its retention | Restore of the scope | [6](../07-backup-recovery/runbooks/06-accidental-deletion.md) |
| Ransomware | Yes, if the repository credentials are isolated and the clean point exists | Restore from a clean Recovery_Point | [5](../07-backup-recovery/runbooks/05-ransomware-infection.md) |
| Catalog corruption | Yes | Standby or snapshot | [7](../07-backup-recovery/runbooks/07-database-corruption.md) |
| Silent corruption | Yes | Repair from a verified Replica | [12](../07-backup-recovery/runbooks/12-silent-corruption.md) |
| Site loss (all nodes and the repository in one place) | No | No recovery for what existed only at the site | [8](../07-backup-recovery/runbooks/08-complete-site-loss.md) |
| Admin credential compromise that covers Hub and repository | No | The repository is labelled not ransomware-resilient | [5](../07-backup-recovery/runbooks/05-ransomware-infection.md) |

**Unprotected scenarios.** Site loss and shared power, unless a node or the repository is placed apart and Verified. Compromise of a credential that serves both the Hub and the repository. Loss of keys.

**Recovery procedure.**

1. Run CB-1. Decide which case applies: node loss with surviving Replicas, repository loss, Catalog loss, or a logical event (deletion, ransomware).
2. For node loss: promote (automatic or manual) if the Catalog authority was lost, then let the repair queue rebuild Replicas from verified sources (CB-2, option 1). Enrol a replacement node and record its Failure_Domain declaration.
3. For a logical event: choose a VALIDATED Recovery_Point from before the damage and restore by CB-3 to a new location.
4. Run CB-4. Report the Time_At_Risk of the Critical assets honestly (CB-5).

**Suitable Library_Scenarios.** Medium, Large, Very Large (storage architecture, 4.5). Very Large on HT-3 or HT-4 is supported only in the base case, and HT-5 is needed for the high case (Capacity_Model section 8).

## 9. DT-6: Multi-site

**Description.** Topology E, normally with topology D at each site. Storage_Nodes sit in two or more places that the user controls, for example the home and a relative's home. A Witness at a third place allows automatic promotion.

**Components.** Nodes at two or more sites, a Backup_Repository at each site or at one site apart from the primary, a Witness at a third location (a small user-owned device, not a cloud service, A-DT08), WAN links between sites.

**Failure_Domains.** The site, plus disk, host and power at each site. Administrative credentials stay separate per site only where the Policy makes them separate.

| Aspect | Value | Basis |
|---|---|---|
| Catalog RPO | At most 5 minutes while the WAN is up | A-C01 |
| Media RPO, burst, WAN leg to the second site | Base 35 min. Low 1.8 min. High 16.0 h, over the uplink only. With the local leg (M1), base about 47 min, high about 19.1 h and low about 2 min. The same values are in the matrix, section 6.8 | A-DT04 (Low), from A-CM27, A-CM18 |
| Media RPO during a WAN outage | The Replica at the other site falls behind. The Critical RPO is exceeded for as long as the outage lasts and the nodes of the primary site are the only Replicas | A-DT04 |
| Initial seeding of a second site over the WAN | Base 13.9 h (Small), 2.4 d (Medium), 11.6 d (Large), 58.0 d (Very Large). High 5.4 d, 22.3 d, 107.7 d, 538.3 d | M8 (F5) |
| Service RTO after site loss | Automatic promotion at the surviving site with quorum: 65 s on LAN values. A multi-site skew bound is larger (A-F04) and the lease rule L > 4E applies. Not modelled. Manual: base 8 h, high 24 h | M9 (65 s); A-F04; A-DT02 |
| Redundancy RTO after site loss | Replicas are rebuilt at a replacement site over the WAN. At least the M8 time for the lost site's share of the library, plus the replacement lead time. Critical Time_At_Risk is at least M6 | M6, M8 (A-DT05) |
| Restore RTO from the surviving site | Local at that site: M2, M3, M4 | Capacity_Model 7.3 |
| Tier targets reached | The only topology that reaches the Critical minimum, with verified spread claims and an immutable copy (storage architecture 4.8). That is a protection level and not an RPO result: the Critical 1 h Backup RPO is not shown reachable (F-CG1, open), the off-site burst lag exceeds 1 h in the high case (RM-F6), and the A-D03 working targets are not met in a 3-node site without a ready spare (RM-F2) | A-102, A-107 |

| Failure | Protected | Result | Runbook |
|---|---|---|---|
| Complete loss of one site | Yes, if the other site holds Replicas and a repository | Promote at the surviving site. Rebuild over the WAN | [8](../07-backup-recovery/runbooks/08-complete-site-loss.md) |
| Node or disk loss at one site | Yes | As DT-5 | [1](../07-backup-recovery/runbooks/01-primary-disk-failure.md), [3](../07-backup-recovery/runbooks/03-secondary-node-failure.md) |
| Network partition between sites | Protected from conflicting writes by the epoch check, but the minority side cannot write | The side with quorum continues. The other waits | Failover document, sections 8 and 9 |
| Ransomware | Yes, if each site's repository has separate credentials and the infection did not reach both | Restore from the unaffected repository | [5](../07-backup-recovery/runbooks/05-ransomware-infection.md) |
| Accidental deletion | Yes, from a Recovery_Point. Replicas at both sites carry the deletion | Restore | [6](../07-backup-recovery/runbooks/06-accidental-deletion.md) |
| Both sites fail inside the rebuild window | No | The Time_At_Risk window of M6 is also the window of double failure | Capacity_Model finding F1 |

**Unprotected scenarios.** A long WAN outage (RPO). Deletion and ransomware where the repository is not isolated at each site. A credential or a key shared by all sites. A skew or partition larger than the bounds of the lease design (failover 8.2). Initial seeding for Large and Very Large libraries, which takes weeks to months over a home uplink (F5).

**Recovery procedure.**

1. Run CB-1 at the surviving site. Freeze pruning at every site.
2. If the lost site held the Catalog authority: promote at the surviving site by the quorum or manual command. Publish the epoch.
3. Restore or rebuild the lost site's roles at a replacement site by CB-2 and CB-3. Where the WAN time (M8) is longer than the RTO of the tier, seed the replacement from the repository by shipping a disk, which is a manual option and not a verified claim (A-DT05).
4. Run CB-4 and recompute the compliance state of every affected asset.

**Suitable Library_Scenarios.** Large, Very Large (storage architecture, 4.6).

## 10. DT-7: Optional cloud

**Description.** Topology F: a cloud Storage_Target added to any of DT-1 to DT-6, usually behind a Gateway or a Storage_Node. The cloud holds encrypted backup objects, or an encrypted off-site Replica. It is never the sole authoritative destination and never a source of authority (vision 3.4, failover section 7).

**Components.** The local topology it is added to, a Gateway or Storage_Node that enforces the Authority_Epoch ahead of the target, a cloud Storage_Target with a Capability_Descriptor, client-side encryption keys with a tested Recovery_Code, provider credentials separate from local administrative credentials.

**Failure_Domains.** The provider account (only if its credentials are independent of the local ones) and the provider's site, which the Ecosystem treats as one domain unless Verified (storage architecture 4.7). Provider durability claims never count as Replicas.

| Aspect | Value | Basis |
|---|---|---|
| Backup RPO of the cloud copy | Section 3.1 (COMMITTED basis, Proposed, pending Reviewer decision): the age of the cut of the newest COMMITTED off-site Recovery_Point. The age of the newest VALIDATED off-site point is the validated-source age, a separate and older figure. The upload lag of a burst over the WAN leg is base 35 min, high 16.0 h (A-DT04). With a full re-read per run, the verification read also crosses the WAN, so the time to COMMITTED is at least the downlink transfer time of the manifest (capacity-gap section 6.3). The Critical 1 h is not shown reachable (F-CG1, open) | A-D02; A-DT04 |
| Initial seeding of the cloud copy over the uplink | Base 13.9 h (Small), 2.4 d (Medium), 11.6 d (Large), 58.0 d (Very Large). High 5.4 d (Small) to 538.3 d (Very Large). Until seeding ends, no off-site copy exists | M8 (F5) |
| Service RTO | Unchanged. The cloud is not in the service path | Vision 3.4 |
| Restore RTO, full restore from the cloud only | Base 3.7 h (Small), 15.4 h (Medium), 2.6 d (Large), 11.8 d (Very Large). High 29.1 h, 5.0 d, 22.6 d, 108.4 d. The 7-day Standard RTO is exceeded for Large (high) and Very Large (base and high). Priority subsets (M11): the Critical 24 h RTO is exceeded for Large (high) and Very Large (high), and the Important 48 h RTO is exceeded for Medium (high, by 0.3 h), Large (high) and Very Large (base and high) | M5 (F4), M11 |
| Restore RTO, with a local repository | M2. The cloud copy is then a site-loss source only | Capacity_Model 7.3 |
| Time to provider-loss recovery | The local topology continues. The off-site and immutable elements are lost until a new Target is seeded | Runbook 10 |
| Tier effect | Adds the off-site element. Adds the immutable element only after the provider's immutability is Verified. All capabilities start Unverified | Storage architecture 3.3 and 4.8 |

| Failure | Protected | Result | Runbook |
|---|---|---|---|
| Complete site loss | Yes, if a VALIDATED encrypted point exists in the cloud and the Recovery_Code is held off-site | Restore from the cloud. RTO is M5 for a full restore. Prioritized restore: Critical assets first (M11, not M3, because the local repository is lost with the site) | [8](../07-backup-recovery/runbooks/08-complete-site-loss.md) |
| Cloud provider unavailable | Local data is not affected | Pause uploads, then re-seed or use a second Target | [10](../07-backup-recovery/runbooks/10-cloud-provider-unavailable.md) |
| Ransomware on the local network | Only if the credentials are isolated, and, for a guarantee, only with provider immutability that is Verified | Restore from a clean point | [5](../07-backup-recovery/runbooks/05-ransomware-infection.md) |
| Lost Recovery_Code or key | No. The cloud copy cannot be decrypted | Unrecoverable | [9](../07-backup-recovery/runbooks/09-lost-encryption-keys.md) |
| Silent corruption in the cloud | Detected by sampled scrub (a full scrub of a metered target has cost) | Repair from local copy, or re-upload | [12](../07-backup-recovery/runbooks/12-silent-corruption.md) |

**Unprotected scenarios.** Account suspension, a billing lock, or a closed account (the data is unreachable, and the local topology must still hold the tier minimum). Theft of the provider credential together with the local administrative credential. An irreversible retention lock set with the wrong length. Key loss. A WAN too slow to seed a large library in time (F5) or to restore it in time (F4).

**Recovery procedure.** For site loss: (1) run CB-1. (2) Obtain replacement hardware and the Recovery_Code from a place outside the lost site. (3) Choose the newest VALIDATED off-site Recovery_Point (CB-2). (4) Restore the Catalog and Critical assets first, then Important, then the rest by CB-3. (5) Run CB-4. If the full restore over the WAN would exceed the Standard RTO (F4), the user is told the estimate before the restore starts. For provider loss, follow runbook 10.

**Suitable Library_Scenarios.** Any, as an addition. A cloud-only repository meets the 7-day Standard RTO only up to Medium in the high case and up to Large in the base case (F4).

## 11. Optional cloud: enablement conditions (Requirement 8.5)

The cloud component is **disabled by default**. It is enabled per destination, and only when every condition below holds. The Governance_Kernel checks the conditions in the enable command. A failed condition keeps the cloud disabled, and the user sees which condition failed.

| # | Condition | Source |
|---|---|---|
| E1 | The user gives an explicit opt-in for the named destination. There is no default destination and no silent enablement | Vision 3.4; AI architecture 11 |
| E2 | A local topology (DT-1 to DT-6) already meets the tier minimums that do not need the cloud. The cloud is an addition and never the only copy | Threat model M18; storage architecture 4.7 |
| E3 | Everything sent is encrypted on the client before it leaves the network, with a vetted library. The provider never holds plaintext or keys | Tier table row 10; threat model M19 |
| E4 | The enable-gate of key management has run: the user was told the outcome of total key loss, holds the Recovery_Code, and passed the test unwrap | Key management, enable gate |
| E5 | The provider credentials are independent of the local administrative credentials, so that the provider account counts as its own Failure_Domain | Tier table row 2; storage architecture 4.7 |
| E6 | A Gateway or Storage_Node enforces the Authority_Epoch ahead of the cloud Target, which is non-fenceable by default. No cloud Target is the sole authoritative destination | Failover section 7; storage architecture 3.3 |
| E7 | A Capability_Descriptor exists for the Target. Every provider capability stays Unverified until a Research_Source confirms it, and an Unverified capability is not counted toward a tier | Storage architecture 3.3; [cloud storage research](../01-research/cloud-storage.md) |
| E8 | The exclusion filter is configured so that the data classes of section 11.1 that must not leave are refused by the destination | AI architecture 11.2 |
| E9 | The user has seen the estimates for initial seeding and for restore over the WAN for the library size (M8, M5), and the cost inputs of scrub and egress, and has chosen a retention length before any retention lock | Capacity_Model findings F4, F5; storage architecture 4.7 |

The cloud is disabled again by a command that stops uploads and leaves the local data intact. Disabling does not delete the cloud copy unless the user separately asks and the retention rules allow it. Enablement and disablement are audited.

### 11.1 Data classes that may leave the local network

| Data class | May leave? | Form and conditions | Basis |
|---|---|---|---|
| Originals (Normal and Hidden) | Yes, only as ciphertext | Inside an encrypted Backup_Repository copy or an encrypted off-site Replica, under E1 to E8. Never as plaintext | Tier table rows 6 and 10; threat model B4 |
| Originals (Vault) | Yes, only as ciphertext | Only inside encrypted backups or encrypted off-site copies, under the Vault rules. Never in a form that a provider can read, and never in an unprotected AI pipeline | INV-033, INV-011; privacy class document |
| Derived content (thumbnails, previews, proxies) | No | It can be regenerated from Originals, is held on serving nodes and is not backed up in the Capacity_Model | A-CM05; A-DT07 (Low) |
| Catalog data | Yes, only as ciphertext | Only as the catalog snapshot inside an encrypted Recovery_Point. The live Catalog and its queries never leave | Backup architecture; A-DT07 |
| Encrypted backups | Yes | This is the main purpose of the cloud component. Client-side encryption, manifests and checksums kept apart from the Target | Threat model M17, M19; tier table row 10 |
| AI data (embeddings, labels, groups) | Yes, only as ciphertext inside an encrypted backup. The face store and contact links never | Face embeddings, face groups and contact links are refused by a cloud destination unless the explicit opt-in of the AI architecture exists. Cloud inference is not an execution option | AI architecture 4 and 11.2 |
| Telemetry | No | No telemetry, usage or crash data is sent by default. Logs, crash reports, audit entries and health reports carry identifiers only. Any diagnostic export is a user-initiated action | AI architecture 11.2 (rule 5); A-DT06 (Low) |

Each "ciphertext" statement means that the key stays on the user's nodes and in the user's Recovery_Code, and that the provider cannot decrypt it.

## 12. Capabilities with the cloud disabled (Requirement 8.6)

With the cloud component disabled, every capability below works. Column 3 gives the reason that the capability has no dependency on the cloud component. The statement for each rests on the cited document and on the principle that cloud is an optional destination and never a required dependency or a source of authority (vision, section 3.4).

| # | Capability | Why there is no cloud dependency | Source |
|---|---|---|---|
| 1 | Capture and import from a Device, a folder or a removable volume | Writes to local storage on the Device. Needs no account and no network | Operating modes 3.1; vision 3.1 |
| 2 | Browse, view and local search | Reads the local Catalog and local derived content | Operating modes 3.1 |
| 3 | Media discovery, duplicates and pairing | Run on local Catalog data. Pure local logic of the Domain_Core | Domain model |
| 4 | Device synchronization and ingest to the Hub, with Ingest_Receipt and Protection_Receipt | Between the user's own Devices and the Hub over the local network | Operating modes 3.2 |
| 5 | Replication to other local Storage_Nodes and Replica placement by Policy | Between the user's own nodes. Cloud Targets are only one adapter class | Operating modes 3.3; storage architecture 5.3 |
| 6 | Integrity verification, scrub and repair | Local checksum reads and repair from verified local Replicas | Storage architecture 6 (rows 12) |
| 7 | Independent backup to a local Backup_Repository and Interim_Backup | Tier row 3 requires one independent copy, which a local disk or NAS satisfies. The off-site element has minimum 0 for Standard | Tier table rows 3 and 6 |
| 8 | Restore of every scope from a local source | The restore path uses a local repository or Replica | Restore architecture; runbooks 1 to 7 |
| 9 | Catalog failover and authority transfer | Nodes of the user and a Witness the user owns. Cloud Targets are non-fenceable and never authoritative | Failover sections 3 and 7 |
| 10 | Governance_Kernel commands, Invariants and audit log | Run in the node. The audit log is stored on the Hub and in Recovery_Points | Governance kernel |
| 11 | Device pairing, identity, trust and revocation | Local trust records and Hub-issued credentials | Device identity; node trust |
| 12 | Key management, Vault, Hidden media and Recovery_Code | Keys are held by the user. There is no escrow and no support copy | Key management; privacy class document |
| 13 | AI processing (tagging, search, faces) | Inference runs on the user's own nodes. The runtime has no network access. Cloud inference is not an option | AI architecture 4 and 11.2 |
| 14 | Health model, alerts and Time_At_Risk reporting | Derived from local facts by a read-only layer | Domain model; logical layers |
| 15 | Offline operation, versioning and migration | Devices work on local data and queue changes | Offline operation document |
| 16 | Export to external media | Writes to a local volume | Operating modes 3.1 |
| 17 | Node and Device enrolment, replacement and decommission | Local commands that restore Replica counts from verified local sources | Node and Device lifecycle |
| 18 | Restore drills and recovery validation | Run against local repositories in an isolated location | Validation policy |

What the user does not get with the cloud disabled: an off-site copy that needs no second site, and, until a second site or an off-site disk exists, recovery from complete site loss. These are protection levels (storage architecture 4.8). They are not capabilities of the Ecosystem. A user who needs them either enables the cloud under section 11 or uses DT-6, or rotates an external disk off-site (an interim procedure, not a feature).

## 13. Effect of the Capacity_Model findings (Requirement 17.10)

Requirement 17.10 requires a revision of a topology, an RPO or an RTO when a calculated result contradicts it, and a record of the change. This document does not edit the documents of other tasks. The table states what this document stated differently because of each finding, and what the owning document should change.

| Finding | Effect on this document | Proposed change elsewhere | Status |
|---|---|---|---|
| F1: Critical Time_At_Risk after node loss exceeds the Critical RPO | DT-3 to DT-6 do not claim that the Critical RPO covers a node loss. They state the Time_At_Risk (M6). DT-5 states that Critical needs a fourth node or a ready spare | The options (a) to (c) of finding F1: spare node, shorter grace for Critical, or a separate Time_At_Risk target (A-138) | Proposed |
| F3: burst import exceeds the Critical RPO in the high case | DT-3, DT-5, DT-6 state the burst lag. DT-2 states that the Critical RPO is not reachable with one node | State whether the RPO clock starts at capture or at the Commit_Gate | Proposed |
| F4: cloud-only restore exceeds the 7-day Standard RTO | DT-7 gives the limits (Large high, Very Large) and the user is told before a restore | RPO and RTO matrix and runbooks 8 and 10 | Matrix done ([RPO and RTO matrix](../10-validation/rpo-rto-matrix.md), sections 4.3 and 8). Runbooks 8 and 10 proposed |
| F5: seeding a large library over the uplink takes weeks to months | DT-6 and DT-7 give the seeding time and do not promise an off-site copy by a date for Large and Very Large | Backup and roadmap documents plan a seeding method | Proposed |
| New: A-D01 uses 1 to 4 hours for a manual promotion, and the Capacity_Model operator response is 1 h (low), 8 h (base), 24 h (high) (A-CM23) | The Service RTO of manual promotion in DT-3 to DT-6 uses the Capacity_Model values. The Critical A-D01 value of 1 hour equals only the low case | Revise A-D01 and the standby-promotion rows of the runbooks to state the base and high values, or state that a standby on call is assumed | A-D01 revised in the runbook overview (version 0.1.1), as RM-F1 of the [RPO and RTO matrix](../10-validation/rpo-rto-matrix.md). Runbooks 1, 2 and 7 updated in the task 16 consistency pass |
| RM-F3: the cloud priority restore of DT-7 was cited as M3, the local figure | Corrected to M11 in DT-7. M11 to M13 added to section 3. The Critical 24 h and Important 48 h RTO are not claimed for a cloud-only restore of Large (high) and Very Large | Runbooks 8 and 10 to state the same | Applied here. Proposed there |
| RM-F6: the off-site RPO of a burst (DT-6 and the cloud copy of DT-7) exceeds the Critical RPO of 1 h and the Important RPO of 4 h in the high case | The off-site Critical RPO is a condition on the uplink: to move a burst within 1 h the uplink must carry the burst bytes in that hour, about 23 Mbps for the base burst of 10.5 GB and about 160 Mbps for the high burst of 72 GB (A-DT04). Below that the off-site RPO is the transfer time of A-DT04 | State the uplink condition where the Critical RPO is claimed for an off-site copy | Applied here |
| RM-F5: runbooks quote the tier RPO for restore in topologies A to C, which use a daily Interim_Backup (A-DT01) | The matrix gives 24 h for DT-1 to DT-3 and DT-4 variants 4a and 4b. Section 2 already limits these topologies to the Standard tier minimum, so no topology changes | A note in the runbooks that the tier RPO applies only when the Backup_Subsystem cadence meets it | Applied in the runbook overview and runbooks 1 to 8, 12 and 13 (task 21.8) |
| RM-F2: the A-D03 working targets for redundancy rebuild are not met in the 3-node reference without a ready spare | Section 3.1 defines the Redundancy RTO with the replacement lead time. DT-3 and DT-5 state the model values and that the A-D03 targets are not met. The objective is unchanged and the options of finding F1 stay open | A note on A-D03 in the runbook overview and in runbooks 1, 3, 12 and 13 | Applied (task 21.8). The gap is open |
| RM-F4: seeding a cloud Target over the uplink exceeds the A-D04 working targets for large libraries | DT-7 states the seeding times (M8, M12, M13). The objective is unchanged | A note on A-D04 in the runbook overview and in runbooks 4, 10 and 13 | Applied (task 21.8). The gap is open for the sizes of matrix section 6.10 |
| F-CG1 and F-CG3 of the [capacity-gap document](../10-validation/rd-05-capacity-gap.md): the Critical 1 h Backup RPO is not shown reachable by a full re-read per run, and "Backup RPO" was defined as "newest usable" while DT-4c, DT-5 and DT-7 used the VALIDATED age | Section 3.1 defines the Backup RPO on COMMITTED evidence and the validated-source age as a separate figure. DT-4, DT-5, DT-6 and DT-7 state the F-CG1 gap. No RPO value is changed | The measurement basis needs a Reviewer decision (capacity-gap section 9, decision 2) | **Proposed, pending Reviewer decision.** The gap stays open |

## 14. Assumptions introduced by this document

These are proposals for registration in the [assumptions log](../10-validation/assumptions-log.md). Task 13.8 consolidates them. Identifiers start with `A-DT` and are not reused. None is measured.

| Identifier | Statement | Confidence | Revisit when |
|---|---|---|---|
| A-DT01 | Before the Backup_Subsystem exists, an Interim_Backup runs daily, so the Backup RPO is 24 hours. This cannot meet the Important (4 h) or Critical (1 h) RPO | Low | The backup cadence of the backup architecture is benchmarked |
| A-DT02 | A manual or semi-automatic promotion takes the operator response time of A-CM23: 1 h (low), 8 h (base), 24 h (high). This replaces the shorter values of A-D01 for the Service RTO of the topologies | Low | The first failover drill (UC-D02) |
| A-DT03 | The user owns or has access to a second site for DT-6, and the inter-site link has the WAN throughput of A-CM18 (100, 40 and 10 Mbps up) | Low | First user topologies are described |
| A-DT04 | The cross-site or cloud RPO of a burst is the WAN transfer of the burst bytes at the uplink rate: burst bytes of A-CM27 (1.35 GB low, 10.5 GB base, 72 GB high) divided by A-CM18 (100, 40, 10 Mbps), which gives 1.8 min, 35 min and 16.0 h. The local leg of M1 is added when both legs run one after the other. This is a derived estimate and not a figure of the Capacity_Model | Low | The replication lag benchmark exists |
| A-DT05 | Capacity_Model figures for rebuild and seeding extend to topologies whose node count differs from the reference (A-CM13): rebuild after the loss of a node uses the replacement lead time plus the initial replication time (M7), and a lost site is rebuilt in at least the WAN time (M8). Shipping a disk avoids the WAN time but is not a verified procedure | Low | The model gains a two-node and a multi-site reference topology |
| A-DT06 | No telemetry, usage data or crash data leaves the local network by default, and diagnostic export is a user-initiated action. The Blueprint defines no telemetry service | Low | An observability or release design adds a reporting feature |
| A-DT07 | Derived content and the live Catalog do not leave the local network. Only catalog snapshots inside an encrypted Recovery_Point do | Low | The backup architecture or a sharing feature changes the rule |
| A-DT08 | The Witness of DT-6 runs on a user-owned device at a third place, not at a cloud provider. A Witness stores no media and holds no authority, so a cloud-hosted Witness would add a cloud dependency to failover | Low | A Witness design is chosen in an ADR |
| A-DT09 | The no-cloud capability list of section 12 is complete for the capabilities the Blueprint defines at this version. A new capability must be added to the list before it is accepted | Low | Each new feature requirement |

Unverified claims proposed for the [unverified-claims index](../10-validation/unverified-claims-index.md):

| Provisional ID | Statement | Confidence |
|---|---|---|
| UC-DT01 | A home user can operate the manual promotion of DT-3 to DT-6 within the base-case operator time of 8 hours | Low |
| UC-DT02 | A cloud provider's immutability and server-side verification can be Verified for the Ecosystem, so DT-7 can count as the immutable element | Low |

## 15. Open items

| # | Item | Owner | Reason |
|---|---|---|---|
| 1 | The RPO and RTO matrix for 13 scenarios and these seven topologies is the [RPO and RTO matrix](../10-validation/rpo-rto-matrix.md) | Done (Requirement 12.26) | It takes the values of this document and of the runbooks and records its revisions in its section 8 |
| 2 | Rebuild and seeding times for two-node and multi-site reference topologies in the Capacity_Model | Capacity_Model update | A-DT05 |
| 3 | Resolution of findings F1, F3, F4, F5 and of the A-D01 difference | Owners named in section 13 | Requirement 17.10 |
| 4 | Drills for each topology's recovery procedure | Recovery test plan (task 13.6) | UC-D02 |
| 5 | Reviewer decision on the measurement basis of the Backup RPO (COMMITTED or VALIDATED) and on the copy-class reading of the tier RPO. Both are Proposed in section 3.1 | Reviewer (capacity-gap section 9, decisions 2 and 5) | F-CG3 |
| 6 | Reviewer decision on whether the replacement lead time counts in the Redundancy RTO. Proposed in section 3.1 as included | Reviewer | A-D10 against the matrix section 7 |

## 16. Requirement coverage

| Requirement | Where addressed |
|---|---|
| 8.1: seven deployment topologies | Sections 4 to 10 (DT-1 to DT-7) |
| 8.2: mapping to Appendix B topologies | Section 2 |
| 8.3: components, Failure_Domains, RPO, RTO, protected and unprotected failures, recovery procedure | Sections 4 to 10, each topology |
| 8.4: RPO and RTO linked to Capacity_Model inputs or Assumptions with a confidence level | Section 3 (M1 to M10), the Basis column of each table, section 14 |
| 8.5: cloud enablement conditions and data classes that may leave the network | Sections 11 and 11.1 |
| 8.6: capability list with no cloud dependency | Section 12 |
| 17.10: contradiction between a result and an RPO or RTO | Section 13 |

## 17. Related documents

- [Storage architecture](../06-storage/storage-architecture.md)
- [Authority, failover and split-brain prevention](../06-storage/failover.md)
- [Operating modes and role assignment](./operating-modes.md)
- [Capacity and performance model](../10-validation/capacity-performance-model.md)
- [RPO and RTO matrix](../10-validation/rpo-rto-matrix.md)
- [Disaster recovery runbooks overview](../07-backup-recovery/runbooks/00-overview.md)
- [Key management](../08-security/key-management.md)
- [AI architecture](../09-ai/ai-architecture.md)
- [Threat model](../03-governance/threat-model.md)
- [Cloud storage research](../01-research/cloud-storage.md)
- [Glossary](./glossary.md)
- [Documentation conventions](../CONVENTIONS.md)
