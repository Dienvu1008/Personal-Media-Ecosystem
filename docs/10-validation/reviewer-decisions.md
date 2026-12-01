# Reviewer Decisions

| Field | Value |
|---|---|
| Title | Reviewer Decisions |
| Status | Draft |
| Version | 0.1.1 |
| Last updated | 2026-11-30 |
| Linked requirements | [R25](../../.kiro/specs/personal-media-ecosystem/requirements.md) (25.2, 25.4), [R10](../../.kiro/specs/personal-media-ecosystem/requirements.md) (10.3), [R12](../../.kiro/specs/personal-media-ecosystem/requirements.md) (12.21, 12.22, 12.23), [R9](../../.kiro/specs/personal-media-ecosystem/requirements.md) (9.11), [R21](../../.kiro/specs/personal-media-ecosystem/requirements.md) (21.1) |

## 1. Purpose

While producing the design, five defects DD-01 to DD-05 were found in the approved `requirements.md`. `requirements.md` has not been modified. Each item below is a deviation proposal. The Reviewer must give a decision on each item. On 2026-12-01 the Reviewer approved all five items through chat. Each design deviation is now an approved decision, recorded in section 4 and in the [amendment log](amendment-log.md) (AM-09 to AM-13).

Source: section "Requirements Defects and Proposed Deviations" in the [design document](../../.kiro/specs/personal-media-ecosystem/design.md).

Open items are kept apart from the approved set. DD-06 (task 21.10) is a Reviewer confirmation requested in [restore-and-protection-policy](../07-backup-recovery/restore-and-protection-policy.md) section 10, item 1. It is not a design deviation, it is **Pending Reviewer decision**, and it is in [section 5](#5-open-items-pending-reviewer-decision). No amendment identifier exists or is reserved for it.

## 2. Summary

| ID | Requirement(s) | Topic | Status |
|---|---|---|---|
| DD-01 | 10.3, 12.21-12.23 | Authority between the tier table and the 3-2-1-1-0 rule | Approved 2026-12-01 |
| DD-02 | 9.11, 12 | Recovery_Point states referenced but not listed in Requirement 9 | Approved 2026-12-01 |
| DD-03 | Appendix C (INV-029 to INV-034), 16.4 | Overlapping candidate invariants | Approved 2026-12-01 |
| DD-04 | 19.1, 19.5, Appendix F (AM-04) | Phase 02/03/04 ordering (no deviation) | Approved 2026-12-01 |
| DD-05 | 21.1 vs 21.4 | Placement of Requirement 13 and 26 outputs | Approved 2026-12-01 |

Open item, not part of the approved set above:

| ID | Requirement(s) | Topic | Status |
|---|---|---|---|
| DD-06 | 12.21, 12.22, 12.23 | Important and Critical assets below minimum on tier row 3 during Phase 02 | **Pending Reviewer decision** |

## 3. Items

### DD-01: Authority between tier table and 3-2-1-1-0 rule

- **Status:** Approved 2026-12-01
- **Requirements:** 10.3, 12.21, 12.22, 12.23
- **Defect:** The tier table (10.3) and the 3-2-1-1-0 target/minimum rule (12.21-12.23) both govern per-tier numeric policy. Neither states which one is authoritative for a value present in both, for example copy count.
- **Deviation taken in the design:** 10.3 is the attribute list (what exists per tier). 12.21-12.23 is the value-setting rule (target and minimum per element). The tier table is a single artifact populated by both. Recorded as a candidate Appendix F amendment for Tech Design to confirm.
- **Decision requested:** Confirm or reject this split of authority. If rejected, name the authoritative requirement for values present in both. State whether the candidate Appendix F amendment is accepted.

### DD-02: Recovery_Point states referenced but not listed in Requirement 9

- **Status:** Approved 2026-12-01
- **Requirements:** 9.11, Requirement 12 (Recovery_Point lifecycle)
- **Defect:** 9.11 says the Recovery_Point state machine uses the states of Requirement 12. The six states (RUNNING, TRANSFERRED, VERIFIED, COMMITTED, VALIDATED, INVALID) are not listed inside Requirement 9.
- **Deviation taken in the design:** The six states are reproduced once, in the Data Models section. The Requirement 9 state-machine catalog and the Requirement 12 lifecycle criteria both reference that single definition. No semantic change.
- **Decision requested:** Accept the single-definition approach, or require the states to be listed in Requirement 9 as well.

### DD-03: Overlapping candidate invariants INV-029 to INV-034

- **Status:** Approved 2026-12-01
- **Requirements:** Appendix C (INV-029 to INV-034), 16.4, 28.4
- **Defect:** INV-032 (media without a Catalog entry is quarantined and never deleted automatically) duplicates the protection intent of INV-014 at the replica level and overlaps Requirement 28.4. INV-029 and INV-030 both constrain a client's pre-write obligations and can be read as two instances of one rule: no premature local action without server-confirmed state.
- **Deviation taken in the design:** Per Reviewer decision 4, genuine duplicates are merged. Each merge is recorded in the amendment log pattern (Appendix F style) in the Governance section of the design. The six candidates are not kept as independent items. INV-001 to INV-028 text is untouched.
- **Decision requested:** Confirm which candidates are genuine duplicates and may be merged (at minimum INV-032 against INV-014, and INV-029 against INV-030). Confirm the merge records in the amendment log.

### DD-04: Phase ordering for Phases 02, 03 and 04

- **Status:** Approved 2026-12-01 (confirmation only; no deviation taken)
- **Requirements:** 19.1, 19.5, 19.8, Appendix F (AM-04)
- **Defect:** None found. 19.1 lists Phase 02 as "Protection_Receipt and Interim Independent Protection" and Phase 03 as "Versioned Backup, Recovery and Disaster Recovery Baseline", which matches AM-04. 19.8 reads naturally only if Phase 04 is replication, which 19.1 also states. Recorded only because the original review (RF-14) discussed a possible swap.
- **Deviation taken in the design:** None. AM-04 is treated as correct as written.
- **Decision requested:** Confirm that AM-04 and the 19.1 ordering stand, and that RF-14 is closed.

### DD-05: Directory placement of Requirement 13 and 26 outputs

- **Status:** Approved 2026-12-01
- **Requirements:** 21.1, 21.4
- **Defect:** 21.1 lists `04-media` and `05-synchronization` as top-level directories. No requirement places the Device Synchronization design (Requirement 26) or the media discovery and management design (Requirement 13) into them, as 9.1 and 10.1 do for the domain model and storage.
- **Deviation taken in the design:** Requirement 26 output goes to `docs/05-synchronization`. Requirement 13 output goes to `docs/04-media`. The assignment is recorded in the Documentation Index design. `requirements.md` is unchanged.
- **Decision requested:** Confirm these two placements, or name different directories.

## 4. Decision log

Recorded on the Reviewer's chat answer Approve all design deviations. Do not edit `requirements.md` or the design as part of recording a decision. Raise an amendment instead.

| ID | Decision (Approved / Rejected / Modified) | Reviewer | Date | Notes |
|---|---|---|---|---|
| DD-01 | Approved | Reviewer (via chat) | 2026-12-01 | Split of authority accepted: 10.3 lists attributes, 12.21-12.23 sets values, one tier table. Amendment AM-09. |
| DD-02 | Approved | Reviewer (via chat) | 2026-12-01 | Single definition of the six states in the Data Models section. Amendment AM-10. |
| DD-03 | Approved | Reviewer (via chat) | 2026-12-01 | Merges accepted as recorded in AM-06 to AM-08. Amendment AM-11 records the confirmation. |
| DD-04 | Approved | Reviewer (via chat) | 2026-12-01 | AM-04 and the 19.1 ordering stand. RF-14 closed. Amendment AM-12. |
| DD-05 | Approved | Reviewer (via chat) | 2026-12-01 | R26 output in `docs/05-synchronization`, R13 output in `docs/04-media`. Amendment AM-13. |

Note: DD-06 has no decision yet and therefore has no row in this log. Its status is in [section 5](#5-open-items-pending-reviewer-decision).

## 5. Open items (Pending Reviewer decision)

This section lists Reviewer decisions that are open and bear on the Group G criteria. Nothing here is approved. Section 5.1 holds the item that affects R12.21 to R12.23 directly. Section 5.2 lists open decisions in other registers that touch Group G and says whether each affects R12.21 to R12.23. The statuses of section 5.2 are copied from the [remediation plan](./reviewer-remediation-plan.md) section 9 on 2026-11-30 and are not decided here.

### 5.1 DD-06: Important and Critical assets below minimum on tier row 3 during Phase 02

- **Status:** Pending Reviewer decision
- **Requirements:** 12.21, 12.22, 12.23 (tier table of 10.3, values set under DD-01)
- **Source:** [restore-and-protection-policy](../07-backup-recovery/restore-and-protection-policy.md) section 10, item 1, and section 4.3.
- **Defect or gap:** Tier row 3 (backup) at the Important and Critical tiers needs a VALIDATED Recovery_Point chain. A qualifying Interim_Backup does not meet it. Row 18 allows no exception for row 3 at these tiers. During Roadmap Phase 02 only an Interim_Backup exists, so Important and Critical assets are below minimum on row 3 until Phase 03 provides a VALIDATED chain. Under 12.23 the Ecosystem then reports those assets as below minimum and not as fully protected. The Standard tier is not affected: a qualifying Interim_Backup meets row 3 there.
- **Position taken in the documents:** The text implements option (a) below. It is not a decision of the Reviewer.
- **Decision requested:** Choose one of the options.
  - (a) Confirm that this is intended: Important and Critical assets are reported below minimum during Phase 02.
  - (b) Allow a qualifying Interim_Backup to meet row 3 at the Important and Critical tiers. This needs a change to the tier table (row 3 and the row 18 exception rule) and a recorded reason and residual risk under 12.22. It would be recorded through the amendment log.
- **Related, not decided here:** tier values A-104 to A-108 and A-R01 to A-R05 are Assumptions awaiting the Capacity_Model and benchmark tasks (restore-and-protection-policy section 10, item 2). They are not Reviewer decisions.

### 5.2 Other open decisions that touch Group G

| Decision | Where | Status | Affects R12.21 to R12.23? |
|---|---|---|---|
| RD-05 (D-05): guarded RUNNING and TRANSFERRED to INVALID, with D-05a-2 to D-05a-4 and LD-1 to LD-6 | [remediation plan](./reviewer-remediation-plan.md) section 9; [rd-05-guard-comparison](./rd-05-guard-comparison.md) | Open. D-05a-1 (guard structure G1 as baseline) is Decided. AM-16 is reserved and not created. | No. It affects R12.8 to R12.15 and R12.27 (checks G-03, G-04, G-10). The G-07 assessment ([group-G-H](./acceptance-assessment/group-G-H.md) section 4.3) classifies it as outside R12.21 to R12.23. |
| O2-1 to O2-5: capacity gap of the Critical 1-hour Backup RPO and the wording of Requirement 12.10 | [remediation plan](./reviewer-remediation-plan.md) section 9; [rd-05-capacity-gap](./rd-05-capacity-gap.md) | Open | Not by its own text. It concerns the Critical Backup RPO of 1 hour in the tier table. It is not an element of the 3-2-1-1-0 model of 12.21. |
| ADR-026 (RD-02, D-02 Decided: the ADR was written without selecting a library) | [ADR-026](../11-decisions/ADR-026.md) | ADR-026 is Proposed with Confidence Low. No library is selected, so the selection is open. | No. |