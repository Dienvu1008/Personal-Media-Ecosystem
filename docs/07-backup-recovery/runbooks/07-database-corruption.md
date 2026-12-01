# Runbook 7: Database Corruption

| Field | Value |
|---|---|
| Title | Runbook 7: Database Corruption |
| Status | Draft |
| Version | 0.1.2 |
| Last updated | 2026-11-30 |
| Linked requirements | [R12](../../../.kiro/specs/personal-media-ecosystem/requirements.md) (12.25; supports 12.19), [R28](../../../.kiro/specs/personal-media-ecosystem/requirements.md) (28.2, 28.3), Appendix E scenario 7 |

Shared blocks CB-1 to CB-5 and the rules for RPO, RTO and rollback are in the [overview](./00-overview.md).

## 1. Trigger

The Catalog database (the authoritative Catalog or a standby) shows corruption: it fails to open, fails its integrity or referential checks, returns results that contradict the media (many orphans in one direction), or a standby rejects a revision because of a digest mismatch and cannot resync.

Not this scenario: a Read_Model (index, cache, projection) is wrong. A Read_Model is rebuilt from the authoritative data and needs no runbook ([domain model, section 5](../../02-architecture/domain-model.md)). Also not this scenario: the whole disk failed (runbook 1) or the Catalog was encrypted by malware (runbook 5).

## 2. Prerequisites

1. The Catalog holder and standby identities, the last applied revision and epoch on each, and the health view of lag.
2. The latest VALIDATED Recovery_Point and its catalog snapshot revision. A catalog snapshot is a catalog revision of the snapshot kind and carries its revision and epoch (catalog replication document, section 3.1).
3. A free target for the restored Catalog that is separate from the live database.
4. Knowledge of whether the corrupted revision reached the standby. The standby verifies the epoch, revision number, parent digest and content digest before applying (catalog replication document, section 3.4), so a corrupt revision is normally rejected.

## 3. Ordered steps

1. **Run CB-1.** Stop writes to the affected Catalog by pausing ingest commits at the Hub. Devices queue offers. Freeze Recovery_Point runs that would capture the corrupt Catalog: a run's cut check refuses an inconsistent snapshot, but do not rely on it (backup architecture, section 5.2).
2. **Do not copy the database files.** A copy of the files of a running database is not a catalog revision (catalog replication document, section 3.3). Do not "repair" in place before a snapshot of the damaged state is kept for analysis.
3. **Find the last good revision.** Compare the holder, the standby and the Recovery_Points by revision and digest. Find the newest revision that passes the integrity and referential checks.
4. **Choose the source.**
   - *A standby that is clean and current:* promote it by the manual promotion command for the Catalog domain. The corrupted holder is reachable, so it must confirm demotion first, or be isolated (failover document, section 5.3). The epoch increases. Its lag is at most 5 minutes (A-C01).
   - *No clean standby:* restore the **Catalog scope** from the newest VALIDATED point whose catalog snapshot passes the isolated-location check. Use CB-2 and CB-3, with the restored Catalog written to a new location.
5. **Restore with CB-3.** After step 5 of the restore (catalog reconciliation), the restored Catalog is reconciled with the media. The Governance_Kernel restore command moves the validated Catalog into place only if it holds the safety snapshot of the old Catalog (no-overwrite rule). The old, corrupted Catalog is kept as the safety snapshot and for analysis.
6. **Reconcile the commit tail and the gap.** Revisions committed after the restored revision R are lost from the Catalog. They are the **commit tail**. Reconcile with the orphan scan: media written after R has no Catalog entry and is quarantined for adoption, never deleted. Catalog entries for media that no node holds are marked missing, and repair starts from a verified source (catalog replication document, sections 4 and 5).
7. **Re-sync the standby.** Reset the standby from a snapshot of the new holder, then revision streaming resumes. A standby is not authoritative until current and verified.
8. **Find the cause.** Check the disk and the host (runbook 1 or 2), the database software, and whether a file-level sync or cloud-drive client touched the database directory. Remove that cause before reopening writes.
9. **Reopen writes.** Resume ingest commits at the new epoch. Devices offer their queued content. Operations deduplicate by operation identifier and checksum (INV-006).
10. **Run CB-4.** Include a new Recovery_Point from the repaired Catalog. For Critical, include the rehearsed Catalog restore of the validation policy, section 5.2.

## 4. Validation steps

| # | Check | Pass condition |
|---|---|---|
| 1 | Integrity | The Catalog passes the database's own integrity check and the referential check. |
| 2 | Revision and epoch | The restored or promoted Catalog has a recorded revision, parent digest and epoch. |
| 3 | Counts against the manifest | Asset, revision and relationship counts match the manifest of the source, or the differences are listed. |
| 4 | Orphans | Orphans in both directions are listed and resolved by decision or quarantined. No deletion happened. |
| 5 | Standby | The standby is at the holder's revision and its lag is within the maximum. |
| 6 | Reconciliation of Devices | Devices reconcile before they upload after offline time beyond the period. |
| 7 | New Recovery_Point | A run on the repaired Catalog passes the cut check and reaches COMMITTED. |

## 5. Expected RPO and RTO (Assumptions)

| Case | Standard RPO / RTO | Important RPO / RTO | Critical RPO / RTO | Label |
|---|---|---|---|---|
| Clean, current standby promoted (topologies B to F) | At most 5 minutes (maximum lag). RTO 1 hour (low), 8 hours (base), 24 hours (high), the same for every tier | At most 5 minutes. Same RTO | At most 5 minutes. Same RTO | A-C01, A-D01, A-DT02, A-RM03 |
| Restore of the Catalog scope from a Recovery_Point | 24 hours / 24 hours | 4 hours / 8 hours | 1 hour / 4 hours | A-D02 (RPO), A-D06 (RTO) |
| Corruption was replicated to every Catalog copy and every snapshot | The age of the newest clean snapshot | Same | Same | Depends on retention |

**RPO basis (RM-F5, task 21.8).** The RPO of the second row is the tier target and applies only where a Backup_Subsystem cadence meets it. In topologies A to C and DT-4 variants 4a and 4b the snapshot comes from a daily Interim_Backup, so the real RPO is 24 hours for every tier (A-DT01). The Critical 1 hour is not shown reachable for Medium, Large and Very Large (F-CG1, gap open). The first row (a clean, current standby) does not depend on a backup. The measurement basis is Proposed, pending Reviewer decision ([overview, section 5.2](./00-overview.md#52-rules-for-the-values)).

The media is not lost in this scenario. The RPO concerns Catalog entries only. Media written after R is found by the orphan scan and adopted, so the Catalog loss may be recoverable in effect, except for metadata edits that existed only in the lost revisions.

Topology effect: topology A has no standby and restores from a Recovery_Point. Topology B has one standby, with manual promotion. Topologies C to E may promote with a quorum. Topology D adds the independent repository as the snapshot source. Topology F does not change the case.

## 6. Rollback

- **The old Catalog is kept** as the safety snapshot until the user releases it. If the restored Catalog proves worse, restore from that snapshot. The reversal is itself a restore with its own safety snapshot.
- **Promotion is not rewound.** To return to the old holder, repair it, let it rejoin through quarantine and promote again.
- **Adopted orphans** can be removed from the Catalog by the normal deletion lifecycle. No rollback deletes media.
- **The safe stopping point** is after step 4: the restored Catalog stays in a separate location and is not yet in place.

## 7. Related documents and residual risk

- [Catalog replication](../../06-storage/catalog-replication.md), [failover](../../06-storage/failover.md), [backup architecture, Consistent_Cut](../backup-architecture.md), [validation policy](../validation-policy.md).
- **Residual risk.** Metadata edits in the commit tail that exist nowhere else are lost. A corrupt Catalog that was valid at the cut check can enter a Recovery_Point, which is why the validation procedure and the rehearsal exist.
