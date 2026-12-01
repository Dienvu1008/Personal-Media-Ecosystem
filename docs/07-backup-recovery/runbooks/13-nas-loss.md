# Runbook 13: NAS Loss

| Field | Value |
|---|---|
| Title | Runbook 13: NAS Loss |
| Status | Draft |
| Version | 0.1.1 |
| Last updated | 2026-11-30 |
| Linked requirements | [R12](../../../.kiro/specs/personal-media-ecosystem/requirements.md) (12.25), Appendix E scenario 13 |

Shared blocks CB-1 to CB-5 and the rules for RPO, RTO and rollback are in the [overview](./00-overview.md).

## 1. Trigger

A NAS used by the Ecosystem is destroyed, stolen, failed beyond repair or permanently unreachable. A NAS has **no inherent authority** and holds authority only through Policy (failover document, section 3). This runbook first finds out which roles the NAS had, because each role has a different loss.

Not this scenario: a host-level node without NAS role (runbook 3), the whole site (runbook 8), a single disk in a redundant NAS volume that still works (runbook 1, redundancy case).

## 2. Prerequisites

1. The Policy and the failure-domain declarations that name the NAS and its roles: Replica node, Storage_Node with its own software, passive share Target behind a Gateway, Backup_Repository, or Interim_Backup destination.
2. The Gateway or node that fronted the NAS, if it was a passive target (topology F or share-based secondary).
3. Replacement hardware or capacity elsewhere (time excluded, A-D10).
4. The Recovery_Code if the NAS held encrypted data, and the repository administrator credential if it was a repository.

## 3. Ordered steps

1. **Run CB-1.** Freeze pruning, tier lowering and decommission commands other than those of this runbook.
2. **Determine the roles and the data class on the NAS.** Use this table.

| NAS role | What was lost | Follow |
|---|---|---|
| Replica Storage_Node (own software) | Replicas on it. Possibly the Catalog standby | Steps 3 to 5, and runbook 3 |
| Passive share Target of a Gateway (a secondary through the share) | The Replicas written through the Gateway | Steps 3 to 5, with the Gateway |
| Backup_Repository | Recovery_Points on it | Runbook 4 |
| Interim_Backup destination | The Interim_Backup | Runbook 4 and step 6 |
| Several roles | Each role as above | All paths. Start with the role with the lowest verified count |

3. **Record the effect on protection.** The Replicas on the NAS stop counting after the offline grace, or at once when the NAS is declared lost. Some assets fall below their tier minimum. The NAS was on a different disk and host from the Hub, so the spread claims that relied on it are no longer met. Recompute the compliance state per asset and show the limiting element.
4. **Remove the NAS from the Policy.** Declare the NAS lost. Run `DrainNodeCommand` and `DecommissionNodeCommand` for a node, or remove the Target for a share. The refusal rule is evaluated against Replicas that count as verified now. If the NAS held the only known Replica of an object, the command is refused unless an exception is recorded (node and Device lifecycle, section 3.3). Resolve that object by restore first. Withdraw the credentials CR for the share. Rotate keys that the NAS held (key management, section 6.3).
5. **Re-place.** The repair queue re-creates Replicas on surviving nodes from verified sources, Critical tier first. Objects with no verified Replica are restored from a VALIDATED Recovery_Point by CB-2 and CB-3, scope Node or Asset, to a new location. Do not restore onto a replacement NAS before it is declared and verified.
6. **If the NAS was the only protected copy of a Standard asset.** An unversioned mirror on a NAS is not a backup, and not an Interim_Backup (restore architecture, section 4.2). If an Interim_Backup was on the NAS, the asset falls to below minimum for the backup requirement. Re-create the Interim_Backup to the qualifying conditions on separate storage: no deletion propagation, versioned or append-only, separate credential, verified.
7. **Replacement NAS.** Build it as a **new** node or Target with a new identity, a new failure-domain declaration, and its own credentials. A replacement of the same model is still new hardware (node and Device lifecycle, section 7). Its disk, host and site claims stay Declared until probed. Its credential must not share the administrator credential of the Hub if it will hold a repository.
8. **A NAS that is recovered.** If the old NAS returns, treat its data as salvage. It is a rejoin through quarantine for a node, and a re-verified Target for a share (failover document, section 9, and replication document, section 9, scenario 8). Do not trust it automatically.
9. **Run CB-4.**

## 4. Validation steps

| # | Check | Pass condition |
|---|---|---|
| 1 | Roles | Every role of the NAS is placed elsewhere, or listed as unplaced. |
| 2 | Verified count | Each asset is at or above its tier minimum, or listed with repair progress. |
| 3 | Spread | The tier row 2 spread is recomputed from Verified claims. |
| 4 | Backup requirement | The backup requirement is met by a VALIDATED chain, or by a qualifying Interim_Backup for Standard, or reported as not met. |
| 5 | Credentials | The credentials of the lost NAS are withdrawn. The replacement does not share the administrator credential of the Hub when it holds a repository. |
| 6 | Orphans | Orphan scan clean for the restored scope. |
| 7 | New Recovery_Point | A run reaches COMMITTED, and then VALIDATED. |

## 5. Expected RPO and RTO (Assumptions)

| Case | Standard RPO / RTO | Important RPO / RTO | Critical RPO / RTO | Label |
|---|---|---|---|---|
| NAS was a Replica or share Target and other verified Replicas survive | RPO 0. Redundancy rebuilt within 7 days (objective, unchanged) | RPO 0. Within 48 hours (objective, unchanged) | RPO 0. Within 24 hours (objective, unchanged) | A-D03 (not met in the 3-node reference without a ready spare, RM-F2) |
| NAS held the only copy of an object. Restore from a Recovery_Point (topologies D to F, where a Backup_Subsystem cadence meets the tier) | Target 24 hours / 7 days | Target 4 hours / 48 hours | Target 1 hour / 24 hours | A-D02 |
| NAS held the only copy of an object. Restore from an Interim_Backup (topologies B and C) | 24 hours / 7 days | 24 hours / 48 hours. The 4 hour target is not reachable | 24 hours / 24 hours. The 1 hour target is not reachable | A-DT01, A-D02 (RM-F5) |
| NAS was the Backup_Repository or Interim_Backup | Live RPO and RTO unchanged. New VALIDATED point within 7 days (objective, unchanged) | Within 48 hours | Within 24 hours | A-D04 (RM-F4) |
| NAS was the only copy and no backup exists | **No recovery** of those objects | Same | Same | An unversioned mirror is not a backup |

**Model results (task 21.8).** *Redundancy (RM-F2).* The redundancy RTO is counted from the failure and includes the replacement lead time of A-CM22 (4 hours with a spare, 72 hours base, 336 hours high). That inclusion is Proposed, pending Reviewer decision. In the 3-node reference the Standard target is met in the base case and missed in the high case, and the Important and Critical targets are missed in both cases. A new second copy for DT-4 variant 4b takes the copy time of M7 (Small 62.7 minutes base and 4.5 hours high, Medium 4.4 hours and 18.7 hours) after a replacement is available ([matrix sections 6.13 and 7](../../10-validation/rpo-rto-matrix.md#7-redundancy-rto-after-the-loss-of-a-node-or-disk-rm-f2)). *Backup chain (RM-F4).* A new repository on a local device meets A-D04 in the base case, counted to the first full copy (M14), and the time to a VALIDATED point is longer ([matrix section 6.4](../../10-validation/rpo-rto-matrix.md#64-scenario-4-backup-repository-failure)). *RPO basis (RM-F5).* The tier RPO in the restore rows is a target, the Interim_Backup gives 24 hours, and the Critical 1 hour is not shown reachable for Medium, Large and Very Large (F-CG1, gap open) ([overview, section 5.2](./00-overview.md#52-rules-for-the-values)). No objective is weakened and the gaps are open.

Topology effect: topology A has no NAS role in the baseline. Topology B often uses the NAS as the secondary, so its loss leaves a single Replica. Topology C may hold several Replicas on NAS devices. Topology D often places the independent repository on a NAS, which makes this case runbook 4. Topology E may have a NAS at each site. Topology F is the share-based secondary case through a Gateway: the NAS is a non-fenceable Target and never a sole authoritative destination (failover document, section 7).

## 6. Rollback

- **Re-placement and restore are additive.** Pause the repair queue to stop. Nothing is deleted.
- **A decommission is terminal.** A NAS that returns is enrolled again as new.
- **A restore that replaced live data** is reversed from its safety snapshot.
- **Key rotation and credential withdrawal are not undone.**
- **The safe stopping point** is after step 3: the effect is recorded and nothing was removed.

## 7. Related documents and residual risk

- [Storage architecture, roles and topologies](../../06-storage/storage-architecture.md), [failover](../../06-storage/failover.md), [node and Device lifecycle](../../06-storage/node-device-lifecycle.md), [restore architecture](../restore-and-protection-policy.md).
- **Residual risk.** A NAS that shares administrative credentials with the Hub is labelled not ransomware-resilient, and its loss may have the same cause as an attack (runbook 5). Home NAS hardware is often a single failure domain for disk, host and power.
