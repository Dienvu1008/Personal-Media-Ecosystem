# RPO and RTO Matrix

| Field | Value |
|---|---|
| Title | RPO and RTO Matrix |
| Status | Draft |
| Version | 0.1.1 |
| Last updated | 2026-11-30 |
| Linked requirements | [R12](../../.kiro/specs/personal-media-ecosystem/requirements.md) (12.26), [R17](../../.kiro/specs/personal-media-ecosystem/requirements.md) (17.10), [R8](../../.kiro/specs/personal-media-ecosystem/requirements.md) (8.4), Appendix E |

Terms are defined in the [glossary](../02-architecture/glossary.md).

## 1. Purpose and reading rules

This document lists an RPO and an RTO for each of the 13 disaster scenarios of Appendix E in each of the seven deployment topologies of the [deployment topologies document](../02-architecture/deployment-topologies.md) (Requirement 12.26). It compares the values with the [Capacity_Model](./capacity-performance-model.md) and records where a result contradicts a stated topology, RPO or RTO (Requirement 17.10). Every value is tied to a Capacity_Model figure or labelled as an Assumption with a confidence level (Requirement 8.4).

Reading rules:

- **Nothing here is measured.** Every Capacity_Model figure is an estimate on the reference hardware tier of its Library_Scenario. No runbook has been executed (UC-D02).
- **Cases.** "Base" is the planning case and "high" is the pessimistic case of the Capacity_Model. The low (optimistic) case is quoted only where a range needs it. A range such as "1.7 h to 14.0 h" runs over the Library_Scenarios that suit the topology (section 4.1).
- **Tier targets.** The tier targets are rows 15 and 16 of the [tier table](../06-storage/storage-architecture.md): RPO 24 h, 4 h and 1 h and RTO 7 d, 48 h and 24 h for Standard, Important and Critical (A-115, A-116). This document compares results with them and defines no second set.
- **Tier triples.** "24 h / 4 h / 1 h" means Standard / Important / Critical. One value means the value is the same for all three tiers. A triple of RTO values is written in the same order (7 d / 48 h / 24 h for the tier RTO, 24 h / 8 h / 4 h for A-D06).
- **Definitions.** RPO and RTO are defined once for each copy class in [section 3.1 of the deployment topologies](../02-architecture/deployment-topologies.md#31-terms-used-in-the-topology-tables) and are not restated here. In short: a Replica RPO (Media RPO, Catalog RPO) rests on the `Protection_Receipt` and the standby lag. A Backup RPO is the age of the cut of the newest **COMMITTED** Recovery_Point (COMMITTED supports "backed up"). The age of the newest **VALIDATED** point is the separate validated-source age (VALIDATED is the only state that supports "validated recovery source"). The COMMITTED basis of the Backup RPO, the copy-class reading of the tier RPO and the inclusion of the replacement lead time in the Redundancy RTO are **Proposed, pending Reviewer decision** (RM-F8, RM-F9). Where a cell below says "the age of the newest clean point" or "24 h / 4 h / 1 h", it means the Backup RPO of that definition for a Backup_Subsystem cadence, and 24 h for a daily Interim_Backup.
- **Critical 1 h Backup RPO.** The [capacity-gap document](./rd-05-capacity-gap.md) shows that a full re-read of the manifest per run does not meet the Critical 1-hour RPO for Medium, Large and Very Large libraries on their reference tiers (F-CG1). The gap is open. No value in this document is adjusted for it. The grid marks the affected cells OK-G (section 3).
- **Excluded time.** Time to obtain replacement hardware and a working network is excluded from every RTO (A-D10), with one exception: the Redundancy RTO of section 7 includes the replacement lead time of A-CM22, because the model counts it (RM-F9, Proposed). The handling time of the shared blocks CB-1 and CB-2 is not in the modelled restore times (A-RM07). The containment time of a ransomware infection is excluded (A-D08).
- **No recovery.** Where the design cannot deliver an outcome, the cell says "No recovery" and gives no number.
- **Sources of the values.** The runbooks supply the case structure ([overview](../07-backup-recovery/runbooks/00-overview.md) and the 13 files). The deployment topologies supply the topology figures M1 to M10. The Capacity_Model supplies the numbers. Where the matrix revises a runbook or topology value, section 8 records the revision.

## 2. Topology key

| ID | Deployment topology | Storage topologies (Appendix B) | Backup source in this matrix |
|---|---|---|---|
| DT-1 | Standalone | A | Interim_Backup, daily (A-DT01) |
| DT-2 | Single hub | A | Interim_Backup, daily (A-DT01) |
| DT-3 | Primary plus secondary PC | B | Interim_Backup, daily (A-DT01) |
| DT-4 | PC plus NAS. 4a NAS is a node, 4b NAS is a passive share, 4c NAS holds an isolated Backup_Repository | 4a: B or C. 4b: B. 4c: D | 4a and 4b: Interim_Backup, daily. 4c: Backup_Subsystem at the tier cadence (A-RM06) |
| DT-5 | Primary plus secondary plus backup | D | Backup_Subsystem at the tier cadence (A-RM06) |
| DT-6 | Multi-site | E, with D at each site | Backup_Subsystem at the tier cadence, one repository per site |
| DT-7 | Optional cloud | F, an addition to DT-1 to DT-6 | Encrypted cloud Recovery_Points, over the WAN |

## 3. Result codes of the grid

| Code | Meaning |
|---|---|
| OK | The RPO and RTO targets of the case are met in the base and the high case. |
| OK-G | As OK, except for the Critical 1 h Backup RPO, which is not shown reachable by a full re-read per run for Medium, Large and Very Large (F-CG1, open, RM-F10). The cell is not a claim that the Critical 1 h Backup RPO is met. Every other RPO and every RTO of the cell is as OK. The Important 4 h Backup RPO was not assessed in the capacity-gap document, and its full re-read figures (Large base 6.95 h, Very Large base 4.35 h) also exceed 4 h, so it is not shown either |
| TAR | RPO and service RTO are met. The redundancy RTO (the time until the Replica counts return to target) is not met in the 3-node reference topology without a ready spare (RM-F2, section 7). |
| BASE | The targets are met in the base case and not in the high case for at least one Library_Scenario. |
| PART | The Standard targets are met. The Important or Critical RPO or RTO is not reachable. |
| COND | The result depends on a condition that the cell states (for example isolated credentials or a held Recovery_Code). |
| NONE | No recovery of data that existed only in the failed domain. |
| N/A | The topology has no component for the scenario. |

## 4. Figures used

### 4.1 Library_Scenarios that suit each topology (A-RM02)

| Topology | Scenarios | Source |
|---|---|---|
| DT-1, DT-2 | Small | Deployment topologies, sections 4 and 5 |
| DT-3 | Small, Medium | Section 6 there |
| DT-4 | Small, Medium, Large | Section 7 there |
| DT-5 | Medium, Large, Very Large | Section 8 there |
| DT-6 | Large, Very Large | Section 9 there |
| DT-7 | Any | Section 10 there |

### 4.2 Local restore times by topology

The reference tier of each scenario is HT-1 (Small, Medium), HT-3 (Large) and HT-5 (Very Large) ([model, section 7.3](./capacity-performance-model.md#73-operations-on-the-reference-tier-requirement-174)). Figures M2 to M4 of the deployment topologies.

| Topology | Full restore (M2), base | Full restore (M2), high | Critical and Catalog (M3), base | Critical and Catalog (M3), high | Critical, Important and Catalog (M4), base | Critical, Important and Catalog (M4), high |
|---|---|---|---|---|---|---|
| DT-1, DT-2 | 1.7 h | 6.5 h | 5.4 min | 59.0 min | 21.1 min | 2.6 h |
| DT-3 | 1.7 h to 7.3 h | 6.5 h to 26.8 h | 5.4 to 22.6 min | 59.0 min to 4.1 h | 21.1 to 88.5 min | 2.6 h to 10.8 h |
| DT-4 | 1.7 h to 14.0 h | 6.5 h to 2.2 d | 5.4 to 43.2 min | 59.0 min to 7.9 h | 21.1 min to 2.8 h | 2.6 h to 20.9 h |
| DT-5 | 7.3 h to 14.0 h | 26.8 h to 2.2 d | 22.6 to 43.2 min | 4.1 h to 7.9 h | 88.5 min to 2.8 h | 10.8 h to 20.9 h |
| DT-6 | 11.5 h to 14.0 h | 37.5 h to 2.2 d | 35.3 to 43.2 min | 5.7 h to 7.9 h | 2.3 h to 2.8 h | 15.0 h to 20.9 h |

Every local restore meets the tier RTO (168 h, 48 h, 24 h) in every cell. The largest ratio is the Critical restore of Large in the high case, 7.9 h against 24 h (model section 7.6).

### 4.3 Cloud-only restore, by scenario (M5, M11)

M5 is the model's figure F-17 (cloud). M11 applies the model's formulas F-17 and F-18 to the Critical and the Critical and Important subsets over the WAN downlink (A-RM01). The tier RTO is 24 h for the Critical subset, 48 h for the Critical and Important subset and 168 h for the full restore.

| Scenario | Full (M5), base | Full (M5), high | Critical and Catalog (M11a), base | Critical and Catalog (M11a), high | Critical, Important and Catalog (M11b), base | Critical, Important and Catalog (M11b), high |
|---|---|---|---|---|---|---|
| Small | 3.7 h | 29.1 h | 11.3 min | 4.4 h | 44.1 min | 11.7 h |
| Medium | 15.4 h | 5.0 d | 47.5 min | 18.3 h | 3.1 h | 48.3 h (exceeds 48 h by 0.3 h) |
| Large | 2.6 d | 22.6 d (exceeds 7 d) | 3.2 h | 82.5 h (exceeds 24 h) | 12.6 h | 9.1 d (exceeds 48 h) |
| Very Large | 11.8 d (exceeds 7 d) | 108.4 d (exceeds 7 d) | 14.5 h | 16.5 d (exceeds 24 h) | 57.0 h (exceeds 48 h) | 43.5 d (exceeds 48 h) |

### 4.4 Seeding over the WAN uplink (M8, M12, M13)

M8 is the model's transfer figure for Originals and Catalog over the uplink (model section 7.2). M12 and M13 apply the same formula (F-11) to the Critical subset and the Critical and Important subset (A-RM01).

| Scenario | All (M8), base | All (M8), high | Critical and Catalog (M12), base | Critical and Catalog (M12), high | Critical, Important and Catalog (M13), base | Critical, Important and Catalog (M13), high |
|---|---|---|---|---|---|---|
| Small | 13.9 h | 5.4 d | 42.9 min | 19.6 h | 2.8 h | 2.2 d |
| Medium | 2.4 d | 22.3 d | 3.0 h | 3.4 d | 11.8 h | 8.9 d |
| Large | 11.6 d | 107.7 d | 14.3 h | 16.4 d | 2.3 d | 43.2 d |
| Very Large | 58.0 d | 538.3 d | 3.0 d | 81.8 d | 11.7 d | 216.1 d |

### 4.5 Other figures

| ID | Figure | Value | Source |
|---|---|---|---|
| M1 | Import burst, time to the second Replica | Base 9.5 min to 11.5 min. High 2.7 h to 3.1 h | Model 7.3, F-20 |
| M6, M10 | Critical Time_At_Risk after loss of one node, and rebuild to full target (3 nodes; Very Large 4 nodes) | See section 7 | Model 7.3, F-14 |
| M7 | Initial replication of the library | Small base 62.7 min, high 4.5 h. Medium base 4.4 h, high 18.7 h. Large base 8.4 h, high 36.2 h | Model 7.3, F-12 |
| M9 | Catalog write gap during promotion | Automatic or semi-automatic 65 s. Manual 1 h (low), 8 h (base), 24 h (high) | Model 7.7, F-21; A-CM23 |
| M14 | Initial backup to a new repository (full copy of Originals and Catalog) | Small 52.2 min (high 6.5 h). Medium 3.7 h (26.7 h). Large 7.0 h (2.2 d). Very Large 6.5 h (39.8 h) | Model 7.3, F-13 |
| A-DT04 | Off-site burst lag over the WAN leg (DT-6 second site, DT-7 cloud copy). With the local leg of M1 added, DT-6 gives base about 47 min, high about 19.1 h and low about 2 min | Low 1.8 min. Base 35 min. High 16.0 h | Deployment topologies, section 14; RM-F6 |
| A-CM22 | Replacement node lead time, counted in the Redundancy RTO of section 7 | 4 h with a spare, 72 h base, 336 h high | Capacity_Model |
| A-C01 | Maximum Catalog standby lag | 5 minutes | Catalog replication document |
| A-D05 | Revocation of a Device, Hub reachable | 15 minutes | Runbook overview 6.1 |
| A-D06 | Restore of the Catalog or a small scope from a Recovery_Point | 24 h / 8 h / 4 h | Runbook overview 6.1 |
| A-D07 | Key recovery with the Recovery_Code in hand | 4 hours | Runbook overview 6.1 |

## 5. Grid: 13 scenarios by seven topologies

Each cell is a result code (section 3). "= Sn" means the values of scenario n apply. The detail of each cell is in the table of section 6 with the same scenario number.

| No. | Scenario | DT-1 | DT-2 | DT-3 | DT-4 | DT-5 | DT-6 | DT-7 |
|---|---|---|---|---|---|---|---|---|
| 1 | Primary disk failure | PART | PART | TAR | 4a TAR. 4b PART. 4c OK | TAR | TAR | As the topology below it |
| 2 | Primary PC failure | PART | PART | TAR | 4a TAR. 4b PART. 4c OK | TAR | TAR | As the topology below it |
| 3 | Secondary node failure | N/A | N/A | TAR | 4a TAR. 4b, 4c = S13 | TAR | TAR | As the topology below it |
| 4 | Backup repository failure | OK | OK | BASE | 4a, 4b = S13. 4c BASE | BASE | BASE | As the topology below it |
| 5 | Ransomware infection | COND, PART | COND, PART | COND, PART | 4a, 4b NONE unless isolated. 4c OK-G | OK-G | OK-G | COND, PART |
| 6 | Accidental deletion | PART | PART | PART | 4a, 4b PART. 4c OK-G | OK-G | OK-G | OK-G |
| 7 | Database corruption | PART | PART | OK | 4a OK. 4b PART. 4c OK-G | OK-G | OK-G | As the topology below it |
| 8 | Complete site loss | NONE | NONE | NONE | NONE | NONE, or COND with a repository apart | BASE | BASE, PART |
| 9 | Lost encryption keys | COND | COND | COND | COND | COND | COND | COND |
| 10 | Cloud provider unavailable | N/A | N/A | N/A | N/A | N/A | N/A | PART |
| 11 | Lost or stolen Device | PART | OK | OK | OK | OK | OK | OK |
| 12 | Silent corruption | PART | PART | OK | 4a OK. 4b COND. 4c OK-G | OK-G | OK-G | OK-G |
| 13 | NAS loss | N/A | = S2 or S4 | N/A | 4a TAR. 4b OK. 4c = S4 | = S3 or S4 | = S3, S4 or S8 | As the topology below it |

Reading the grid: OK-G marks the cells that were OK before task 21.8 and that depend on a Backup_Subsystem for the Critical 1 h RPO (DT-4c, DT-5, DT-6 and DT-7 in scenarios 5, 6, 7 and 12, the rows that finding F-CG1 names). In scenarios 7 and 12 the primary case (a clean Catalog standby, a HEALTHY Replica) meets the RPO without a backup, and OK-G concerns only the fallback to a Recovery_Point. The rows for scenario 8 are already BASE or PART. No RPO or RTO value was changed, only the result code. No topology reaches OK in every row. DT-1 to DT-3 are PART in the rows that depend on a backup, because a daily Interim_Backup cannot meet the Important RPO of 4 h or the Critical RPO of 1 h (RM-F5). DT-3 to DT-6 are TAR in the node-loss rows because of Critical Time_At_Risk (finding F1 of the model, RM-F2). DT-1 to DT-5 are NONE in the site-loss row unless a backup sits off-site. DT-7 changes the site-loss and provider-loss rows only, and its cloud-only restore does not meet the Critical or Important RTO for large libraries in the high case (RM-F3).

## 6. Matrix by scenario

Each table lists RPO, then RTO in the base and the high case, then the basis. The RPO column gives Standard / Important / Critical where the tiers differ.

### 6.1 Scenario 1: Primary disk failure

| Topology | RPO | RTO, base | RTO, high | Basis and label |
|---|---|---|---|---|
| DT-1 | 24 h (age of the newest Interim_Backup run). Important and Critical RPO not reachable | 1.7 h (Small restore). With the Interim_Backup in the cloud (the DT-7 addition): 3.7 h | 6.5 h. Cloud: 29.1 h | M2, M5; A-DT01 (Low); A-D10 |
| DT-2 | Ingested content 24 h (Backup RPO of a daily Interim_Backup). Important and Critical RPO not reachable. Content without a Protection_Receipt 0 (still on the Device) | 1.7 h (Small only). Cloud repository only: 3.7 h | 6.5 h. Cloud repository only: 29.1 h | M2, M5; A-DT01; runbook 1 |
| DT-3 | Media 0 after the Protection_Receipt. Before it, the burst lag M1 applies (base 9.5 to 11.5 min, high 2.7 to 3.1 h). Catalog at most 5 min. All tiers | Manual promotion 8 h | 24 h | M1, M9; A-C01 (Low); A-DT02 (Low); A-101 (Medium) for the Media RPO of 0. Replaces A-D01 (RM-F1). Redundancy: section 7 |
| DT-4 | 4a as DT-3. 4b 24 h (Interim_Backup on the share). 4c Backup RPO 24 h / 4 h / 1 h (F-CG1) if the cadence holds | 4a 8 h. 4b, 4c 1.7 h to 14.0 h. Critical and Catalog first 5.4 to 43.2 min | 4a 24 h. 4b, 4c 6.5 h to 2.2 d. Critical and Catalog first 59.0 min to 7.9 h | M9, M2, M3; A-RM06 |
| DT-5 | Media 0 after the Protection_Receipt. Before it, the burst lag M1 (base 9.5 to 11.5 min, high 2.7 to 3.1 h). Catalog at most 5 min | Automatic 65 s with three or more voters. Manual 8 h | Automatic 65 s. Manual 24 h | M1, M9; A-DT02; A-101 (Medium) for the Media RPO of 0 |
| DT-6 | As DT-5, and the Replica at the second site lags a burst by the WAN leg: base 35 min, high 16.0 h, low 1.8 min (about 47 min, 19.1 h and 2 min with the local leg, section 6.8) | As DT-5 | As DT-5 | M1, M9; A-DT02; A-DT04 (Low); RM-F6 |
| DT-7 | As the topology below it. The cloud is not in the service path | As below | As below | Deployment topologies, section 10 |

### 6.2 Scenario 2: Primary PC failure

| Topology | RPO | RTO, base | RTO, high | Basis and label |
|---|---|---|---|---|
| DT-1 | 24 h. If the old disk is intact and closed cleanly, 0 | 1.7 h (restore) | 6.5 h | M2; A-DT01; A-D10 |
| DT-2 | Ingested content 24 h. Queued Device content 0 | 1.7 h. Devices re-send content that has no Protection_Receipt | 6.5 h | M2; A-DT01 |
| DT-3 | Media 0. Catalog at most 5 min. Attestation that PC A is off is required | 8 h (manual promotion) | 24 h | M9; A-C01; A-DT02 |
| DT-4 | 4a as DT-3. 4b 24 h. 4c Backup RPO 24 h / 4 h / 1 h (F-CG1) | 4a 8 h. 4b, 4c 1.7 h to 14.0 h. Critical and Catalog first 5.4 to 43.2 min | 4a 24 h. 4b, 4c 6.5 h to 2.2 d. Critical and Catalog first 59.0 min to 7.9 h | M9, M2, M3 |
| DT-5 | Media 0. Catalog at most 5 min | 65 s automatic. 8 h manual | 65 s automatic. 24 h manual | M9 |
| DT-6 | As DT-5, including the off-site burst lag of section 6.1 | As DT-5 | As DT-5 | M9; A-DT04 |
| DT-7 | As the topology below it | As below | As below | Deployment topologies, section 10 |

### 6.3 Scenario 3: Secondary node failure

| Topology | RPO | RTO, base | RTO, high | Basis and label |
|---|---|---|---|---|
| DT-1 | N/A. No secondary. A failed backup disk is scenario 4 | N/A | N/A | Deployment topologies, section 4 |
| DT-2 | N/A. No secondary | N/A | N/A | Section 5 there |
| DT-3 | 0. Replica count falls to 1, which is the Standard minimum. The standby Catalog is lost, so the Catalog has no standby until a new one is in sync | Service 0. Redundancy: section 7 | Service 0. Redundancy: section 7 | A-D03 (not met without a ready spare, RM-F2; the objective is unchanged); runbook 3 |
| DT-4 | 4a as DT-3. 4b, 4c = S13 | 4a service 0 | 4a service 0 | Runbook 3, 13 |
| DT-5 | 0 | Service 0. Redundancy: section 7 | Service 0. Redundancy: section 7 | M6, M10; A-101 (Medium) for the RPO of 0 |
| DT-6 | 0. A node at the remote site is rebuilt over the WAN. See M8 (section 4.4) | Service 0. Redundancy: section 7 | Service 0. Redundancy: section 7 | M6, M8; A-DT05; A-101 (Medium) for the RPO of 0 |
| DT-7 | As the topology below it | As below | As below | Deployment topologies, section 10 |

### 6.4 Scenario 4: Backup repository failure

The live library is intact, so the live RPO and RTO do not change. The RPO below is the exposure until the first independent copy exists on a new repository. During that time a deletion or ransomware event has no independent copy. A COMMITTED point supports "backed up", so the exposure for that claim ends at the first COMMITTED point. A VALIDATED point is the first validated recovery source, and it comes later by the validation latency (up to 14 d, 7 d and 72 h, tier row 11). The RTO is the time to a first full copy (M14), counted from an available target. M14 excludes the verification re-read and the validation latency, so it is a lower bound of the Backup-chain RTO. The tier working target of A-D04 is 7 d / 48 h / 24 h for Standard / Important / Critical (RM-F4).

| Topology | RPO | RTO, base | RTO, high | Basis and label |
|---|---|---|---|---|
| DT-1 | History before the loss is lost. Next failure is unprotected until the new copy exists | 52.2 min | 6.5 h | M14; A-D04 (Low) |
| DT-2 | As DT-1 | 52.2 min | 6.5 h | M14; A-D04 |
| DT-3 | As DT-1 | 52.2 min to 3.7 h | 6.5 h to 26.7 h. Exceeds 24 h for Medium | M14; A-D04; A-RM04 |
| DT-4 | 4a, 4b = S13. 4c as DT-1 | 4c 52.2 min to 7.0 h | 4c 6.5 h to 2.2 d. Exceeds 24 h for Medium and 48 h for Large if the whole library is copied before Critical and Important subsets are protected | M14; A-RM04 |
| DT-5 | As DT-1. The live nodes continue | 3.7 h to 7.0 h | 26.7 h to 2.2 d | M14; A-D04; A-RM04 |
| DT-6 | The repository at the other site survives. No gap in history if it is current | 6.5 h to 7.0 h for a local rebuild | 39.8 h to 2.2 d | M14; A-RM04 |
| DT-7 | The cloud copy survives. Rebuilding the local repository takes M14 | Per DT-1 to DT-6 | Per DT-1 to DT-6 | M14 |

### 6.5 Scenario 5: Ransomware infection

The RTO excludes containment and the search for a clean point (A-D08). A Replica is not a backup. A copy that the infected host can reach with write or delete rights is not ransomware-resilient and is not counted.

| Topology | RPO | RTO, base | RTO, high | Basis and label |
|---|---|---|---|---|
| DT-1 | COND: only if the Interim_Backup is versioned and its credential is not reachable from the Device. Then 24 h. Otherwise no assurance | 1.7 h after containment | 6.5 h | M2; A-DT01; A-D08 |
| DT-2 | As DT-1 | 1.7 h | 6.5 h | M2 |
| DT-3 | As DT-1. The secondary carries the infection | 1.7 h to 7.3 h | 6.5 h to 26.8 h | M2 |
| DT-4 | 4a, 4b: a mounted share is reachable, so no assurance. 4c with isolated credentials: Backup RPO 24 h / 4 h / 1 h (as DT-5, F-CG1) | 1.7 h to 14.0 h. Critical and Catalog first 5.4 to 43.2 min | 6.5 h to 2.2 d. Critical and Catalog first 59.0 min to 7.9 h | M2, M3; A-D02; A-RM06 |
| DT-5 | Backup RPO 24 h / 4 h / 1 h (COMMITTED basis, Proposed). The data lost on restore is the age of the cut of the clean point that the restore uses: VALIDATED, or COMMITTED as a labelled emergency restore. The Critical 1 h is not shown reachable (F-CG1, OK-G). Isolated repository credentials required | 7.3 h to 14.0 h | 26.8 h to 2.2 d | M2; A-D02; UC-D01 |
| DT-6 | As DT-5. The repository at the site the infection did not reach is used | 11.5 h to 14.0 h | 37.5 h to 2.2 d | M2; A-D02 |
| DT-7 | Cloud source only if its credential is isolated. A guarantee needs Verified provider immutability | Full 3.7 h (Small) to 11.8 d (Very Large). Critical and Catalog first: section 4.3 | Full 29.1 h to 108.4 d. Critical and Catalog first 4.4 h to 16.5 d | M5, M11; UC-DT02 |

### 6.6 Scenario 6: Accidental deletion

Replicas carry the deletion, so only the independent backup protects against it after the trash and the Tombstone window. The RTO below is for a small scope (A-D06). A Library-scope restore uses the local restore times of section 4.2.

| Topology | RPO | RTO, base and high | Basis and label |
|---|---|---|---|
| DT-1 | In trash 0. Otherwise 24 h from the Interim_Backup, which must keep versions | In trash minutes. Small scope 24 h / 8 h / 4 h. Library 1.7 h base, 6.5 h high | A-D06 (Low); A-DT01; M2 |
| DT-2 | As DT-1 | As DT-1 | A-D06; M2 |
| DT-3 | In trash 0. Tombstone committed and a Replica still holds the bytes: 0. Otherwise 24 h | As DT-1. Library 1.7 h to 7.3 h base, 6.5 h to 26.8 h high | A-D06; M2 |
| DT-4 | 4a, 4b as DT-3. 4c Backup RPO 24 h / 4 h / 1 h (F-CG1) | Small scope 24 h / 8 h / 4 h. Library 1.7 h to 14.0 h base, 6.5 h to 2.2 d high | A-D06; M2; A-RM06 |
| DT-5 | Backup RPO 24 h / 4 h / 1 h (F-CG1 for the Critical 1 h), inside the tier retention (30, 180, 365 days) | Small scope 24 h / 8 h / 4 h. Library 7.3 h to 14.0 h base, 26.8 h to 2.2 d high | A-D06; M2; tier row 9 |
| DT-6 | As DT-5. Replicas at both sites carry the deletion | Library 11.5 h to 14.0 h base, 37.5 h to 2.2 d high | A-D06; M2 |
| DT-7 | As the topology below it. A cloud point inside its retention is an extra source | As below | Deployment topologies, section 10; tier row 9 |

Deleted longer ago than the tier retention: No recovery from backup (all topologies).

### 6.7 Scenario 7: Database corruption

The media is not lost. The RPO concerns Catalog entries. Media written after the restored revision is found by the orphan scan and adopted, so some metadata edits are lost and no media is. Promotion after corruption is operator-confirmed, so the manual values apply even where automatic promotion exists (A-RM03).

| Topology | RPO (Catalog) | RTO, base | RTO, high | Basis and label |
|---|---|---|---|---|
| DT-1 | 24 h (newest snapshot in the Interim_Backup) | Catalog scope 24 h / 8 h / 4 h target. Model upper bound 5.4 min (Critical and Catalog restore) | Target as base. Model upper bound 59.0 min | A-D06 (Low); M3 |
| DT-2 | As DT-1 | As DT-1 | As DT-1 | A-D06; M3 |
| DT-3 | At most 5 min if the standby is clean and current. Otherwise 24 h | 8 h | 24 h | A-C01; A-DT02; A-RM03 |
| DT-4 | 4a as DT-3. 4b 24 h. 4c snapshot at the tier cadence | 4a 8 h. 4b, 4c Catalog scope target 24 h / 8 h / 4 h | 4a 24 h. 4b, 4c as base | A-DT02; A-D06 |
| DT-5 | At most 5 min with a clean standby. Else the newest clean snapshot, 24 h / 4 h / 1 h | 8 h | 24 h | A-C01; A-RM03; A-D02 |
| DT-6 | As DT-5 | 8 h | 24 h | As DT-5 |
| DT-7 | As the topology below it. The cloud holds a snapshot only inside an encrypted Recovery_Point | As below | As below | A-DT07 |

If the corruption reached every Catalog copy and every snapshot, the RPO is the age of the newest clean snapshot and depends on retention (runbook 7).

### 6.8 Scenario 8: Complete site loss

| Topology | RPO | RTO, base | RTO, high | Basis and label |
|---|---|---|---|---|
| DT-1 | NONE for data that existed only at the site. With an off-site or rotated backup, the age of that backup (user choice, not a Blueprint figure) | 1.7 h after the new hardware exists | 6.5 h | M2; Runbook 8 |
| DT-2 | As DT-1. Content still on Devices away from the site survives (RPO 0 for it) | 1.7 h | 6.5 h | M2 |
| DT-3 | As DT-1 | 1.7 h to 7.3 h | 6.5 h to 26.8 h | M2 |
| DT-4 | As DT-1. The NAS stands at the same site | 1.7 h to 14.0 h | 6.5 h to 2.2 d | M2 |
| DT-5 | NONE with everything in one home. With a repository placed apart and Verified: Backup RPO 24 h / 4 h / 1 h (F-CG1 for the Critical 1 h) | With a repository apart: 7.3 h to 14.0 h. Critical and Catalog first 22.6 to 43.2 min | 26.8 h to 2.2 d. Critical and Catalog first 4.1 h to 7.9 h | M2, M3; A-D02 |
| DT-6 | Base about 47 min (WAN 35 min plus local M1 leg). Low about 2 min. High about 19.1 h. The Critical RPO of 1 h is met in the base case and exceeded in the high case. The Important RPO of 4 h is exceeded in the high case. The Standard RPO of 24 h is met in both cases | Automatic promotion at the surviving site with quorum 65 s. Manual 8 h. Local restore of the lost roles: 11.5 h to 14.0 h | Manual 24 h. Restore 37.5 h to 2.2 d | A-DT04 (Low); M9; M2 |
| DT-7 | Backup RPO of the cloud copy: the age of the cut of the newest COMMITTED cloud point (Proposed basis). The validated-source age of the newest VALIDATED cloud point is a separate, older figure. Upload lag of a burst base 35 min, high 16.0 h over the uplink. The Critical 1 h is not shown reachable (F-CG1) | Full restore 3.7 h (Small) to 11.8 d (Very Large). Critical and Catalog first 11.3 min to 14.5 h | Full 29.1 h to 108.4 d. Critical and Catalog first 4.4 h to 16.5 d | M5, M11, A-DT04; RM-F3 |

In DT-6 the redundancy of the lost site is rebuilt over the WAN. The time is at least M8 for the lost site's share plus the replacement lead time, and Critical Time_At_Risk is at least M6 (A-DT05). Shipping a disk avoids the WAN time and is not a verified procedure.

DT-7 meets the Standard 168 h RTO for a full restore up to Large in the base case and Medium in the high case. It meets the Critical 24 h RTO for the Critical subset up to Medium in the high case and up to Very Large in the base case. It meets the Important 48 h RTO up to Large in the base case and, for Medium in the high case, misses it by 0.3 h (section 4.3).

### 6.9 Scenario 9: Lost encryption keys

The tier RPO and RTO do not apply to data that cannot be decrypted. No time is stated for the no-recovery cases.

| Topology | RPO | RTO (all tiers) | Basis and label |
|---|---|---|---|
| DT-1 to DT-3 | Recovery_Code or an unlock path held: 0, with key recovery in 4 h, then the restore that applies. No key-store copy and no Recovery_Code: No recovery of the Vault and of an encrypted Interim_Backup. Normal and Hidden content on the nodes stays readable | 4 h plus the restore of the scope (A-D06) | A-D07 (Low); key management 8.1; INV-025 |
| DT-4 | As DT-1 to DT-3. For 4c the encrypted repository is the content at risk | As above | As above |
| DT-5, DT-6 | As DT-4. All backup history is encrypted, so loss of every key path makes it No recovery. Live Replicas that are not encrypted remain | As above | As above |
| DT-7 | Same, and the cloud copy cannot be decrypted. It does not count toward any copy count (INV-025) | As above | As above |

### 6.10 Scenario 10: Cloud provider unavailable

The cloud is disabled by default ([topologies, section 11](../02-architecture/deployment-topologies.md#11-optional-cloud-enablement-conditions-requirement-85)). Without a cloud Target, DT-1 to DT-6 have no component for this scenario and are unaffected. An Interim_Backup that the user has put in the cloud is the DT-7 addition to DT-1.

| Topology | RPO | RTO, base | RTO, high | Basis and label |
|---|---|---|---|---|
| DT-1 to DT-6 | N/A. No cloud Target | N/A | N/A | Runbook 10 |
| DT-7 | Live data 0. No service interruption. The off-site copy lags by the length of the outage, which the Ecosystem does not control | Re-seed an off-site copy elsewhere, Critical and Catalog first (M12): 42.9 min (Small) to 3.0 d (Very Large). Critical and Important (M13): 2.8 h to 11.7 d. All (M8): 13.9 h to 58.0 d | M12: 19.6 h to 81.8 d. M13: 2.2 d to 216.1 d. All: 5.4 d to 538.3 d | M8, M12, M13; A-D04; RM-F4 |

Against the A-D04 working targets (Critical 24 h, Important 48 h, Standard 7 d) the re-seeding results are:

- **Base case.** The Critical subset meets 24 h up to Large (14.3 h) and misses it for Very Large (3.0 d). The Critical and Important subset meets 48 h up to Medium (11.8 h) and misses it for Large (2.3 d) and Very Large (11.7 d). The full copy meets 7 d up to Medium (2.4 d) and misses it for Large (11.6 d) and Very Large (58.0 d).
- **High case.** Only Small meets its Critical target (19.6 h) and its full-copy target (5.4 d). The Critical and Important subset misses 48 h from Small upward (2.2 d for Small).

This is finding F5 of the model applied to the objectives (RM-F4).

### 6.11 Scenario 11: Lost or stolen Device

The tier RPO and RTO are not the measure. The measures are the revocation time and the set of items without a Protection_Receipt.

| Topology | RPO | RTO | Basis and label |
|---|---|---|---|
| DT-1 | The Device is the Library, so this is scenario 2: 24 h, restore 1.7 h base, 6.5 h high. No Hub exists, so there is nothing to revoke. Protection of the stolen data is by Vault encryption | 1.7 h base, 6.5 h high | M2; runbook 2; A-DT01 |
| DT-2 to DT-6 | Items with a Protection_Receipt: 0. Items on the Device without a receipt: lost if the Device is not recovered | Revocation 15 minutes from the report when the Hub is reachable. If the Hub is unreachable the Device is not excluded until it is reached. Vault key rotation within 24 hours (working target) | A-D05 (Low); A-D07 |
| DT-6 | As above. Propagation of the revocation to the other sites is not modelled | As above plus WAN propagation | A-RM05 (Low) |
| DT-7 | As the topology below it. The cloud adds a provider credential that the Device may hold, which is rotated with the Vault key | As below | Runbook 11 |

### 6.12 Scenario 12: Silent corruption

The detection delay is not an RTO. It bounds how long corruption stays unfound by scrub: 90, 30 and 14 days for Standard, Important and Critical (A-112). A read finds it earlier.

| Topology | RPO | RTO, base and high | Basis and label |
|---|---|---|---|
| DT-1 | Repair only from the Interim_Backup, 24 h. If the corruption reached the backup before detection: object lost | Small scope 24 h / 8 h / 4 h (A-D06) | A-D06; A-DT01; runbook 12 |
| DT-2 | As DT-1 | As DT-1 | A-D06; A-DT01; runbook 12 |
| DT-3 | 0 if the other node's Replica is HEALTHY | Repair within 7 d / 48 h / 24 h of the single object (A-D03). This is not the node-rebuild case of section 7 | A-D03 (Low); A-101 (Medium) for the RPO of 0 |
| DT-4 | 4a as DT-3. 4b COND: the share is a source only after its checksum read is Verified. 4c: also the repository, Backup RPO 24 h / 4 h / 1 h (F-CG1) | As DT-3 | Storage architecture 3.3 |
| DT-5 | 0, with the independent repository as a further source | As DT-3 | A-D03 (Low); A-101 (Medium) for the RPO of 0 |
| DT-6 | As DT-5, with a Replica at the other site | As DT-3 | A-D03 (Low); A-101 (Medium); A-DT04 for the lag of the Replica at the other site |
| DT-7 | As the topology below it. The cloud copy is scrubbed by sample, so the detection delay of the cloud copy is not bounded by the tier cadence | As below | Runbook 12 |

No verified source: the object is lost and no RTO is defined.

### 6.13 Scenario 13: NAS loss

| Topology | RPO | RTO, base | RTO, high | Basis and label |
|---|---|---|---|---|
| DT-1 | N/A. No NAS role | N/A | N/A | Runbook 13 |
| DT-2 | NAS as Hub = scenario 2. NAS as backup disk = scenario 4 | As there | As there | Sections 6.2 and 6.4 |
| DT-3 | N/A. A NAS in place of a PC is scenario 3 | N/A | N/A | Section 6.3 |
| DT-4 | 4a: 0, other node survives. 4b: the live copy on the PC is intact (RPO 0), the second copy is lost, and the backup on the share is lost. 4c: = S4 | 4a service 0. Redundancy: section 7. 4b: new second copy per M7 (Small 62.7 min, Medium 4.4 h) after a replacement | 4b: 4.5 h, 18.7 h. Copy time only (M7). The replacement lead time of A-CM22 adds to the Redundancy RTO (RM-F9) | M7; A-D03 (not met without a ready spare, RM-F2; the objective is unchanged) |
| DT-5 | NAS as node = scenario 3. NAS as repository = scenario 4 | As there | As there | Sections 6.3 and 6.4 |
| DT-6 | As DT-5, per site. Loss of every NAS at a site is scenario 8 for that site | As there | As there | Sections 6.3, 6.4 and 6.8 |
| DT-7 | As the topology below it | As below | As below | Deployment topologies, section 10 |

NAS was the only copy of an object and no backup exists: No recovery of those objects. An unversioned mirror is not a backup.

## 7. Redundancy RTO after the loss of a node or disk (RM-F2)

Scenarios 1, 2, 3 and 13 leave redundancy to rebuild. The runbooks (A-D03) state that redundancy is rebuilt within 7 d, 48 h and 24 h for Standard, Important and Critical. The Capacity_Model gives these results (model section 7.3, F-14; deployment topologies M6 and M10). The replacement node lead time (A-CM22: 4 h with a spare on hand, 72 h in the base case, 336 h in the high case) dominates, because in a 3-node topology a Critical asset has three Replicas on three nodes and cannot be re-placed until a new node exists. The figures below are the Redundancy RTO of the [definitions](../02-architecture/deployment-topologies.md#31-terms-used-in-the-topology-tables), which includes that lead time (RM-F9, Proposed). Excluding it, as A-D10 does for every other RTO, would leave the rebuild copy time alone (M7, 62.7 min to 8.4 h base) and would remove the gap by definition. That reading is not adopted here and is a Reviewer decision.

| Topology | Time_At_Risk of Critical assets, base | Time_At_Risk of Critical assets, high | Important below target until, base | Important below target until, high | Rebuild to full target, base | Rebuild to full target, high |
|---|---|---|---|---|---|---|
| DT-3 (2 nodes) | Not applicable: three Replicas cannot exist. Standard minimum (1) holds, so Standard Time_At_Risk is 0 | Same | Not applicable | Not applicable | Standard target after replacement: 3.0 d (Small) to 3.2 d (Medium), extended to two nodes by A-DT05 | 14.2 d to 14.9 d |
| DT-4 4a (2 or 3 nodes) | As DT-3 | As DT-3 | As DT-3 | As DT-3 | As DT-3 | As DT-3 |
| DT-5 (3 nodes: Medium, Large) | 3.0 d | 14.2 d to 14.3 d | 3.0 d to 3.1 d | 14.4 d to 14.9 d | 3.2 d to 3.3 d | 14.9 d to 15.7 d |
| DT-5 (4 nodes: Very Large) | 4.4 h | 8.6 h | 5.4 h | 16.0 h | 9.1 h | 27.9 h |
| DT-6 | As DT-5 for the surviving site. A lost site adds at least M8 (section 4.4) | As DT-5 | As DT-5 | As DT-5 | As DT-5 plus M8 | As DT-5 plus M8 |
| DT-5, spare node ready (low case, A-CM22 4 h) | 4.0 h to 4.1 h | | 4.0 h to 4.3 h | | 4.2 h to 5.8 h (Small to Large) | |

| Objective (A-D03) | Standard 7 d | Important 48 h | Critical 24 h |
|---|---|---|---|
| 3-node reference, base | Met (3.0 d to 3.3 d) | Not met (3.0 d to 3.1 d) | Not met (3.0 d) |
| 3-node reference, high | Not met (14.2 d to 15.7 d) | Not met (14.4 d to 14.9 d) | Not met (14.2 d to 14.3 d) |
| 4-node Very Large, base and high | Met (9.1 h, 27.9 h) | Met (5.4 h, 16.0 h) | Met (4.4 h, 8.6 h) |
| Spare node ready, 3 nodes | Met | Met | Met |

Result: the A-D03 objectives hold only when a spare node is ready (4 h) or the library has four nodes. In the 3-node reference topology with a 72 h or 336 h replacement lead time, the Critical and Important objectives fail in both cases, and the Standard objective fails in the high case. DT-1 and DT-2 have no redundancy to rebuild, and DT-4 variants 4b and 4c hold no Replica. The A-D03 objective (7 d, 48 h, 24 h) is not changed. The shortfall is recorded as a gap (RM-F2). The options of model finding F1 stay open.

## 8. Findings and revisions (Requirement 17.10)

The table lists each result that contradicts a stated topology, RPO or RTO, and the revision. "Applied" means the owning document was edited by this task and states the change. "Proposed" means the owning document of another task should change, and the matrix uses the revised value until it does.

| Id | Contradiction | Evidence | Revision | Status |
|---|---|---|---|---|
| RM-F1 | The runbook overview A-D01 states a service RTO of 4 h, 2 h and 1 h for Standard, Important and Critical after a standby promotion. The Capacity_Model operator response time is 1 h (low), 8 h (base) and 24 h (high), and the failover write gap is the same for every tier. The 1 h Critical value holds only in the low case. The Critical tier RTO of 24 h is met in the high case with no margin | Model 7.7; A-CM23; topologies section 13 | A-D01 is revised in the [runbook overview](../07-backup-recovery/runbooks/00-overview.md) to the A-DT02 values. The topologies document records the change as applied. Section 5 of runbooks 1, 2 and 7 was updated to the revised values in the task 16 consistency pass. This matrix uses the revised values | Applied in the overview, the topologies and runbooks 1, 2 and 7 |
| RM-F2 | A-D03 (redundancy rebuilt within the tier RTO) is contradicted by the node rebuild model | Section 7 | The matrix states the redundancy RTO as the replacement lead time plus the rebuild, and says that the A-D03 values hold only with a ready spare or four nodes. The options of model finding F1 (fourth node or spare, shorter grace for Critical, separate Time_At_Risk target) stay open. The A-D03 targets are unchanged and the shortfall is recorded as a gap | Applied (task 21.8, promoted from Proposed): the model result is noted on A-D03 in the overview and in runbooks 1, 3, 12 and 13. The objective is unchanged and the gap is open. The Redundancy RTO definition (RM-F9) is Proposed |
| RM-F3 | The deployment topologies document gave the Critical-first restore from the cloud as M3, which is the local restore time. The cloud-only priority restore is slower: the Critical subset exceeds 24 h for Large (high) and Very Large (high), and the Critical and Important subset exceeds 48 h for Medium (high, by 0.3 h), Large (high), and Very Large (base and high) | Section 4.3 | The topologies document is corrected to M11 and M11 to M13 are added there. A cloud-only repository is not claimed to meet the Critical or Important RTO for these libraries | Applied in the topologies. Proposed for runbooks 8 and 10 |
| RM-F4 | A-D04 states that a backup chain is re-established within the tier RTO. Seeding a cloud Target over the uplink exceeds it for large libraries | Sections 4.4 and 6.10; model finding F5 | The matrix states the seeding times and the targets that fail. A-D04 holds for a cloud Target only for the library sizes in section 6.10. A local Backup_Repository (M14) meets it in the base case, counted to the first full copy. M14 excludes the verification re-read and the validation latency | Applied (task 21.8, promoted from Proposed): in the topologies (M12, M13), in the overview on A-D04 and in runbooks 4, 10 and 13. The objective is unchanged and the gap is open for the sizes of section 6.10 |
| RM-F5 | The runbooks quote the tier RPO (24 h / 4 h / 1 h) for "restore from a Recovery_Point" in storage topologies A to C. Those topologies use a daily Interim_Backup, whose RPO is 24 h. The Important and Critical RPO cannot be met by restore in DT-1 to DT-3 and in DT-4 variants 4a and 4b | A-DT01; topologies section 2 | The matrix gives 24 h and marks the cells PART. The tier RPO is stated as reached only where a Backup_Subsystem cadence meets it (A-D02, A-RM06). This agrees with the reachable-tier column of the topologies document and does not change a topology | Applied (task 21.8, promoted from Proposed): rule 2 of section 5.2 of the overview and a note in runbooks 1 to 8, 12 and 13 |
| RM-F6 | The off-site RPO of a burst in DT-6 and of the cloud copy in DT-7 exceeds the Critical RPO of 1 h and the Important RPO of 4 h in the high case. To copy a burst within 1 h the uplink must carry the burst bytes in that hour: base 10.5 GB needs about 23 Mbps (the base uplink is 40 Mbps), high 72 GB needs about 160 Mbps (the high uplink is 10 Mbps) | A-DT04; A-CM18; A-CM27 | The off-site Critical RPO is a condition on the uplink. It is not claimed for links below about 23 Mbps with the base burst. Recorded in the topologies document | Applied in the topologies |
| RM-F7 | Model finding F1: Critical Time_At_Risk after a node loss exceeds the Critical RPO of 1 h in every case (4.4 h to 14.3 d). Model finding F3: the burst lag exceeds 1 h in the high case | Model 7.6 | No change to a topology. The matrix reports both as TAR and M1. The decision remains with the owners of the options of F1 and F3 | Proposed (model section 9) |
| RM-F8 | "Backup RPO" was defined in the topologies as "the age of the newest usable Recovery_Point", while the DT-4c, DT-5 and DT-7 rows and the matrix used the age of the newest VALIDATED point. A COMMITTED point supports "backed up". Only a VALIDATED point supports "validated recovery source", and it is older by the validation latency (up to 72 h for Critical). A 1 h RPO measured on VALIDATED age cannot be guaranteed (capacity-gap finding F-CG3) | [Capacity-gap document](./rd-05-capacity-gap.md) sections 3 and 4; glossary (Recovery_Point); Requirements 12.11, 12.17; INV-002 | One definition in the topologies section 3.1 is used by all four documents: Backup RPO on COMMITTED evidence, validated-source age as a separate figure, the RPO of a restore as the age of the cut of the point used. The requirements do not fix the basis, so it is **Proposed, pending Reviewer decision** (capacity-gap section 9, decision 2). Both figures are kept and neither is hidden | Applied as a Proposed definition (task 21.8). Not decided |
| RM-F9 | A-D10 excludes hardware lead time from every RTO. Section 7 and M6, M10 include the replacement lead time (A-CM22) in the redundancy rebuild time | A-D10; section 7 | The Redundancy RTO is defined with the lead time, so that the A-D03 gap of RM-F2 is not removed by definition. Excluding it would leave the copy time alone (M7) and make the A-D03 targets look met | Applied as a Proposed definition (task 21.8). Not decided |
| RM-F10 | The cells marked OK for DT-4c, DT-5, DT-6 and DT-7 in scenarios 5, 6, 7 and 12 assume that the Critical 1 h Backup RPO is reachable by backup. A full re-read per run takes more than 1 h in every case on the reference tiers of Medium, Large and Very Large, from 1.25 h (Medium, low) to 25.84 h (Large, high), against 1 h (capacity-gap finding F-CG1, section 6.1) | [Capacity-gap document](./rd-05-capacity-gap.md) sections 6.1 and 6.5 | The cells are marked OK-G. No RPO or RTO value is changed or weakened. The gap stays open and the Critical 1 h target stays in the tier table | Recorded as an open gap (task 21.8). Reviewer decisions 1, 3 and 5 of the capacity-gap document remain open |

No result contradicts the claim that a local restore meets every tier RTO in every case (section 4.2), or the maximum Catalog standby lag of 5 min (A-C01).

### 8.1 Reconciliation record of task 21.8 (checks I-07, I-08, K-03)

**Method.** A script compared every number with a time unit (min, h, d, s; ranges "a to b" expanded to both ends) in the RPO, RTO, restore, redundancy, seeding and tier-target rows of sections 4 to 10 of the [deployment topologies](../02-architecture/deployment-topologies.md) with the rows of this matrix that carry the same DT label (sections 4 to 7), in both directions. It also compared the rows M1 to M13 of section 3 of the topologies with sections 4.2 to 4.5 here. The script was run read-only and is not part of the Blueprint. Before the edits, 16 topology rows held a value that is absent from the matrix rows of the same topology (3 of them held a value absent from the matrix altogether: DT-3 rebuild, DT-5 Time_At_Risk and DT-6 low burst lag). After the edits, 10 rows remain. Each remaining row is listed in the second table and is a difference of scope or of form, not of value.

Disagreements found and their resolution. "Consistency" means the document was brought into line with an approved value or an existing statement. "Normative-proposal" means a definition or rule is proposed and needs a Reviewer decision.

| # | Where | Disagreement | Resolution | Type |
|---|---|---|---|---|
| 1 | Topologies DT-2 against matrix 6.1 DT-2 (I-08 a, F-02) | Local restore RTO "1.7 h to 14.0 h, 6.5 h to 2.2 d" against 1.7 h and 6.5 h. DT-2 suits Small only (matrix section 4.1) | Topologies DT-2 states the Small values, and the Critical-first values 5.4 min and 59.0 min | Consistency |
| 2 | Topologies DT-2 | Cloud-only restore "3.7 h (Small) to 2.6 d (Large)" and a Large high case for a topology that suits Small | Small only: 3.7 h and 29.1 h. The matrix 6.1 DT-2 and DT-1 rows now carry the same cloud-only values | Consistency |
| 3 | Topologies DT-3 against matrix 7 | Rebuild copy time quoted for Small to Large (62.7 min to 8.4 h, 4.5 h to 36.2 h). DT-3 suits Small and Medium | Topologies DT-3 states Small and Medium (62.7 min to 4.4 h, 4.5 h to 18.7 h). Matrix M7 gains the Large value (8.4 h, 36.2 h) so both documents carry the same M7 | Consistency |
| 4 | Topologies DT-3 | Restore from the Interim_Backup cited M2 without values | The Small and Medium values of matrix 4.2 are stated | Editorial |
| 5 | Topologies DT-5 against matrix 4.2 | Restore RTO quoted as the whole range of M2 to M4 including Small values (1.7 h, 5.4 min, 21.1 min, 6.5 h, 59.0 min, 2.6 h). DT-5 suits Medium to Very Large | Topologies DT-5 states the matrix values (22.6 to 43.2 min, 4.1 to 7.9 h, 88.5 min to 2.8 h, 10.8 to 20.9 h, 7.3 to 14.0 h, 26.8 h to 2.2 d) | Consistency |
| 6 | Topologies DT-5 against matrix 7 | Critical Time_At_Risk high "14.0 d to 14.3 d" (14.0 d is the Small value) against 14.2 d to 14.3 d | 14.2 d to 14.3 d (Medium, Large) | Consistency |
| 7 | Topologies DT-5 against matrix 7 | Rebuild to full target "4.2 h to 3.3 d, 14.2 d to 15.7 d" (range of M10 including Small) against 3.2 d to 3.3 d and 9.1 h (base), 14.9 d to 15.7 d and 27.9 h (high) | The matrix values | Consistency |
| 8 | Matrix DT-6 against topologies DT-6 (I-08 b, F-02) | Matrix rows 6.1 and 6.2 said "As DT-5" and omitted the off-site burst lag (base 35 min, high 16.0 h, low 1.8 min) that the topologies and matrix 6.8 give | Matrix 6.1 and 6.2 state the lag with A-DT04 and RM-F6. Topologies DT-6 states "low about 2 min" with the local leg, as matrix 6.8 does | Consistency |
| 9 | Topologies 3.1, DT-4c, DT-5, DT-7 against matrix DT-5, DT-7 (F-CG3) | Backup RPO defined as "newest usable Recovery_Point" but computed on the age of the newest VALIDATED point | One definition in topologies 3.1, used by all four documents: Backup RPO on COMMITTED evidence, validated-source age separate, RPO of a restore as the age of the cut of the point used. **Proposed, pending Reviewer decision** (RM-F8) | Normative-proposal |
| 10 | A-D10 against matrix section 7 | A-D10 excludes hardware lead time from every RTO. The redundancy rebuild figures include the replacement lead time (A-CM22) | Redundancy RTO is defined with the lead time, so the A-D03 gap stays visible. **Proposed, pending Reviewer decision** (RM-F9) | Normative-proposal |
| 11 | Overview 5.1 and topologies 3.1 | RTO clock: "start of the runbook" against "start of the restore" | Section 3.1: the clock of a case starts at the confirmed trigger and excludes hardware time (A-D10). The Restore RTO starts when the target exists. CB-1 and CB-2 handling time is not in the model (A-RM07) | Consistency |
| 12 | Matrix grid, rows 5, 6, 7, 12 (F-CG1) | OK for DT-4c, DT-5, DT-6 and DT-7 although the Critical 1 h Backup RPO is not shown reachable | Code OK-G. No value changed. Gap open (RM-F10) | Consistency |
| 13 | Matrix 6.3 and 6.13, labels "A-D03 revised" | A-D03 was never revised. The label read as a changed objective | "A-D03 (not met without a ready spare, RM-F2; the objective is unchanged)" | Editorial |
| 14 | Matrix 6.4 and 6.10 | Tier RTO written "24 h / 48 h / 7 d", the reverse of the Standard / Important / Critical order used everywhere else | Written 7 d / 48 h / 24 h, or with tier names | Editorial |
| 15 | Matrix 6.4 | RPO "until the first VALIDATED point" and RTO to the "first full copy" (M14) measured different evidence states | RPO split into the COMMITTED point (backed up) and the VALIDATED point (validated source). M14 stated as a lower bound of the Backup-chain RTO | Consistency |
| 16 | Matrix 6.2 DT-7, 6.3 DT-7, 6.6 DT-7, 6.12 DT-2, DT-5, DT-6, 6.13 DT-2, DT-3, DT-5, DT-6, DT-7 and the Media RPO of 0 (G-09, GH-F03) | Blank Basis cells. A Media RPO of 0 with no Assumption | Basis cells filled. A-101 (Medium) named for the RPO of 0 | Editorial |
| 17 | Runbook overview 5.2 and runbooks 1 to 8, 12, 13 | The tier RPO quoted for restore in topologies A to C, which use a daily Interim_Backup (RM-F5) | See the runbook edits in the change register. RM-F5 promoted to Applied | Consistency |

Rows that remain in the comparison after the edits, and why they are not disagreements:

| Topology and row | Values absent from the matrix rows of that topology | Reason |
|---|---|---|
| DT-2 Backup RPO row | 1 h | The tier target triple 24 h, 4 h, 1 h is quoted. The matrix says "Important and Critical RPO not reachable" |
| DT-3 Service RTO row | 1 h | The low case of A-DT02. The matrix reports the base and high cases (section 1, reading rules) |
| DT-3 and DT-4 redundancy rows | 62.7 min, 4.4 h, 4.5 h, 18.7 h, 72 h, 336 h | The topologies list the components (lead time and copy time). The matrix section 7 lists the sums |
| DT-4 Catalog RPO row | 5 min | The matrix gives it as A-C01 in sections 4.5 and 6 for the other topologies |
| DT-5 redundancy row | 7 d, 48 h | The A-D03 working targets that the cell compares with |
| DT-5 tier-target row | 6.95 h, 4.35 h | Full re-read times quoted from the capacity-gap document. They are in the OK-G definition of section 3 as the same figures |
| DT-6 seeding row | M8 for Small to Very Large | M8 is the whole-range figure. The matrix gives it in section 4.4 and cites it in 6.3. DT-6 suits Large and Very Large |
| DT-7 seeding and restore rows | M5 and M8 for all four libraries | DT-7 is an addition to any topology. The matrix gives the same values in sections 4.3 and 4.4 |

The M1 to M13 rows of the topologies carry no value that is absent from the matrix. The only differences are the Small value of M6 high (14.0 d, not a scenario of DT-3 to DT-6 in section 7), the form "8.0 h" and "24.0 h" for 8 h and 24 h (M9), and the DT-6 derived values of matrix 4.2 (35.3 min, 5.7 h, 2.3 h, 15.0 h), which lie inside the ranges that M3 and M4 give.

## 9. Assumptions introduced by this document

These are proposals for registration in the [assumptions log](./assumptions-log.md). Task 13.8 consolidates them. Identifiers start with `A-RM` and are not reused. None is measured.

| Identifier | Statement | Confidence | Revisit when |
|---|---|---|---|
| A-RM01 | The figures M11 to M13 are derived by applying the Capacity_Model formulas F-17, F-18 and F-11 (WAN branch) to the Critical subset and the Critical and Important subset with the model inputs of the same case. They are not part of the generated output of `capacity_model.py` | Low | The script adds the subset cases |
| A-RM02 | Each topology is evaluated on the Library_Scenarios of section 4.1, on the reference hardware tier of each scenario (HT-1, HT-1, HT-3, HT-5). A topology on slower hardware than the reference tier takes longer, and section 7.4 of the model gives the base-case differences | Low | A user describes a topology outside these pairs |
| A-RM03 | A promotion that follows Catalog corruption, and not a node loss, needs an operator confirmation that the standby is clean. The manual values of A-DT02 apply even where automatic promotion exists | Low | The failover drill (UC-D02) |
| A-RM04 | Backup rebuild and seeding copy Critical first, then Important, then Standard. The time of a subset is at most the time of the full copy, so the full-copy time is used as an upper bound where the model has no subset figure | Low | The backup throughput benchmark |
| A-RM05 | The 15 minute revocation time of A-D05 applies at the Catalog authority. The time for other sites to learn of a revocation in DT-6 is not modelled | Low | The multi-site reference topology is added to the model |
| A-RM06 | A Backup_Subsystem run can meet the tier cadence (one run within 24 h, 4 h or 1 h). The model has no incremental backup figure, only the full copy (M14), so the claim that an incremental run finishes within 1 h is not tested. Step 8 of the run re-reads the whole manifest, and that re-read exceeds 1 h for Medium, Large and Very Large on the reference tiers (F-CG1, RM-F10), so the claim is not shown for the Critical 1 h and the gap is open | Low | The backup benchmark and the Reviewer decisions of the capacity-gap document, section 9 |
| A-RM07 | The modelled restore times (M2 to M5, M11) are the restore part only. The handling time of the shared blocks CB-1 (stabilize and record) and CB-2 (choose the source) is not in the Capacity_Model figures. A case RTO measured from the confirmed trigger is therefore larger than the figure by that handling time | Low | The first restore drill (UC-D02) records the per-step times |
| A-RM08 | The definitions of section 3.1 of the deployment topologies are the single definition of RPO and RTO for each copy class: Backup RPO on COMMITTED evidence, the validated-source age as a separate figure, and the Redundancy RTO including the replacement lead time. All three are Proposed, pending Reviewer decision (RM-F8, RM-F9). They fix no tier value | Low | The Reviewer decides decisions 2 and 5 of the capacity-gap document, section 9, and the lead-time question of RM-F9 |

Unverified claim proposed for the [unverified-claims index](./unverified-claims-index.md):

| Provisional ID | Statement | Confidence |
|---|---|---|
| UC-RM01 | An incremental backup run on home hardware finishes inside the tier RPO (1 h for Critical), so DT-4c, DT-5 and DT-6 can reach the Important and Critical backup RPO. The full re-read of step 8 does not (F-CG1), so the claim stays open | Low |

The matrix also relies on A-D01 (revised), A-D02 to A-D10, A-DT01 to A-DT05, A-DT07, A-C01, A-CM13 to A-CM27, UC-D01, UC-D02, UC-DT01 and UC-DT02, which are defined in the documents cited above.

## 10. Open items

| # | Item | Owner | Reason |
|---|---|---|---|
| 1 | Done in task 21.8: the RM-F2, RM-F4 and RM-F5 notes are in the overview and in the runbooks named in section 8. The RM-F3 notes for runbooks 8 and 10 stay Proposed | Runbook owner | RM-F3 |
| 2 | Choose among the options of model finding F1 and F3 | Owners named in model section 9 | RM-F7 |
| 3 | Drill each scenario in each topology to replace these estimates | Recovery test plan (task 13.6) | UC-D02 |
| 4 | Consolidate A-RM01 to A-RM08 and UC-RM01 | Task 13.8 | Registration. A-RM07 and A-RM08 are new in task 21.8 and are not yet in the assumptions log |
| 5 | Reviewer decision on the Backup RPO measurement basis (RM-F8), on the lead time in the Redundancy RTO (RM-F9) and on the open Critical 1 h gap (RM-F10) | Reviewer | Capacity-gap document, section 9, decisions 1, 2, 3 and 5 |

## 11. Requirement coverage

| Requirement | Where addressed |
|---|---|
| 12.26: values for each of the 13 scenarios and each topology | Sections 5 and 6 |
| 17.10: revise on contradiction and record | Sections 7 and 8; edits to the topologies document and the runbook overview |
| 8.4: RPO and RTO linked to Capacity_Model inputs or Assumptions with a confidence level | Sections 4, 6 and 9 |

## 12. Related documents

- [Deployment topologies and recovery objectives](../02-architecture/deployment-topologies.md)
- [Capacity and performance model](./capacity-performance-model.md)
- [Disaster recovery runbooks overview](../07-backup-recovery/runbooks/00-overview.md)
- [Storage architecture](../06-storage/storage-architecture.md)
- [Recovery test plan](./recovery-test-plan.md)
- [Critical RPO capacity gap](./rd-05-capacity-gap.md)
- [Assumptions log](./assumptions-log.md)
- [Unverified-claims index](./unverified-claims-index.md)
- [Documentation conventions](../CONVENTIONS.md)
