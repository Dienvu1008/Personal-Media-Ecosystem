# Runbook 1: Primary Disk Failure

| Field | Value |
|---|---|
| Title | Runbook 1: Primary Disk Failure |
| Status | Draft |
| Version | 0.1.2 |
| Last updated | 2026-11-30 |
| Linked requirements | [R12](../../../.kiro/specs/personal-media-ecosystem/requirements.md) (12.25), Appendix E scenario 1 |

Shared blocks CB-1 to CB-5 and the rules for RPO, RTO and rollback are in the [overview](./00-overview.md).

## 1. Trigger

Start this runbook when one of these is reported for the disk or volume that holds the primary Replica store, the Catalog database or the Hub staging area:

- A volume or device error from the node, a failed S0 or S1 check, or a read failure on a Replica ([replication document, section 9, scenario 1](../../06-storage/replication-integrity-health.md)).
- A Disk_Redundancy degrade report (a redundant volume has lost one disk).
- Node health Degraded or Critical on the capacity or Replica dimension, with a disk cause.

Not this scenario: the whole host is down (runbook 2), a disk of a secondary node (runbook 3), a disk of the backup repository (runbook 4), a disk of a NAS (runbook 13), or bytes that are wrong but readable (runbook 12).

## 2. Prerequisites

1. Administrator access to the Hub or the node's local interface.
2. A replacement disk of at least the capacity of the failed one, or free capacity on another node.
3. The inventory of what the disk held: Replica records, the Catalog location, staging and Read_Models. It comes from the Replica records and the failure-domain declaration, not from the failed disk.
4. The identity and state of the latest VALIDATED Recovery_Point, and the Recovery_Code if the repository is encrypted (key management, section 7.1).
5. Topology known (A to F) and whether a Catalog standby exists (topologies B to F).

## 3. Ordered steps

1. **Run CB-1.** Freeze destructive operations. Hold the latest VALIDATED Recovery_Point.
2. **Classify the failure.**
   - *Redundant volume, one disk down.* Disk_Redundancy is not a backup and not a second Replica. The node is Degraded. No re-placement starts, because the Replicas are still readable. Replace the disk and let the volume rebuild. Then run the rebuild-triggered S1 and go to step 9. If a second disk fails during the rebuild, treat the volume as lost.
   - *Volume lost or no redundancy.* Continue with step 3.
3. **Record the loss.** The Replica records on the lost volume are retired. The affected assets drop below their tier minimum where no other verified Replica exists. The alert and Time_At_Risk clock start (replication document, section 8). Identify the assets that now have **no verified copy**.
4. **Restore service for the Catalog if it was on the lost volume.**
   - Topologies B to F with a standby: promote the standby by the manual promotion command. The previous authority is unreachable, so an attestation (powered off, isolated or fenced) is required (failover document, section 5.3). The epoch increases. Reconcile the commit tail (catalog replication document, section 4).
   - Topology A, or no standby: restore the **Catalog scope** from the latest VALIDATED Recovery_Point by CB-3, to the replacement disk. The revision of the point is the new promotion baseline.
5. **Re-place media from verified Replicas.** The priority repair queue creates new Replicas on surviving nodes from verified sources, Critical tier first (replication document, section 8.4). Do not delete any Replica to make room.
6. **Restore objects with no verified Replica.** For each such object, choose the source by CB-2 and restore by CB-3 with scope Asset or Library, into a new location. If no source exists, report the object as lost and keep any salvaged bytes quarantined (replication document, section 6.5).
7. **Install the replacement disk.** Create the volume. Record the new volume identity in the failure-domain declaration. Disk and host claims are Declared until a probe verifies them, and only Verified claims count (storage architecture, section 7).
8. **Move Replicas back if the plan requires it.** Placement decides, not the operator. Re-placement onto the new volume uses the normal placement decision and the verify-then-converge flow.
9. **Run CB-4.**

## 4. Validation steps

| # | Check | Pass condition |
|---|---|---|
| 1 | Verified Replica count per asset | Every asset is at or above its tier minimum. Assets below target are listed with the repair progress. |
| 2 | Assets with no verified copy | Zero, or each remaining asset is listed in the report as lost with the reason. |
| 3 | Rebuilt volume scrub | The event-triggered S1 completes with no unresolved error. |
| 4 | Catalog integrity | The Catalog passes its integrity and referential checks. Its revision and epoch are recorded. |
| 5 | Orphan scan | No unreviewed orphan from this recovery. Quarantined media and missing entries are listed. |
| 6 | Authority | Exactly one holder per Authority_Domain, at the new epoch. |
| 7 | New Recovery_Point | A run after the recovery reaches COMMITTED. It is not reported as validated until the validation procedure passes. |

## 5. Expected RPO and RTO (Assumptions)

All values are Assumptions of low confidence. Identifiers refer to the [overview](./00-overview.md), section 6.1.

| Case | Standard RPO / RTO | Important RPO / RTO | Critical RPO / RTO | Label |
|---|---|---|---|---|
| A verified Replica and, for the Catalog, a standby survive (topologies B to F) | Media 0. Catalog at most 5 minutes (A-C01). Service 1 hour (low), 8 hours (base), 24 hours (high), the same for every tier | Same as Standard | Same as Standard | A-D01, A-DT02, A-C01 |
| Redundancy rebuilt to the tier target (objective, unchanged. Not met in the 3-node reference without a ready spare: see the note below) | Within 7 days | Within 48 hours | Within 24 hours | A-D03 (RM-F2) |
| No verified copy of an object, restore from a Recovery_Point (topologies D to F, where a Backup_Subsystem cadence meets the tier) | Target 24 hours / 7 days | Target 4 hours / 48 hours | Target 1 hour / 24 hours | A-D02, A-115, A-116 |
| No verified copy of an object, restore from an Interim_Backup (topology A always, and topologies B and C) | 24 hours / 7 days | 24 hours / 48 hours. The 4 hour target is not reachable | 24 hours / 24 hours. The 1 hour target is not reachable | A-DT01, A-D02 (RM-F5) |
| Redundant volume, one disk down | 0 / the time to replace and rebuild the disk | Same | Same | Not a data-loss case |

**Model results (task 21.8).** *Redundancy (RM-F2).* The A-D03 targets are objectives and are not changed. With the replacement lead time of A-CM22 (4 hours with a spare, 72 hours base, 336 hours high), the 3-node reference meets the Standard target only in the base case, and misses the Important and Critical targets in both cases. They are met with a ready spare or four nodes ([overview, A-D03](./00-overview.md#61-assumptions), [matrix section 7](../../10-validation/rpo-rto-matrix.md#7-redundancy-rto-after-the-loss-of-a-node-or-disk-rm-f2)). The gap is open. *RPO basis (RM-F5).* The tier RPO in the restore rows is a target. The real RPO is the age of the cut of the point used, the Interim_Backup gives 24 hours, and the Critical 1 hour is not shown reachable for Medium, Large and Very Large with a Backup_Subsystem (F-CG1, gap open). The measurement basis is Proposed, pending Reviewer decision ([overview, section 5.2](./00-overview.md#52-rules-for-the-values)).

Topology effect: topology A has no second Replica and no standby, so every case is a restore from an Interim_Backup or a Recovery_Point and the data loss is the age of the point used. Topologies B and C differ in the number of surviving Replicas and so in how many assets lose their last verified copy. Topologies D and E add the independent backup and a second site. Topology F adds a cloud copy that may serve as a source if its claims are Verified.

## 6. Rollback

- **Re-placement and restore are additive.** To stop, pause the repair queue. Nothing is removed. Replicas already created stay and are verified.
- **A restore that replaced live data** is reversed from its safety snapshot (overview, section 5.3).
- **The standby promotion is not rewound.** To return authority to the original node after its disk is replaced, run a new promotion after the node rejoins through quarantine and reconciliation.
- **A lost object cannot be rolled back.** The safe stopping point is the report that lists it, with its salvage bytes kept.

## 7. Related documents and residual risk

- [Replication, integrity and health](../../06-storage/replication-integrity-health.md), [failover](../../06-storage/failover.md), [catalog replication](../../06-storage/catalog-replication.md), [restore architecture](../restore-and-protection-policy.md).
- **Residual risk.** In topology A an asset younger than the newest Recovery_Point has no copy. A second disk failure during redundancy rebuild or repair removes the last verified Replica of assets that were repaired only once.
