# Runbook 4: Backup Repository Failure

| Field | Value |
|---|---|
| Title | Runbook 4: Backup Repository Failure |
| Status | Draft |
| Version | 0.1.1 |
| Last updated | 2026-11-30 |
| Linked requirements | [R12](../../../.kiro/specs/personal-media-ecosystem/requirements.md) (12.25), Appendix E scenario 4 |

Shared blocks CB-1 to CB-5 and the rules for RPO, RTO and rollback are in the [overview](./00-overview.md).

## 1. Trigger

A Backup_Repository is unreadable, lost, destroyed, or fails a verification so that its Recovery_Points can no longer be trusted: a deleted object listed in a manifest, an unreadable catalog snapshot, a failed VERIFIED or VALIDATED run that cannot be repaired, or loss of the host or medium that holds it.

The live data is intact. This runbook restores **the backup**, not the library.

Not this scenario: live data was also lost (use the matching runbook first, then this one; for both at once see runbook 8), the repository was encrypted by malware (runbook 5), or the repository is a cloud target that is only unreachable (runbook 10).

## 2. Prerequisites

1. A new target for a Backup_Repository with its own credentials. The writer, reader and administrator credential classes are separate (backup architecture, section 4.1). The administrator credential is not placed on any live system.
2. The Recovery_Code or a recovery copy of the key store, if the repository is encrypted. Key recovery for the new repository must be possible before any encrypted write (key management, section 5.1).
3. A healthy live Replica set that can serve as the source of a new baseline.
4. If another repository or an off-site copy of the history exists, its identity and state.

## 3. Ordered steps

1. **Run CB-1.** Freeze pruning and early expiry on every surviving repository and Recovery_Point.
2. **Establish the loss.** Record which Recovery_Points were in the repository and their last states. A point in the lost repository no longer counts toward any claim. The backup requirement (tier row 3) of every asset that depended on it is **not met** from this moment. The compliance state falls to below minimum for Important and Critical, and for Standard unless a qualifying Interim_Backup exists ([restore architecture, section 7](../restore-and-protection-policy.md)).
3. **Tell the user plainly.** Protection against deletion, corruption and ransomware is gone for the assets concerned until a new chain is VALIDATED. Replicas do not replace it, because replication propagates deletion (replication document, section 9, scenario 7).
4. **Check for a surviving history.** If an off-site or second repository holds Recovery_Points, validate its latest point and use it as the base. Label any point that is not VALIDATED.
5. **Prepare the new repository.** Create it with the three credential classes. Run the credential probes: the writer cannot delete or overwrite, the administrator credential is not on a live system, and retention cannot be shortened from the Hub. Until the probes pass, label the repository **not ransomware-resilient** (backup architecture, section 4.2).
6. **Verify the live source before the first backup.** Run S1 on the live Replicas. A corrupt object must not enter the new chain. Repair first from verified sources (replication document, section 6).
7. **Run the first full Recovery_Point.** Build the Consistent_Cut (backup architecture, section 5). Pass the cut check. Move the point through TRANSFERRED and VERIFIED to COMMITTED.
8. **Validate the point.** Run the three-part validation procedure of the [validation policy](../validation-policy.md): the catalog snapshot in an isolated location, the end-to-end restore of a stratified sample, and the verification age of every referenced object. A VALIDATED point re-establishes the backup requirement.
9. **Re-establish the chain and the cadence.** Resume the tier's backup schedule. Retention starts again from the new chain. Deleted content that existed only in the lost history is not recoverable.
10. **If the Interim_Backup applies** (Roadmap Phase 02), re-create it to qualifying conditions as the interim measure. It is never reported as a full backup.
11. **Run CB-4.** Include the key-recovery validation for the new repository if it is encrypted. Data validation and key-recovery validation are reported separately (key management, section 7.2).

## 4. Validation steps

| # | Check | Pass condition |
|---|---|---|
| 1 | New repository label | Ransomware-resilient (verified) only if all four conditions pass with fresh probes. Otherwise it carries the label **not ransomware-resilient** and the failing condition. |
| 2 | Latest point | VALIDATED, with the three checks passed before the tier deadline. |
| 3 | Backup requirement | Tier row 3 is met for each asset in scope, or the asset is listed as below minimum with the reason. |
| 4 | Key recovery (encrypted) | VALIDATED for the current key-store version. |
| 5 | Credential separation | The Hub and replication components cannot delete or shorten retention in the new repository. |
| 6 | Negative checks | A repository with a deleted object listed in the manifest fails at VERIFIED. A failed run leaves the previous VALIDATED point untouched. |
| 7 | Compliance | The derived state for every asset is reported, with the limiting element. |

## 5. Expected RPO and RTO (Assumptions)

The live library is not affected, so the live RPO and RTO are not changed. The values below describe the **backup**.

| Case | Standard RPO / RTO | Important RPO / RTO | Critical RPO / RTO | Label |
|---|---|---|---|---|
| Live data intact. Time to a VALIDATED point on a new repository (Backup-chain RTO, objective unchanged) | Backup history before the loss: lost. New point within 7 days | Within 48 hours | Within 24 hours | A-D04 (RM-F4) |
| Live data lost while the repository is also lost | No recovery from the repository. Use the live Replicas, an off-site copy or runbook 8 | Same | Same | See runbook 8 |
| A second repository or off-site history survives (topologies D to F, where a Backup_Subsystem cadence meets the tier) | Target 24 hours / 7 days (restore) | Target 4 hours / 48 hours | Target 1 hour / 24 hours | A-D02 |
| An Interim_Backup is the only surviving history (topologies A to C) | 24 hours / 7 days (restore) | 24 hours / 48 hours. The 4 hour target is not reachable | 24 hours / 24 hours. The 1 hour target is not reachable | A-DT01, A-D02 (RM-F5) |

**Model results (task 21.8).** *Backup chain (RM-F4).* The A-D04 targets are objectives and are not changed. A local Backup_Repository meets them in the base case, counted to the first full copy (M14: Small 52.2 minutes, Medium 3.7 hours, Large 7.0 hours, Very Large 6.5 hours). M14 excludes the verification re-read and the validation latency, so the time to a VALIDATED point is longer. In the high case M14 exceeds 24 hours for Medium (26.7 hours) and exceeds 48 hours for Large if the whole library is copied before the Critical and Important subsets are protected ([matrix section 6.4](../../10-validation/rpo-rto-matrix.md#64-scenario-4-backup-repository-failure)). The gap is open for those sizes. *RPO basis (RM-F5).* The tier RPO in the restore rows is a target, the real RPO is the age of the cut of the point used, and the Critical 1 hour is not shown reachable for Medium, Large and Very Large (F-CG1, gap open) ([overview, section 5.2](./00-overview.md#52-rules-for-the-values)).

Topology effect: topology A has no independent backup in the Blueprint baseline, so a failure of the only Interim_Backup leaves a single copy. Topologies B and C keep two or more Replicas but no independent copy. Topology D has the independent backup that this runbook rebuilds. Topology E may have a repository at a second site that survives. Topology F may hold an off-site copy in a cloud account with separate credentials.

## 6. Rollback

- **A new repository is additive.** To stop, leave the new repository unused. Surviving data is untouched.
- **A failed run** leaves the previous VALIDATED point untouched (INV-028).
- **Lost history is not recoverable by rollback.** The safe stopping point is the report that states the earliest recoverable point.
- **Key store copies** created for the new repository are versioned. A rotation caused by this runbook is not undone.

## 7. Related documents and residual risk

- [Backup architecture](../backup-architecture.md), [validation policy](../validation-policy.md), [restore architecture and Interim_Backup](../restore-and-protection-policy.md), [key management](../../08-security/key-management.md).
- **Residual risk.** From the loss until the first VALIDATED point, a deletion or ransomware event on the live system has no independent copy to restore from. A new repository with unverified credential isolation is labelled not ransomware-resilient.
