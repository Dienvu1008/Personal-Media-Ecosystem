# Runbook 8: Complete Site Loss

| Field | Value |
|---|---|
| Title | Runbook 8: Complete Site Loss |
| Status | Draft |
| Version | 0.1.1 |
| Last updated | 2026-11-30 |
| Linked requirements | [R12](../../../.kiro/specs/personal-media-ecosystem/requirements.md) (12.25; supports 12.19, 12.21), Appendix E scenario 8 |

Shared blocks CB-1 to CB-5 and the rules for RPO, RTO and rollback are in the [overview](./00-overview.md).

## 1. Trigger

Every node, disk, NAS and local backup at the site is destroyed, stolen or unreachable for an extended time: fire, flood, theft, a power event, or a long evacuation. Only Devices that were away and off-site copies may remain.

Not this scenario: one host (runbook 2), the repository only (runbook 4), a cloud outage only (runbook 10).

## 2. Prerequisites

1. **An off-site copy exists.** This is the single decisive prerequisite. It is a Replica at a second site (topology E), an off-site Recovery_Point (topology D with an off-site repository), or a cloud copy (topology F), each with its site claim Verified. Standard assets may have none, because the Standard minimum for the off-site element is 0 ([restore architecture, section 5.4](../restore-and-protection-policy.md)). If none exists, only Devices can contribute (step 3).
2. The Recovery_Code, kept in a place that is not at the lost site (key management, section 5.2). Without it, an encrypted off-site copy cannot be opened (runbook 9).
3. Replacement hardware, a network link, and the administrator credential of the off-site repository from a clean machine. The time to obtain them is excluded from the RTO (A-D10).
4. The identity and state of the newest VALIDATED off-site Recovery_Point.

## 3. Ordered steps

1. **Run CB-1.** The incident record starts at the time the loss is confirmed. Prevent pruning on the off-site repository and hold its newest points.
2. **Take stock of what survives.** List, from the off-site copy and from any record that survived, the Recovery_Points with their states and ages, the off-site Replicas, the cloud copies and the Devices. State to the user which tiers meet their off-site element, and which assets had no off-site copy and are lost with the site.
3. **Collect Device content.** Devices hold local originals that had no Protection_Receipt, and may hold offline-available copies. A Device may also hold a copy of an asset that was deleted at the Hub before the loss. Mark all such content as untrusted until it is ingested again by checksum.
4. **Choose the source by CB-2.** Use the newest VALIDATED off-site point. Without a VALIDATED point, use a COMMITTED point and label the restore an **unvalidated emergency restore**. For topology F, a cloud copy is a source only if its checksum evidence is intact and its encryption key recovers.
5. **Revoke what was lost.** Revoke the node identities and the target credentials CR of the lost nodes, and any stolen host's keys. Rotate keys that the lost hosts held (key management, section 6.3). A stolen disk without encryption at rest exposes its data (node trust, section 6.2).
6. **Build the new site.** Install the Hub and the nodes on new hardware. Enroll them as new nodes with new declarations. Set the Policy, the tier assignments and the node identities from the restored configuration. The Ecosystem scope includes these (restore scopes, section 2 of the restore architecture).
7. **Recover the key store.** Run the key-recovery procedure with the Recovery_Code (key management, section 7.1, "Lost every node and Device, with repository and Recovery_Code"). Time bound A-D07.
8. **Restore the Ecosystem scope.** Use CB-3. Restore in this order: configuration and key store, Catalog, then the Library in the order of tier (Critical, Important, then Standard) so that the most valuable assets return first. Restore to the new empty site. Vault content restores in encrypted form. Each step keeps a per-object result.
9. **Re-place Replicas.** After the library is in place, the placement decision creates Replicas on the new nodes and, with them, the tier counts. Restored data is not claimed to be at its tier until Replicas are verified.
10. **Reconnect Devices.** Pair each Device again with the new Hub if its identity cannot be re-verified. The Device offers content that was not ingested. Deduplication by checksum applies (INV-006).
11. **Rebuild the independent backup and the off-site copy.** Run runbook 4 for the new repository and re-establish the off-site copy by the tier's off-site element. Until both are VALIDATED, the assets are reported at the level they have.
12. **Run CB-4.**

## 4. Validation steps

| # | Check | Pass condition |
|---|---|---|
| 1 | Source | The point used is VALIDATED or labelled. Its catalog snapshot passed the isolated check. |
| 2 | Catalog and library | Counts match the manifest. Every restored object matches its checksum. Failures are listed. |
| 3 | Configuration | Policy, tier assignments and node trust are restored. No lost node has a valid identity. |
| 4 | Keys | Key recovery is VALIDATED for the restored store, after a sample of Vault and backup objects decrypts. |
| 5 | Tier state | Each asset's compliance state is reported with its limiting element. Assets without off-site copy are reported as such. |
| 6 | Devices | Reconnected Devices reconcile and re-offer content. |
| 7 | Backup | A new Recovery_Point is COMMITTED and then VALIDATED. |

## 5. Expected RPO and RTO (Assumptions)

| Case | Standard RPO / RTO | Important RPO / RTO | Critical RPO / RTO | Label |
|---|---|---|---|---|
| Off-site VALIDATED point or off-site Replicas, hardware available | The age of the cut of the newest off-site point that the restore uses. Target 24 hours / 7 days | Target 4 hours / 48 hours | Target 1 hour / 24 hours | A-D02, A-D10, UC-D01 |
| Off-site copy exists but is not VALIDATED | The age of the newest COMMITTED point, labelled | Same | Same | Backup architecture, section 9 |
| No off-site copy | **No recovery** of assets that existed only at the site. Only Device content survives | Same | Same | Standard minimum for the off-site element is 0 |
| Encrypted off-site copy and no Recovery_Code | No recovery of the encrypted content (see runbook 9) | Same | Same | Key management, section 8.1 |

**RPO basis (RM-F5, task 21.8).** The tier RPO in the first row is a target and applies only where an off-site Backup_Subsystem cadence meets it. In topologies A to C the off-site source is a rotated or off-site Interim_Backup, and the RPO is its age (a user choice, not a Blueprint figure). The off-site copy of a burst also lags by the transfer time over the uplink (base 35 minutes, high 16.0 hours for a burst, A-DT04, RM-F6), and the Critical 1 hour is not shown reachable for Medium, Large and Very Large (F-CG1, gap open). The second row (COMMITTED, not VALIDATED) is the Backup RPO on COMMITTED evidence. The measurement basis is Proposed, pending Reviewer decision ([overview, section 5.2](./00-overview.md#52-rules-for-the-values)).

The RTO assumes a full restore of the Ecosystem scope over the available network. For a Large or Very Large library the transfer time from a cloud or a remote repository can dominate, and the tier RTO is Unverified for these scales (UC-D01). A large library may be restored Critical tier first, so the RTO of the Critical assets is met before the RTO of Standard.

Topology effect: topologies A to C have no second site and meet this runbook only through an off-site Recovery_Point. Topology D meets it with an off-site repository. Topology E has Replicas at a second site, and a Witness at a third location lets the surviving site promote. Topology F provides a cloud copy as an off-site source.

## 6. Rollback

- **Restores go to a new empty site**, so no live data is overwritten. Discard a failed restore location and start again from the same or an older point.
- **Revocation and key rotation are not undone.** Lost hardware that is recovered enrolls as new.
- **A decision about which point to use can be redone** by restoring from another point into another location. The earlier location is kept until released.
- **The safe stopping point** is after step 4. The source is chosen and held, nothing is built.

## 7. Related documents and residual risk

- [Storage architecture, topologies and tiers](../../06-storage/storage-architecture.md), [restore architecture](../restore-and-protection-policy.md), [key management](../../08-security/key-management.md), [threat model](../../03-governance/threat-model.md) (TH-32, R12).
- **Residual risk.** Standard assets without an off-site copy are lost with the site. The Ecosystem reports the protection level honestly and does not claim disaster protection without an off-site copy (ER-15). Time to restore a large library over a home connection is an Assumption.
