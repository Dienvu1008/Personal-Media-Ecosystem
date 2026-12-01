# Restore Architecture, Interim_Backup and 3-2-1-1-0 Policy

| Field | Value |
|---|---|
| Title | Restore Architecture, Interim_Backup and 3-2-1-1-0 Policy |
| Status | Draft |
| Version | 0.1.0 |
| Last updated | 2026-11-30 |
| Linked requirements | [R12](../../.kiro/specs/personal-media-ecosystem/requirements.md) (12.19, 12.20, 12.21, 12.22, 12.23, 12.24) |

This document defines how a restore works (scopes, seven steps, the no-overwrite rule), what an Interim_Backup is, how each Protection_Tier sets the five elements of the 3-2-1-1-0 model, and how the compliance state of an asset is derived. It builds on the [storage architecture](../06-storage/storage-architecture.md), the [backup architecture](./backup-architecture.md) and the [validation policy](./validation-policy.md).

## 1. Scope and reading rules

- **The tier table is the single source of tier values.** The values of sections 5 and 6 are quoted from rows 1 to 8 and 18 of the [tier table](../06-storage/storage-architecture.md#62-the-tier-table). This document adds the justification, the residual risk and the evaluation rules. It defines no second set of values. If a value differs, the tier table governs and this document is corrected. The tier table is approved by the Reviewer (DD-01, AM-09; see the [reviewer decisions](../10-validation/reviewer-decisions.md)).
- **Every numeric value is an Assumption.** The tier-table assumptions (A-104 to A-108) apply to the 3-2-1-1-0 elements. Values introduced here have identifiers `A-Rnn` and a confidence level (section 9). None is measured. All are revisited when the Capacity_Model and benchmark results exist (Requirement 12.18, 12.21). Illustrative figures in review material are non-binding examples and are not used as authority (Requirement 12.21).
- **Unverified claims do not count.** Counting uses Verified failure-domain claims and Verified capabilities only, unless a recorded exception exists ([storage architecture, section 7.3](../06-storage/storage-architecture.md#73-the-counting-rule)).
- The Recovery_Point states are defined once in [domain-lifecycle.md, section 5.5](../02-architecture/domain-lifecycle.md#55-recovery_point). The emergency restore from a COMMITTED point is defined in [backup-architecture.md, section 9](./backup-architecture.md#9-emergency-restore-from-a-committed-recovery_point-requirement-1216). Both use the restore architecture below and are not repeated.
- Invariants relied on: INV-002, INV-024, INV-028, INV-033, INV-034. They are defined in `docs/03-governance/invariants.yaml`.

## 2. Restore scopes (Requirement 12.19)

A restore has exactly one scope. The scope fixes what is read from the source, what the target is, and which Governance_Kernel gate applies.

| Scope | What is restored | Typical cause | Notes |
|---|---|---|---|
| File | One Stored_Object, or one file of an asset (for example a sidecar). | Accidental deletion or corruption of one file. | Restored by content identity. |
| Asset | One asset with all Media_Revisions, variants and relationships that its Recovery_Point holds. | Deleted or damaged asset. | Catalog records of the asset come from the catalog snapshot of the same Recovery_Point. |
| Album | An album, its membership records and the assets that the album references. | Deleted album or mass deletion in an album. | Assets that are still live are not restored again. They are compared by content identity. |
| Library | All assets and metadata of one library. | Loss of the library on all Replicas. | Needs a catalog restore first or together. |
| Catalog | The Catalog at the revision R of the Recovery_Point. | Catalog corruption or loss. | Restores the database only. Media is not touched. Follows the catalog authority rules of the [catalog replication document](../06-storage/catalog-replication.md). |
| Node | The content and role of one Storage_Node. | Hardware loss, node rebuild. | Rebuilds Replicas from verified sources first and from backup where no Replica exists. The new node records its failure-domain declaration. |
| Ecosystem | All libraries, the Catalog and the configuration needed to run (Policy, node identities, tier assignments). | Loss of the site or of every node. | The largest scope. Used by the disaster recovery runbooks. |
| Vault | Vault content in encrypted form, together with its key-recovery path. | Loss of Vault content or of the device that holds its keys. | Restores only in encrypted form. Decryption follows the Vault rules for key custody (INV-033). Not reported as recoverable when decryption material cannot be recovered. |

Rules:

1. A larger scope is a sequence of smaller ones. It runs the seven steps once for the whole restore and keeps a per-object result.
2. Vault content in any scope (for example an album that contains Vault assets) follows the Vault rules for those assets only. The other assets restore normally.
3. The source is a Recovery_Point (VALIDATED, or COMMITTED as an emergency restore), an Interim_Backup (section 4), or, for a node or repair case, a verified Replica. The report states which.

## 3. The seven steps and the no-overwrite rule (Requirements 12.19, 12.20)

### 3.1 The seven steps

Every restore, of every scope, runs these steps in this order. A step that fails stops the restore and leaves live data unchanged. A failure never skips to a later step.

| # | Step | What it does | Fails when |
|---|---|---|---|
| 1 | **Source and target validation** | The source is read with the reader credential ([backup-architecture.md, section 4.1](./backup-architecture.md#41-three-credential-classes)). The Recovery_Point state, its manifest and its catalog snapshot are checked. The requester is authorized. The target is identified and, if it holds live data, the restore is marked a replacement (section 3.2). The label of the source (VALIDATED or unvalidated emergency) is set. | The source is not eligible, the manifest is unreadable, the target is not writable by the restore component, or authorization fails. |
| 2 | **Free-space check** | The needed space is computed from the manifest: temporary area, the target and the safety snapshot of step 3.2. Space for all three is required before any copy starts. | Any area lacks space, including a margin of A-R01. |
| 3 | **Restore to a temporary location** | Objects are copied to a staging area on the target storage that is separate from live data. No live path is written. For a replacement, the safety snapshot of section 3.2 is taken before step 6. | A read fails, a decryption fails, or the staging area becomes unavailable. |
| 4 | **Checksum validation** | Every restored object is compared to its recorded checksum and size. Vault objects are checked in encrypted form. | One mismatch, unreadable or missing object. The object is excluded from commit and listed in the report. A failure never lowers the standard for the others. |
| 5 | **Catalog reconciliation** | Restored objects and restored catalog records are reconciled with the live Catalog by the `RestoreReconcile` interaction through the Governance_Kernel. Media without a Catalog entry is quarantined and never deleted. A Catalog entry without media is marked missing and repair starts from a verified source (Property 20). | The reconciliation finds a conflict that the rules cannot decide, or the Catalog revision is newer than the restore can reconcile. The conflict goes to a user decision. |
| 6 | **Commit** | The Governance_Kernel restore command moves the staged and validated objects into place and commits the Catalog changes. For a replacement, the commit happens only if the safety snapshot exists and is verified. | The Commit_Gate fails, the snapshot is missing, or the authority state of the target changed since step 1. |
| 7 | **Audit** | The restore is recorded in the audit log: source and its state and label, scope, requester, target, safety snapshot identity, per-object result and times. A failed audit write blocks reporting success (fail-closed). | The audit entry cannot be written. |

The step order matches the production restore path that validation check 2 uses. That check runs steps 1 to 4 against a temporary location and stops before step 5 ([validation policy, section 3.2](./validation-policy.md)).

### 3.2 The no-overwrite rule (Requirement 12.20)

> **A restore never overwrites live data unless a Governance_Kernel command authorizes it and a snapshot of the live data exists before the overwrite.**

1. **What counts as overwrite.** Any write that would replace, remove or hide an object, a Catalog record or a configuration entry that is live (reachable through the live Catalog or the live node). Writing into an empty target or into a separate location is not an overwrite.
2. **Default is no overwrite.** A restore writes to a new location, or adds objects that do not exist live. A restore of an existing live asset creates the restored revision as a separate item for the user to compare, unless the user issues the replacement command.
3. **Replacement needs two things before step 6.**
   - **A Governance_Kernel command.** The command is decided, executed, verified, committed and audited like any other cross-aggregate change. It names the scope, the source, the target and the objects to replace. It passes the restore Commit_Gate.
   - **A prior snapshot of the live data** for the exact set that the replacement would change (the **safety snapshot**). It is created at step 3, verified by checksum, and held until the user releases it or the retention period of A-R02 ends. It is a snapshot of the live state of the affected objects and the Catalog records, not a Recovery_Point, and it does not count toward any 3-2-1-1-0 element.
4. **A restore onto a live system is an authority transition.** When the target node is live and serving, the restore follows the authority transition rules of the failover design (`docs/06-storage/failover.md`, planned, Requirement 11): the node's Authority_Epoch and fencing apply, and no silent overwrite is possible (design scenario for restore onto a live system).
5. **Rollback.** Until the safety snapshot is released, the replacement can be reversed from it. The rollback is itself a restore and follows this rule, so it takes its own safety snapshot.
6. **Dry run.** A restore may run steps 1 to 5 as a dry run. The result shows what would be replaced. It writes nothing live.
7. **Negative cases.**

| # | Setup | Expected result |
|---|---|---|
| RN-1 | A restore targets a live path without a replacement command. | The restore writes to a separate location. Live data is unchanged. |
| RN-2 | A replacement command exists but the safety snapshot cannot be created (no space or a read error). | The restore stops at step 3. Live data is unchanged. |
| RN-3 | The snapshot exists but fails checksum verification. | The commit is refused. |
| RN-4 | A restore from a COMMITTED, not VALIDATED point replaces live data. | It follows the same rule and is also labelled unvalidated ([backup-architecture.md, section 9](./backup-architecture.md#9-emergency-restore-from-a-committed-recovery_point-requirement-1216)). |
| RN-5 | The audit write fails after commit. | Success is not reported. The restore is marked incomplete and the failure is surfaced. |

These cases are to be added to the Scenario_Catalog in `docs/10-validation`. This document assigns no scenario identifiers.

## 4. The Interim_Backup (Requirement 12.24)

### 4.1 Definition

An **Interim_Backup** is an independently recoverable copy of valuable media and of the metadata needed to use it, that does not propagate deletions, and that meets the applicable minimum policy of the tier. It exists so that valuable media on a Hub is not held without an independent protection path before the full Backup_Subsystem exists (Roadmap Phase 02, Requirement 19.6, 19.7). It is replaced, not extended, by the Backup_Subsystem in Roadmap Phase 03.

An Interim_Backup is a **qualifying** Interim_Backup only if all conditions below hold. A copy that meets none or some of them is not an Interim_Backup for protection purposes.

| # | Condition | What it means | Evidence |
|---|---|---|---|
| 1 | **Independently recoverable** | The content can be restored without the Hub, the live Catalog or any replication component being available. It holds, with the objects, a manifest with content identity, checksum and size of each object, and a metadata export with the catalog data needed to relate the objects to assets (identity, revisions, relationships, tier). | A restore from the Interim_Backup alone to an empty location, with checksum match. |
| 2 | **No deletion propagation** | A deletion or a Tombstone on the Hub or on a Replica does not remove or change the Interim_Backup copy. Deleted content stays for at least the retention of the tier (tier row 9: 30 days for Standard). | The writer does not send Tombstones and holds no delete right on retained content (condition 3). A test deletes an asset on the Hub and the object still restores. |
| 3 | **Versioned or append-only history** | Overwrites and deletions on the source create new history in the copy and never replace earlier history. A plain mirror that copies the current state does not satisfy this. | The copy keeps a version history for the retention period, or is written append-only. |
| 4 | **Credential separation** | The credential that the Hub and replication components hold has no right to delete or shorten retention on the Interim_Backup. | Section 7.2 of the storage architecture, evidence for the administrative-credential dimension. |
| 5 | **Verified** | Every object was read back and matched its checksum after writing, and a periodic verification meets the tier's scrub cadence (tier row 12). | A verification record per object with a date. |
| 6 | **Meets the minimum policy** | It meets the elements of the Standard minimum that apply to it: it counts as the independent copy of tier row 3, is at least on a different disk and host from the live Replicas (tier row 2, Standard minimum), and follows the encryption rule of tier row 10 where it is removable or off-site. | The compliance evaluation of section 7. |

### 4.2 What an Interim_Backup is not

- **An unversioned mirror is not a backup and is not an Interim_Backup.** A synchronized or mirrored copy of the live state propagates deletions and corruption. It is never described as a full backup or as ransomware-resistant (Requirement 12.24, [backup architecture, section 4.2](./backup-architecture.md)). It may be kept as a Replica, and it is counted as one only if it meets the Replica rules.
- **An Interim_Backup is not a full backup.** It has no Consistent_Cut, no six-state lifecycle, no VALIDATED state and no restore validation in the sense of the [validation policy](./validation-policy.md). It is never reported as "recoverable" in the validated sense, only as "interim copy, restore tested on date X" or "not restore tested".
- **An Interim_Backup is not ransomware-resistant by name.** It is described as ransomware-resistant only if it meets the repository conditions of backup architecture section 4.2 (credential isolation and versioning or immutability, each Verified). A copy on an external disk or share without verified versioning carries the label **not ransomware-resilient** (UC-S03).
- **An Interim_Backup is not an Ingest_Receipt or a Protection_Receipt.** The Protection_Receipt counts it as the backup copy of row 3 only when it meets section 4.1.

### 4.3 Effects on tiers and the Interim_Backup lifecycle

| Tier | Effect while only an Interim_Backup exists |
|---|---|
| Standard | A qualifying Interim_Backup meets the backup requirement (tier row 3). An asset can meet the Standard minimum. Target needs the other elements of section 5. |
| Important | Row 3 also needs a VALIDATED Recovery_Point chain. An Interim_Backup does not meet it. The asset is below minimum on row 3 until Roadmap Phase 03. Row 18 does not allow an exception for row 3 at this tier. See open item 1. |
| Critical | As Important. Row 3 may not be excepted. |

Lifecycle: the Interim_Backup is retired for a scope only after the Backup_Subsystem has a VALIDATED Recovery_Point that holds every asset in that scope, and the retention history of the Interim_Backup is covered by retained points or kept until its own retention ends. It is not deleted before then.

## 5. The 3-2-1-1-0 model per tier (Requirements 12.21, 12.22)

### 5.1 The model and the way elements are counted

The full model is: at least **3** copies, on **2** media types, **1** copy off-site, **1** copy immutable or offline, and **0** unresolved errors after verification. This document uses it as the reference. Each tier sets a target and a minimum for each element, and may set a minimum below the full model.

Counting rules, used for every element:

1. **Copies** are all verified copies of the asset's content, including the live Replicas (the primary counts) and backup copies (Recovery_Point chain or qualifying Interim_Backup). A copy with an unresolved verification error does not count (Requirement 10.8). The safety snapshot does not count (section 3.2). An unversioned mirror is a copy only if it is a verified Replica.
2. **Media types** are distinct classes of storage medium holding counted copies: internal disk, external disk, network share on a NAS, object store, or other offline medium. Two classes count as different only if the disk dimension of the failure-domain declaration is also Verified as distinct (A-R03).
3. **Off-site copy** is a counted copy whose site claim differs from the site of the primary and is Verified (probe-tested site claim, [storage architecture, section 7.2](../06-storage/storage-architecture.md#72-declared-versus-verified-claims)), or is counted by a recorded exception (section 6.2). A cloud provider's location is one site unless verified otherwise.
4. **Immutable or offline copy** is a counted copy that is either on a Storage_Target or Storage_Node whose immutability capability is Verified, or an offline copy: a medium that is disconnected from every host that holds a delete credential, with the connect and disconnect events recorded by a Storage_Node (A-R04). An operator statement alone leaves the claim Declared, and a Declared claim does not count.
5. **Verification of errors** counts unresolved errors: a checksum mismatch, a missing or unreadable object, or a failed repair, on any counted copy of the asset, found by scrub, validation or restore. The number is 0 when the latest check shows no unresolved error. An error is resolved when the bad copy is repaired from a verified source or removed from the count and the copy count is restored by a new verified copy. An element with no check result within twice the scrub cadence of tier row 12 cannot meet its target, and meets its minimum only if the result is no older than that (A-R05).
6. **Spread and credential isolation** are tested under tier row 2, not under these elements. A copy in a repository labelled not ransomware-resilient counts toward the copy element only if row 2 allows it, as described in [backup architecture, section 4.2](./backup-architecture.md).

### 5.2 Target and minimum per element

The values below are the values of tier-table rows 4 to 8. Format: target / minimum.

| Element | Full model | Standard | Important | Critical | Tier-table row and assumption |
|---|---|---|---|---|---|
| Copies | 3 | 3 / 2 | 4 / 3 | 5 / 4 | Row 4, A-104 |
| Media types | 2 | 2 / 1 | 2 / 2 | 2 / 2 | Row 5, A-105 |
| Off-site copy | 1 | 1 / 0 | 1 / 1 | 2 / 1 | Row 6, A-106 |
| Immutable or offline copy | 1 | 1 / 0 | 1 / 0 | 1 / 1 | Row 7, A-107 |
| Verification of errors (unresolved errors) | 0 | 0 / 0 | 0 / 0 | 0 / 0 | Row 8, A-108 |

How each value comes about, using the Replica counts of row 1 (2 / 1, 3 / 2, 3 / 3) and one backup copy (row 3):

- Copies target Standard = 2 Replicas + 1 backup = 3, minimum = 1 Replica + 1 backup = 2.
- Copies target Important = 3 + 1 = 4, minimum = 2 + 1 = 3.
- Copies target Critical = 3 Replicas + 1 backup + 1 additional off-site or immutable copy = 5, minimum = 3 + 1 = 4.

### 5.3 Justification per element and tier (Requirement 12.21)

Each value is justified by the inputs the requirement names. None is derived from a measurement yet. Where the Capacity_Model has no figure, the cost input is stated qualitatively and the value is an Assumption.

| Element | Tier | Value (t / m) | Justification | Inputs and what is missing |
|---|---|---|---|---|
| Copies | Standard | 3 / 2 | Target equals the full model. Minimum is one live copy plus one independent backup, the smallest set in which a single failure never removes the last copy and a deletion does not remove the backup. | Risk tolerance: single-site home use. Cost: one extra full copy. Capacity_Model: storage per extra copy missing (A-104). |
| Copies | Important | 4 / 3 | One more Replica than Standard, because the recovery objectives (RPO 4 h, RTO 48 h) require a repair source to remain after one node loss. Minimum equals the full model. | Recovery objectives: tier rows 15 and 16. Cost: second Replica of the whole tier content. |
| Copies | Critical | 5 / 4 | Three Replicas and the backup, plus a second protected copy at another location, because loss is not acceptable and RTO is 24 h. Minimum has three Replicas and a backup so that one node loss during an outage leaves two verified Replicas. | Failure-domain design: copies spread over at least 2 sites (row 2). Cost: highest. |
| Media types | Standard | 2 / 1 | Target gives independence from a medium-specific fault. Minimum 1 accepts that a home setup may keep the Replica and the backup on the same medium class. | Cost: none for 1, an extra disk or cloud for 2. Home hardware is limited (A-105, Low). |
| Media types | Important | 2 / 2 | Important assets must not be exposed to one medium-type fault, such as a firmware error that affects all disks of one class. | Failure-domain design: disk dimension verified. |
| Media types | Critical | 2 / 2 | As Important. A third medium type is not required because the media classes available to a home user are few. | Risk tolerance and limited number of media classes. |
| Off-site copy | Standard | 1 / 0 | Target is the full model. Minimum 0 lets a single-site MVP_A setup meet the minimum, because a second site is not affordable for every user. | Cost: second site or cloud. Failure-domain design: site claims often stay Declared (storage architecture, section 7.2, rule 3). |
| Off-site copy | Important | 1 / 1 | An asset of this tier cannot survive a site loss without a copy elsewhere. | Recovery objectives: RTO 48 h assumes a surviving copy. |
| Off-site copy | Critical | 2 / 1 | Two off-site copies remove a single off-site point of failure. Minimum 1 is the full model. | Cost: second provider account or site. |
| Immutable or offline copy | Standard | 1 / 0 | Target is the full model. Minimum 0 because verified immutability and offline-rotation evidence are not available in the MVP (UC-007, UC-S01, UC-S03). | Risk tolerance: credential isolation is the barrier. |
| Immutable or offline copy | Important | 1 / 0 | Minimum 0 because provider and file-system immutability capabilities are Unverified, so the minimum cannot depend on them yet. | See section 5.4. |
| Immutable or offline copy | Critical | 1 / 1 | Critical assets cannot rely on credential isolation alone against credential theft or ransomware. | Failure-domain design: needs a Verified immutability capability or an offline copy with recorded events. |
| Verification of errors | All | 0 / 0 | A known-corrupt copy is not protection (Requirement 10.8). A non-zero value can never be a target or a minimum. | Scrub and validation cadence (rows 11 and 12). Revisit with the Capacity_Model for scrub cost, never to relax the value. |

### 5.4 Minimums below the full model: reason and residual risk (Requirement 12.22)

Where a tier minimum is below the full 3-2-1-1-0 model, the reason and the residual risk are recorded here. The tier table's own list ([section 6.2](../06-storage/storage-architecture.md#62-the-tier-table)) is the same set, restated per element.

| Tier | Element and minimum | Full model | Reason | Residual risk |
|---|---|---|---|---|
| Standard | Copies, minimum 2 | 3 | A single-site, single-hub setup in MVP_A. An independent local backup is the realistic minimum. | Loss of one copy leaves one copy. A fault during that period loses the asset. |
| Standard | Media types, minimum 1 | 2 | A Replica and a backup may sit on the same medium class in a home setup. | A fault common to the medium class affects both. |
| Standard | Off-site copy, minimum 0 | 1 | A second site or a cloud account is not available to every user. | Fire, theft or flood at the one site loses every copy. |
| Standard | Immutable or offline copy, minimum 0 | 1 | Verified immutability and offline evidence are not available (section 5.3). | Ransomware or a stolen credential can reach the local backup when it is not isolated. |
| Important | Immutable or offline copy, minimum 0 | 1 | Provider and file-system immutability are Unverified (storage architecture, section 3.3), so a minimum cannot depend on them. | A credential theft that deletes the backup history is not blocked by an immutable copy. Credential isolation (tier row 2) is the only barrier. |
| Critical | Off-site copy, minimum 1 against target 2 | 1 | The minimum equals the full model. The second off-site copy needs a second provider account or site. | A single off-site location is a single point of failure for the off-site element. |

All other minimums (Important copies 3, media types 2, off-site 1, Critical copies 4, media types 2, immutable 1, and zero errors) meet or exceed the full model, and need no reason here.

## 6. Exceptions that touch the elements

Exceptions use the mechanism of [storage architecture, section 7.4](../06-storage/storage-architecture.md#74-recorded-exceptions) and the limits of tier row 18. This section only states how they interact with the elements.

### 6.1 Where an exception can apply

| Tier | Elements for which an exception can count a Declared claim | Elements that cannot be excepted |
|---|---|---|
| Standard | Any element. Expires within 90 days or at review. | None |
| Important | Copies, media types, off-site and immutable (rows 4 to 7), and spread (row 2). Expires within 60 days. | Verification of errors (row 8), backup requirement (row 3), Replica count below 2 (row 1). |
| Critical | Off-site and immutable (row 6 and 7) and spread (row 2). Expires within 30 days. | Copies, media types, verification of errors, backup requirement, Replica count. |

### 6.2 Rules

1. An exception makes a Declared claim count. It does not make the claim Verified.
2. An asset that counts an element by exception is reported as **counted by exception**, with the residual risk. It is **never reported as meets target through an exception alone** (Requirement 12.23). It can meet minimum.
3. At expiry the claim is not counted, and the compliance re-evaluation of section 7 runs.

## 7. Compliance state per asset (Requirement 12.23)

### 7.1 The three states

| State | Meaning |
|---|---|
| **Meets target** | Every element of the tier meets its target, every attribute of the tier table that has a target meets it, and every counted claim is Verified or covered by no exception. |
| **Meets minimum** | Every element meets its minimum and at least one element does not meet its target, or at least one element or attribute is counted by exception. |
| **Below minimum** | At least one element or attribute is below its minimum. |

The Ecosystem **never reports an asset as fully protected unless it meets target**. Meets minimum is reported as "protected at a lower level" with the elements that are short. Below minimum is reported as an unmet protection requirement with the shortfall. An Interim_Backup is never described as full protection.

### 7.2 Derivation

For each asset, the Governance_Kernel evaluates these items for the asset's tier, and the compliance state is the **lowest** result of all of them.

| Item | Source | Evaluated against |
|---|---|---|
| Verified Replica count | Tier row 1 | Target and minimum |
| Failure-domain spread | Tier row 2 | Verified claims only |
| Backup requirement | Tier row 3 | A qualifying Interim_Backup (Standard) or VALIDATED chain within the validation deadline |
| Copies, media types, off-site, immutable or offline | Tier rows 4 to 7 | Counting rules of section 5.1 |
| Unresolved errors | Tier row 8 | Zero, with the freshness rule of section 5.1, rule 5 |
| Validation and scrub currency | Tier rows 11 and 12 | The maximum verification age and the scrub cadence |
| Encryption at rest | Tier row 10 | Required scopes |

Rules:

1. The state is derived, never stored as an input. It is recomputed after tier assignment or change, after a replica or backup event, after a check result, after an exception is issued or expires, and when a Verified claim expires. The trigger is the compliance re-evaluation of [storage architecture, section 6.3](../06-storage/storage-architecture.md#63-tier-changes-and-privacy_class).
2. An item with no data (a check that never ran, a claim without a record) is Unverified and counts as not met. It cannot produce meets target.
3. The report states, for each asset, the state, the **limiting element** (the item that set the state), each claim that was counted, each that was not counted, and each exception in use (storage architecture, section 7.3, consequence 5).
4. The Protection_Receipt states that the tier minimum is met for an asset revision. It counts only Verified Replicas and a backup copy that satisfies row 3. It does not state meets target.
5. Privacy_Class does not change the state. A Vault asset must also satisfy the Vault rules, which are evaluated separately.

### 7.3 Examples

| Asset | Situation | State | Limiting element |
|---|---|---|---|
| Standard | 2 Replicas on two hosts (Verified), a qualifying Interim_Backup on an external disk (Verified disk), site and off-site claims Declared, no immutable copy, no errors. | Meets minimum | Off-site and immutable copies below target (minimum is 0). |
| Standard | As above plus an off-site copy with a Verified site claim and an offline disk with recorded events. | Meets target | None |
| Standard | An unversioned mirror on a NAS is the only second copy. | Below minimum | Copies and backup requirement. The mirror is not an Interim_Backup. |
| Important | Three Verified Replicas, a VALIDATED chain, a Verified off-site copy, no immutable copy, host claims Verified, site claim Declared and counted by exception. | Meets minimum | Immutable copy below target, spread counted by exception. |
| Important | The Phase 02 situation: Interim_Backup only, no Recovery_Point chain. | Below minimum | Backup requirement (row 3). |
| Critical | 3 Replicas, one scrub found an unrepaired checksum mismatch. | Below minimum | Verification of errors (row 8). |

## 8. Failure handling summary

| Situation | Behavior |
|---|---|
| A restore step fails | The restore stops. Live data is unchanged. The report lists the failed step and the per-object result. |
| The safety snapshot cannot be taken | No replacement. The restore may continue as a restore to a separate location if the user chooses. |
| The source Recovery_Point is not VALIDATED | The restore is labelled unvalidated emergency restore and follows backup architecture section 9. |
| The Interim_Backup fails condition 2, 3 or 4 of section 4.1 | It stops counting as the backup copy. The affected assets move to below minimum and the user is shown why. |
| A Verified claim expires | The claim reverts to Declared. The compliance re-evaluation runs and the state may fall. |
| A check does not run within its cadence | The affected element cannot meet its target (section 5.1, rule 5). |

## 9. Assumptions and unverified claims

### 9.1 Assumptions

None of these is measured.

| ID | Statement | Confidence | Basis and revisit condition |
|---|---|---|---|
| A-R01 | The free-space check requires the needed space plus a margin of 10 percent. | Low | Chosen to avoid a full volume during staging. Revisit with benchmark results. |
| A-R02 | A safety snapshot is kept until the user releases it, and for at most 30 days after the restore commit. | Low | Chosen to match the Standard backup retention (tier row 9). Revisit with storage cost data. |
| A-R03 | Two media classes count as different only if their disk claims are Verified as distinct. | Medium | Follows the counting rule for unverified claims. |
| A-R04 | An offline copy needs connect and disconnect events recorded by a Storage_Node to count. | Low | An operator statement is a Declared claim. Revisit when the offline procedure exists. |
| A-R05 | An element has no valid result if the last check is older than twice the scrub cadence of tier row 12. | Low | Chosen as a tolerance for a missed run. Revisit with the Capacity_Model. |

The 3-2-1-1-0 values themselves are A-104 to A-108 in the [assumption register](../06-storage/storage-architecture.md#65-assumption-register-for-tier-values). The identifiers above are proposals for registration in the [assumptions log](../10-validation/assumptions-log.md).

### 9.2 Unverified claims to register

Each claim is Unverified and proposed for registration in the [unverified-claims index](../10-validation/unverified-claims-index.md). UC-007, UC-S01 and UC-S03 are held by the storage architecture and the backup architecture and are used here.

| Provisional ID | Statement | Confidence | Where used |
|---|---|---|---|
| UC-R01 | A Storage_Node can reliably record the connect and disconnect events of a removable medium on all target platforms. | Low | Section 5.1, rule 4 |
| UC-R02 | A restore snapshot of the affected live objects and Catalog records can be taken at the scale of the Library_Scenarios without stopping the live Catalog. | Low | Section 3.2 |

## 10. Open items

| # | Item | Owner | Reason |
|---|---|---|---|
| 1 | Important and Critical assets cannot meet row 3 before Roadmap Phase 03, because only a VALIDATED chain satisfies it and row 18 does not allow an exception. They are below minimum during Phase 02. Reviewer to confirm that this is intended or to allow a qualifying Interim_Backup at these tiers. | Reviewer, with DD-01 | Section 4.3. |
| 2 | Tier values A-104 to A-108 and A-R01 to A-R05. | Capacity_Model and benchmark tasks | Section 9. |
| 3 | Authority transition rules for a restore onto a live node. | `docs/06-storage/failover.md`, planned | Section 3.2, rule 4. |
| 4 | Restore scenarios RN-1 to RN-5 in the Scenario_Catalog. | Scenario_Catalog task | Section 3.2. |
| 5 | The disaster recovery runbooks use these restore scopes and steps. | Runbook task, Requirement 12.25 | They are written in this directory. |
