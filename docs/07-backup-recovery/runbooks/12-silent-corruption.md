# Runbook 12: Silent Corruption

| Field | Value |
|---|---|
| Title | Runbook 12: Silent Corruption |
| Status | Draft |
| Version | 0.1.1 |
| Last updated | 2026-11-30 |
| Linked requirements | [R12](../../../.kiro/specs/personal-media-ecosystem/requirements.md) (12.25; supports 12.12), [R10](../../../.kiro/specs/personal-media-ecosystem/requirements.md) (10.8, 10.9), Appendix E scenario 12 |

Shared blocks CB-1 to CB-5 and the rules for RPO, RTO and rollback are in the [overview](./00-overview.md).

## 1. Trigger

Bytes of a Stored_Object differ from their recorded checksum without any error from the storage layer: a scrub (S1) mismatch, a read-time checksum failure, a failed verification at repair or backup, a failed check 3 of a validation, or a user report of a damaged file that opens wrongly.

Repeated corruption on one node or volume is a hardware warning, and the node-level alert applies (replication document, section 6.1, point 5).

Not this scenario: bytes are missing or the volume is unreadable (runbook 1), many files changed at once with signs of an attack (runbook 5), or the Catalog is corrupt (runbook 7).

## 2. Prerequisites

1. The health view with the finding: the object, the node and the Replica state.
2. The list of Replicas of the object and their last verification times, and the Recovery_Points that contain it.
3. The reader credential for the Backup_Repository, to read a backup copy as a repair source.
4. If the object is encrypted: access to the key (key management) so that the repair source can be checked.

## 3. Ordered steps

1. **Run CB-1 for the object scope.** Do not delete the corrupt copy. It is retained until a verified replacement exists (replication document, section 6.3). Pause any pruning of Recovery_Points that hold the object.
2. **Confirm.** A finding moves the Replica from HEALTHY to SUSPECT, and reads switch to another HEALTHY Replica. A confirmation read decides: SUSPECT stays SUSPECT, becomes CORRUPTED or returns to HEALTHY (replication document, section 3). Do not act on an unconfirmed finding.
3. **Quarantine.** A CORRUPTED Replica leaves the verified count. It is a quarantined copy. It is never a repair source and never presented as a valid Original. Check whether the verified count is now below the tier minimum, which raises the alert (replication document, section 8).
4. **Find a verified source** by the verified-source rule (replication document, section 6.2): another HEALTHY Replica whose checksum matches, in the current revision. A STALE Replica is a source only for the revision that it holds.
5. **Repair from a Replica.** Write the repaired copy beside the corrupt one, preferably on the same node, or on another node if space is short. Verify it by checksum. Only then does it become HEALTHY. The corrupt copy is not removed to make room (replication document, section 9, scenario 5).
6. **If no HEALTHY Replica exists,** repair from backup (replication document, section 6.4). Read the object from the VALIDATED Recovery_Point with the reader credential. Prefer a point whose check 3 verified this object recently, and note that a verify-read result reused from a COMMITTED point is not accepted for VALIDATED claims (validation policy, section 3.3). Verify the bytes by checksum and create a new Replica. The backup is not changed.
7. **If no verified source exists.** Mark the object **no verified copy**. Keep the quarantined bytes for inspection with other tools, because a partly damaged media file may still be readable. Tell the user which asset is affected. Never present the quarantined bytes as valid (replication document, section 6.5).
8. **Check the backup side.** If the same object is corrupt in a Recovery_Point, the point does not meet its validation check 3. A repository corruption is a backup problem, and runbook 4 applies if the repository cannot be trusted. Validation is read-only and never repairs (validation policy, section 3.4). The object is repaired in the repository by a new write in the next run, not by changing the old point.
9. **Look for the cause.** Event-triggered S1 runs on the same node and volume after a repeated finding. A failing disk, memory or controller leads to runbook 1 or the node replacement of runbook 3. A corruption that appears on every Replica at once suggests a source problem (for example a bad import) and is reviewed against the ingest checksum.
10. **Run CB-4.**

## 4. Validation steps

| # | Check | Pass condition |
|---|---|---|
| 1 | Repaired copy | The new Replica matches the recorded checksum and size, and is HEALTHY. |
| 2 | Verified count | The asset is at or above its tier minimum, or listed with repair progress. |
| 3 | No lost last copy | The repair did not remove the last verified Replica (INV-014, last-verified-Replica rule). |
| 4 | Scope scrub | An S1 over the node or volume that had the finding completes with no unresolved error. |
| 5 | Backup side | The Recovery_Points that hold the object are checked, and any corrupt one is reported. |
| 6 | Unresolvable objects | Each is listed, with its quarantined bytes retained. |
| 7 | Compliance | Zero unresolved errors for the asset after the check (tier row 8) before it reports meets target. |

## 5. Expected RPO and RTO (Assumptions)

| Case | Standard RPO / RTO | Important RPO / RTO | Critical RPO / RTO | Label |
|---|---|---|---|---|
| A HEALTHY Replica survives | RPO 0. Repair within 7 days | RPO 0. Within 48 hours | RPO 0. Within 24 hours | A-D03 (single object, not the node rebuild of RM-F2) |
| Repair from a VALIDATED Recovery_Point (a Backup_Subsystem cadence meets the tier) | Target 24 hours / 24 hours (small scope) | Target 4 hours / 8 hours | Target 1 hour / 4 hours | A-D02, A-D06 |
| Repair from an Interim_Backup (topologies A to C) | 24 hours / 24 hours (small scope) | 24 hours / 8 hours. The 4 hour target is not reachable | 24 hours / 4 hours. The 1 hour target is not reachable | A-DT01, A-D02, A-D06 (RM-F5) |
| No verified source | The object is lost. No RTO | Same | Same | Replication document, section 6.5 |
| Detection delay | Corruption is found at the next full checksum read, at most 90 days | At most 30 days | At most 14 days | Tier row 12, A-112 |

**Model results (task 21.8).** *A-D03 (RM-F2).* The first row repairs one object from a HEALTHY Replica. It is not the node or disk rebuild for which the Capacity_Model shows the A-D03 targets are not met in the 3-node reference without a ready spare ([overview, A-D03](./00-overview.md#61-assumptions)). The objective is unchanged. *RPO basis (RM-F5).* The tier RPO in the restore rows is a target, the Interim_Backup gives 24 hours, and the Critical 1 hour is not shown reachable for Medium, Large and Very Large (F-CG1, gap open) ([overview, section 5.2](./00-overview.md#52-rules-for-the-values)).

The detection delay is not an RTO. It is the longest time that corruption can stay unfound by scrub, and it bounds the exposure. A read of the object finds it earlier. A shorter cadence reduces the delay at the cost of read load.

Topology effect: topology A has one copy and relies on the backup for repair. Topology B has two Replicas, so a corrupt copy has one possible source. Topologies C to E have more sources, and topology D adds the independent repository. Topology F may add a cloud copy as a source if its checksum evidence is Verified.

## 6. Rollback

- **Repair is additive.** The corrupt copy stays in quarantine until a verified replacement exists. If a repair fails, the original state is unchanged.
- **A repair that wrote the wrong revision** is removed as a Replica by the normal removal rules after a correct Replica exists. The last-verified-Replica rule applies.
- **Release of quarantined bytes** is a user decision after the repair, through a governed command. It is not part of this runbook.

## 7. Related documents and residual risk

- [Replication, integrity and health](../../06-storage/replication-integrity-health.md), [validation policy](../validation-policy.md), [backup architecture](../backup-architecture.md).
- **Residual risk.** A corruption that exists before the first checksum was recorded (corrupt at ingest) is faithfully replicated and backed up. A single Replica with a matching corrupt backup has no good source.
