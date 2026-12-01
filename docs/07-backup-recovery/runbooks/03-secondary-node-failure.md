# Runbook 3: Secondary Node Failure

| Field | Value |
|---|---|
| Title | Runbook 3: Secondary Node Failure |
| Status | Draft |
| Version | 0.1.1 |
| Last updated | 2026-11-30 |
| Linked requirements | [R12](../../../.kiro/specs/personal-media-ecosystem/requirements.md) (12.25), Appendix E scenario 3 |

Shared blocks CB-1 to CB-5 and the rules for RPO, RTO and rollback are in the [overview](./00-overview.md).

## 1. Trigger

A Storage_Node that does not hold the Catalog authority (a secondary, a Replica node or a standby) is unreachable beyond the offline grace (default 4 hours, A-137), or the user declares it lost, or its hardware fails.

Not this scenario: the node held the authority (runbook 2), the node is a NAS (runbook 13), the node is the Backup node or repository (runbook 4), or the node is reachable but its data is wrong (runbook 12). A node that is offline for a short time and returns needs no runbook. It reconciles on its own (replication document, section 9, scenarios 3 and 6).

## 2. Prerequisites

1. The Policy shows which roles the node held: Replica node, Catalog standby, Witness, Gateway.
2. The list of assets whose verified count depends on this node (health view).
3. Capacity on the remaining nodes, or replacement hardware (excluded from the RTO, A-D10).
4. If the node held a key (KT, KB), the Recovery_Code or another recovery copy of the key store (key management, section 7.1).

## 3. Ordered steps

1. **Run CB-1.** Freeze destructive operations. Do not decommission the node until step 4.
2. **Confirm the effect.** The node's Replicas stop counting as verified after the offline grace. The Governance_Kernel recalculates every asset. Assets below the tier minimum raise the alert and start Time_At_Risk (replication document, section 8). Assets at or above the minimum are reported as meets minimum.
3. **Decide: wait or declare lost.**
   - If the node is expected back within its Maximum_Offline_Period, wait and let the repair queue protect the most exposed assets first.
   - Otherwise declare it lost. Its Replica records are retired and re-placement starts at once, without waiting for the grace (replication document, section 9, scenario 2).
4. **Remove the node from the Policy.** Run `DrainNodeCommand` and then `DecommissionNodeCommand` for the unreachable node. The refusal rule applies to Replicas that count as verified now, so a lost node does not block. One case blocks: the node is the only known holder of an object's Replica. Then the command is refused unless an exception is recorded (node and Device lifecycle, section 3.3). Resolve that object first by step 5.
5. **Protect assets that fell below the minimum.** Re-place from verified Replicas on surviving nodes. For an object whose only copy was on the node, choose the source by CB-2: the salvaged disk after verification, then a Recovery_Point (node and Device lifecycle, section 7.2, point 3). Restore by CB-3 with scope Node or Asset into a surviving node.
6. **If the node held a role,** move it by Policy: a new Catalog standby is enrolled and given the Catalog by snapshot and then revision stream (catalog replication document, section 3), a Witness is replaced and brought up to the current epoch before it votes (failover document, section 10.1), a Gateway is replaced with the old Gateway's credentials revoked.
7. **Enroll the replacement node** with `ReplaceNodeCommand` or `EnrollNodeCommand`. It gets a new identity and a new failure-domain declaration. The old identity stays Decommissioned or Revoked.
8. **Rotate keys** that the node held, if it was lost or stolen: KS and CR in every case, KV if the disk is lost, KT for a Replica node (key management, section 6.3).
9. **Run CB-4.**

## 4. Validation steps

| # | Check | Pass condition |
|---|---|---|
| 1 | Verified count | No asset is below its tier minimum, or each is listed with repair progress. |
| 2 | Spread | The tier row 2 spread is re-evaluated from Verified claims. An asset that lost its second site or host is shown as such. |
| 3 | Node state | The old node is Decommissioned or Revoked. The new node is Active and its declaration is recorded. |
| 4 | Roles | One standby, and the Witness votes only at the current epoch where used. |
| 5 | Scrub | S1 on re-placed Replicas passes. |
| 6 | Health model | Overall status is not Critical because of this node. |

## 5. Expected RPO and RTO (Assumptions)

| Case | Standard RPO / RTO | Important RPO / RTO | Critical RPO / RTO | Label |
|---|---|---|---|---|
| Another verified Replica survives | RPO 0. No service interruption. Redundancy rebuilt within 7 days (objective, unchanged) | RPO 0. Redundancy rebuilt within 48 hours (objective, unchanged) | RPO 0. Redundancy rebuilt within 24 hours (objective, unchanged) | A-D03 (not met in the 3-node reference without a ready spare, RM-F2) |
| The node was the only holder of an object, restore from a Recovery_Point (topologies D to F, where a Backup_Subsystem cadence meets the tier) | Target 24 hours / 7 days | Target 4 hours / 48 hours | Target 1 hour / 24 hours | A-D02 |
| The node was the only holder of an object, restore from an Interim_Backup (topologies B and C) | 24 hours / 7 days | 24 hours / 48 hours. The 4 hour target is not reachable | 24 hours / 24 hours. The 1 hour target is not reachable | A-DT01, A-D02 (RM-F5) |

**Model results (task 21.8).** *Redundancy (RM-F2).* The redundancy RTO is counted from the failure and includes the replacement lead time of A-CM22 (4 hours with a spare, 72 hours base, 336 hours high). That inclusion is Proposed, pending Reviewer decision. In the 3-node reference the Standard target is met in the base case (3.0 days to 3.3 days) and missed in the high case, and the Important target (3.0 days to 3.1 days base, 14.4 days to 14.9 days high) and the Critical target (3.0 days base, 14.2 days to 14.3 days high) are missed in both cases. With four nodes or a ready spare all three are met. In topology B the Standard minimum of 1 holds, so Standard Time_At_Risk is 0 ([overview, A-D03](./00-overview.md#61-assumptions), [matrix section 7](../../10-validation/rpo-rto-matrix.md#7-redundancy-rto-after-the-loss-of-a-node-or-disk-rm-f2)). The objectives are not weakened and the gap is open. *RPO basis (RM-F5).* The tier RPO in the restore rows is a target, the real RPO is the age of the cut of the point used, and the Critical 1 hour is not shown reachable for Medium, Large and Very Large (F-CG1, gap open) ([overview, section 5.2](./00-overview.md#52-rules-for-the-values)).

Topology effect: topology A has no secondary. Topology B has one secondary, so its loss leaves a single Replica and the asset is at its minimum of 1 at best, and below the Important and Critical minimum. Topologies C to E have more Replicas and may stay above the minimum. In topology B the loss of the secondary also removes the only standby. Topology F adds a cloud Replica that may count if its claims are Verified.

## 6. Rollback

- **Re-placement is additive.** Pause the repair queue to stop. Nothing is deleted.
- **A node that returns after it was declared lost** is a new node. Its Replicas are salvage. They count only after re-verification and a user decision. It does not regain authority by returning (INV-019, INV-022).
- **Decommission is terminal.** It cannot be undone. If the node must come back, enroll it again.
- **Key rotation is not undone.**

## 7. Related documents and residual risk

- [Node and Device lifecycle](../../06-storage/node-device-lifecycle.md), [replication, integrity and health](../../06-storage/replication-integrity-health.md), [failover](../../06-storage/failover.md).
- **Residual risk.** While redundancy is rebuilt, a second node loss can remove the last verified Replica of assets that had only two. In topology B the single remaining node is also the only copy of the Catalog until a new standby is in sync.
