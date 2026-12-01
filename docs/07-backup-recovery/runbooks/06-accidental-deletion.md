# Runbook 6: Accidental Deletion

| Field | Value |
|---|---|
| Title | Runbook 6: Accidental Deletion |
| Status | Draft |
| Version | 0.1.1 |
| Last updated | 2026-11-30 |
| Linked requirements | [R12](../../../.kiro/specs/personal-media-ecosystem/requirements.md) (12.25; supports 12.2, 12.19, 12.20), Appendix E scenario 6 |

Shared blocks CB-1 to CB-5 and the rules for RPO, RTO and rollback are in the [overview](./00-overview.md).

## 1. Trigger

The user reports that one or more assets, an album or a library area are missing, or the system reports a deletion that the user did not intend. Two cases exist (replication document, section 9, scenario 7):

- **(a) Deleted through the system.** The asset is Trashed, or a Tombstone was committed and Replicas were removed.
- **(b) Bytes disappeared outside the system.** A Replica is missing without a committed Tombstone. This is a loss, not a deletion, and is handled by runbook 12 and the repair queue. This runbook handles it only when no Replica survives.

Not this scenario: a mass change that looks like an attack (runbook 5), or a Catalog that is damaged (runbook 7).

## 2. Prerequisites

1. The identity of the affected assets, or the album and time range, and the time of the deletion as best the user knows.
2. The Policy value for the trash retention period (an Assumption of the deletion lifecycle, to be recorded in the assumptions log).
3. The latest VALIDATED Recovery_Points, and their retention for the tier of the asset (tier row 9: 30, 180 or 365 days).
4. If the assets are in the Vault: the unlock path or the Recovery_Code (key management, section 7.1).

## 3. Ordered steps

1. **Stop further damage.** Run CB-1 for the affected scope only. Hold the Recovery_Points that contain the assets. Do not run a purge, and do not let a Tombstone-driven Replica removal continue for the scope. Pause the deleting rule or Device if the cause is a rule or a sync from a Device.
2. **Find the state of the asset.** Read the Catalog and the audit log: the lifecycle step reached (Trashed, Tombstone committed, Replicas removed), the actor and the time ([deletion lifecycle, section 1](../../05-synchronization/deletion-lifecycle-and-purge.md)).
3. **If the asset is in trash.** Restore it from trash. This creates no Tombstone and needs no reconciliation (deletion lifecycle, section 1, point 5). Go to step 8.
4. **If a Tombstone is committed and Replicas remain.** Restoring a tombstoned asset is a new decision by the Kernel, not an undo, because the Tombstone propagated. Recover the asset from a verified Replica that still holds the bytes, by a restore command that records the reversal, or from a Recovery_Point (step 5).
5. **If Replicas were removed.** Choose the source by CB-2, and the narrowest scope that covers the loss: File, Asset or Album. The Recovery_Point is not touched by the deletion (INV-015, INV-020). Pick the point that holds the newest revision of the asset before the deletion and inside the retention of its tier.
6. **Restore by CB-3.** Restore to a **separate location**. The restored revision comes back as a separate item for the user to compare. A live asset is not overwritten without a replacement command and a safety snapshot (no-overwrite rule). Assets that are still live are compared by content identity and are not restored again.
7. **Reconcile the Catalog.** The `RestoreReconcile` interaction links restored objects to Catalog entries or creates them under the Governance_Kernel. A Catalog entry created by a restore is a new commit under the current epoch. Objects without an entry are quarantined and never deleted. If Devices still hold the deletion Tombstone, they reconcile before they upload (INV-030). The restored asset must not be deleted again by an old Tombstone, so the restore records its identity against the Tombstone.
8. **Set the protection back.** The restored asset returns at its Protection_Tier. Verified Replica count rises by the repair queue. Report the compliance state until it meets its target or minimum.
9. **Run CB-4.**

## 4. Validation steps

| # | Check | Pass condition |
|---|---|---|
| 1 | Restored content | Every restored object matches its recorded checksum and size. The user opens a sample and confirms it is the intended revision. |
| 2 | Catalog | Each restored asset has one Catalog entry, its relationships and its tier. No duplicate, no orphan. |
| 3 | Tombstone | A restored asset is not deleted again by a Tombstone from a Device that was offline. |
| 4 | Replicas | The verified count reaches the tier minimum, then the target. |
| 5 | Retention | The Recovery_Points that were used are still retained. |
| 6 | Report | The report lists the assets restored, the revision and the source and its label. |

## 5. Expected RPO and RTO (Assumptions)

| Case | Standard RPO / RTO | Important RPO / RTO | Critical RPO / RTO | Label |
|---|---|---|---|---|
| In trash | 0 / minutes | 0 / minutes | 0 / minutes | Depends on the trash retention Policy value |
| Tombstone committed, a verified Replica still holds the bytes | 0 / 24 hours | 0 / 8 hours | 0 / 4 hours | A-D06 |
| Replicas removed, restore from a Recovery_Point | Work after the newest point before deletion is lost. Target 24 hours. RTO 24 hours (small scope) | 4 hours. RTO 8 hours | 1 hour. RTO 4 hours | A-D02, A-D06 |
| Deleted longer ago than the tier retention (30, 180, 365 days) | No recovery from backup | Same | Same | Tier row 9 |

A large Library scope restore uses the tier RTO of rows 15 and 16 (A-116) instead of the small-scope value.

**RPO basis (RM-F5, task 21.8).** The RPO in the restore row is the tier target. It applies only where a Backup_Subsystem cadence meets it. In topologies A to C and DT-4 variants 4a and 4b the Interim_Backup must keep versions and gives 24 hours for every tier, so the Important 4 hours and Critical 1 hour are not reachable (A-DT01). The Critical 1 hour is not shown reachable for Medium, Large and Very Large (F-CG1, gap open). The measurement basis of the Backup RPO is Proposed, pending Reviewer decision ([overview, section 5.2](./00-overview.md#52-rules-for-the-values)).

Topology effect: the independent backup is the only protection against deletion, because Replicas propagate deletion. Topologies A to C have no independent copy in the baseline and rely on the trash and the Interim_Backup, which must meet the no-deletion-propagation condition. Topologies D to F have the independent repository.

## 6. Rollback

- **A restore that replaced live data** is reversed from its safety snapshot.
- **A restore to a separate location** is rolled back by discarding that location. Nothing live changes.
- **A reversal of a Tombstone** is a new committed decision. To undo the restore, delete the asset again through the normal deletion lifecycle.
- **A purged asset cannot be rolled back.** A governed purge removes recoverability by design and is outside this runbook.

## 7. Related documents and residual risk

- [Deletion lifecycle and purge](../../05-synchronization/deletion-lifecycle-and-purge.md), [backup architecture, deletion retention](../backup-architecture.md), [restore architecture](../restore-and-protection-policy.md).
- **Residual risk.** A deletion that is noticed after the retention of the tier cannot be restored from backup. Work created and deleted between two Recovery_Points is not in any point.
