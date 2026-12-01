# MVP Evaluation

| Field | Value |
|---|---|
| Title | MVP Evaluation |
| Status | Draft |
| Version | 0.2.0 |
| Last updated | 2026-11-30 |
| Linked requirements | [R19](../../.kiro/specs/personal-media-ecosystem/requirements.md) (19.9, 19.10) |

## 1. Purpose and inputs

This document compares the two candidate first releases and the two possible orderings of backup and multi-node replication. It answers Requirement 19.9 and 19.10.

- **MVP_A**: Local Library plus One Hub.
- **MVP_B**: Local Library plus Multi-Node Protection.

The phase contents, dependencies and complexity ratings come from the [roadmap](./roadmap.md). The roadmap fixes the ordering of Requirement 19.1: Phase 03 (versioned backup, recovery and disaster recovery baseline) comes before Phase 04 (multi-node replication, scrubbing, repair and failover). This document does not change that order. It evaluates it.

All ratings here are relative judgments. They are Assumptions, not measurements. The complexity labels are the roadmap labels (A-RP00 to A-RP04, [roadmap section 2](./roadmap.md#2-complexity-rubric-and-assumptions-requirement-193)). No calendar date, duration or currency amount appears. "Cost" means relative cost drivers (nodes, storage targets, test sets, operating effort), ranked against each other.

## 2. Phase dependencies (Requirement 19.9)

### 2.1 Phases each candidate needs, under the ordering of Requirement 19.1

| Phase | Name | Complexity (roadmap) | MVP_A | MVP_B |
|---|---|---|---|---|
| 00 | Architecture, Governance, Security Foundations and Key-Management Design | M, Medium | Needed | Needed |
| 01 | Local Media Foundation | L, Medium | Needed | Needed |
| 02 | Device Synchronization, Controlled Ingestion, Protection_Receipt and Interim Independent Protection | L, Low | Needed | Needed |
| 03 | Versioned Backup, Recovery and Disaster Recovery Baseline | XL, Low | Needed (see 2.2) | Needed |
| 04 | Multi-Node Replication, Integrity Scrubbing, Repair and Failover | XL, Low | Not needed | Needed |

- **MVP_A depends on Phases 00 to 03.** This is the statement in [roadmap section 1](./roadmap.md#1-purpose-and-reading-guide).
- **MVP_B depends on Phases 00 to 04.** Phase 04 depends on Phase 03, so MVP_B contains MVP_A.
- Neither candidate needs Phase 05 to 08. Phase 06, 07 and 08 can follow either one ([roadmap section 3.2](./roadmap.md#32-phase-dependency-table)). Phase 05 depends on Phases 00 to 04, so it follows MVP_B.
- Key management: K1 is a Phase 02 gate and K2 is within Phase 03. K3 (multi-node rotation) is in Phase 04. MVP_A therefore needs K1 and K2. MVP_B also needs K3 ([roadmap section 6](./roadmap.md#6-key-management-placement-requirement-195)).

### 2.2 The internal cut A-MVP01 (Phases 00 to 02)

Amendment AM-14 ([amendment log](../10-validation/amendment-log.md)) is authoritative: MVP_A is Phases 00 to 03, and Phases 00 to 02 are the internal cut A-MVP01, not a release of MVP_A. The design document lists MVP_A as Phases 00, 01 and 02. AM-14 supersedes that entry. The cut is a valid internal milestone, with these limits taken from [roadmap section 5.3](./roadmap.md#53-phase-02-device-synchronization-controlled-ingestion-protection_receipt-and-interim-independent-protection):

| Property of the 00-02 cut | Consequence |
|---|---|
| Protection is the Interim_Backup only. | It meets the Standard tier backup row only. It has no Recovery_Point lifecycle and no restore validation. Its restore is reported as "interim copy, restore tested", never "validated". |
| No Protection_Receipt for Important and Critical assets. | Device cleanup for those tiers does not exist. The Device keeps its copy. |
| K2 and the disaster recovery runbook drills do not exist yet. | No key-recovery drill and no proven disaster recovery runbook. |

The 00-02 cut still satisfies Requirements 19.6 and 19.7, because valuable media is ingested only when a qualifying Interim_Backup exists. This document uses Phases 00 to 03 as the MVP_A definition, because the roadmap does so and because it is the first cut that has a validated restore path. The 00-02 cut is called "MVP_A early cut" or "A-MVP01" where it matters. Phase 02 cleanup rules are unchanged: Device cleanup for Important and Critical media does not exist before Phase 03.

## 3. Comparison of MVP_A and MVP_B (Requirement 19.9)

| Dimension | MVP_A (Phases 00 to 03) | MVP_A early cut (Phases 00 to 02) | MVP_B (Phases 00 to 04) |
|---|---|---|---|
| User value | A single Hub with controlled ingestion, Device cleanup for all tiers, versioned backup and tested restore. The user can recover from deletion, corruption, ransomware and Hub loss. | Same convenience (ingest, sync, Device cleanup for Standard tier). Recovery is from the Interim_Backup only. | Everything in MVP_A, plus Replicas on several nodes: availability when one node is down, verified repair of silent corruption, and controlled failover. |
| Value not delivered | Availability during Hub failure. Recovery takes a restore from the backup (runbooks 01, 02). | Same as MVP_A, plus no validated restore. | None of the Phase 05 to 08 value (other platforms, organization, AI, Vault user experience). |
| Data-protection level | One live copy plus versioned, independent, restore-validated Recovery_Points. Protects against deletion, corruption and ransomware if the repository passes the isolation probes. A site loss is covered only if a Backup_Repository is off-site. | One live copy plus one independent Interim_Backup copy. Protects against Hub loss and propagated deletion. No versioning, no validation. | MVP_A protection plus verified Replicas. Adds protection against single-node loss and silent corruption of one copy. A Replica is never counted as the backup (INV-007, INV-015). |
| Risk if shipped alone | Medium. Remaining exposure is the Hub as the single live copy, and the time to restore after Hub loss. Requirement 19.7 is met by the backup, not by redundancy. | Medium to high. Important and Critical media have no validated recovery chain. Restore has been tested on a sample but the claim is limited. | Lower exposure in operation. Higher delivery risk: more unverified claims and two XL phases must pass before anything ships. RK-C01 (ordering) applies. |
| Complexity | XL at Phase 03 (Low confidence). First enforcement of 6 Critical Invariants in Phase 02 and 10 in Phase 03. | L at Phase 02 (Low confidence). 6 Critical Invariants first enforced. | XL at Phases 03 and 04 (Low confidence). Adds 7 Critical Invariants in Phase 04 (17 in Phases 03 and 04 together, after the 6 of Phase 02). Adds the failover matrix of nine scenarios and failure-injection tests. |
| Cost drivers (relative) | One Hub, one Backup_Repository target (local disk or remote), a K1 and K2 key process, restore drills. | One Hub, one Interim_Backup target. Lowest of the three. | MVP_A drivers plus at least two more Storage_Nodes, a standby for the Catalog, node enrollment, scrub load, K3 rotation, and the failover test set. Highest of the three. |
| Operating burden on the user | Run and check backup and drills. | Check the Interim_Backup. | Run, monitor and update several nodes. Understand health states and the failover steps. |
| Main exit evidence | 02-A1 to 02-A12, 03-A1 to 03-A10 | 02-A1 to 02-A12 | MVP_A evidence plus 04-A1 to 04-A8 |

### 3.1 Reading of the comparison

1. **MVP_A is the smaller commitment and still safe.** Its protection rests on one mechanism that the roadmap fully specifies and tests (the Phase 03 baseline). Nothing in MVP_A relies on replication.
2. **MVP_B adds availability, and little protection that MVP_A lacks.** Replicas protect against single-node loss and silent corruption. The backup already protects against deletion, corruption, ransomware and Hub loss in MVP_A. The extra protection of MVP_B is narrower than its extra complexity (two XL phases in a row, Low confidence in both).
3. **The early cut of MVP_A is an acceptable internal milestone, not a recommended release for users with Important or Critical media.** It has no validated recovery path for those tiers and no cleanup for them.
4. **MVP_B is not a different product line.** It is MVP_A plus Phase 04. Choosing MVP_A first costs no rework for MVP_B, because Phase 04 builds on the backup baseline and uses the backup as the fallback repair source.

### 3.2 Conditions that would change this reading

| Condition | Effect on the reading |
|---|---|
| The user already runs several nodes (for example a NAS and a second PC) at the first release. | Value of MVP_B rises. The cost drivers of MVP_B are already paid for. The order of phases does not change. |
| Hub downtime is not acceptable to the user (availability needed). | MVP_A's restore time becomes the main gap. Phase 04 moves from "later" to "next", after Phase 03. |
| Phase 03 or Phase 04 measurements (A-111, A-112, A-113, A-135) show larger effort than the Low-confidence ratings assume. | MVP_A's advantage over MVP_B grows. |
| The Phase 02 exception path for K1 is used ([roadmap section 6](./roadmap.md#6-key-management-placement-requirement-195)). | The early cut of MVP_A carries a "plaintext by declared exception" label. MVP_A (Phase 03) is unaffected, because the exception closes at Phase 03 entry. |

## 4. Ordering comparison (Requirement 19.10)

### 4.1 The two orderings

| Ordering | Sequence | Source |
|---|---|---|
| **Order B-first** (independent backup before advanced multi-node replication) | 02 Interim protection, then 03 backup and DR baseline, then 04 multi-node replication | The approved ordering in Requirement 19.1 and the roadmap |
| **Order R-first** (multi-node replication before backup) | 02 Interim protection, then multi-node replication, then backup and DR baseline | The alternative that Requirement 19.10 asks to compare. Raised in review finding RF-14 and open question OQ-09 ([requirements review](../requirements-review.md)). |

In both orderings Phase 00, 01 and 02 come first. Phase 02 keeps the Interim_Backup in both, so valuable media is never held by one Hub alone (Requirement 19.7). The question is what happens after Phase 02.

### 4.2 Comparison on dependency

| Aspect | Order B-first | Order R-first |
|---|---|---|
| What multi-node replication depends on | Phases 00, 01, 02, 03. Phase 04 uses VALIDATED Recovery_Points as the fallback repair source and K1 and K2 key records ([roadmap section 3.3](./roadmap.md#33-mechanism-check)). | Phases 00, 01, 02 only on paper. In practice it needs a repair source for the case where all Replicas are bad. That source is the Phase 03 backup, which does not exist yet. |
| Rule 19.4 (no capability depends on a later mechanism) | Met. | **Broken** for repair fallback, for any Replica counted as protection of Important and Critical tiers, and for K2 (rotation after revocation across nodes needs K2 first). The phase would need either a temporary substitute or a scope cut. |
| Rule 19.8 (backup baseline before relying on replication) | Met by construction. | **Broken** by definition. The ecosystem would rely on replication as its primary resilience before the baseline exists. |
| Device cleanup for Important and Critical tiers | Enabled at Phase 03, before any Replica logic. | Needs a VALIDATED Recovery_Point chain, so it waits for the late Phase 03. Replicas do not satisfy the receipt rule (INV-007, INV-015). |
| Where the Phase 03 and Phase 04 work meets | Phase 04 adds to a stable backup. The Backup_Subsystem stays unchanged. | Phase 03 must be retrofitted onto a running replicated deployment: the backup must read from a consistent source that now has an epoch and a failover mechanism (consistent cut across nodes). Phase 03 gets harder. |

### 4.3 Comparison on cost

| Cost driver | Order B-first | Order R-first |
|---|---|---|
| Delay to the first multi-node deployment | Higher. Phase 03 (XL) comes first. | Lower for the first deployment. |
| Delay to the first validated restore | Lower. The earliest. | Higher. The restore path arrives after the multi-node system. |
| Rework | Low. Each phase is built once on its stated dependencies. | High. A temporary repair-source substitute is built and then replaced. Phase 03 changes to fit multi-node cut semantics. The Phase 04 protection claims (04-A8) must be rewritten. |
| Test cost | Phase 04 tests reuse Phase 03 restore results. | Failover and corruption tests need their own recovery fallback. Failure-injection runs happen with no clean fallback. |
| Hardware and operating cost before the first release | Lower. One Hub and one repository suffice until Phase 04. | Higher. Several nodes must exist before any validated backup does. |
| Cost of a coordination bug | Bounded. A split-brain merge error or a replication defect can be recovered from a VALIDATED Recovery_Point. | Unbounded in the worst case. A defect that corrupts all Replicas at once has no clean restore point. |
| Chance of a user losing media in the gap | Covered by the Interim_Backup (Phase 02), then by the baseline (Phase 03). | Covered by the Interim_Backup, but only the Standard tier. Important and Critical media wait for a baseline that arrives last. |

### 4.4 Summary table

| Criterion | Order B-first | Order R-first |
|---|---|---|
| Dependency correctness | Correct | Violates 19.4 and 19.8 |
| Delay to multi-node availability | Longer | Shorter |
| Delay to validated recovery | Shorter | Longer |
| Rework | Low | High |
| Worst-case loss exposure | Bounded by a validated Recovery_Point | Unbounded if a coordination bug hits all Replicas |
| Hardware needed before first release | Lower | Higher |

## 5. Recommendation and confidence

**Recommendation.** Keep the ordering of Requirement 19.1: independent backup (Phase 03) before advanced multi-node replication (Phase 04). Release incrementally in this sequence:

1. **MVP_A** after Phase 03 as the first user release. The Phase 02 milestone is an internal checkpoint (the early cut of MVP_A), and it is released only to users whose media is Standard tier.
2. **MVP_B** after Phase 04 as the second release. It adds availability and verified repair on top of the backup baseline.

| Item | Confidence | Basis |
|---|---|---|
| Order B-first is safer than Order R-first | **High** | The result follows from dependency analysis and from Requirements 19.4 and 19.8, not from estimates of effort. Order R-first has a capability that depends on a mechanism in a later phase. The loss-bounding argument (a VALIDATED Recovery_Point exists when replication fails) does not depend on any number. |
| MVP_A is the better first release than MVP_B | **Medium** | It depends on the user having no immediate need for multi-node availability (section 3.2) and on the cost ranking, which rests on Low-confidence complexity ratings (A-RP03, A-RP04). |
| Relative cost ranking (MVP_A below MVP_B, early cut below MVP_A) | **Medium** | The ranking is robust. The size of the gaps is not known. Phase 03 and Phase 04 are both XL with Low confidence. |
| Overall recommendation | **High** for the ordering, **Medium** for the choice of first release | |

What would lower the confidence: a measured result that Phase 03 is much larger than Phase 04 for the intended deployment, or an Approved scope in which Hub downtime is unacceptable (section 3.2). Neither changes the ordering, because rule 19.4 is a dependency rule and not a cost rule. They would change only how soon Phase 04 starts after Phase 03.

## 6. Assumptions used

| ID (proposed) | Statement | Confidence |
|---|---|---|
| A-MVP01 | MVP_A is Phases 00 to 03. The early cut (Phases 00 to 02) is an internal milestone. | Medium |
| A-MVP02 | The extra data protection of MVP_B over MVP_A is limited to single-node loss, availability and repair of silent corruption in one copy. | Medium |
| A-MVP03 | The cost ranking is early cut, then MVP_A, then MVP_B. The gaps are unknown. | Medium |
| A-MVP04 | The user does not need multi-node availability at the first release. | Low |

These identifiers are registered in the [assumptions log](../10-validation/assumptions-log.md#213-roadmap-a-rp-mvp-evaluation-a-mvp-and-adr-basis-a-adr) (task 16).

## 7. Open items

- The design document states MVP_A as Phases 00, 01 and 02 and the roadmap states Phases 00 to 03. This document keeps both and defines MVP_A as 00 to 03 with an early cut. The Reviewer should confirm one definition, and the design table should then be aligned in a later amendment.
- A-MVP01 to A-MVP04 are registered in the assumptions log (task 16).
- Replace the relative cost ranking with Capacity_Model figures when measurements of A-111, A-112, A-113 and A-135 exist.

## 8. Requirement coverage

| Requirement | Where addressed |
|---|---|
| 19.9 | Sections 2 and 3 (phase dependencies, value, risk, data protection, complexity, cost) |
| 19.10 | Sections 4 and 5 (cost and dependency comparison of both orderings, recommendation, confidence) |
