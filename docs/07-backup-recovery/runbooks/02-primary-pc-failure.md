# Runbook 2: Primary PC Failure

| Field | Value |
|---|---|
| Title | Runbook 2: Primary PC Failure |
| Status | Draft |
| Version | 0.1.2 |
| Last updated | 2026-11-30 |
| Linked requirements | [R12](../../../.kiro/specs/personal-media-ecosystem/requirements.md) (12.25), Appendix E scenario 2 |

Shared blocks CB-1 to CB-5 and the rules for RPO, RTO and rollback are in the [overview](./00-overview.md).

## 1. Trigger

The host that runs the Hub (the primary PC, the Catalog holder and the ingest endpoint) does not start, is destroyed, or is unreachable beyond the offline grace and will not return soon. The disks of the host may or may not be intact.

Not this scenario: only a disk failed and the host runs (runbook 1), the host is a secondary node (runbook 3), the host was encrypted by malware (runbook 5), or the whole site is lost (runbook 8).

## 2. Prerequisites

1. Replacement hardware that can run the Hub role, or a surviving node that can take the Catalog authority (topologies B to F). Time to obtain it is excluded from the RTO (A-D10).
2. Whether the host's disks are intact and readable on other hardware.
3. The latest VALIDATED Recovery_Point, the Recovery_Code if backups are encrypted, and the administrator credentials of the repository reader class (backup architecture, section 4.1).
4. The node identity facts: the Hub's node identity is Revoked or Decommissioned if it is not coming back, and a new host enrolls as a new node (node and Device lifecycle, section 4.2).
5. Knowledge of the Devices that have uploads in flight. Devices keep their local copy until they hold a Protection_Receipt (INV-029).

## 3. Ordered steps

1. **Run CB-1.** Freeze destructive operations. Tell the user that Devices will queue ingest and that nothing queued is protected until a receipt exists.
2. **Decide the path.**
   - *Standby exists (topologies B to F).* Go to step 3.
   - *No standby (topology A, or Mode A or B with one Hub).* Go to step 5.
3. **Promote the standby.** Run the manual promotion command for the Catalog domain, and the media-objects domain if the old host held it. The old host is not reachable, so state the attestation method (powered off, isolated or credentials revoked). If the old host is only unreachable and may be running, wait `L + E` as the failover document states, or fence it, before promotion (failover document, section 8.4). The epoch increases. Publish it to every reachable node.
4. **Reconcile the commit tail.** The standby's applied revision is the promotion baseline. Revisions the old host committed above it are the commit tail. They are not on the new holder. If the old disk is readable, read its Catalog and quarantine the tail for review. Do not apply it silently (catalog replication document, section 4). Go to step 8.
5. **Build the new Hub.** Install the Hub role on replacement hardware. Enroll it as a new node with its own identity and failure-domain declaration (node and Device lifecycle, sections 4 and 7). Its trust is granted by Policy, not by the hardware.
6. **Choose the Catalog source.**
   - If the old disk is intact: attach it read-only. The Catalog on it is **not** trusted as copied files. A copy of a running database's files is not a catalog revision (catalog replication document, section 3.3). Use it only if the database was closed or has its own verified backup, and then label it with its revision. Otherwise use the Recovery_Point.
   - Otherwise restore the Catalog scope from the latest VALIDATED Recovery_Point by CB-3. Record the catalog revision of the point as the new baseline.
7. **Restore media if the old host held the only copy.** Re-place from verified Replicas of surviving nodes first. For objects with no verified Replica, choose the source by CB-2 and restore by CB-3 with scope Node or Library into the new host. If the old disk is intact and the objects verify by checksum, re-adopt them as salvage Replicas only after a re-verification and a user decision (node and Device lifecycle, section 7.4).
8. **Re-open authority and ingest.** Confirm the new holder at the new epoch. Devices reconnect and offer their queued content. Operations carry stable identifiers and deduplicate (INV-006). A Device offline beyond its Maximum_Offline_Period reconciles first (deletion lifecycle, section 5).
9. **Handle the old identity.** If the old host will not return, run revocation or decommission for it so that its credentials and keys are withdrawn. Rotate the keys that the host held per the rotation table of key management (section 6.3). If it returns later, it rejoins as a node through quarantine (failover document, section 9).
10. **Run CB-4.**

## 4. Validation steps

| # | Check | Pass condition |
|---|---|---|
| 1 | Authority | One holder per domain, at the new epoch. The old host is not accepted as a writer. |
| 2 | Catalog | Revision and epoch recorded. Integrity and referential checks pass. The commit tail is listed and each item has a decision or is quarantined. |
| 3 | Counts | The asset count and the object count match the manifest of the source, or the differences are in the report. |
| 4 | Device ingest | A test asset offered by a Device receives an Ingest_Receipt and later a Protection_Receipt. |
| 5 | Replicas | Every asset is at or above its tier minimum, or is listed with its repair progress. |
| 6 | Orphan scan and scrub | Complete, with quarantined media and missing entries listed. |
| 7 | Recovery_Point | A new run reaches COMMITTED. |

## 5. Expected RPO and RTO (Assumptions)

| Case | Standard RPO / RTO | Important RPO / RTO | Critical RPO / RTO | Label |
|---|---|---|---|---|
| Standby promoted (topologies B to F) | Catalog at most 5 minutes. Media 0. Service 1 hour (low), 8 hours (base), 24 hours (high), the same for every tier | Same RPO. Same service time | Same RPO. Same service time | A-D01, A-DT02, A-C01 |
| Old disk intact and Catalog closed cleanly | 0 / the time to move the disk and verify it | Same | Same | A-D10 |
| No standby, restore from a Recovery_Point (a Backup_Subsystem exists and its cadence meets the tier) | Target 24 hours / 7 days | Target 4 hours / 48 hours | Target 1 hour / 24 hours | A-D02, A-115, A-116 |
| No standby, restore from an Interim_Backup (topology A, and Mode A or B with one Hub, before a Backup_Subsystem exists) | 24 hours / 7 days | 24 hours / 48 hours. The 4 hour target is not reachable | 24 hours / 24 hours. The 1 hour target is not reachable | A-DT01, A-D02 (RM-F5) |
| Work queued on Devices | 0 for content that stays on the Device | Same | Same | Devices keep local copies until a Protection_Receipt |

**RPO basis (RM-F5, task 21.8).** The tier RPO in the restore rows is a target. The real RPO is the age of the cut of the point used. The Interim_Backup gives 24 hours, and the Critical 1 hour is not shown reachable for Medium, Large and Very Large with a Backup_Subsystem (F-CG1, gap open). The measurement basis is Proposed, pending Reviewer decision ([overview, section 5.2](./00-overview.md#52-rules-for-the-values)).

Topology effect: topology B has no quorum, so promotion is manual and needs the attestation. Topologies C and E may use semi-automatic or automatic promotion where their quorum rules allow it, and then the service time is 65 seconds (A-D01). Topology D adds the independent backup as the source for step 6. Topology F does not change the case.

## 6. Rollback

- **Promotion is not rewound.** To move authority back to the repaired host, run a new promotion after it has rejoined through quarantine and reconciliation.
- **Commit tail:** a quarantined tail is not deleted. If the user rejects it, it stays in quarantine until released.
- **Catalog restore that replaced live data** is reversed from its safety snapshot.
- **Revocation and key rotation are not undone.** If the old host is found, it enrolls as a new node.
- **Safe stopping point:** after step 4 or step 6, with the new holder not yet serving, nothing is exposed and the user may pause.

## 7. Related documents and residual risk

- [Failover](../../06-storage/failover.md), [catalog replication](../../06-storage/catalog-replication.md), [node and Device lifecycle](../../06-storage/node-device-lifecycle.md), [node trust](../../08-security/node-trust.md).
- **Residual risk.** A false attestation lets two holders write. The epoch check and rejoin quarantine reduce the harm and do not remove it. Content that exists only on a Device and has no receipt is not protected by the Ecosystem.
