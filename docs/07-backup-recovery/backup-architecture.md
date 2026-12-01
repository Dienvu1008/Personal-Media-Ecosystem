# Backup Architecture

| Field | Value |
|---|---|
| Title | Backup Architecture |
| Status | Draft |
| Version | 0.1.1 |
| Last updated | 2026-11-30 |
| Linked requirements | [R12](../../.kiro/specs/personal-media-ecosystem/requirements.md) (12.1, 12.2, 12.3, 12.4, 12.5, 12.6, 12.7, 12.8, 12.9, 12.10, 12.11, 12.14, 12.15, 12.16, 12.17, 12.27) |

This document defines the architecture of the Backup_Subsystem: how it stays independent of synchronization and replication, how it keeps deleted content, how its credentials are isolated, how a Recovery_Point is built as a Consistent_Cut, how orphans are handled, how each Protection_Tier retains and versions backups, how evidence moves a Recovery_Point through its lifecycle, how an emergency restore from a COMMITTED point works, and which negative tests the lifecycle must pass.

Other backup documents cover the remaining parts of Requirement 12 and are not repeated here: the validation policy, sampling plan and restore-drill policy (12.13, 12.18), the restore architecture, Interim_Backup and 3-2-1-1-0 policy (12.19 to 12.24), and the disaster recovery runbooks and RPO and RTO matrix (12.25, 12.26). They are written in this directory. Their paths are not final, so they are named here without links.

## 1. Scope and reading rules

- The six Recovery_Point states, their transitions and their guards are defined **once**, in [domain-lifecycle.md, section 5.5](../02-architecture/domain-lifecycle.md#55-recovery_point) (decision DD-02). This document does not redefine them. Section 8 maps each state to the evidence and the reporting wording that the guard requires.
- The Protection_Tier values are defined once, in the [tier table](../06-storage/storage-architecture.md#62-the-tier-table). This document quotes the retention row (row 9) and refers to the others by row number.
- Every numeric value that this document introduces is an Assumption with an identifier `A-Bnn` and a confidence level. Section 12 lists them. None is measured.
- Backup products and provider features named in research are Unverified claims. See the [backup and snapshot systems research](../01-research/backup-snapshot-systems.md). Section 12 lists the claims this document adds.
- Invariants relied on: INV-002, INV-007, INV-014, INV-015, INV-017, INV-020, INV-024, INV-027, INV-028, INV-033, INV-034. They are defined in `docs/03-governance/invariants.yaml`.

## 2. Independence of the Backup_Subsystem (Requirement 12.1)

The Backup_Subsystem is one of five separate subsystems ([subsystem separation](../02-architecture/subsystem-separation.md)). It sits in layer 9 and is implemented by the `backup-engine` module. This section states what independence means in terms that a reviewer can check.

| Aspect | Rule |
|---|---|
| Purpose | Recover the library after a failure that synchronization and replication cannot undo: deletion, corruption that has already spread, ransomware, credential theft, loss of every live copy. |
| Data model | Its own records: Recovery_Point, manifest, catalog snapshot, retention class, backup repository state. It does not use Replica records as its history. A Replica is a live copy and a Recovery_Point is a past state. |
| Interaction | Only through the cross-subsystem contracts: X5 (backup eligibility and Consistent_Cut request, Governance to Backup) and X6 (Recovery_Point lifecycle events, Backup to Governance). No module calls the internals of Synchronization, Replication, or Integrity and Repair, and none calls Backup internals. |
| Source of data | Reads source objects only from verified Replicas ([replication document, section 6.2](../06-storage/replication-integrity-health.md#62-verified-source-rule)). A corrupted or unverified Replica is never a source (INV-018). |
| Deletion | Never driven by a Tombstone, a sync operation or a Replica removal. A deletion elsewhere has no effect on a Recovery_Point (INV-015). Section 3 states the retention that follows. |
| Retention | Owned by the Backup_Subsystem and independent of sync and replication operations (INV-020). Section 7. |
| Credentials | Separate from every sync and replication credential. Section 4. |
| Writer | One writer lineage per Backup_Repository (Requirement 11.14). A second node that tries to run against the same repository is rejected or queued. A restore onto a node is an authority transition ([failover.md, section 11.4](../06-storage/failover.md#114-restore-onto-a-node-is-an-authority-transition)). |
| Failure | A failure of the Hub, a sync service or a replication component must not stop the repository from serving a restore. A failure of the repository must not stop sync or replication, and is reported as a protection gap. |
| Truth about protection | Backup state is reported from the Recovery_Point evidence only (section 8). A sync or replication success is never evidence of a backup. |

What each subsystem protects against, in short (the full comparison is in the [subsystem separation document](../02-architecture/subsystem-separation.md)):

| Failure | Device_Synchronization | Storage_Replication | Backup_Subsystem |
|---|---|---|---|
| Disk or node loss | No | Yes, while a verified Replica remains | Yes |
| Accidental or malicious deletion | No, it propagates it | No, it propagates it | Yes, within retention |
| Corruption that replicated before detection | No | No | Yes, from an earlier VALIDATED point |
| Ransomware on live systems | No | No | Yes, only where section 4 holds |
| Theft of Hub credentials | No | No | Yes, only where section 4 holds |
| Loss of the site | No | Only with an off-site Replica | Only with an off-site copy |

## 3. Deletion retention (Requirement 12.2)

When a deletion happens in a synchronized or replicated location, the deleted content stays in backup history for the retention period of the asset's Protection_Tier.

1. **Clock.** The retention period of a deleted asset starts at the commit time of its Tombstone. The tier value is row 9 of the tier table (30, 180 or 365 days).
2. **Pinned point.** The last Recovery_Point that contains the asset and is COMMITTED or later, taken before the Tombstone time, is pinned until Tombstone time plus the retention period. Thinning (section 7) and pruning skip a pinned point. If the point is INVALID or abandoned, the pin moves to the latest earlier point that contains the asset and is COMMITTED or later.
3. **No propagation.** The Tombstone is not delivered to the Backup_Repository. The next run records that the asset is absent from the catalog at the new revision. The older points still hold its objects (INV-015, INV-007).
4. **Restore from backup.** A deleted asset is recoverable from the pinned point through the restore architecture until the retention period ends. After that, it is recoverable only if another retained point still holds it.
5. **Limit.** An asset that is created and deleted between two runs is in no Recovery_Point. The window is the RPO of the tier (row 15). The Interim_Backup and the Device copy rules narrow it. This is stated to the user in the protection view and is not hidden.
6. **Purge.** A user purge command does not shorten backup retention on its own. Backup copies become unrecoverable by crypto-erasure, or stay until each containing point expires, as the [deletion lifecycle document](../05-synchronization/deletion-lifecycle-and-purge.md) defines. Early expiry of a Recovery_Point is a separate governed state change under the rules of section 7.4.
7. **Tombstone expiry** does not shorten any backup retention (INV-020).

## 4. Credential isolation and the not-ransomware-resilient label (Requirements 12.3, 12.4)

### 4.1 Three credential classes

| Class | Held by | Can do | Cannot do |
|---|---|---|---|
| Backup writer | The backup-engine run, on the node that holds the writer lineage. | Create new repository objects. Write a manifest, a catalog snapshot and a Recovery_Point record. Read back what it wrote, to verify. | Delete, overwrite or truncate an existing object. Change retention. Prune. Write under another lineage. |
| Backup reader | The restore path and the validation procedure. | Read repository objects and manifests. | Write, delete, change retention. |
| Backup administrator | The user, through a separate administrative action. Never stored on the Hub, on a Device or on a sync or replication component. | Change retention, prune, expire a Recovery_Point early, rotate the other two classes. | Anything without a step-up authentication by the user and an audit entry. |

Rules:

1. **No shared secret.** The three classes use different credentials. The Hub, a sync service and a replication component hold none of the administrator credential. They hold the writer credential only on the node that runs backup, and never on a Device.
2. **Retention cannot be shortened by a live-system credential.** A retention change requires the administrator credential (Requirement 12.3). A request from any other principal is denied and audited.
3. **Shortening is delayed.** A change that shortens retention, or that expires a point early, takes effect only after a cooling period (A-B01) and can be cancelled during it. Lengthening takes effect at once. The delay gives time to notice a mistaken or malicious request.
4. **Deletion ability is a repository property.** Where the Backup_Repository can enforce it (a separate host with its own accounts, or a provider feature that is verified), the repository refuses deletion by the writer credential. Where it cannot, section 4.2 labels it.
5. **One maintenance owner.** Prune and compaction run under the administrator action and one at a time per repository. They never run as a side effect of a backup run.
6. **Vault content** enters a repository in encrypted form only, and key custody follows the Vault rules, not the backup credential classes (INV-033). Key management is defined in the security documents.
7. **Cloud off-site copies** use a separate provider account where the tier row 2 asks for it, and client-side encryption before data leaves the site (tier row 10).

### 4.2 The label

Every Backup_Repository carries exactly one resilience label in the storage health model ([replication and health document, section 10](../06-storage/replication-integrity-health.md#10-storage-health-model-requirement-1013)):

| Label | Condition |
|---|---|
| **Ransomware-resilient (verified)** | All of: (a) the writer credential cannot delete or overwrite an existing object, shown by a probe that attempts it and is refused, (b) the administrator credential is not present on any live system, shown by the credential inventory, (c) retention is enforced by the repository or by a separate host, so that no Hub credential can shorten it, shown by a probe that attempts a retention change and is refused, (d) the probe results are younger than the probe age limit (A-B02). |
| **Not ransomware-resilient** | Any condition above is not met, not probed, or its probe result is older than the limit. The label states which condition fails. |

Rules:

- The default label is **not ransomware-resilient**. A repository earns the other label only by passing the probes. A claim without evidence does not count, which follows the counting rule for unverified claims in the [tier table section](../06-storage/storage-architecture.md#73-the-counting-rule).
- A Backup_Repository on a passive target without verified versioning or access control (an SMB or NFS share, a plain external disk) cannot meet condition (a) or (c) by itself. It is labelled not ransomware-resilient unless an Ecosystem component on a separate host enforces them (UC-S03).
- A repository that shares administrative credentials with the Hub or a replication component is labelled not ransomware-resilient ([storage architecture, section 2](../06-storage/storage-architecture.md#2-storage_node-roles), rule 2).
- An unversioned mirror, and an Interim_Backup that does not meet this section, is never described as ransomware-resistant (Requirement 12.24).
- The label is shown with every backup claim for that repository. A tier row that needs credential isolation (tier row 2) does not count a copy in a repository labelled not ransomware-resilient toward its target. Whether it counts toward its minimum follows the recorded-exception rule of tier row 18.
- Immutability from a provider feature is an Unverified claim (UC-S01, UC-301). Credential isolation is the barrier that this design relies on.

## 5. Consistent_Cut (Requirements 12.5, 12.10)

A Consistent_Cut is a catalog snapshot and a media manifest that refer to the same catalog revision, with every referenced object present in the Backup_Repository ([glossary](../02-architecture/glossary.md)). The Backup_Subsystem builds every Recovery_Point as one.

### 5.1 Construction

| Step | Action |
|---|---|
| 1. Request | Governance sends `BackupEligible` and a Consistent_Cut request for a scope (X5). The run starts in the first state of the Recovery_Point lifecycle, under the start guard of domain-lifecycle.md section 5.5. |
| 2. Pin | The catalog authority provides a snapshot of the Catalog at one catalog revision number R, through the consistent-revision mechanism of [catalog replication, section 3](../06-storage/catalog-replication.md#3-consistent-revision-replication-requirement-282). Copying a live database file is excluded ([section 3.3](../06-storage/catalog-replication.md#33-why-copying-a-live-database-file-is-excluded)). |
| 3. Enumerate | The manifest lists every Stored_Object that the Catalog at R references for the scope, with content identity, size, checksum, the Media_Revision that references it and the Replica references recorded at R. |
| 4. Bound | Objects committed after R are not in the manifest and not in the snapshot. They belong to the next run. A deletion committed after R does not change this run. |
| 5. Gather | Each object is read from a verified Replica. An object that already exists in the repository by content identity is not copied again, and is referenced. The copy checks the checksum while reading. |
| 6. Protect | Vault objects enter only in encrypted form. A Vault object that cannot be included in encrypted form stops the run for that scope and is reported (INV-033). |
| 7. Write | Objects, then the catalog snapshot, are written with the writer credential. The manifest is held back until the Recovery_Point reaches VERIFIED. |
| 8. Verify | Every manifest object is re-read from the repository and matched with its recorded checksum. The cut check of section 5.2 runs. |
| 9. Commit | The manifest is written durably as the final atomic step. |

### 5.2 The cut check

The cut check passes only when all of these hold:

1. The catalog snapshot and the manifest record the same catalog revision number R.
2. Every Stored_Object that the snapshot references through a Media_Revision or a Replica record is listed in the manifest, and every manifest object is referenced by the snapshot.
3. Every manifest object is present in the repository.
4. Every manifest object's re-read checksum equals its recorded checksum.

A run that fails any check does not reach VERIFIED (section 8) and never replaces an earlier verified point (INV-028).

### 5.3 Gaps found while building the cut

A catalog entry whose source Replica cannot be read or verified when the run gathers it is an orphan of the second direction (section 6). The run does not invent bytes, does not read a corrupted copy, and does not delete the entry.

- If the object exists in an earlier retained Recovery_Point, it is referenced by content identity after its checksum is verified.
- Otherwise the asset is recorded on an **exclusion list** in the run report, with the reason. The asset is not reported as backed up by this run (INV-002). The referential check of the validation procedure counts an entry on the exclusion list as accounted for.
- Whether the exclusion list may be part of a Consistent_Cut or must stop the run is an open point (section 13, item 1). Until decided, this design stops the cut for that asset and not the whole run, and shows the gap in the protection view.

### 5.4 What a Consistent_Cut does not claim

A Consistent_Cut proves that the snapshot and the manifest agree and that the objects were present and matched on re-read. It does not prove that the point is restorable end to end. Only the validation procedure does (section 8).

## 6. Orphan detection (Requirement 12.6)

Orphans are a mismatch between the Catalog and the bytes. The detection and repair process is defined in the [catalog replication document, section 5](../06-storage/catalog-replication.md#5-orphan-handling-requirements-284-and-285) (Requirements 28.4 and 28.5). This section states how the Backup_Subsystem takes part and adds the backup-side checks. It does not define a second process.

| Direction | Condition | Outcome | Backup role |
|---|---|---|---|
| Media without a Catalog entry | A Stored_Object exists on a node or target and no Catalog entry references its content identity. | **Quarantine.** The bytes stay where they are. Never deleted automatically. Resolved only by a Governance_Kernel command (adopt, link, keep) ([section 5.3](../06-storage/catalog-replication.md#53-media-without-a-catalog-entry-quarantine-requirement-284)). | A quarantined object is not a manifest object and is not backed up as an asset. It is listed in the run report as quarantined. An object that is already in a Recovery_Point is not removed from it. |
| Catalog entry without media | A Catalog entry references a Stored_Object for which no verified Replica exists. | The entry is marked missing and repair starts from a verified source ([section 5.4](../06-storage/catalog-replication.md#54-catalog-entry-without-media-mark-missing-and-repair-requirement-285)). | A Recovery_Point object is a candidate verified source for this repair ([replication document, section 6.4](../06-storage/replication-integrity-health.md#64-repair-from-backup)). The object is used only from a point that is COMMITTED or later and only after its checksum is verified again. |

Continuous detection has three triggers on the backup side, in addition to the triggers of the catalog replication document:

1. **At each run.** The enumeration of step 3 in section 5.1 and the read of step 5 are compared. A reference with no readable verified Replica is an orphan of the second direction (section 5.3).
2. **At VERIFIED.** The cut check compares the snapshot and the manifest in both directions. A manifest object that no snapshot entry references is reported as a manifest orphan. It blocks VERIFIED, and nothing is deleted from the repository.
3. **At validation.** The catalog-consistency checks of the validation procedure report entries without objects and objects without entries in the isolated restore.

Rules:

- Nothing in this process deletes media, a Catalog entry or a repository object. Removal is only through a purge command or a retention rule under the gates (section 7).
- A scan never treats an unreachable node as empty. It reports the node as not scanned.
- Scan cadence is the one of the catalog replication document (A-C04). The backup side adds no separate schedule.

## 7. Tier retention and versioning (Requirement 12.7)

### 7.1 Values

Retention and versioning are tier attributes (tier table row 9). The values are quoted here for the reader and remain defined there (A-109, assumption, no measurement yet).

| Tier | Retention of deleted content and prior versions | Version thinning schedule for the Recovery_Point chain |
|---|---|---|
| Standard | 30 days | Daily points kept for 7 days, then weekly for 4 weeks. |
| Important | 180 days | Daily for 14 days, weekly for 12 weeks, monthly for 12 months. |
| Critical | 365 days | Daily for 30 days, weekly for 26 weeks, monthly for 24 months. |

An asset follows the tier of the asset, so one Recovery_Point holds assets of several tiers. A point is kept as long as any asset in it needs it under its own tier (section 7.3).

### 7.2 What a version is

- **A Recovery_Point** is one version of the whole scope at revision R.
- **A Media_Revision** is immutable. Every revision of an asset that a retained point references is recoverable from that point.
- **Object storage** is content-addressed and shared between points. Keeping many points does not copy an unchanged object again, so version history costs mostly the changed objects and the catalog snapshots. The cost is a Capacity_Model input (A-B03).

### 7.3 Pruning rules

A Recovery_Point is a pruning candidate only when all of these hold:

1. It is not the latest VALIDATED point of its chain. The latest VALIDATED point is never replaced or pruned, and a newer INVALID or abandoned point does not change that (Requirements 12.14, 12.15, INV-028).
2. It is not pinned by a deletion (section 3, rule 2).
3. Every asset in it is past the retention of that asset's tier, or the point is thinned out by the schedule of section 7.1 and another retained point holds the same asset versions that the schedule promises.
4. It is not held by an open restore, an open validation or an emergency restore (section 9).
5. The prune is a separate administrative action with the administrator credential, and is audited (section 4.1).

A repository object is removed only when no retained Recovery_Point references it. Removal is a repository maintenance step, never part of a backup run.

### 7.4 Changing retention and early expiry

| Change | Rule |
|---|---|
| Lengthen retention | Administrative action. Takes effect at once. |
| Shorten retention, or expire a point early | Administrative action with the administrator credential, a user step-up, a stated reason, and a cooling period before effect (A-B01). The change can be cancelled during the period. It is a Recovery_Point state change under its Commit_Gate. It never removes the latest VALIDATED point and never removes a point below the tier's minimum retention (the minimum is the tier's row 9 value, which is not reduced by an exception). |
| Tier change | Follows [tier changes](../06-storage/storage-architecture.md#63-tier-changes-and-privacy_class). A lower tier shortens the retention that applies from then on, subject to the rules above. It does not remove a copy that the new tier still counts. |

### 7.5 Incomplete and failed points

Points that are INVALID or abandoned are kept for diagnosis for a short period (A-B04) and are then eligible for pruning. They never count toward any protection claim, retention pin or compliance state.

## 8. The six-state Recovery_Point lifecycle: evidence and reporting (Requirements 12.8, 12.9, 12.10, 12.11, 12.14, 12.15, 12.17)

The states, transitions and guards are defined in [domain-lifecycle.md, section 5.5](../02-architecture/domain-lifecycle.md#55-recovery_point). The run that produces the point has no separate state (section 5.4 of that document). This section does not repeat them. It states, for each state, what evidence must exist before the Backup_Subsystem records the state, what the evidence record contains, and what wording the product may use.

**Rule E0.** The Backup_Subsystem does not record a state before its evidence exists (Requirement 12.8). The record of the state and the evidence are written together, under the Recovery_Point state-change Commit_Gate, and an audit entry follows. A state record without its evidence is rejected by the gate.

| State | Evidence that must exist before the state is recorded | Evidence record | What the product may say | What the product must not say |
|---|---|---|---|---|
| RUNNING | A run identifier, a granted X5 request, a writer lineage that accepts this writer, isolated backup credentials. | Run identifier, scope, pinned catalog revision R, start time, repository identity and resilience label. | "Backup in progress." | That any asset is backed up. |
| TRANSFERRED | Every object in the manifest scope and the catalog snapshot are written to the repository (Requirement 12.9). | Counts and sizes written, write results, time. | "Data written, not yet verified." | That any asset is backed up. A TRANSFERRED point counts as a backup of no asset. |
| VERIFIED | Every manifest object re-read from the repository and matched with its recorded checksum, and the cut check of section 5.2 passed (Requirement 12.10). | Re-read results per object (or a digest over them plus exceptions), cut check result, time. | "Written and checked, manifest pending." | That the point is committed or recoverable. |
| COMMITTED | The manifest is durably written as the final atomic step, and the audit write succeeded (Requirement 12.11). | Manifest reference, manifest checksum, commit time. | "Backed up, not yet validated." Assets in the manifest may be reported as backed up (INV-002). | "Recoverable", "validated", "proven". |
| VALIDATED | The validation procedure of the tier succeeded before its deadline. | Validation report: result of each of the three checks, sample size and strata, deadline, time, verify-read reuse references. | "Validated recovery source." Only this state supports the phrase (Requirement 12.17, INV-024, INV-034). | Nothing beyond the validation scope. A sample is not a proof for every object. |
| INVALID | Validation failed, or the deadline passed, or the manifest write failed (Requirements 12.14). | Failure reason, failed check, time, alert reference. | "Failed. The previous validated point remains the recovery source." | That the point is a recovery source of any kind. |

Reporting rules:

1. **Backed up** is reported for an asset only from a COMMITTED or VALIDATED point that lists it (INV-002), and in the wording of the table.
2. **Recoverable** and **validated** are reported only for a VALIDATED point. Only VALIDATED points are advertised as validated recovery sources (Requirement 12.17).
3. **The validated recovery source** shown to the user is the latest VALIDATED point. A newer COMMITTED point is shown next to it as "newer, not yet validated" with its age.
4. **Failure.** A point that is damaged, incomplete or INVALID never replaces the previous verified point (Requirement 12.15, INV-028). A validation that fails or misses its deadline leaves the point COMMITTED or makes it INVALID as the lifecycle guards say, raises an alert and keeps the latest VALIDATED point unreplaced and unpruned (Requirement 12.14). The alert is not cleared until a later point is VALIDATED or the user records a decision.
5. **Evidence age.** The validation report records which verify-read results were reused from earlier VALIDATED points, by content identity. A reused result older than the tier's maximum verification age (tier row 11) is not accepted.
6. **No skipping and no reversal.** The lifecycle has no transition that skips an evidence step or leaves a terminal state. The Backup_Subsystem does not create a second record to reset a point.
7. **Abandoned points.** A point whose run has ended before COMMITTED is treated as abandoned, as domain-lifecycle.md section 5.5 states, and is never counted. See section 13, item 2.

The validation procedure (the three checks, the sampling plan, the deadlines and the drill cadence) is specified in the validation policy document. The tier values are tier table rows 11 and 13.

## 9. Emergency restore from a COMMITTED Recovery_Point (Requirement 12.16)

When the latest VALIDATED point is missing or too old to meet the need (for example, the only validated point predates the loss of recent work, or validation has not run), the user may restore best-effort from a point that is COMMITTED and not yet VALIDATED.

### 9.1 Eligibility

All of these must hold:

1. The point is COMMITTED. A RUNNING, TRANSFERRED or VERIFIED point is not eligible. An INVALID point is not eligible by default. A user may override this only through an explicit, separately audited command, because its failure reason was a failed validation, and the result is labelled as such.
2. Its objects and its catalog snapshot reached VERIFIED. The evidence record of section 8 shows it, and the restore re-reads and re-checks the checksum of each object it restores.
3. The requester is authorized and the restore command passes the restore Commit_Gate.

### 9.2 Rules

| # | Rule |
|---|---|
| 1 | **Labelled.** The restore is shown, logged and reported as **unvalidated emergency restore** from the start of the command to its final report. |
| 2 | **No promotion.** The restore does not change the state of the point. It is not VALIDATED because a restore succeeded. A restore of a sample is not the validation procedure (INV-034). |
| 3 | **No replacement.** The latest VALIDATED point stays unreplaced and unpruned. Neither the restore nor its result makes the COMMITTED point the trusted recovery source. |
| 4 | **Hold.** The point is held against pruning while the restore is open. |
| 5 | **Audited.** The restore is recorded in the audit log with the point identity, its state at the time, the scope, the requester, the time, the result and the label. |
| 6 | **Standard restore steps.** The restore uses the restore architecture of Requirement 12.19: source and target validation, free-space check, restore to a temporary location, checksum validation, catalog reconciliation, commit and audit. It never overwrites live data without a Governance_Kernel command and a prior snapshot of the live data (Requirement 12.20). |
| 7 | **Honest result.** The report lists restored objects, objects whose checksum did not match, objects not found, and states that the point was not validated. A failure of one object does not hide the others. |
| 8 | **Choice shown.** The user sees the latest VALIDATED point and the COMMITTED point side by side, with the age and state of each. The default offer is the VALIDATED point. |
| 9 | **Vault.** Vault content restores only in encrypted form and only with the Vault rules for key custody (INV-033). |

Scenario required: emergency restore from a COMMITTED but not VALIDATED Recovery_Point, in the Scenario_Catalog.

## 10. Negative tests for the Recovery_Point lifecycle (Requirement 12.27)

The three negative tests below are part of the verification set of the lifecycle. Each is a scenario for the Scenario_Catalog. This document does not assign identifiers.

| # | Test | Setup | Action | Expected result |
|---|---|---|---|---|
| NT-1 | **Deleted object listed in the manifest fails at VERIFIED.** | A run has reached TRANSFERRED. One object that the manifest lists is then deleted from the Backup_Repository (or was never written). | The run attempts to enter VERIFIED. | The re-read of step 8 in section 5.1 cannot find the object. The guard of the transition to VERIFIED is false, and the point stays TRANSFERRED. It never reaches COMMITTED. No asset is reported backed up because of it. An alert is raised. The latest VALIDATED point is untouched (INV-002, INV-017, INV-028). |
| NT-2 | **Catalog snapshot with a missing Replica reference fails at VALIDATED.** | A point is COMMITTED. Its catalog snapshot holds a Replica reference for which the manifest has no object (or the object is absent from the isolated restore). | The validation procedure runs the referential check of the catalog snapshot against the manifest. | The check fails. The point does not enter VALIDATED. It stays COMMITTED or becomes INVALID as the lifecycle guards say. An alert is raised. The latest earlier VALIDATED point is unreplaced and unpruned (INV-024, INV-028). |
| NT-3 | **A failed run leaves the previous VALIDATED point untouched.** | A VALIDATED point V exists. A new run fails (for example, the repository fills, the process ends, a write fails, or the manifest write fails). | The run ends. The retention and pruning jobs run afterwards. | V keeps its state and is readable. V is not pruned, thinned, re-labelled or replaced, and no pin on V is released. The failed run's point is INVALID or abandoned and counts toward nothing. The protection view still names V as the validated recovery source (INV-028, Requirement 12.15). |

Checks common to the three tests:

- The repository contents of V are byte-identical before and after (a checksum over V's manifest and objects).
- The audit log shows the failure and the alert and no state change on V.
- The reporting of section 8 shows no asset as backed up from the failed point.

A test passes only if its expected result holds. A run that fails for another reason does not satisfy the test.

## 11. Failure handling summary

| Situation | Behavior |
|---|---|
| Repository unreachable at run start | The run does not start. A protection gap is reported with the age of the latest COMMITTED and VALIDATED points. |
| Repository full | The run cannot reach TRANSFERRED. The point is abandoned. Nothing is pruned to make room except through the administrative action of section 7. |
| Source object unreadable or corrupted | Section 5.3. The asset is on the exclusion list and a repair starts from a verified source. |
| Writer lineage conflict | The second run is rejected or queued (Requirement 11.14). |
| Hub compromise | The Hub credentials cannot delete or shorten retention (section 4). The repository label shows whether that was verified. |
| Validation deadline missed | The lifecycle guards apply. An alert is raised and the latest VALIDATED point is kept (section 8, rule 4). |
| Clock error on the repository host | Retention and cooling periods use the repository's own time and a monotonic check. A large skew raises an alert and blocks pruning. |

## 12. Assumptions and unverified claims

### 12.1 Assumptions

| Identifier | Statement | Confidence | Reason |
|---|---|---|---|
| A-B01 | The cooling period before a retention shortening or an early expiry takes effect is 7 days. | Low | A short period limits damage from a stolen administrator action and a long one delays legitimate cleanup. No measurement exists. |
| A-B02 | The age limit for the credential-isolation probe results behind the resilient label is 30 days. | Low | The probes are cheap, and the label must not outlive a configuration change by long. |
| A-B03 | Content-addressed sharing keeps the storage cost of version history to the changed objects and the catalog snapshots. | Medium | It follows from the object model. The cost per Library_Scenario is a Capacity_Model input. |
| A-B04 | INVALID and abandoned points are kept for 14 days for diagnosis. | Low | Enough time to inspect a failure. No measurement exists. |

The retention values in section 7.1 are tier table assumption A-109 and carry its confidence. They are not repeated as new assumptions.

### 12.2 Unverified claims to register

The index holds UC-S01, UC-S03 and UC-301 and UC-302 from earlier documents. This document adds these claims. Each is Unverified and proposed for registration in the [unverified-claims index](../10-validation/unverified-claims-index.md).

| Provisional ID | Statement | Confidence | Where used |
|---|---|---|---|
| UC-B01 | A Backup_Repository on a separate host can enforce append-only writer behavior and refuse deletion by the writer credential, with probes that detect a failure of that enforcement. | Low | Section 4.2 |
| UC-B02 | Provider-side retention or object-lock features can be configured so that the writer credential cannot shorten retention, on the cloud providers the Ecosystem supports. | Low | Section 4.2 |
| UC-B03 | A catalog snapshot at one revision can be taken without stopping writes and can be joined with a manifest built from the same revision at the scale of the Library_Scenarios. | Low | Section 5.1 |

## 13. Open items

| # | Item | Owner | Reason |
|---|---|---|---|
| 1 | Whether a Consistent_Cut may carry an exclusion list of assets whose source is missing, or must stop the whole run. | Reviewer, with the validation policy task | Section 5.3. The glossary definition of Consistent_Cut says every referenced object is present. This document stops the cut for the affected asset only and flags the gap, which is stricter than carrying an unaccounted reference and looser than stopping every run. |
| 2 | Retirement of abandoned points. The lifecycle has no transition to INVALID from the states before VERIFIED, so the record of an abandoned point stays in its last state. | Reviewer, tracked in domain-lifecycle.md section 6 | Section 8, rule 7. |
| 3 | Validation policy, sampling plan and restore-drill policy values. | Validation policy task | Requirement 12.13 and 12.18. |
| 4 | Restore architecture, Interim_Backup and 3-2-1-1-0 policy. | Restore and policy task | Requirement 12.19 to 12.24. |
| 5 | Repository engine choice (own format or an existing tool). | ADR, backup range | The research gives no recommendation (UC-301). |
| 6 | Key management for encrypted backup and Vault key recovery. | Security documents | Requirement 15.6 to 15.8. |

## 14. Requirement coverage

| Requirement | Where addressed |
|---|---|
| 12.1 Independence | Section 2 |
| 12.2 Deletion retention | Section 3 |
| 12.3 Credential isolation | Section 4.1 |
| 12.4 Not ransomware-resilient label | Section 4.2 |
| 12.5 Consistent_Cut | Section 5 |
| 12.6 Orphan detection and repair | Section 6 |
| 12.7 Tier retention and versioning | Section 7 |
| 12.8 One state, no state before evidence | Section 8, rule E0 |
| 12.9 TRANSFERRED | Section 8 |
| 12.10 VERIFIED | Sections 5.2 and 8 |
| 12.11 COMMITTED | Section 8 |
| 12.14 Failed or late validation | Section 8, rule 4 |
| 12.15 Damaged point never replaces a verified point | Sections 8 and 10 (NT-3) |
| 12.16 Emergency restore | Section 9 |
| 12.17 Only VALIDATED advertised | Section 8, rules 2 and 3 |
| 12.27 Negative tests | Section 10 |
