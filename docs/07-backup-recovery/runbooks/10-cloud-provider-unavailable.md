# Runbook 10: Cloud Provider Unavailable

| Field | Value |
|---|---|
| Title | Runbook 10: Cloud Provider Unavailable |
| Status | Draft |
| Version | 0.1.1 |
| Last updated | 2026-11-30 |
| Linked requirements | [R12](../../../.kiro/specs/personal-media-ecosystem/requirements.md) (12.25), Appendix E scenario 10 |

Shared blocks CB-1 to CB-5 and the rules for RPO, RTO and rollback are in the [overview](./00-overview.md).

## 1. Trigger

A cloud provider that holds a Storage_Target, an off-site Backup_Repository copy or an off-site Replica is unreachable or unusable: a regional outage, an account suspension, a billing lock, a credential problem at the provider, an API change, or a provider that stops service. The condition is a failure to reach or use the provider, not a loss of data that the provider held.

There are three sub-cases:

- **(a) Temporary outage.** The provider is expected back.
- **(b) Account loss or long outage.** The data may be inaccessible for a long time or permanently.
- **(c) Combined with another loss.** The cloud copy is needed as a source for runbook 8 or 5 and cannot be reached.

Not this scenario: the local repository failed (runbook 4), or a cloud object is corrupt (runbook 12).

## 2. Prerequisites

1. The inventory of what the provider holds: which Targets, which Replicas, which Recovery_Points, and the tier elements that count them (off-site, immutable, copies).
2. The provider credentials CR and the account owner contact.
3. Another place that can host a copy: a second provider account, another site or a removable medium. The credentials for it are separate from the Hub's.
4. The Recovery_Code if the cloud copy is client-side encrypted (the baseline for cloud copies, tier row 10).

## 3. Ordered steps

1. **Run CB-1.** Freeze pruning, retention changes and lifecycle rules at the provider, so that a recovered account does not expire data. Pause scheduled uploads to the unreachable Target so that they do not queue endlessly.
2. **Confirm the local state.** The local Replicas, Catalog and local Backup_Repository are unaffected. Run the health view. Verify that no asset depends on the cloud for its **minimum** copy count.
3. **Report the effect on protection.** A Target that is unreachable beyond the offline grace stops counting. The off-site and the immutable elements fall for the assets that relied on it. The compliance state falls to meets minimum or below minimum by the tier row. The Ecosystem does not claim disaster protection while the off-site copy is not counted (ER-15). The user sees the limiting element.
4. **Decide by sub-case.**
   - *(a) Temporary.* Wait for the offline grace and the Time_At_Risk escalation. Do nothing destructive. Go to step 8 when the provider returns.
   - *(b) Long or permanent.* Continue with step 5.
   - *(c) Combined.* Use any other source by CB-2 (another off-site copy, a local point, Devices). If the cloud copy was the only off-site source, the recovery of the other runbook is limited to what remains. Record the loss as an accepted gap.
5. **Create a replacement off-site copy.** Set up a second Target with separate credentials and a separate account, with client-side encryption before data leaves the site (tier row 10). Seed it from a verified local source: a Replica or the local repository. Do not seed it from the unreachable provider.
6. **Restore the element.** Upload, then verify by reading back and comparing checksums, as the tier requires (backup architecture, section 5). A claim that the new Target is off-site, immutable or versioned stays Declared until probed.
7. **Close the old Target.** For a permanent loss, remove the Target from the Policy only after the replacement is Verified. Withdraw the old credentials CR. Do not delete the old provider data or account if it is only temporarily blocked.
8. **When the provider returns.** Run a verification pass on the returned Target: existence and size, then a checksum read of a sample and then a full pass at the tier cadence. Check that no object changed or expired while it was away. Resume uploads. The Target counts again only after its claims are re-verified.
9. **Run CB-4.**

## 4. Validation steps

| # | Check | Pass condition |
|---|---|---|
| 1 | Local protection | Assets meet their tier minimum from local Replicas and the local repository. |
| 2 | Off-site element | Each asset's off-site element is met by a Verified copy, or reported as not met with the reason. |
| 3 | Replacement | The new Target passes the read-back checksum verification. Its credentials are not on the Hub's administrative account. |
| 4 | Returned Target | After the provider returns, a verification pass finds no unexplained missing or changed object. |
| 5 | Encryption | The cloud copy is encrypted before upload. The key recovery for it is VALIDATED. |
| 6 | Report | The compliance state and the limiting element are reported per asset. |

## 5. Expected RPO and RTO (Assumptions)

| Case | Standard RPO / RTO | Important RPO / RTO | Critical RPO / RTO | Label |
|---|---|---|---|---|
| (a) Temporary outage, local copies healthy | RPO 0 for live data. No service interruption. The off-site copy lags by the outage duration | Same | Same | The provider's recovery time is not under the Ecosystem's control |
| (b) Re-establish an off-site copy elsewhere (objective, unchanged. Met only for the library sizes in the note below) | Within 7 days of an available Target | Within 48 hours | Within 24 hours | A-D04 (RM-F4) |
| (c) Cloud copy needed as a source for another runbook and unreachable | Recovery is limited to the other sources. If none, **no recovery** | Same | Same | See runbook 8 |

**Model result for case (b) (RM-F4, task 21.8).** Seeding a new Target over the uplink takes the times of M12, M13 and M8 ([matrix section 6.10](../../10-validation/rpo-rto-matrix.md#610-scenario-10-cloud-provider-unavailable)). In the base case the Critical subset meets 24 hours up to Large (14.3 hours) and misses it for Very Large (3.0 days). The Critical and Important subset meets 48 hours up to Medium (11.8 hours) and misses it for Large (2.3 days) and Very Large (11.7 days). The full copy meets 7 days up to Medium (2.4 days) and misses it for Large (11.6 days) and Very Large (58.0 days). In the high case only Small meets the Critical target (19.6 hours) and the full-copy target (5.4 days), and the Critical and Important subset misses 48 hours from Small upward. The objectives are not weakened and the gap is open for the other sizes ([overview, A-D04](./00-overview.md#61-assumptions)).

No RTO is promised for the provider's own recovery. The RTO of case (b) depends on upload bandwidth, which is an Assumption of the Capacity_Model.

Topology effect: topologies A to E can hold a local-only baseline and are unaffected when no cloud Target exists. Topology F is the cloud topology: the cloud is an addition and never a sole authoritative destination (failover document, section 7). The loss of the provider therefore removes an off-site and possibly an immutable copy, and does not remove authority. In topology D or E, the independent repository or a second site continues to serve.

## 6. Rollback

- **A replacement Target is additive.** To stop, leave the new Target unused. Nothing is deleted.
- **A paused schedule** resumes when the user releases it.
- **Removal of the old Target from the Policy** is not rolled back automatically. The Target is added again as a new Target and its claims are re-verified.
- **Withdrawn credentials** are not reissued. New credentials are created.

## 7. Related documents and residual risk

- [Failover, fenceable and non-fenceable targets](../../06-storage/failover.md), [storage architecture, targets and claims](../../06-storage/storage-architecture.md), [backup architecture](../backup-architecture.md).
- **Residual risk.** A provider account lock or provider failure can remove the off-site copy with no warning. A provider's location is one site unless Verified otherwise. Provider immutability is an Unverified claim (UC-S01), so credential isolation is the barrier that the design relies on.
