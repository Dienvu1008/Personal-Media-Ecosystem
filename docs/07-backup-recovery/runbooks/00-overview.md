# Disaster Recovery Runbooks: Overview, Shared Blocks and Assumptions

| Field | Value |
|---|---|
| Title | Disaster Recovery Runbooks: Overview, Shared Blocks and Assumptions |
| Status | Draft |
| Version | 0.1.3 |
| Last updated | 2026-11-30 |
| Linked requirements | [R12](../../../.kiro/specs/personal-media-ecosystem/requirements.md) (12.25; supports 12.19, 12.20, 12.26), Appendix E |

This directory holds the 13 disaster recovery runbooks of Appendix E, one file per scenario. This overview defines the template, the shared blocks that every runbook calls, the meaning of RPO and RTO, and the assumptions and unverified claims that the runbooks introduce. It builds on the [backup architecture](../backup-architecture.md), the [restore architecture and protection policy](../restore-and-protection-policy.md), the [validation policy](../validation-policy.md), the [storage architecture](../../06-storage/storage-architecture.md), the [failover document](../../06-storage/failover.md), the [catalog replication document](../../06-storage/catalog-replication.md), the [replication, integrity and health document](../../06-storage/replication-integrity-health.md), the [node and Device lifecycle](../../06-storage/node-device-lifecycle.md), the [key management document](../../08-security/key-management.md), the [node trust model](../../08-security/node-trust.md) and the [Device identity document](../../08-security/device-identity.md).

## 1. Scope and reading rules

- **Documentation only.** A runbook states required operator and system behavior. It names no product, command line or library. Commands such as `PromoteCommand` or `DrainNodeCommand` are Governance_Kernel commands of the design documents, not shell commands.
- **Nothing here has been executed.** No runbook has been run on real hardware. Every step is a design statement until a restore drill of the recovery test plan in `docs/10-validation` (task 13.6) runs it. This is recorded as UC-D02 (section 6).
- **Every RPO and RTO value is an Assumption.** None is measured. Each value is labelled with its identifier (section 5) and has a confidence level. The values are revisited when the Capacity_Model, the benchmarks and the first restore drills exist (Requirement 12.18, 12.21).
- **The tier table is the source of tier objectives.** The tier RPO and RTO targets are rows 15 and 16 of the [tier table](../../06-storage/storage-architecture.md): Standard 24 hours and 7 days, Important 4 hours and 48 hours, Critical 1 hour and 24 hours (A-115, A-116). The runbooks quote them and do not define a second set. RPO and RTO are defined once for each copy class in [section 3.1 of the deployment topologies](../../02-architecture/deployment-topologies.md#31-terms-used-in-the-topology-tables). Section 5.1 below summarizes that definition, and the topologies document governs if they differ.
- **Topologies are the storage topologies A to F** of the [storage architecture](../../06-storage/storage-architecture.md). A runbook states what changes per topology. The [RPO and RTO matrix](../../10-validation/rpo-rto-matrix.md) of Requirement 12.26 lists the values of the 13 runbooks for each topology. Where the Capacity_Model contradicts a runbook value, the matrix records the contradiction (its section 8) and this directory keeps the objective unchanged and notes the result.
- **Restores follow the restore architecture.** Every runbook that restores data uses the seven steps and the no-overwrite rule of the [restore architecture](../restore-and-protection-policy.md). No runbook overwrites live data without a Governance_Kernel command and a prior safety snapshot (Requirement 12.20).
- **Invariants relied on:** INV-002, INV-010, INV-014, INV-015, INV-019, INV-021, INV-022, INV-024, INV-025, INV-028, INV-033, INV-034. They are defined in `docs/03-governance/invariants.yaml`.

## 2. The 13 runbooks

| No. | Scenario | Origin | File | Main restore scope |
|---|---|---|---|---|
| 1 | Primary disk failure | Approved | [01-primary-disk-failure.md](./01-primary-disk-failure.md) | Node, Catalog, Asset |
| 2 | Primary PC failure | Approved | [02-primary-pc-failure.md](./02-primary-pc-failure.md) | Node, Catalog |
| 3 | Secondary node failure | Approved | [03-secondary-node-failure.md](./03-secondary-node-failure.md) | Node |
| 4 | Backup repository failure | Approved | [04-backup-repository-failure.md](./04-backup-repository-failure.md) | None (rebuild of the backup) |
| 5 | Ransomware infection | Approved | [05-ransomware-infection.md](./05-ransomware-infection.md) | Ecosystem, Library |
| 6 | Accidental deletion | Approved | [06-accidental-deletion.md](./06-accidental-deletion.md) | File, Asset, Album, Library |
| 7 | Database corruption | Approved | [07-database-corruption.md](./07-database-corruption.md) | Catalog |
| 8 | Complete site loss | Approved | [08-complete-site-loss.md](./08-complete-site-loss.md) | Ecosystem |
| 9 | Lost encryption keys | Approved | [09-lost-encryption-keys.md](./09-lost-encryption-keys.md) | Vault, key store |
| 10 | Cloud provider unavailable | Approved | [10-cloud-provider-unavailable.md](./10-cloud-provider-unavailable.md) | None, or Ecosystem when combined with 8 |
| 11 | Lost or stolen Device | Additional | [11-lost-or-stolen-device.md](./11-lost-or-stolen-device.md) | None (revocation), Vault key rotation |
| 12 | Silent corruption | Additional | [12-silent-corruption.md](./12-silent-corruption.md) | File, Asset |
| 13 | NAS loss | Additional | [13-nas-loss.md](./13-nas-loss.md) | Node, or rebuild of the backup |

## 3. Runbook template

Every runbook has the same sections, in this order.

| Section | Content |
|---|---|
| Header | The document header of the conventions, with the linked requirements. |
| 1. Trigger | The signals that start the runbook and the condition that must hold. States what is not this scenario and which runbook to use instead. |
| 2. Prerequisites | What must be true or in hand before step 1: access, hardware, credentials, the Recovery_Code, the state of the latest Recovery_Point. |
| 3. Ordered steps | Numbered steps. Order matters. A step that fails stops the runbook at that step, unless the step says how to continue. |
| 4. Validation steps | Checks that show the recovery worked. The runbook ends only when they pass or when each failure is recorded in the report as an accepted loss. |
| 5. Expected RPO and RTO | Values by tier and case, each labelled Assumption with its identifier, and the effect of the topology. |
| 6. Rollback | How to undo or stop the recovery safely, and what cannot be undone. |

Each runbook also lists, at its end, the related documents and the residual risk.

## 4. Shared blocks

The runbooks call these blocks by name. A block is part of the runbook that calls it.

### 4.1 Block CB-1: Stabilize and record

1. Write the start time, the reporter, the signals and the affected nodes, Devices and Backup_Repositories into the incident record. The record becomes the audit input of the final report.
2. **Freeze destructive operations** on the affected scope: no Recovery_Point pruning, no early expiry of retention, no purge command, no Tombstone-driven Replica removal, no `DrainNodeCommand` or `DecommissionNodeCommand` that is not part of the runbook, no tier lowering.
3. **Hold the Recovery_Points** that the runbook may need against pruning (backup architecture, section 9.2, rule 4). Record their identities and states.
4. Do not repair, reformat or reuse the failed media before the runbook says so. Failed media is a salvage source (node and Device lifecycle, section 7.4).
5. Tell the user which assets are currently below their tier minimum or have no verified copy, from the health model, with the limiting element ([restore architecture, section 7](../restore-and-protection-policy.md)).

### 4.2 Block CB-2: Choose the source

Choose the restore source in this order, and record the choice and the label of the source in the report.

1. **A verified Replica**, for a node or repair case ([replication document, section 6.2](../../06-storage/replication-integrity-health.md)). It needs no restore command beyond the repair queue.
2. **The latest VALIDATED Recovery_Point** whose state is VALIDATED and whose catalog snapshot predates the damage (backup architecture, section 8).
3. **A qualifying Interim_Backup**, only where the Backup_Subsystem does not exist yet (Roadmap Phase 02). It is described as an interim copy and never as a validated backup ([restore architecture, section 4](../restore-and-protection-policy.md)).
4. **A COMMITTED but not VALIDATED Recovery_Point**, as an **unvalidated emergency restore**. Use it only when no source above serves the need. The user sees both points side by side (backup architecture, section 9.2, rule 8).

A source with a failed or missing check is not used for a claim of success. Vault content restores only in encrypted form (INV-033).

### 4.3 Block CB-3: Restore by the seven steps

1. Select the scope of the [restore architecture](../restore-and-protection-policy.md) (section 2 there): File, Asset, Album, Library, Catalog, Node, Ecosystem or Vault.
2. Run the seven steps in order: source and target validation, free-space check, restore to a temporary location, checksum validation, catalog reconciliation, commit and audit.
3. Restore to a **new or empty location**. Replacement of live data needs a Governance_Kernel replacement command and a verified safety snapshot first (no-overwrite rule). A restore onto a live node is an authority transition and follows the failover design.
4. A restored object that fails its checksum is excluded from commit and listed. It does not lower the standard for the others.
5. A failed audit write blocks the report of success.

### 4.4 Block CB-4: Close the recovery

1. Run an event-triggered S1 scrub on every restored or rebuilt scope ([replication document, section 5.3](../../06-storage/replication-integrity-health.md)).
2. Run the orphan scan for the scope ([catalog replication document, section 5](../../06-storage/catalog-replication.md)). Media without a Catalog entry is quarantined. A Catalog entry without media is marked missing. Nothing is deleted.
3. Recompute the compliance state of every affected asset. Report the state, the limiting element and every claim that was counted and every claim that was not.
4. Start a new Recovery_Point run once the Catalog is current. Record that the new point is COMMITTED or VALIDATED only when the evidence of the backup architecture exists.
5. Release the holds of CB-1 only when the user confirms and the runbook has no open item.
6. Write the final report: scenario, source and label, scope, objects restored, objects not restored and why, elapsed times against the RPO and RTO of the runbook, and the validation results.
7. Offer a restore drill of the same scope as soon as practical, because a real recovery that ran without a drill is a first execution of this runbook (UC-D02).

### 4.5 Block CB-5: Honest reporting

- A recovery is reported as complete only when every validation step of the runbook passed. Otherwise it is reported as partial, with the list of what is not recovered.
- An asset without a verified copy is reported as lost. It is never reported as protected.
- A restore from a COMMITTED point carries the label **unvalidated emergency restore** from the first step to the final report.
- A copy that cannot be decrypted is reported as unrecoverable and does not count toward any copy count (INV-025).

## 5. RPO, RTO and the rollback principle

### 5.1 Definitions used in the runbooks

| Term | Meaning in a runbook |
|---|---|
| **RPO** | The longest period of committed work that can be lost in the case described, counted back from the failure. RPO 0 means no committed and acknowledged work is lost in that case. For a case that rests on a **live copy** (Replica, Catalog standby) it is the Media RPO and Catalog RPO of the topologies document: 0 once the `Protection_Receipt` exists, and at most 5 minutes for the Catalog (A-C01). For a case that restores from a **backup** it is the age of the cut of the Recovery_Point that the restore uses. A COMMITTED point supports "backed up" and sets the Backup RPO. Only a VALIDATED point is a validated recovery source, and the age of the newest one is a separate, older figure. Before the Backup_Subsystem exists the source is an Interim_Backup, which has no state and is labelled interim. The COMMITTED basis is **Proposed, pending Reviewer decision** (see section 5.2, rule 2). |
| **RTO** | The time from the start of the runbook (the trigger is confirmed) until the validation steps pass for the case described. Time to obtain replacement hardware is excluded (A-D10), with one exception: the redundancy rebuild of A-D03 is counted from the failure and includes the replacement lead time of the Capacity_Model (A-CM22). That inclusion is **Proposed, pending Reviewer decision**. The modelled restore times do not include the handling time of CB-1 and CB-2 (A-RM07 of the matrix). A promotion has the Service RTO of A-D01. A restore has the Restore RTO. A rebuilt backup chain has the Backup-chain RTO of A-D04. |
| **Case** | The runbook splits its values by the situation that decides them, for example "a verified copy survives" and "restore from backup". |
| **Tier values** | Values are given for Standard, Important and Critical assets. A tier is the Protection_Tier of the asset (tier table row 17). |

### 5.2 Rules for the values

1. All values are Assumptions with a stated identifier and a confidence level, none measured (section 1).
2. Where a runbook restores from a Recovery_Point, the expected RPO and RTO are the tier targets of rows 15 and 16 (A-D02). They are targets, and a target is not a result. The real RPO is the age of the cut of the point that the restore uses, and it is limited by the backup cadence. In topologies A to C and in DT-4 variants 4a and 4b the source is a daily Interim_Backup, so the real RPO is 24 hours for every tier and the Important 4 hours and Critical 1 hour are not reachable by restore (A-DT01, RM-F5 of the matrix). Where a Backup_Subsystem exists, the cadence is meant to meet the tier RPO, and for the Critical 1 hour that is not shown for Medium, Large and Very Large libraries: a full re-read of the manifest per run exceeds 1 hour ([capacity-gap finding F-CG1](../../10-validation/rd-05-capacity-gap.md)). The gap is open and the target is unchanged. If the age of the point used is larger than the tier RPO, the runbook states the real age in the report and does not state the tier RPO as achieved. **Measurement basis (Proposed, pending Reviewer decision):** the Backup RPO is measured on COMMITTED evidence, and the age of the newest VALIDATED point is reported next to it as the validated-source age and is never called the Backup RPO. The wording of the definitions is in the [topologies document, section 3.1](../../02-architecture/deployment-topologies.md#31-terms-used-in-the-topology-tables).
3. A case in which the recovery is impossible (for example no copy and no key) states "no recovery" and does not carry a time. A number is never given for an outcome that the design cannot deliver.
4. A topology that has no component for a case (for example no standby in topology A) uses the restore case.

### 5.3 Rollback principle

1. **Recovery is additive.** Steps write to new locations or add objects. Nothing deletes failed media, quarantined bytes or the old Recovery_Points.
2. **A replacement of live data is reversed from its safety snapshot** (restore architecture, section 3.2, rule 5). The reversal is a restore, so it takes its own safety snapshot.
3. **A promotion is not rewound.** The epoch only increases. To return authority to the old node, run a new promotion after its rejoin quarantine and reconciliation (failover document, section 9).
4. **A key rotation is not undone.** Rotation replaces keys. A key that may be exposed is never put back.
5. **Revocation is not undone.** A revoked Device or node identity stays revoked and the hardware enrolls again as new (Device identity, section 6.9).
6. When a runbook cannot roll back a step, its rollback section says so and names the safe stopping point instead.

## 6. Assumptions and unverified claims

### 6.1 Assumptions

None of these is measured. The identifiers are proposals for registration in the [assumptions log](../../10-validation/assumptions-log.md).

| ID | Statement | Value | Confidence | Basis and revisit condition |
|---|---|---|---|---|
| A-D01 | Time from the trigger to restored service when a verified copy and, where the topology has one, a standby Catalog survive and the operator promotes manually or confirms a semi-automatic promotion. Excludes rebuild of redundancy. **Revised in version 0.1.1** (see the revision note below the table). | The same for every tier, because a promotion moves the whole Catalog authority: 1 hour (low), 8 hours (base), 24 hours (high), the operator response time of A-CM23 (A-DT02). Automatic promotion with a quorum: 65 seconds (L + E) | Low | The earlier values (Standard 4 hours, Important 2 hours, Critical 1 hour) were chosen as an operator response time and contradicted the Capacity_Model: the Important and Critical values are below its base case of 8 hours, and 1 hour equals only its low case. The Critical tier RTO of 24 hours is met in the high case with no margin. Revisit with the first failover drill (UC-D02). |
| A-D02 | When a runbook restores from a Recovery_Point, its expected RPO and RTO equal the tier targets of rows 15 and 16 (A-115, A-116). | As the tier table. Value unchanged | Low | The tier values are themselves Assumptions. Revisit with Capacity_Model restore times. **Scope note (task 21.8):** this holds only where a Backup_Subsystem cadence meets the tier RPO. A daily Interim_Backup gives 24 hours (A-DT01). The Critical 1 hour is not shown reachable for Medium, Large and Very Large (F-CG1, RM-F10 of the matrix, gap open). The measurement basis of the Backup RPO is Proposed (section 5.2, rule 2). |
| A-D03 | Redundancy lost to a node or disk failure is rebuilt, and Time_At_Risk ends, within the RTO of the tier. | Standard 7 days, Important 48 hours, Critical 24 hours. Value unchanged | Low | Follows the escalation rule of the replication document, section 8.3 (A-138). Revisit with repair throughput benchmarks. **Model result (task 21.8, RM-F2 of the matrix):** with the replacement lead time of A-CM22 (4 h with a spare, 72 h base, 336 h high), the rebuild is met in the 3-node reference only with a ready spare or four nodes. In the 3-node reference the Standard target is met in the base case (3.0 d to 3.3 d) and missed in the high case, and the Important and Critical targets are missed in both cases ([matrix, section 7](../../10-validation/rpo-rto-matrix.md#7-redundancy-rto-after-the-loss-of-a-node-or-disk-rm-f2)). The objective is not weakened and the gap is open. The options of model finding F1 stay open. |
| A-D04 | Time to re-establish an independent, VALIDATED backup chain for an affected scope after the repository is lost. Counted from the availability of a new repository. | Standard 7 days, Important 48 hours, Critical 24 hours. Value unchanged | Low | Equals the tier RTO as a working target. Revisit with the backup throughput benchmark. **Model result (task 21.8, RM-F4 of the matrix):** a local Backup_Repository meets it in the base case, counted to the first full copy (M14). M14 excludes the verification re-read and the validation latency, so it is a lower bound of the time to a VALIDATED point. Seeding a cloud Target over the uplink meets it only for the library sizes of [matrix section 6.10](../../10-validation/rpo-rto-matrix.md#610-scenario-10-cloud-provider-unavailable): in the base case the Critical subset up to Large, the Critical and Important subset up to Medium and the full copy up to Medium. In the high case only Small meets the Critical and the full-copy target, and the Critical and Important subset meets 48 hours for no size. The objective is not weakened and the gap is open for the other sizes. |
| A-D05 | Time from the report of a lost or stolen Device to the committed revocation, when the Hub is reachable. | 15 minutes | Low | Operator response time. Revisit with the first drill. |
| A-D06 | RTO of a restore of the Catalog scope, or of a small scope (File, Asset, Album), from a Recovery_Point, counted from a usable target. | Standard 24 hours, Important 8 hours, Critical 4 hours | Low | Chosen to be much smaller than the Library restore time. Revisit with restore benchmarks. |
| A-D07 | Time to run the key-recovery procedure of key management, section 7.2, with the Recovery_Code in hand. Excludes the restore that follows. | 4 hours | Low | Operator procedure time. Revisit with the first key-recovery drill. |
| A-D08 | Time to contain a ransomware infection and select a clean Recovery_Point is not bounded and is excluded from the RTO. The RPO is the age of the newest clean point. | Not bounded | Low | The dwell time of an infection is unknown. Revisit when detection evidence exists. |
| A-D09 | The Hub, node or NAS responsible for the failure is replaced by hardware that the user already holds or can buy within the time of the case. | Not bounded | Low | Hardware procurement is outside the design. |
| A-D10 | Time to obtain replacement hardware and a working network is excluded from every RTO. | Excluded | Medium | Follows A-D09. Stated so that no RTO hides it. |

**Revision note for A-D01 (Requirement 17.10).** Version 0.1.1 replaced the per-tier values of A-D01 with the operator response time of the Capacity_Model (section 7.7, A-CM23). The change resolves the contradiction recorded as RM-F1 in the [RPO and RTO matrix](../../10-validation/rpo-rto-matrix.md#8-findings-and-revisions-requirement-1710) and in section 13 of the [deployment topologies](../../02-architecture/deployment-topologies.md). The tables of section 5 in runbooks 1, 2 and 7 were aligned with the revised values in the task 16 consistency pass.

**Revision note for version 0.1.2 (task 21.8, Requirement 17.10).** No value of A-D01 to A-D10 changed. Version 0.1.2 (1) points section 5.1 to the single definition of RPO and RTO for each copy class in the topologies document, (2) restates rule 2 of section 5.2 so that the tier RPO is a target and the real RPO is the age of the point used, (3) adds a scope note to A-D02 and model-result notes to A-D03 and A-D04, which record the gaps of RM-F2, RM-F4 and the Critical 1 hour Backup RPO (F-CG1) without weakening an objective, and (4) links the matrix. The COMMITTED basis of the Backup RPO and the inclusion of the replacement lead time in the Redundancy RTO are Proposed, pending Reviewer decision.

### 6.2 Unverified claims to register

Each claim is Unverified and proposed for registration in the [unverified-claims index](../../10-validation/unverified-claims-index.md).

| Provisional ID | Statement | Confidence | Where used |
|---|---|---|---|
| UC-D01 | An Ecosystem-scope restore can meet the tier RTO at the Library_Scenarios Medium, Large and Very Large on home-class hardware and network links. | Low | Runbooks 5 and 8 |
| UC-D02 | The ordered steps of each runbook work as written on real hardware. No runbook has been executed. | Low | All runbooks |

## 7. Open items

| # | Item | Owner | Reason |
|---|---|---|---|
| 1 | Done: the [RPO and RTO matrix](../../10-validation/rpo-rto-matrix.md) lists the values of the 13 runbooks for each topology. Its section 8 records the results that contradict A-D03, A-D04 and the tier RPO. | RPO and RTO matrix task (Requirement 12.26) | Section 1. |
| 2 | The restore drills for each runbook scope and their pass criteria. | Recovery test plan, task 13.6 | UC-D02. |
| 3 | The Scenario_Catalog entries for the negative cases of the runbooks. This document assigns no scenario identifiers. | Scenario_Catalog task | Each runbook lists its negative cases. |
| 4 | The values of A-D01 to A-D10. | Capacity_Model and benchmark tasks | Section 6.1. |
| 5 | Reviewer decision on the Backup RPO measurement basis and on the lead time in the Redundancy RTO (both Proposed in section 5), and on the open Critical 1 hour gap. | Reviewer | Matrix RM-F8, RM-F9, RM-F10. |

## 8. Requirement coverage

| Requirement | Where addressed |
|---|---|
| 12.25: at least 13 runbooks covering Appendix E, each with trigger, prerequisites, ordered steps, validation steps, expected RPO, expected RTO and rollback | Sections 2 and 3, and the 13 files of this directory |
| 12.19, 12.20 as used by the runbooks | Block CB-3 and the rollback principle |
| Labelled Assumptions for every RPO and RTO value | Section 6.1 and section 5 of each runbook |
