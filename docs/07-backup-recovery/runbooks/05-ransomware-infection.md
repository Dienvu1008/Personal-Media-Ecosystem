# Runbook 5: Ransomware Infection

| Field | Value |
|---|---|
| Title | Runbook 5: Ransomware Infection |
| Status | Draft |
| Version | 0.1.1 |
| Last updated | 2026-11-30 |
| Linked requirements | [R12](../../../.kiro/specs/personal-media-ecosystem/requirements.md) (12.25; supports 12.3, 12.4, 12.24), Appendix E scenario 5 |

Shared blocks CB-1 to CB-5 and the rules for RPO, RTO and rollback are in the [overview](./00-overview.md).

## 1. Trigger

Any host, Device, share or node of the Ecosystem shows signs of malicious encryption or mass modification: unreadable or renamed media, ransom notes, mass checksum mismatches on scrub, a sudden mass change in the Catalog, or a security alert from the host.

Because replication copies changes, assume that every live Replica reachable from the infected credentials may be encrypted or about to be.

Not this scenario: a single deleted asset (runbook 6), a few corrupt files with no sign of an attack (runbook 12), or a stolen Device (runbook 11).

## 2. Prerequisites

1. A clean machine, not connected to the infected network, from which to operate. It holds no credential of the Ecosystem.
2. The Recovery_Code, kept outside the Ecosystem (key management, section 5.2).
3. The administrator credential of the Backup_Repository, which is **not** present on any live system (backup architecture, section 4.2). It is used only from the clean machine.
4. Clean replacement hardware or reimaged hosts. The infected hosts are not reused without reinstalling.
5. The label of each Backup_Repository: ransomware-resilient (verified), or not ransomware-resilient with the failing condition.

## 3. Ordered steps

1. **Contain first.** Disconnect the infected hosts and Devices from the network. Revoke the credentials that they hold: Device sessions, node identities, share and target credentials CR (Device identity, section 6, and node and Device lifecycle, section 3.4). Do not shut hosts down before evidence is considered if the user wants forensics.
2. **Run CB-1.** The freeze is the key action here. **Stop every backup run and every replication stream** that the infected hosts can reach, so that corrupted data does not become a new Recovery_Point or overwrite a Replica. Hold all Recovery_Points against pruning.
3. **Protect the backup.** From the clean machine, check the repository: the writer credential could not delete or overwrite, retention could not be shortened. Read the repository with the reader credential only. If the repository is labelled **not ransomware-resilient**, treat it as potentially damaged and test it before use. It is never described as ransomware-resistant without the verified label (backup architecture, section 4.2).
4. **Find the infection time.** Use the audit log, scrub findings, Catalog revision history and node posture to find the first sign. Mark the earliest suspect time T0.
5. **Choose a clean Recovery_Point.** List the Recovery_Points in the repository with their catalog revision times. Select the newest VALIDATED point created **before T0**. A point created after T0 is suspect. Validate it by the validation procedure before use if it is the only choice, and label any COMMITTED point used as an **unvalidated emergency restore** (backup architecture, section 9). The time of this search is not bounded (A-D08).
6. **Rebuild the environment.** Reinstall the Hub and nodes on clean systems. Enroll them as new nodes with new identities and declarations. Pair Devices again after cleaning them (Device identity, section 4.5). Old identities stay Revoked.
7. **Rotate keys.** Rotate every key that an infected host held, in the order of key management, section 6.3: KS and CR in every case, KV where the disk was reachable, KT for a Replica node or Hub, KB for a Backup node, KX for a Device that held it unlocked. Rotation does not make the attacker unable to read what it already copied. The user is told this limit. Offer DEK rotation for objects that the attacker could reach.
8. **Restore.** Restore the Catalog scope and then the Library scope from the chosen point by CB-3, to the clean nodes, **not** onto the infected storage. Vault content restores in encrypted form only (INV-033). The seven steps apply, including checksum validation of every object.
9. **Reconcile the gap.** Content created between the chosen point and T0 may exist on Devices that were clean, on non-infected Replicas, or in the infected storage. Verify by checksum before adopting any object. Quarantine anything that fails. Never overwrite the restored library with unverified data.
10. **Re-establish the backup.** Create a new chain in the repository only after the live system is clean and verified. If the old repository was not verified resilient, build a new one by runbook 4.
11. **Run CB-4.** Include a new scan of every restored object and a review of the credential inventory for the new nodes.

## 4. Validation steps

| # | Check | Pass condition |
|---|---|---|
| 1 | Containment | No infected host or credential can reach the new nodes, the repository or any target. The credential inventory shows it. |
| 2 | Source point | The chosen point was created before T0, is VALIDATED, or is labelled as an unvalidated emergency restore. |
| 3 | Restored objects | Every object matches its recorded checksum. Objects that do not match are listed and excluded. |
| 4 | Catalog and library | Orphan scan clean, with quarantine and missing entries listed. |
| 5 | Keys | The rotated keys are in use and the key recovery state is updated (STALE until a drill passes). |
| 6 | Repository | The label is stated with fresh probe results. Its writer credential cannot delete or overwrite. |
| 7 | New Recovery_Point | A run on the restored system reaches COMMITTED and then VALIDATED. |

## 5. Expected RPO and RTO (Assumptions)

| Case | Standard RPO / RTO | Important RPO / RTO | Critical RPO / RTO | Label |
|---|---|---|---|---|
| Clean VALIDATED point available, repository ransomware-resilient (verified) | The age of the cut of the clean point that the restore uses, target 24 hours / 7 days | Target 4 hours / 48 hours | Target 1 hour / 24 hours | A-D02, A-D08, UC-D01 |
| Repository not ransomware-resilient | No assurance. The RPO is the age of the newest point that passes validation, and may be none | Same | Same | Backup architecture, section 4.2 |
| Only Replicas survive and they are encrypted | No recovery from the Replicas | Same | Same | Replication is not backup |

**RPO basis (RM-F5, task 21.8).** The tier RPO in the first row is a target and applies only where a Backup_Subsystem cadence meets it. In topologies A to C and DT-4 variants 4a and 4b a daily Interim_Backup gives 24 hours for every tier, and only if it is versioned and its credential is not reachable from the infected host (A-DT01). The Critical 1 hour is not shown reachable for Medium, Large and Very Large (F-CG1, gap open). A restore from a COMMITTED point that is not VALIDATED loses the age of that point and carries the label of an unvalidated emergency restore. The measurement basis is Proposed, pending Reviewer decision ([overview, section 5.2](./00-overview.md#52-rules-for-the-values)).

The RTO starts when the infected hosts are contained and a clean machine and clean hardware are available. Containment time and the search for a clean point are not bounded (A-D08, A-D10). A Library-scope restore at Medium, Large and Very Large scale is an Unverified claim (UC-D01).

Topology effect: in topologies A to C there is no independent backup in the baseline, and the Interim_Backup is only as good as its credential isolation. Topology D provides the independent repository with credential isolation that this runbook relies on. Topology E may keep a repository at a site that the infection did not reach. Topology F adds an off-site cloud copy in a separate account, which is a source only with a Verified label.

## 6. Rollback

- **Containment is reversible only by an explicit user action.** Revoked identities are never reactivated. Hardware enrolls again as new.
- **Restore** goes to a new location, so the old (infected) storage is untouched and stays available for forensics. A replacement of anything live is reversed from its safety snapshot.
- **Key rotation is not undone.**
- **The choice of the clean point can be changed.** Restore again from an older point to another new location and compare. The earlier restored location is kept until the user releases it.
- **The safe stopping point** is after step 5. Nothing is restored, and all evidence and points are held.

## 7. Related documents and residual risk

- [Backup architecture, credential isolation](../backup-architecture.md), [threat model](../../03-governance/threat-model.md), [key management](../../08-security/key-management.md), [node trust](../../08-security/node-trust.md), [Device identity](../../08-security/device-identity.md).
- **Residual risk.** Backup history that includes corrupted data from before T0 is not detectable by checksum, because the checksum matches the corrupted bytes. An unversioned mirror or a copy on a share without verified versioning is not ransomware-resistant. Data already copied by the attacker stays exposed.
