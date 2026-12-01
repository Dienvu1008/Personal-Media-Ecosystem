# Risk Disposition Proposal

| Field | Value |
|---|---|
| Title | Risk Disposition Proposal |
| Status | Draft |
| Version | 0.2.0 |
| Last updated | 2026-11-30 |
| Linked requirements | [R20](../../.kiro/specs/personal-media-ecosystem/requirements.md) (20.1, 20.5), [R24](../../.kiro/specs/personal-media-ecosystem/requirements.md) (24.6) |

### Revision history

| Version | Date | Change |
|---|---|---|
| 0.1.0 | 2026-11-30 | First disposition report for the 26 High risks, with a recommended disposition per risk and counts by recommendation. |
| 0.2.0 | 2026-11-30 | Rewritten as a complete proposal (task 21.5). Every entry has the same fields, including existing controls split into documentary and code-dependent, residual risk, owner, reassessment trigger and the exact Reviewer question. Counts by recommendation and the "accept with conditions" label are removed, because the Reviewer decides each risk individually. Adds the RK-O01 taxonomy analysis, evidence for the RK-T05 and RK-C01 rating proposals, ADR-026 traceability for RK-S02, and the list of register reference fixes (section 7). |

## 1. Status and scope

This document supports decision D-09 of the [reviewer remediation plan](./reviewer-remediation-plan.md) (section 9). It gives, for each of the 26 High-exposure risks of the [risk register](./risk-register.md), the information the Reviewer needs to decide that risk.

- **Nothing is accepted.** Every entry has Reviewer acceptance **Pending**. A proposal is the Author's suggestion and is not a decision. Only the Reviewer records acceptance, in [risk-register section 3](./risk-register.md#3-exposure-summary-and-reviewer-acceptance) and in [reviewer-decisions](./reviewer-decisions.md).
- **Each risk is decided on its own.** No entry depends on another entry being accepted, and this document proposes no batch acceptance. Where one open decision (for example RD-05) touches several risks, each entry repeats the question that applies to it.
- **Ratings are the Author's judgment** (task 13.8, TM-A2). The Reviewer has not confirmed them. A different rating is a proposal only (section 4.6). **No register rating is changed.**
- **No Critical band is created.** Section 4.7 gives the evidence and the options. Creating a band needs the Reviewer's approval.
- Documentation only. The files edited by this task are listed in section 7.

### 1.1 Scale and terms

Scale (from [register section 1.1 and 1.2](./risk-register.md#1-how-to-read-this-register)): likelihood Low 1, Medium 2, High 3. Impact Low (inconvenience or rework), Medium (loss of a capability or a missed target), High (loss of user data, loss of confidentiality or a failed phase exit). Exposure is likelihood times impact. Exposure 6 or 9 is the High band, 3 or 4 Medium, 1 or 2 Low. Detectability does not change exposure.

| Term | Meaning |
|---|---|
| Documentary control | Text that exists now (a rule, design, runbook, test plan, policy, **Accepted** ADR, Active or Adopted Invariant). It lowers a risk only if later phases implement it. It is a design decision, not evidence that the behavior works. |
| Code-dependent control | A test, drill, benchmark or enforced gate that exists only once a later Roadmap_Phase delivers code. **None exists today.** The roadmap criterion that would create it is named. |
| Not counted | **Proposed** ADRs (ADR-001, 002, 006 to 012, 014, 018, 023 and ADR-026) and any unadopted proposal. They record an intention. I do not count them as controls. |
| Owner | The role from [register section 1.3](./risk-register.md#13-owner-roles) plus the module that carries the behavior ([design module catalog](../../.kiro/specs/personal-media-ecosystem/design.md)). The Blueprint names roles and no persons. Assigning a person is outside this document. |
| Exit criterion | A roadmap acceptance criterion (for example 02-A9) or, where none exists, a criterion that I propose and that needs a Reviewer-approved roadmap amendment. |

## 2. Verification of the High-exposure set

I recomputed exposure from the L and I columns of register section 2 (not from the section 3 summary).

| Category | High-exposure risks | Count |
|---|---|---|
| Technical | RK-T01, T02, T03, T05, T06 | 5 |
| Data loss | RK-D01, D02, D03, D04, D06, D07, D08 | 7 |
| Security | RK-S01, S02, S03, S04, S05, S07 | 6 |
| Platform policy | RK-P01, P02 | 2 |
| Licensing | none | 0 |
| Scope | RK-C01, C03, C04 | 3 |
| Operational | RK-O01, O02, O04 | 3 |
| **Total** | | **26 of 44** |

- **26 is correct:** 25 at exposure 6 and **RK-O01 at exposure 9** (High × High). The other 18 risks are Medium (15) or Low (3). The register section 3 summary agrees with my recomputation for all 44 rows.
- The [final report](./final-report.md) already carries this correction (section 6). The same wrong sentence ("26 risks have exposure 6") may remain in older text of other documents. I did not edit them.
- Register section 1.2 defines no Critical band. Section 4.7 deals with that.

## 3. Summary table

Reviewer acceptance is **Pending for every risk**. "Proposed disposition" is a suggestion, not a decision, and is not a recommendation to accept. Dispositions: **Defer** (residual risk carried to a named phase with an exit criterion), **Mitigate further** (a missing exit criterion is proposed first), **Decide first** (an open Reviewer decision blocks the entry), **Retain** (the risk cannot be reduced by documentation, conditions are proposed). Details are in section 5.

| ID | Title | Category | L | I | Exposure | Proposed disposition | Phase | Owner role (module) | Reviewer acceptance |
|---|---|---|---|---|---|---|---|---|---|
| RK-T01 | Flutter and Rust core cannot reach media, background or native APIs | Technical | Medium | High | 6 | Mitigate further | Phase 01 | Architect (shared core) | Pending |
| RK-T02 | SQLite, FTS5 or sqlite-vec do not scale to Large libraries | Technical | Medium | High | 6 | Defer | Phase 01 | Architect (`catalog-core`) | Pending |
| RK-T03 | Catalog replication too slow or inconsistent for the standby lag bound | Technical | Medium | High | 6 | Defer | Phase 04 | Storage Lead (`replication-engine`) | Pending |
| RK-T05 | Capacity_Model inputs unmeasured, tier RPO and RTO unreachable | Technical | High | Medium | 6 | Decide first | RD-05 O-2, then Phase 01 | Architect (Capacity_Model) | Pending |
| RK-T06 | Mobile background limits stop timely ingestion | Technical | High | Medium | 6 | Defer | Phase 05 | Architect (`sync-engine`) | Pending |
| RK-D01 | Valuable media on one Hub before independent protection | Data loss | Medium | High | 6 | Defer | Phase 02 | Product Owner (`sync-engine`, `backup-engine`) | Pending |
| RK-D02 | Silent corruption goes undetected or spreads | Data loss | Medium | High | 6 | Defer | Phase 04 | Storage Lead (`integrity-repair`) | Pending |
| RK-D03 | Ransomware or operator error reaches Replicas and backup | Data loss | Medium | High | 6 | Defer | Phase 03 | Backup Lead (`backup-engine`) | Pending |
| RK-D04 | A backup exists but cannot be restored | Data loss | Medium | High | 6 | Decide first | RD-05, then Phase 03 | Backup Lead (`backup-engine`) | Pending |
| RK-D06 | Device deletes local copy before receipt, or stale offline submit | Data loss | Medium | High | 6 | Defer | Phase 02 | Product Owner (`sync-engine`) | Pending |
| RK-D07 | Replicas share a hidden failure domain | Data loss | Medium | High | 6 | Mitigate further | Phase 04 | Storage Lead (`replication-engine`) | Pending |
| RK-D08 | Second failure inside the rebuild window | Data loss | Medium | High | 6 | Mitigate further | Phase 04 | Storage Lead (`replication-engine`, `health-observability`) | Pending |
| RK-S01 | Lost or stolen Device keeps access | Security | Medium | High | 6 | Defer | Phase 02 | Security Lead (`security-kernel`) | Pending |
| RK-S02 | Platform has no usable non-exportable key store | Security | Medium | High | 6 | Defer | Phase 02 (K1 gate) | Security Lead (`security-kernel`) | Pending |
| RK-S03 | Decrypted Vault data leaks to platform backup, cache or AI | Security | Medium | High | 6 | Defer | Phase 08 | Security Lead (`security-kernel`) | Pending |
| RK-S04 | Compromised sync credential deletes or shortens backup retention | Security | Medium | High | 6 | Defer | Phase 03 | Backup Lead (`backup-engine`) | Pending |
| RK-S05 | Media parser exploit runs code in Device or Hub process | Security | Medium | High | 6 | Mitigate further | Phase 01 | Security Lead (`security-kernel`, media parsers) | Pending |
| RK-S07 | Face data without consent, or revocation misses restored copies | Security | Medium | High | 6 | Defer | Phase 07 | AI Lead (`ai-scheduler`) | Pending |
| RK-P01 | App-store policy limits media and storage permissions | Platform policy | Medium | High | 6 | Mitigate further | Phase 05 | Product Owner (mobile clients) | Pending |
| RK-P02 | iOS limits make unattended ingestion impossible | Platform policy | High | Medium | 6 | Defer | Phase 05 | Product Owner (`sync-engine`, iOS client) | Pending |
| RK-C01 | Replication built before independent backup | Scope | Medium | High | 6 | Retain | Phase 03 exit, Phase 04 entry | Product Owner (roadmap) | Pending |
| RK-C03 | Roadmap ratings and ordering are Assumptions | Scope | High | Medium | 6 | Retain | Each phase boundary | Product Owner (roadmap) | Pending |
| RK-C04 | Blueprint not validated by an implementation | Scope | High | Medium | 6 | Retain | Phase 01 | Architect (Blueprint) | Pending |
| RK-O01 | No runbook has been executed | Operational | High | High | **9** | Defer | Phase 03 | Operator (`backup-engine`, runbooks) | Pending |
| RK-O02 | User skips scrubs, validation or drills, protection claims go stale | Operational | High | Medium | 6 | Mitigate further | Phase 04 | Operator (`health-observability`) | Pending |
| RK-O04 | Home or WAN throughput lower than assumed | Operational | High | Medium | 6 | Mitigate further | Phase 03 | Operator (`backup-engine`, `replication-engine`) | Pending |

A "Defer" proposal means: if the Reviewer accepts the residual risk for the start of Phase 01, the named phase carries the exit criterion. It does not mean the risk is controlled. Requirement 24.6 needs a recorded Reviewer acceptance for each risk, and that is a decision the Reviewer takes per risk.

## 4. Cross-cutting findings

### 4.1 Nothing in the register is runtime-controlled today

The Blueprint is documentation only (Requirement 23). Every control in this document is documentary. No test, drill, benchmark or gate has run. For each High risk the register's Validation column is a **future** activity. An acceptance now can only mean that the design is adequate to start Phase 01 and that the named phase will produce evidence. It cannot mean that the risk is controlled.

### 4.2 Roadmap exit criteria that do not cover a High risk

I compared the Validation column of each High risk with the exit criteria in the [roadmap](../12-roadmap/roadmap.md). These High risks have a register validation method that **no roadmap criterion requires**. Adding a criterion needs a Reviewer-approved roadmap amendment. I did not edit the roadmap.

| Risk | Missing criterion | Phase |
|---|---|---|
| RK-T01 | A per-platform spike (read the media library, run a background task, call the core). 01-A1 to 01-A5 test other things. | Phase 01 |
| RK-T05 | Measurement of the top-ranked sensitivity inputs (survey of real libraries B-10 and disk-rate calibration B-07 of the [benchmark plan](./sensitivity-benchmark-slo.md)). No criterion requires a measurement. | Phase 01 |
| RK-D07 | Probe tests for host, disk and credential independence per platform. 04-A1 to 04-A8 do not name them. | Phase 04 |
| RK-D08 | Rebuild benchmark per hardware tier and the node-loss scenario. Not in 04-A1 to 04-A8. | Phase 04 |
| RK-S05 | Parser-isolation spike and fuzzing. 01-A1 checks that indexers do not write Originals. It does not test parser isolation. | Phase 01 |
| RK-O04 | Throughput benchmark on the reference profiles. No Phase 02 or Phase 03 criterion requires a measured throughput. | Phase 03 |
| RK-P01 | Store-policy review and pre-submission test. 05-A1 to 05-A4 do not name them. | Phase 05 |
| RK-O02 | Health-model test with stale evidence. 04-A5 covers unknown or critical health, not stale evidence. | Phase 04 |

### 4.3 Reviewer decisions that touch High risks

| Decision | State in the files I read | Risks it touches |
|---|---|---|
| RD-01 and D-01a, MVP_A is Phases 00 to 03 | Recorded as AM-14 (2026-11-30). | RK-D01, RK-C01, RK-C04 |
| RD-02 and D-02a, ADR-026 | [ADR-026](../11-decisions/ADR-026.md) exists. Status **Proposed**, Confidence Low, no library selected. Selection is a Phase 01 or Phase 02 prototype result. D-11 (when ADR-026 is selected and how it gates K1) is open. | RK-S02 |
| RD-03 and D-03a, CG-08 and CG-09 | Recorded as AM-15. Device revocation is in CG-08. | RK-S01 |
| RD-04 and D-04a, date convention | Applied. 19 documents carry unverified future dates ([date-audit](./date-audit.md)). | RK-C03 |
| **RD-05 and D-05a**, INVALID transitions and verification deadline | **Open.** AM-16 is reserved and not created. Open items O-1 (run liveness), O-2 (Critical RPO capacity gap), O-3. | RK-T05, RK-D04, RK-O01, RK-O04 |
| RD-06 and D-06a, "candidate" wording | Applied in task 19.5. I did not see a Reviewer confirmation. | RK-D06 |
| DD-01 to DD-05 | Approved 2026-12-01 via chat (AM-09 to AM-13). The date 2026-12-01 is an unverified future date in the date-audit. | RK-T05 (DD-01), RK-D04 (DD-02), RK-C01 (DD-04) |

### 4.4 The open capacity gap O-2

[rd-05-capacity-gap](./rd-05-capacity-gap.md) tests the step 8 re-read of every manifest object against the Critical RPO of 1 hour (tier table row 15, A-115, Low confidence). Its section 6.1 results, which I read and did not recompute, are:

- Large (reference tier HT-3): `T_verify` 2.34 h (low), 6.95 h (base), 25.84 h (high), which is 2.3, 7.0 and 25.8 times the 1-hour limit.
- Very Large (HT-5): 1.46 h, 4.35 h, 16.15 h.
- Medium (HT-1) also exceeds 1 hour in all three cases (1.25, 3.65, 13.37 h).
- Small (HT-1) passes the necessary test in the low and base cases only.
- Across the other tiers, only Large on HT-5 in the low and base cases passes. No tier passes for Very Large.

All figures have confidence Low. The document keeps the gap open and weakens no RPO. It lists alternatives (a) to (e) and recommends none. The Reviewer decision is open. O-2 is not a register entry. It counts against RK-T05, RK-D04, RK-O04 and, through the runbook content, RK-O01.

### 4.5 ADR and Invariant citation check

All ADR-001 to ADR-026 files exist ([ADR index](../11-decisions/README.md): 13 Accepted, 13 Proposed). Every INV identifier in the register is in the [invariant catalog](../03-governance/invariant-catalog.md). INV-031 and INV-032 are retired and are not cited by a High risk. Findings and their state after this task:

| # | Finding | Affects | State |
|---|---|---|---|
| C-1 | No risk cited ADR-026, although RK-S02 depends on it. | RK-S02 | **Fixed in the register** (section 7). RK-L03 and RK-D05 are not High and are not edited. |
| C-2 | RK-S02 did not name UC-811 to UC-814 (platform key stores). | RK-S02 | **Fixed** (section 7). |
| C-3 | Register section 1.1 said the ADR files are not yet written. All 26 exist. | register 1.1 | **Fixed** (section 7). |
| C-4 | RK-C03 cited ADR-021 (backup retention). A roadmap rating is not a retention decision. | RK-C03 | **Fixed** (link removed, AM-04 and AM-12 named). |
| C-5 | RK-C05 called INV-029 to INV-034 "candidates". AM-08 adopted INV-029, 030, 033, 034. AM-06 and AM-07 retired INV-031 and INV-032. AM-11 confirmed them. | RK-C05 (Low) | **Fixed** (section 7). |
| C-6 | RK-O01 did not cite INV-034. | RK-O01 | **Fixed** (section 7). |
| C-7 | RK-D08 did not cite INV-025. | RK-D08 | **Fixed** (section 7). |
| C-8 | RK-T05 and RK-O04 cite ADR-021 and ADR-025, and no ADR covers capacity. The figures sit in the tier table and [rpo-rto-matrix](./rpo-rto-matrix.md). | RK-T05, RK-O04 | Left as is. Not objectively wrong. |

### 4.6 Rating changes proposed with evidence (register unchanged)

These are proposals for the Reviewer. **The register keeps L High / I Medium for RK-T05 and L Medium / I High for RK-C01.** For the other 24 risks I did not find evidence against the register's ratings. That is not a confirmation. The Reviewer has not rated them.

#### RK-T05: impact Medium to High (exposure 6 to 9)

| Item | Detail |
|---|---|
| Register rating | L High, I Medium, exposure 6. Impact Medium means "a loss of a capability or a missed target". |
| Evidence for a higher impact | (1) [rd-05-capacity-gap](./rd-05-capacity-gap.md) section 6.1: the Critical 1-hour RPO fails the necessary test for Large and Very Large in all three cases, and the gap is 2.3 to 25.8 times for Large and 1.5 to 16.2 times for Very Large. (2) Section 4.3 of that document: Replicas do not cover ransomware, propagated deletion, corruption or site loss, so the shortfall sits in the backup path that those scenarios depend on. (3) Requirement 17.10 says that a result that contradicts the RPO makes the Author revise the topology, the RPO or the RTO. A contradiction in the design text that the Reviewer must resolve before the Phase 03 design is final is closer to the register's "failed phase exit" than to a missed target. (4) The gap exists in the design text, so it does not depend on measurement. |
| Evidence against | (1) The figures derive from Assumptions of Low confidence (A-CM15, A-CM16, A-CM28, A-CM30, A-115). (2) The gap concerns a stated target (Medium in the register's words), not directly user data. (3) It is disclosed, and a Reviewer decision (RD-05 O-2) can resolve it by a design change without a failed phase. (4) No roadmap criterion currently tests the Critical RPO, so "failed phase exit" is not shown. |
| Effect if accepted by the Reviewer | RK-T05 would be the second risk at exposure 9 (with RK-O01). That strengthens the case for a decision on section 4.7. |
| Author's view | The evidence supports raising impact to High only if the Reviewer reads the register's "failed phase exit" to include a tier target that the design cannot reach. I propose it and do not apply it. |

#### RK-C01: likelihood Medium to Low (exposure 6 to 3)

| Item | Detail |
|---|---|
| Register rating | L Medium, I High, exposure 6. |
| Evidence for a lower likelihood | (1) AM-04 (Reviewer decision OQ-09): backup baseline is Phase 03 and multi-node replication is Phase 04. (2) AM-12 (DD-04): the Reviewer confirmed AM-04 and the Requirement 19.1 ordering and closed RF-14. The date 2026-12-01 of AM-12 is an unverified future date in the date-audit, and the approval is recorded as "via chat". (3) Roadmap Phase 04 lists Phases 00 to 03 as dependencies, and [mvp-evaluation](../12-roadmap/mvp-evaluation.md) places the backup in MVP_A. (4) AM-14: MVP_A is Phases 00 to 03, so the first release includes the backup baseline. (5) INV-007, INV-015 and INV-020 state that a Replica is never a backup. |
| Evidence against | (1) The ordering is a plan. Nothing prevents a team from building replication early, and no automated check exists. (2) 04-A8 (a report on an asset with Replicas and no verified backup does not say "protected") can only run after Phase 04 code exists. (3) The scope risk also covers users and developers who treat replication as protection, which an ordering decision does not change. (4) The confirmation settles the plan, and the register's likelihood is about behavior. |
| Effect if accepted by the Reviewer | Exposure 3 is the Medium band. The High set would be 25, and Requirement 24.6 would no longer require a recorded acceptance for RK-C01. The Reviewer may still record one. |
| Author's view | The confirmation reduces the chance that the order is wrong, and does not reduce the chance that it is ignored. The evidence is moderate. I propose Low and do not apply it. |

### 4.7 RK-O01: should exposure 9 be classed Critical?

**Evidence read.**

1. [Requirement 24.6](../../.kiro/specs/personal-media-ecosystem/requirements.md) (line 472): the final report states readiness only when "every open Critical or High risk has a recorded Reviewer acceptance". The roadmap criterion 00-A5 and register section 1.2 use the same words. A grep of `requirements.md` for "Critical or High", "Critical risk" and "risk" with "Critical" finds this one sentence.
2. [Requirement 20.1](../../.kiro/specs/personal-media-ecosystem/requirements.md) lists the fields of a risk (likelihood, impact, detectability and others). No requirement defines a scale, a band or the word Critical for a risk. Requirement 20.5 lists categories only.
3. Register section 1.2 defines exposure 6 or 9 as High, 3 or 4 as Medium, 1 or 2 as Low. A grep of the register for "Critical" finds only the 24.6 wording (section 1.2) and uses of Critical for the Protection_Tier and for tier text in the risk rows. The register has **no Critical band**.
4. "Critical" already has two other meanings in the Blueprint: a Protection_Tier name (Critical tier, 1-hour RPO) and an Invariant severity ([invariant catalog](../03-governance/invariant-catalog.md)). A third meaning for risks would add ambiguity (for example "Critical risk to Critical-tier assets").
5. The gate is the same under every option: any open risk at exposure 6 or 9 needs a recorded Reviewer acceptance. All 26 are in the set whatever the label.
6. RK-O01 is the only exposure 9 in the register. If the RK-T05 proposal (section 4.6) is accepted, there would be two.
7. RK-O01 is certain (no drill has run) and High impact, but it causes harm only when a recovery is needed before a drill. No Hub holds data before Phase 02, and Phase 03 criteria 03-A7 and 03-A8 are the drills.

**Options.**

| Option | What changes | Needs | Consequence |
|---|---|---|---|
| A. Keep two bands (High is 6 or 9) | Nothing. RK-O01 stays High. | Nothing. | 24.6 is met. The top-rated risk is not set apart. The [final report](./final-report.md) already states that RK-O01 is the highest-rated risk. |
| B. Define Critical as exposure 9 by amendment | Register section 1.2 gains a band. RK-O01 (and RK-T05 if raised) is Critical. | **Reviewer approval**, an amendment-log entry (next unused identifier after AM-16, which is reserved for RD-05) and an edit of register section 1.2 and 3. Possibly 24.6 wording and the glossary. | No change to the gate unless the Reviewer adds a stricter rule for Critical, for example acceptance only if the exit criterion is in the next phase. Adds the naming collision of point 4. |
| C. Treat RK-O01 as High with a named note | The Reviewer records RK-O01 separately, with a note that it is the highest exposure, and no band is defined. | Nothing beyond the Reviewer's own decision text. | Same gate. The distinction lives in the decision record. |

**Recommendation.** On this evidence I do not recommend defining a Critical band: it does not change the gate and it collides with two existing uses of the word. Option A or C meets Requirement 24.6. If the Reviewer wants top-exposure risks treated more strictly, option B is the route and **needs Reviewer approval**. I did not create or edit any band.

## 5. Dispositions

Each entry carries Reviewer acceptance **Pending**. "Question" is the exact decision requested. Abbreviations in exit criteria refer to the [roadmap](../12-roadmap/roadmap.md).

### 5.1 RK-T01 Flutter and Rust core cannot reach media, background or native APIs

| Item | Detail |
|---|---|
| Statement | Flutter and the Rust core with UniFFI or flutter_rust_bridge do not give the media, background and native-module access the Ecosystem needs on one or more platforms (UC-001, UC-002, UC-702). |
| Impact, likelihood, exposure | I High, L Medium, D Medium. Exposure 2 × 3 = **6**. Author's judgment. |
| Documentary controls | Core behind a defined contract so the UI can change ([logical-layers](../02-architecture/logical-layers.md)). [technology-evaluation](../01-research/technology-evaluation.md). |
| Code-dependent controls | None exist. Planned: per-platform spike (not required by any Phase 01 criterion, section 4.2). 05-A1 on each added platform (Phase 05). |
| Not counted | ADR-001 and ADR-002 (both Proposed, claims unverified). |
| Residual risk | High. No prototype exists, so the answer is unknown. A failure changes cost and schedule, and forces native UI shells. It does not by itself lose data. |
| Proposed mitigation or deferral | **Mitigate further, then defer to Phase 01.** Add a Phase 01 exit criterion: a recorded spike result for the Phase 01 desktop and Hub targets, with the ADR-001 and ADR-002 revisit conditions checked. Mobile results follow in Phase 05 (05-A1). |
| Owner | Architect; shared core and UI binding. |
| Reassessment trigger | A spike fails on any platform. Either ADR changes status. The supported platform list changes. |
| Question | (1) Do you approve adding a Phase 01 exit criterion for the per-platform spike (roadmap amendment)? (2) Do you accept the residual risk of RK-T01 (exposure 6) for the start of Phase 01 on the condition that this criterion is met in Phase 01? Yes, No or Modify. |
| Reviewer acceptance | **Pending** |

### 5.2 RK-T02 SQLite, FTS5 or sqlite-vec do not scale to Large libraries

| Item | Detail |
|---|---|
| Statement | SQLite with FTS5 and WAL mode does not sustain Catalog concurrency or size for the Large and Very Large Library_Scenarios, and sqlite-vec is too slow or inaccurate at the vector counts (UC-003, UC-704, UC-705). |
| Impact, likelihood, exposure | I High, L Medium, D Medium. Exposure **6**. |
| Documentary controls | Repository interface over the store. Benchmark plan with reference datasets RD-S, RD-M, RD-L and p95 targets ([sensitivity-benchmark-slo](./sensitivity-benchmark-slo.md)). |
| Code-dependent controls | None exist. Planned: 01-A4 (Small scenario, offline), 06-A3 (Medium, p95). No criterion runs the Large scenario. |
| Not counted | ADR-006 (Proposed), including its PostgreSQL fallback. |
| Residual risk | Medium to High. The Small result (01-A4) says little about Large. The Large and Very Large scenarios have no scheduled run, so the problem could appear after Phase 06. The fallback is a design option and has no test. |
| Proposed mitigation or deferral | **Defer to Phase 01.** Exit criterion: 01-A4 met, or the measured value recorded, plus a recorded decision on the phase in which RD-L is run. |
| Owner | Architect; `catalog-core`. |
| Reassessment trigger | 01-A4 measurement. Any Catalog p95 above the SLO. A change of the Large record counts. |
| Question | Do you accept the residual risk of RK-T02 (exposure 6) for the start of Phase 01, on the condition that 01-A4 is met or its measured value recorded, and that the phase for the Large-scenario benchmark is decided in Phase 01? Yes, No or Modify. |
| Reviewer acceptance | **Pending** |

### 5.3 RK-T03 Catalog replication too slow or inconsistent for the standby lag bound

| Item | Detail |
|---|---|
| Statement | Catalog replication to a standby is not fast or consistent enough, so the lag bound (A-C01, A-F02) is exceeded and a promotion loses committed revisions. |
| Impact, likelihood, exposure | I High, L Medium, D Medium. Exposure **6**. |
| Documentary controls | Lag reported in the health model and no automatic promotion above the bound ([catalog-replication](../06-storage/catalog-replication.md), [failover](../06-storage/failover.md)). ADR-022 (Accepted, authority and fencing). INV-019, 021, 022. |
| Code-dependent controls | None exist. Planned: 04-A7 (lag benchmark, Large), 04-A3 (nine failover scenarios). |
| Not counted | ADR-023 (Proposed): the mechanism is chosen by benchmark and is not decided. |
| Residual risk | Medium. The mechanism is undecided. The manual fallback (restore the newest Catalog snapshot) loses the writes after that snapshot. |
| Proposed mitigation or deferral | **Defer to Phase 04.** Exit criterion: 04-A7 (bound met, or result recorded and ADR-023 revised) and 04-A3. |
| Owner | Storage Lead; `replication-engine`. |
| Reassessment trigger | Phase 04 benchmark result. A change of A-C01. ADR-023 status change. |
| Question | Do you accept the residual risk of RK-T03 (exposure 6) for the start of Phase 01, on the condition that 04-A7 and 04-A3 are met in Phase 04? Yes, No or Modify. |
| Reviewer acceptance | **Pending** |

### 5.4 RK-T05 Capacity_Model inputs unmeasured, tier RPO and RTO unreachable

| Item | Detail |
|---|---|
| Statement | Capacity_Model inputs (A-CM01 to A-CM30) are unmeasured, so storage, time and throughput figures are far from real values and the tier RPO and RTO targets (A-115, A-116) are unreachable. |
| Impact, likelihood, exposure | I Medium, L High, D Medium. Exposure 3 × 2 = **6**. **Proposal (section 4.6): I High, exposure 9. Register unchanged.** |
| Documentary controls | Low, base and high cases. Sensitivity ranking and benchmark plan ([capacity-performance-model](./capacity-performance-model.md), [sensitivity-benchmark-slo](./sensitivity-benchmark-slo.md)). [rpo-rto-matrix](./rpo-rto-matrix.md). Tier table as the single artifact (AM-09). ADR-021 and ADR-025 (Accepted) state the policy, and no ADR covers capacity. |
| Code-dependent controls | None exist. No roadmap criterion requires a measurement (section 4.2). |
| Not counted | The benchmark plan is a plan. It has produced no measurement. |
| Residual risk | High. Every input is an Assumption (most with Low confidence). In addition, [rd-05-capacity-gap](./rd-05-capacity-gap.md) shows that the Critical 1-hour RPO cannot be met for Medium, Large and Very Large under the step 8 text, in all three cases for Large and Very Large. This is a design question that measurement cannot settle (the gap holds even in the low case). |
| Proposed mitigation or deferral | **Decide first:** RD-05 open item O-2. Afterwards defer to Phase 01 with a new exit criterion to measure the top-ranked inputs (B-10, B-07) and compare them with the model. I propose no acceptance before O-2 is decided, since the decision may change the Phase 03 design. |
| Owner | Architect; Capacity_Model. Consumers: `backup-engine`, `health-observability`. |
| Reassessment trigger | O-2 decision. First measured value of any A-CM input. A change of A-115 or A-116. A change of the Library_Scenarios. |
| Question | (1) Which alternative (a) to (e) of [rd-05-capacity-gap](./rd-05-capacity-gap.md) section 8, or none, do you choose for O-2? (2) Do you accept the rating change of impact to High (exposure 9)? (3) After (1), do you accept the residual risk of RK-T05 for the start of Phase 01 on the condition that a Phase 01 criterion measures the top-ranked inputs? Yes, No or Modify, for each. |
| Reviewer acceptance | **Pending** |

### 5.5 RK-T06 Mobile background limits stop timely ingestion

| Item | Detail |
|---|---|
| Statement | Mobile platform limits on background execution, power and permissions stop timely Device ingestion and sync (UC-603, UC-600, UC-218, UC-611). |
| Impact, likelihood, exposure | I Medium, L High, D Medium. Exposure **6**. UC-218 is refuted for iOS. |
| Documentary controls | Foreground-assisted ingestion, resumable transfers, user-visible Protection_Receipt status, no promised background timing ([device-sync-and-ingestion](../05-synchronization/device-sync-and-ingestion.md), platform capability matrix). INV-006, 008, 029. |
| Code-dependent controls | None exist. Planned: 05-A4 (overnight ingest of the base-case burst per mobile platform). |
| Not counted | ADR-012 (Proposed). |
| Residual risk | Medium. The design assumes limits and promises nothing, so the loss is delay and a user prompt, not data. INV-029 keeps the Device copy until receipt. Real iOS and Android limits are untested. |
| Proposed mitigation or deferral | **Defer to Phase 05.** Exit criterion: 05-A4. |
| Owner | Architect; `sync-engine`. |
| Reassessment trigger | A platform OS release that changes background rules. First device test. |
| Question | Do you accept the residual risk of RK-T06 (exposure 6) for the start of Phase 01, on the condition that 05-A4 is met in Phase 05? Yes, No or Modify. |
| Reviewer acceptance | **Pending** |

### 5.6 RK-D01 Valuable media on one Hub before independent protection

| Item | Detail |
|---|---|
| Statement | Valuable media accumulates on one Hub before an independent protection path exists, and a Hub failure loses it. |
| Impact, likelihood, exposure | I High, L Medium, D Medium. Exposure **6**. |
| Documentary controls | Interim_Backup definition and gating ([restore-and-protection-policy](../07-backup-recovery/restore-and-protection-policy.md) section 4). Roadmap Phase 02 rules. AM-14 (MVP_A is Phases 00 to 03). INV-002, 016, 025, 029. |
| Code-dependent controls | None exist. Planned: 02-A9 (Hub-loss drill with restore from the Interim_Backup alone), 02-A11 (no valuable-media ingestion without a qualifying Interim_Backup), 02-A4, 02-A10. |
| Not counted | ADR-011 (Proposed). |
| Residual risk | Medium. No Hub ingests data before Phase 02, so no exposure exists in Phase 01. In Phase 02 the Interim_Backup is a daily copy with no versioning or validation (RM-F5 of the rpo-rto-matrix), so the loss window is up to a day. |
| Proposed mitigation or deferral | **Defer to Phase 02.** Exit criterion: 02-A9, 02-A11 and 02-A4. |
| Owner | Product Owner; `sync-engine` and `backup-engine` (Interim_Backup). |
| Reassessment trigger | Any change to the Interim_Backup definition. The first Hub that holds user data. A failed 02-A9. |
| Question | Do you accept the residual risk of RK-D01 (exposure 6) for the start of Phase 01, on the condition that 02-A9, 02-A11 and 02-A4 are met in Phase 02? Yes, No or Modify. |
| Reviewer acceptance | **Pending** |

### 5.7 RK-D02 Silent corruption goes undetected or spreads

| Item | Detail |
|---|---|
| Statement | Silent corruption on a disk or share goes undetected or is copied into other Replicas and backups (UC-S21, UC-S22, UC-402). |
| Impact, likelihood, exposure | I High, L Medium, D **Low**. Exposure **6**. Low detectability means it can stay hidden. |
| Documentary controls | Checksum on read and on scrub, scrub cadence by tier (A-112), a corrupted Replica is never a source ([replication-integrity-health](../06-storage/replication-integrity-health.md)). ADR-019 and ADR-020 (Accepted). INV-013, 018, 023, 026. |
| Code-dependent controls | None exist. Planned: 04-A1, 04-A6 (corruption injection per node platform), scrub benchmark against A-135. |
| Not counted | None. |
| Residual risk | Medium to High. Until Phase 04 no scrub runs. Before then the only recovery path is the Phase 03 backup, which has the same checksum basis. Every claim in UC-S21, S22 and 402 is unverified. |
| Proposed mitigation or deferral | **Defer to Phase 04.** Exit criterion: 04-A1 and 04-A6. |
| Owner | Storage Lead; `integrity-repair`. |
| Reassessment trigger | Any checksum mismatch found in testing. A measured corruption rate that differs from the model. |
| Question | Do you accept the residual risk of RK-D02 (exposure 6, low detectability) for the start of Phase 01, on the condition that 04-A1 and 04-A6 are met in Phase 04? Yes, No or Modify. |
| Reviewer acceptance | **Pending** |

### 5.8 RK-D03 Ransomware or operator error reaches Replicas and backup

| Item | Detail |
|---|---|
| Statement | Ransomware or an operator error deletes or encrypts data on the Hub and the effect reaches Replicas and the backup (UC-B01, UC-B02, UC-S03). |
| Impact, likelihood, exposure | I High, L Medium, D Medium. Exposure **6**. |
| Documentary controls | Separate backup credentials, append-only or object-lock repositories, cooling period (A-B01) ([backup-architecture](../07-backup-recovery/backup-architecture.md)). [Runbook 05](../07-backup-recovery/runbooks/05-ransomware-infection.md). ADR-021 (Accepted). INV-007, 015, 020, 027. |
| Code-dependent controls | None exist. Planned: 03-A2, 03-A4, 03-A8 (runbook 05 executed), provider retention-lock tests (UC-007). |
| Not counted | ADR-011 (Proposed). |
| Residual risk | Medium to High. Isolation of credentials is untested. A repository that fails the probe is only labelled "not ransomware-resilient". That label does not fix it. Provider capabilities are unverified (UC-B01, B02, 007). |
| Proposed mitigation or deferral | **Defer to Phase 03.** Exit criterion: 03-A4 and 03-A8. |
| Owner | Backup Lead; `backup-engine`. |
| Reassessment trigger | A failed isolation probe. A change of provider. The first executed run of runbook 05. |
| Question | Do you accept the residual risk of RK-D03 (exposure 6) for the start of Phase 01, on the condition that 03-A2, 03-A4 and 03-A8 are met in Phase 03? Yes, No or Modify. |
| Reviewer acceptance | **Pending** |

### 5.9 RK-D04 A backup exists but cannot be restored

| Item | Detail |
|---|---|
| Statement | A backup exists but cannot be restored (damaged repository, missing key, missing Catalog snapshot, or an untested procedure) (UC-D01, UC-D02). |
| Impact, likelihood, exposure | I High, L Medium, D **Low**. Exposure **6**. Caution: if RD-05 is decided against the current text, the likelihood that a Recovery_Point never reaches a valid state for Large libraries rises. I propose no change before RD-05. |
| Documentary controls | A point is valid only after restore validation, validation levels by tier (A-111), [validation-policy](../07-backup-recovery/validation-policy.md), [recovery-test-plan](./recovery-test-plan.md), [runbook 04](../07-backup-recovery/runbooks/04-backup-repository-failure.md). Six Recovery_Point states (AM-10). ADR-021 and ADR-025 (Accepted). INV-017, 024, 028, 034. |
| Code-dependent controls | None exist. Planned: 03-A1, 03-A3, 03-A7 (RT-DR01, 06, 07, 12), 03-A9. |
| Not counted | ADR-011 (Proposed). The RD-05 proposals ([deadline](./rd-05-deadline-proposal.md), [liveness](./rd-05-run-liveness-proposal.md), [guard comparison](./rd-05-guard-comparison.md)) are unadopted. |
| Residual risk | High. The state machine has no transition for a run that ends before VERIFIED, run liveness is undefined (O-1), and the verification step cannot meet the Critical RPO for Large libraries (O-2). Zero drills have run. |
| Proposed mitigation or deferral | **Decide first:** RD-05 (D-05a), O-1 and O-2. Afterwards defer to Phase 03 with 03-A1, 03-A3, 03-A7 and 03-A9. |
| Owner | Backup Lead; `backup-engine`. |
| Reassessment trigger | The RD-05 decision and AM-16. The first restore drill result. A change of A-111. |
| Question | (1) Do you decide RD-05 (D-05a), O-1 and O-2? (2) After that, do you accept the residual risk of RK-D04 (exposure 6, low detectability) for the start of Phase 01 on the condition that 03-A1, 03-A3, 03-A7 and 03-A9 are met in Phase 03? Yes, No or Modify, for each. |
| Reviewer acceptance | **Pending** |

### 5.10 RK-D06 Device deletes local copy before receipt, or stale offline submit

| Item | Detail |
|---|---|
| Statement | A Device deletes its local copy before a Hub Protection_Receipt confirms the protection minimum, or a long-offline Device submits stale changes. |
| Impact, likelihood, exposure | I High, L Medium, D Medium. Exposure **6**. |
| Documentary controls | Protection_Receipt gating, reconciliation before a long-offline submit, Maximum_Offline_Period ([device-sync-and-ingestion](../05-synchronization/device-sync-and-ingestion.md), [offline-versioning-migration](../05-synchronization/offline-versioning-migration.md)). INV-029 and INV-030 (Adopted, AM-08), INV-006, 008. |
| Code-dependent controls | None exist. Planned: 02-A4 (fault injection between the two receipts), 02-A5 (offline period past the limit). |
| Not counted | ADR-012 (Proposed). |
| Residual risk | Medium. Both controls are rules until code enforces them. Reconciliation depends on Tombstone retention being longer than the offline limit, which is not tested. |
| Proposed mitigation or deferral | **Defer to Phase 02.** Exit criterion: 02-A4 and 02-A5. |
| Owner | Product Owner; `sync-engine`. |
| Reassessment trigger | A failed fault-injection test. A change of Maximum_Offline_Period or Tombstone retention. |
| Question | Do you accept the residual risk of RK-D06 (exposure 6) for the start of Phase 01, on the condition that 02-A4 and 02-A5 are met in Phase 02? Yes, No or Modify. |
| Reviewer acceptance | **Pending** |

### 5.11 RK-D07 Replicas share a hidden failure domain

| Item | Detail |
|---|---|
| Statement | Replicas share a failure domain (host, disk, power or site) that the claim of independence hides (A-102, UC-S04, UC-S05). |
| Impact, likelihood, exposure | I High, L Medium, D Medium. Exposure **6**. |
| Documentary controls | Count only Verified failure-domain claims, re-verify every 90 days (A-119). Declared claims do not count towards the tier minimum ([storage-architecture](../06-storage/storage-architecture.md)). ADR-017 and ADR-019 (Accepted). INV-013, 025. |
| Code-dependent controls | None exist. No roadmap criterion requires the probes (section 4.2). |
| Not counted | ADR-018 (Proposed). |
| Residual risk | Medium to High. The probes for host, disk and credential independence are unverified (UC-S04, S05). A wrong "Verified" label would overstate protection. |
| Proposed mitigation or deferral | **Mitigate further, then defer to Phase 04.** Add a Phase 04 exit criterion: failure-domain probes pass on each supported platform and a Declared claim is not counted. |
| Owner | Storage Lead; `replication-engine`. |
| Reassessment trigger | A probe that gives a false "independent" result. A new supported platform. The 90-day re-verification. |
| Question | (1) Do you approve adding the Phase 04 failure-domain probe criterion (roadmap amendment)? (2) Do you accept the residual risk of RK-D07 (exposure 6) for the start of Phase 01, on the condition that this criterion is met in Phase 04? Yes, No or Modify. |
| Reviewer acceptance | **Pending** |

### 5.12 RK-D08 Second failure inside the rebuild window

| Item | Detail |
|---|---|
| Statement | A second failure inside the rebuild window destroys the remaining copies, because rebuild takes longer than the Time_At_Risk limit (UC-403, A-CM21, A-D03). |
| Impact, likelihood, exposure | I High, L Medium, D Medium. Exposure **6**. |
| Documentary controls | Time_At_Risk escalation (A-138), repair before scrub, one independent backup copy at every tier ([replication-integrity-health](../06-storage/replication-integrity-health.md), [node-device-lifecycle](../06-storage/node-device-lifecycle.md)). ADR-020 and ADR-025 (Accepted). INV-014 and INV-025 (the under-protected state is not reported as fully protected). |
| Code-dependent controls | None exist. No roadmap criterion requires a rebuild benchmark (section 4.2). The capacity model already shows Critical Time_At_Risk after node loss driven by replacement lead time (A-CM22), which no benchmark can settle (SN2 of the sensitivity document). |
| Not counted | None. |
| Residual risk | High for Critical assets in three-node topologies. Rebuild depends on unmeasured inputs and on the lead time for a replacement node. The backup copy is the fallback, and its validity depends on RK-D04. |
| Proposed mitigation or deferral | **Mitigate further, then defer to Phase 04.** Add a Phase 04 criterion: a rebuild benchmark per hardware tier and the node-loss scenario, compared with the Time_At_Risk limit. Also record the policy or topology choice for lead time that SN2 says a benchmark cannot make. |
| Owner | Storage Lead; `replication-engine` and `health-observability`. |
| Reassessment trigger | A measured rebuild time above the Time_At_Risk limit. A change of A-CM22 or A-138. |
| Question | (1) Do you approve adding the Phase 04 rebuild-benchmark criterion (roadmap amendment)? (2) Do you accept the residual risk of RK-D08 (exposure 6) for the start of Phase 01, on the condition that this criterion is met in Phase 04? Yes, No or Modify. |
| Reviewer acceptance | **Pending** |

### 5.13 RK-S01 Lost or stolen Device keeps access

| Item | Detail |
|---|---|
| Statement | A lost or stolen Device keeps access to the Hub or to media (A-D05, A-I03). |
| Impact, likelihood, exposure | I High, L Medium, D Medium. Exposure **6**. |
| Documentary controls | Device identity, short-lived tokens (A-N08), revocation bound (A-L02) ([device-identity](../08-security/device-identity.md), [runbook 11](../07-backup-recovery/runbooks/11-lost-or-stolen-device.md)). CG-08 includes Device revocation (AM-15). INV-004, 010. |
| Code-dependent controls | None exist. Planned: 02-A1, 02-A6 (revoked while offline), 08-A3 (advanced revocation path). |
| Not counted | ADR-010 (Proposed). |
| Residual risk | Medium. Until revocation reaches the Hub, a thief with an unlocked Device has access. The non-exportable key depends on the platform store (RK-S02). |
| Proposed mitigation or deferral | **Defer to Phase 02.** Exit criterion: 02-A1 and 02-A6. Advanced path 08-A3 in Phase 08. |
| Owner | Security Lead; `security-kernel`. |
| Reassessment trigger | A failed revocation test. A change of A-L02 or A-N08. Any change of RK-S02. |
| Question | Do you accept the residual risk of RK-S01 (exposure 6) for the start of Phase 01, on the condition that 02-A1 and 02-A6 are met in Phase 02? Yes, No or Modify. |
| Reviewer acceptance | **Pending** |

### 5.14 RK-S02 Platform has no usable non-exportable key store

| Item | Detail |
|---|---|
| Statement | A target platform has no hardware-backed or non-exportable key store, or the Ecosystem software cannot use it (UC-N03, UC-I01, UC-K01, TM-A3). |
| Impact, likelihood, exposure | I High, L Medium, D Medium. Exposure **6**. Rating unchanged by this task. |
| Traceability (added in register 0.1.2) | **ADR-026** (Cryptographic library selection). **Status: Proposed. It is not an implemented control and no library is selected.** Confidence Low. UC-800 to UC-816 from ADR-026, of which UC-811 (Android Keystore), UC-812 (Windows TPM), UC-813 (Linux Secret Service and keyring) and UC-814 (Apple keychain) are the platform key-store claims. All are Unverified, confidence Low. UC-K01 and UC-N03 are related to UC-811 to UC-814. |
| Documentary controls | Refuse key-holding roles to a node without a secret store (A-K04), platform protection status shown, ECDSA P-256 fallback (A-K03) ([key-management](../08-security/key-management.md), [node-trust](../08-security/node-trust.md)). INV-004. |
| Code-dependent controls | None exist. Planned: the K1 gate (Phase 02), 02-A12 (no encrypted object before Recovery_Code, scan finds no key bytes), 05-A2 per added platform that holds keys, 00-A3 (ADR-026 exists, status may be Proposed). |
| Not counted | **ADR-026 (Proposed)** and ADR-010 (Proposed). 00-A3 is met by the existence of the ADR and says nothing about its selection. |
| Residual risk | Medium to High. No library is selected, and every platform key-store claim is unverified. K1 in Phase 02 needs the library settled first. If a platform lacks a store, it loses key-holding roles, which is a reduction of scope and not a loss of data. |
| Proposed mitigation or deferral | **Defer to Phase 02 (K1 gate).** Exit criterion: ADR-026 Accepted, or the library recorded from a prototype as a Reviewer-approved exception, and the per-platform secret-store spike recorded before K1. 05-A2 for added platforms. |
| Owner | Security Lead; `security-kernel`. |
| Reassessment trigger | The ADR-026 prototype result. Any of UC-811 to UC-814 found false. A new supported platform. |
| Question | Do you accept the residual risk of RK-S02 (exposure 6) for the start of Phase 01, on the condition that ADR-026 is settled (or an exception recorded) and the secret-store spike is recorded before the K1 gate in Phase 02? Also, when must ADR-026 be selected (open item D-11)? Yes, No or Modify. |
| Reviewer acceptance | **Pending** |

### 5.15 RK-S03 Decrypted Vault data leaks to platform backup, cache or AI

| Item | Detail |
|---|---|
| Statement | Decrypted Vault data reaches a platform backup, a thumbnail cache, a share sheet or an unprotected AI pipeline (UC-V01, UC-V02). |
| Impact, likelihood, exposure | I High, L Medium, D **Low**. Exposure **6**. |
| Documentary controls | Vault bytes only on an unlocked Device, never in an unprotected AI pipeline, Vault backup off by default (A-V07) ([privacy-class-and-vault](../08-security/privacy-class-and-vault.md)). INV-005, 011, 033. |
| Code-dependent controls | None exist. Planned: 03-A5 (backup of a Vault asset refused without an encrypted path), 08-A2, 08-A4 (VT-15 leak tests), Vault key-version check (A-V08). |
| Not counted | ADR-010 and ADR-014 (Proposed). |
| Residual risk | Medium. A leak to an operating-system cache is hard to see (low detectability). No Vault exists before Phase 08, so no exposure exists before then, except through the backup path (03-A5). |
| Proposed mitigation or deferral | **Defer to Phase 08.** Exit criterion: 08-A2 and 08-A4. 03-A5 earlier for the backup path. |
| Owner | Security Lead; `security-kernel`. |
| Reassessment trigger | A leak test finding any plaintext Vault byte. A platform OS backup change. Any decision to enable Vault earlier than Phase 08. |
| Question | Do you accept the residual risk of RK-S03 (exposure 6, low detectability) for the start of Phase 01, on the condition that 08-A2 and 08-A4 are met in Phase 08 and Vault is not enabled before then? Yes, No or Modify. |
| Reviewer acceptance | **Pending** |

### 5.16 RK-S04 Compromised sync credential deletes or shortens backup retention

| Item | Detail |
|---|---|
| Statement | A compromised Hub or sync credential deletes or shortens retention in a Backup_Repository, or a share cannot issue write-only credentials (UC-N04). |
| Impact, likelihood, exposure | I High, L Medium, D Medium. Exposure **6**. |
| Documentary controls | Separate writer credential without delete right, retention change by a separate action (A-B02) ([backup-architecture](../07-backup-recovery/backup-architecture.md)). ADR-021 (Accepted). INV-020, 027. |
| Code-dependent controls | None exist. Planned: 03-A4 (retention reduction with a sync credential denied), credential-isolation probes and the negative test NT of the recovery test plan. |
| Not counted | ADR-011 (Proposed). |
| Residual risk | Medium to High. Whether a share can issue write-only credentials is unverified (UC-N04). A repository that cannot isolate credentials is labelled, and the label is not a fix. |
| Proposed mitigation or deferral | **Defer to Phase 03.** Exit criterion: 03-A4. |
| Owner | Backup Lead; `backup-engine`. |
| Reassessment trigger | A failed probe. A new repository type. A change in provider credential features. |
| Question | Do you accept the residual risk of RK-S04 (exposure 6) for the start of Phase 01, on the condition that 03-A4 is met in Phase 03? Yes, No or Modify. |
| Reviewer acceptance | **Pending** |

### 5.17 RK-S05 Media parser exploit runs code in Device or Hub process

| Item | Detail |
|---|---|
| Statement | A decoder or parser exploit in a media file runs code in the Device or Hub process (TM-A4). |
| Impact, likelihood, exposure | I High, L Medium, D **Low**. Exposure **6**. Untrusted input is present in every phase from Phase 01. |
| Documentary controls | Parsers isolated from key material, media treated as untrusted, decoder updates ([threat-model](../03-governance/threat-model.md)). ADR-005 (Accepted, modular monolith). INV-001. |
| Code-dependent controls | None exist. No roadmap criterion tests parser isolation or fuzzing (section 4.2). |
| Not counted | ADR-008 (Proposed). |
| Residual risk | High. In Phase 01 no key material exists, so isolation from keys cannot be tested until Phase 02. In a modular monolith, isolation is a boundary inside one process unless a separate process is chosen, and that choice is not recorded. |
| Proposed mitigation or deferral | **Mitigate further, then defer to Phase 01.** Add a Phase 01 criterion for a parser-isolation spike and a fuzzing run of the decoders in use, and repeat the isolation test in Phase 02 when key material exists. |
| Owner | Security Lead; `security-kernel` and the media parsers. |
| Reassessment trigger | A fuzzing crash. A new decoder dependency. The introduction of key material (Phase 02). |
| Question | (1) Do you approve adding the Phase 01 parser-isolation and fuzzing criterion, and its Phase 02 repeat (roadmap amendment)? (2) Do you accept the residual risk of RK-S05 (exposure 6, low detectability) for the start of Phase 01 on the condition that the criterion is met? Yes, No or Modify. |
| Reviewer acceptance | **Pending** |

### 5.18 RK-S07 Face data without consent, or revocation misses restored copies

| Item | Detail |
|---|---|
| Statement | Face data is stored or used without consent, or consent revocation does not reach restored or offline copies (A-A10 to A-A13, UC-A02). |
| Impact, likelihood, exposure | I High, L Medium, D Medium. Exposure **6**. |
| Documentary controls | Local-only face data by default, per-owner consent, deletion deadline in Policy, reapplication of revocations on restore ([ai-architecture](../09-ai/ai-architecture.md)). ADR-015 (Accepted). INV-003, 011. |
| Code-dependent controls | None exist. Planned: 07-A5 (revocation across online, offline and restored nodes), 07-A6. |
| Not counted | ADR-009 (Proposed). |
| Residual risk | Medium. No AI task exists before Phase 07. After a restore from an old Recovery_Point, face data could reappear until revocations are replayed. |
| Proposed mitigation or deferral | **Defer to Phase 07.** Exit criterion: 07-A5. Face tasks stay disabled until then. |
| Owner | AI Lead; `ai-scheduler`. |
| Reassessment trigger | Any plan to enable a face task earlier. A change of the consent model. A failed 07-A5. |
| Question | Do you accept the residual risk of RK-S07 (exposure 6) for the start of Phase 01, on the condition that face tasks stay disabled and 07-A5 is met in Phase 07? Yes, No or Modify. |
| Reviewer acceptance | **Pending** |

### 5.19 RK-P01 App-store policy limits media and storage permissions

| Item | Detail |
|---|---|
| Statement | App-store policy limits the media or storage permissions a full-library backup app needs (UC-610, UC-609). |
| Impact, likelihood, exposure | I High, L Medium, D Medium. Exposure **6**. |
| Documentary controls | User-driven photo picker, narrowest permission, alternative channel on Android, current policy read at the start of Phase 05 (register mitigation). Platform capability matrix. |
| Code-dependent controls | None exist. 05-A3 records platform limits in the matrix. No criterion requires a store policy review or a pre-submission test (section 4.2). |
| Not counted | ADR-001 (Proposed). |
| Residual risk | Medium to High. Policy is external and can change at any time. The mitigation is a plan to read the policy later. |
| Proposed mitigation or deferral | **Mitigate further, then defer to Phase 05.** Add a Phase 05 criterion: a dated store-policy review is recorded and a pre-submission test passes on each store, with 05-A3. |
| Owner | Product Owner; mobile clients. |
| Reassessment trigger | A store policy change. A rejected submission. The start of Phase 05. |
| Question | (1) Do you approve adding the Phase 05 store-policy review criterion (roadmap amendment)? (2) Do you accept the residual risk of RK-P01 (exposure 6) for the start of Phase 01, on the condition that it is met in Phase 05? Yes, No or Modify. |
| Reviewer acceptance | **Pending** |

### 5.20 RK-P02 iOS limits make unattended ingestion impossible

| Item | Detail |
|---|---|
| Statement | iOS background and file-access limits make unattended ingestion impossible (UC-603, UC-609). The Syncthing project states the same limit for iOS (RS-635). |
| Impact, likelihood, exposure | I Medium, L High, D Medium. Exposure **6**. |
| Documentary controls | iOS limits in the platform matrix, foreground-assisted ingestion, user-driven import as fallback ([device-sync-and-ingestion](../05-synchronization/device-sync-and-ingestion.md)). INV-029 keeps the Device copy until receipt. |
| Code-dependent controls | None exist. Planned: 05-A4 on iOS (BGProcessingTask test with a real library). |
| Not counted | ADR-012 and ADR-001 (Proposed). |
| Residual risk | Medium. The design already assumes the limit. What remains is how the product describes it to the user, and whether the user notices an unfinished ingest. |
| Proposed mitigation or deferral | **Defer to Phase 05.** Exit criterion: 05-A4 on iOS, with the exact limit recorded if ingest does not complete. |
| Owner | Product Owner; `sync-engine` and the iOS client. |
| Reassessment trigger | An iOS release that changes background rules. The first device test. |
| Question | Do you accept the residual risk of RK-P02 (exposure 6) for the start of Phase 01, on the condition that 05-A4 is met on iOS in Phase 05? Yes, No or Modify. |
| Reviewer acceptance | **Pending** |

### 5.21 RK-C01 Replication built before independent backup

| Item | Detail |
|---|---|
| Statement | Teams build multi-node replication before independent backup, and treat replication as protection against deletion or corruption. |
| Impact, likelihood, exposure | I High, L Medium, D Medium. Exposure **6**. **Proposal (section 4.6): L Low, exposure 3. Register unchanged.** |
| Documentary controls | Roadmap order: backup baseline in Phase 03, multi-node replication in Phase 04 (AM-04, confirmed by AM-12). AM-14 (MVP_A is Phases 00 to 03). A Replica is never counted as a backup. INV-007, 015, 020. ADR-017 and ADR-019 (Accepted) describe the Replica model. |
| Code-dependent controls | None exist. Planned: the Phase 03 exit review, 04-A8 (no "protected" report for an asset without a verified backup copy), the Traceability_Matrix phase dependency check. |
| Not counted | ADR-011 and ADR-018 (Proposed). |
| Residual risk | Medium. The control is a plan and a rule, with no automated check before Phase 04. The ordering can be ignored by a contributor, and the confusion of a Replica with a backup is a user-understanding risk too. |
| Proposed mitigation or deferral | **Retain, with conditions to be recorded if the Reviewer accepts:** Phase 04 work does not start until the 03-A criteria pass; no report says "protected" without a verified backup copy (04-A8); AM-14 stays in force. |
| Owner | Product Owner; roadmap. |
| Reassessment trigger | Any proposal to start Phase 04 work before the Phase 03 exit review. A change of AM-04, AM-12 or AM-14. The first user report that mislabels a Replica as a backup. |
| Question | (1) Do you accept the rating change to likelihood Low (exposure 3)? (2) Independently of (1), do you accept the residual risk of RK-C01 for the start of Phase 01, on the three conditions above? Yes, No or Modify, for each. |
| Reviewer acceptance | **Pending** |

### 5.22 RK-C03 Roadmap ratings and ordering are Assumptions

| Item | Detail |
|---|---|
| Statement | Roadmap complexity ratings and phase ordering are Assumptions, and a later measurement changes the order or the effort (Requirement 19.3). |
| Impact, likelihood, exposure | I Medium, L High, D Medium. Exposure **6**. |
| Documentary controls | Each rating labelled as an Assumption with a confidence (assumptions log, A-RP family). No calendar dates without a basis ([date-audit](./date-audit.md)). Amendment log for re-plans. [roadmap](../12-roadmap/roadmap.md), [mvp-evaluation](../12-roadmap/mvp-evaluation.md). AM-04 and AM-12 confirm the ordering. |
| Code-dependent controls | None exist. No criterion tests the ratings. Phase reviews at phase boundaries (register section 4). |
| Not counted | None. The register previously cited ADR-021, which does not apply and has been removed (section 7). |
| Residual risk | Medium. Ratings can only be improved by measurement and cannot be settled by documentation. A wrong order costs rework, not data. |
| Proposed mitigation or deferral | **Retain, with conditions to be recorded if the Reviewer accepts:** every rating stays labelled as an Assumption; the roadmap is re-reviewed at the start and end of each phase; a change of order is recorded in the amendment log. |
| Owner | Product Owner; roadmap. |
| Reassessment trigger | The first measurement that changes a complexity rating. The end of each phase. Any amendment that changes the phase order. |
| Question | Do you accept the residual risk of RK-C03 (exposure 6) for the start of Phase 01, on the three conditions above? Yes, No or Modify. |
| Reviewer acceptance | **Pending** |

### 5.23 RK-C04 Blueprint not validated by an implementation

| Item | Detail |
|---|---|
| Statement | The Blueprint is not validated by an implementation, so design errors remain until Phase 01 and later. |
| Impact, likelihood, exposure | I Medium, L High, D **Low**. Exposure **6**. |
| Documentary controls | Unverified claims in one index ([unverified-claims-index](./unverified-claims-index.md)), assumptions log, benchmark plan, amendment process, [final-report](./final-report.md) with the acceptance assessment. ADR-005 (Accepted). |
| Code-dependent controls | None exist. Planned: Phase 01 prototypes and benchmarks. No criterion requires the top-ranked assumptions to be covered. |
| Not counted | None. |
| Residual risk | High and certain at this stage. More documentation cannot reduce it. RD-05 O-2 is an example of a design contradiction found only by calculation on the text, which shows that other contradictions may remain. |
| Proposed mitigation or deferral | **Retain, with conditions to be recorded if the Reviewer accepts:** Phase 01 prototypes cover the top-ranked assumptions of the sensitivity ranking; a disproved claim triggers an amendment before dependent work continues; the Reviewer accepts that the Blueprint is a design and not a tested system. |
| Owner | Architect; Blueprint. |
| Reassessment trigger | The first prototype result that disproves a claim. The end of Phase 01. |
| Question | Do you accept the residual risk of RK-C04 (exposure 6, low detectability) for the start of Phase 01, on the three conditions above? Yes, No or Modify. |
| Reviewer acceptance | **Pending** |

### 5.24 RK-O01 No runbook has been executed

| Item | Detail |
|---|---|
| Statement | No runbook has been executed, so a real recovery meets steps that fail or are unclear (UC-D02). |
| Impact, likelihood, exposure | I High, L High, D Medium. Exposure 3 × 3 = **9**, the only exposure 9 in the register. Classification: see section 4.7 (Reviewer approval needed for any change of band). |
| Documentary controls | 13 runbooks ([overview](../07-backup-recovery/runbooks/00-overview.md)), [recovery-test-plan](./recovery-test-plan.md), the "unvalidated" label. ADR-025 (Accepted). INV-024 and INV-034. |
| Code-dependent controls | None exist. Planned: 03-A7 (Groups A to D and at least one Group E drill), 03-A8 (runbook 01 and runbook 05 executed end to end on a clean target and results recorded). |
| Not counted | The runbooks themselves are text, and none has been proven. |
| Residual risk | High. Likelihood is certain until a drill runs. Runbooks 04 and 07 depend on Recovery_Point states that RD-05 has not finished. A recovery in Phase 02 (Interim_Backup only) has runbooks that have not been executed. |
| Proposed mitigation or deferral | **Defer to Phase 03.** Exit criterion: 03-A7 and 03-A8. Condition for the interval: no Hub holds user data before Phase 02, and in Phase 02 the Interim_Backup restore is drilled (02-A9). |
| Owner | Operator; `backup-engine` and the runbooks. |
| Reassessment trigger | The first executed drill. Any RD-05 decision that changes a runbook step. Any real recovery event. |
| Question | Do you accept the residual risk of RK-O01 (exposure 9) for the start of Phase 01, on the condition that 02-A9 is met in Phase 02 and 03-A7 and 03-A8 are met in Phase 03? Separately: which of options A, B and C of section 4.7 do you choose for the classification of exposure 9? Yes, No or Modify. |
| Reviewer acceptance | **Pending** |

### 5.25 RK-O02 User skips scrubs, validation or drills

| Item | Detail |
|---|---|
| Statement | The user skips scrubs, validation or restore drills, so protection claims go stale (A-113, A-RT04). |
| Impact, likelihood, exposure | I Medium, L High, D Medium. Exposure **6**. |
| Documentary controls | Reminders, maximum verification age (A-R05), a status that falls to unknown when evidence is stale ([replication-integrity-health](../06-storage/replication-integrity-health.md)). ADR-020 and ADR-025 (Accepted). INV-025, 026. |
| Code-dependent controls | None exist. 04-A5 covers unknown or critical health only. No criterion tests stale evidence (section 4.2). |
| Not counted | None. |
| Residual risk | Medium. The risk depends on user behavior, which a design cannot test. A stale status is shown, and the user can still ignore it. |
| Proposed mitigation or deferral | **Mitigate further, then defer to Phase 04.** Add to Phase 04 a test with stale evidence: status falls to unknown, the displayed protection is downgraded and a reminder is sent. Exit criterion: 04-A5 and this test. |
| Owner | Operator; `health-observability`. |
| Reassessment trigger | Measured alert or reminder acknowledgement rates. A change of A-R05 or A-113. |
| Question | (1) Do you approve adding the stale-evidence test to Phase 04 (roadmap amendment)? (2) Do you accept the residual risk of RK-O02 (exposure 6) for the start of Phase 01, on the condition that 04-A5 and this test are met in Phase 04? Yes, No or Modify. |
| Reviewer acceptance | **Pending** |

### 5.26 RK-O04 Home or WAN throughput lower than assumed

| Item | Detail |
|---|---|
| Statement | Home or WAN throughput is lower than assumed, so seeding, replication and restore take longer than the RTO and RPO (A-CM15 to A-CM18, A-DT04). |
| Impact, likelihood, exposure | I Medium, L High, D Medium. Exposure **6**. |
| Documentary controls | Low, base and high cases, local repository preferred for restore, copy work ordered by tier ([capacity-performance-model](./capacity-performance-model.md), [rpo-rto-matrix](./rpo-rto-matrix.md)). ADR-021 and ADR-025 (Accepted). |
| Code-dependent controls | None exist. No criterion requires a measured throughput (section 4.2). |
| Not counted | The "ship a disk" contingency is not a verified procedure (A-DT05). |
| Residual risk | Medium to High. The same inputs drive the O-2 gap. Cloud restore and off-site RPO exceed the tier targets in the high case (rpo-rto-matrix RM-F6). |
| Proposed mitigation or deferral | **Mitigate further, then defer to Phase 03.** Add a Phase 03 criterion: a recorded throughput benchmark on the reference profiles, with restore times compared with the tier RTO. |
| Owner | Operator; `backup-engine` and `replication-engine`. |
| Reassessment trigger | A measured throughput below the low case. The RD-05 O-2 decision. A change of A-CM15 to A-CM18. |
| Question | (1) Do you approve adding the Phase 03 throughput-benchmark criterion (roadmap amendment)? (2) Do you accept the residual risk of RK-O04 (exposure 6) for the start of Phase 01, on the condition that it is met in Phase 03? Yes, No or Modify. |
| Reviewer acceptance | **Pending** |

## 6. How the Reviewer can use this proposal

1. Decide RD-05 (D-05a), O-1 and O-2 when convenient. RK-T05 and RK-D04 are blocked on them, and RK-O01 and RK-O04 depend on them.
2. Decide separately whether to amend the roadmap with each criterion listed in section 4.2. Each amendment is one question inside the entry of the risk it concerns.
3. Decide section 4.7 (the classification of exposure 9) and the two rating proposals of section 4.6. They are independent of the acceptance of any risk.
4. Record acceptance, rejection or a request for more mitigation **per risk** in [register section 3](./risk-register.md#3-exposure-summary-and-reviewer-acceptance) and in [reviewer-decisions](./reviewer-decisions.md). This document records none.
5. Requirement 24.6 needs a recorded Reviewer acceptance for each open High risk before Phase 01 begins. A deferral is acceptable only if the Reviewer accepts the residual risk for the start of Phase 01. That decision is the Reviewer's for each risk.

## 7. Edits made by this task

Files edited: this document, [risk-register](./risk-register.md) and [change-register](./change-register.md) (one row appended for each of the two other edited files). No other file was edited.

### 7.1 risk-register.md (version 0.1.1 to 0.1.2, last updated 2026-11-30)

No rating (L, I, D), mitigation, contingency, owner, phase or section 3 summary value was changed.

| # | Location | Edit | Verification |
|---|---|---|---|
| 1 | Header | Version 0.1.1 to 0.1.2. Date stays 2026-11-30. | Instruction. |
| 2 | Section 1.1, Links row | Replaced the sentence that the ADR files are not yet written and are not linked. It now says that the ADR files are in `docs/11-decisions` and that ADR-026 is Proposed. | All 26 files exist ([ADR index](../11-decisions/README.md)). |
| 3 | RK-S02 description | Added UC-800 to UC-816 (ADR-026), naming UC-811 to UC-814 as the platform key-store claims. | [unverified-claims-index](./unverified-claims-index.md) rows UC-800 to UC-816 and ADR-026 B.8. |
| 4 | RK-S02 links | Added ADR-026 with the note "Proposed, not an implemented control". | ADR-026 section 8: Status Proposed. |
| 5 | RK-C03 links | Removed ADR-021 and cited AM-04 and AM-12. | ADR-021 is "Backup retention". AM-04 and AM-12 are the phase order amendments. |
| 6 | RK-C05 description | "Candidate invariants" replaced by the adopted and retired status. | Invariant catalog status column and AM-06, AM-07, AM-08, AM-11. |
| 7 | RK-O01 links | Added INV-034. | Catalog: INV-034 Adopted. RK-D04 already cites it. |
| 8 | RK-D08 links | Added INV-025. | Catalog: INV-025 "Fully protected only at policy target", Active. |

### 7.2 Findings not applied

C-8 (no ADR for capacity) is not an error and is unchanged. RK-L03 and RK-D05 could also cite ADR-026, and they are not High risks, so the register was not edited for them. The final report's older wording is unchanged and left to task 20.12 or later.

## 8. Sources

[risk-register](./risk-register.md), [final-report](./final-report.md), [reviewer-remediation-plan](./reviewer-remediation-plan.md), [reviewer-decisions](./reviewer-decisions.md), [rd-05-capacity-gap](./rd-05-capacity-gap.md), [rd-05-deadline-proposal](./rd-05-deadline-proposal.md), [amendment-log](./amendment-log.md), [unverified-claims-index](./unverified-claims-index.md), [roadmap](../12-roadmap/roadmap.md), [mvp-evaluation](../12-roadmap/mvp-evaluation.md), [ADR index](../11-decisions/README.md), [ADR-026](../11-decisions/ADR-026.md), [invariant-catalog](../03-governance/invariant-catalog.md), [governance-kernel](../03-governance/governance-kernel.md), [requirements](../../.kiro/specs/personal-media-ecosystem/requirements.md) (20.1, 20.5, 24.6, 17.10).
