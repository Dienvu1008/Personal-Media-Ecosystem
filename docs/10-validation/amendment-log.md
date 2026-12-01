# Amendment Log (Appendix F)

| Field | Value |
|---|---|
| Title | Amendment Log (Appendix F) |
| Status | Draft |
| Version | 0.4.1 |
| Last updated | 2026-11-30 |
| Linked requirements | [R25](../../.kiro/specs/personal-media-ecosystem/requirements.md) (25.1, 25.2, 25.3, 25.4) |

## 1. Purpose and rules

This log is the Appendix F amendment log. Master Prompt V2.0 is the Normative_Baseline for Appendices A to E (25.1). An item of Appendices A to E changes only through an entry in this log (25.2). A Blueprint document that deviates from such an item references the entry that authorizes the deviation (25.4).

Each entry records identifier, date, item, change, reason and approver. Identifiers are never reused. Dates use `YYYY-MM-DD`. Four kinds of date exist (see [CONVENTIONS section 5](../CONVENTIONS.md#5-date-conventions-rd-04-d-04a-d-08a)): actual date, placeholder, `date not recorded` and unverified future date. The dates in this log are approval dates, not document modification dates. AM-01 to AM-05 show the placeholder `2025-01-01`, labelled as such: the date of the requirements revision that recorded them is not established.

## 2. Entries

| Identifier | Date | Item | Change | Reason | Approver |
|---|---|---|---|---|---|
| AM-01 | 2025-01-01 (placeholder) | Directory layout | Master Prompt section 20 layout adopted. `10-validation` chosen over `07-validation`. Domain model and deployment topologies in `02-architecture`, failover in `06-storage`, threat model in `03-governance`. | The Master Prompt used both names and has no folder for these documents. | Approved review |
| AM-02 | 2025-01-01 (placeholder) | Disaster recovery scenarios | 13 scenarios: the 10 approved plus lost or stolen Device, silent corruption and NAS loss. | Reviewer decision OQ-10. | Approved review |
| AM-03 | 2025-01-01 (placeholder) | Vault | Vault changed from Protection_Tier to Privacy_Class. | Reviewer decision OQ-03. | Approved review |
| AM-04 | 2025-01-01 (placeholder) | Roadmap | Phases renumbered: backup baseline is Phase 03 and multi-node replication is Phase 04. | Reviewer decision OQ-09. | Approved review |
| AM-05 | 2025-01-01 (placeholder) | Invariants | INV-029 to INV-034 proposed as candidates. INV-001 to INV-028 are unchanged. | Review findings RF-03, RF-10, RF-02, RF-11, RF-22, RF-01. | Approved review |
| AM-06 | date not recorded | Invariants, candidate INV-031 | Candidate INV-031 merged into INV-021 as an interpretation note: a Storage_Node rejects a write with an Authority_Epoch lower than the highest it has seen for the Authority_Domain. The text of INV-021 is unchanged. Identifier INV-031 is retired and never reused. See [invariant-catalog.md](../03-governance/invariant-catalog.md). | INV-031 is the write-receiver enforcement of INV-021 and would test the same property (Property 28) under two identifiers. Design item DD-03. | Design phase recommendation (DD-03); approved by the Reviewer via chat, 2026-12-01 (AM-11) |
| AM-07 | date not recorded | Invariants, candidate INV-032 | Candidate INV-032 merged into INV-014 as an interpretation note: media without a Catalog entry is quarantined and never deleted automatically. The text of INV-014 is unchanged. Identifier INV-032 is retired and never reused. See [invariant-catalog.md](../03-governance/invariant-catalog.md). | INV-032 and INV-014 both state that the system does not delete data it cannot explain. Negative test is Property 20. Design item DD-03. | Design phase recommendation (DD-03); approved by the Reviewer via chat, 2026-12-01 (AM-11) |
| AM-08 | date not recorded | Invariants, candidates INV-029, INV-030, INV-033, INV-034 | Candidates adopted as distinct Invariants with their proposed statements and all fields of Requirement 16.3. No identifier changed. INV-001 to INV-028 are unchanged. | Each is unique: no baseline Invariant covers Device-side deletion gating (INV-029), offline reconciliation (INV-030), plaintext Vault in backup (INV-033) or the external claim of validation (INV-034). Design item DD-03. | Design phase recommendation (DD-03); approved by the Reviewer via chat, 2026-12-01 (AM-11) |
| AM-09 | 2026-12-01 | Requirements 10.3 and 12.21 to 12.23 (DD-01) | The tier table has one artifact. 10.3 is the attribute list. 12.21 to 12.23 set the target and minimum values. Where both describe one quantity the table has one row and one value. `requirements.md` is unchanged. | Neither requirement states which governs a value present in both. | Reviewer, via chat, 2026-12-01 |
| AM-10 | 2026-12-01 | Requirement 9.11 (DD-02) | The six Recovery_Point states (RUNNING, TRANSFERRED, VERIFIED, COMMITTED, VALIDATED, INVALID) are defined once in the design Data Models section. Requirements 9 and 12 reference that definition. No semantic change. | 9.11 refers to Requirement 12 states that Requirement 9 does not list. | Reviewer, via chat, 2026-12-01 |
| AM-11 | 2026-12-01 | Invariants (DD-03) | Reviewer confirms the merges and adoptions recorded in AM-06, AM-07 and AM-08. | Reviewer decision on DD-03. | Reviewer, via chat, 2026-12-01 |
| AM-12 | 2026-12-01 | Roadmap (DD-04) | Confirms AM-04 and the Requirement 19.1 phase ordering. No change. RF-14 is closed. | Reviewer decision on DD-04. | Reviewer, via chat, 2026-12-01 |
| AM-13 | 2026-12-01 | Requirement 21.1 (DD-05) | Requirement 26 output is placed in `docs/05-synchronization`. Requirement 13 output is placed in `docs/04-media`. | No requirement assigns these directories. | Reviewer, via chat, 2026-12-01 |
| AM-14 | 2026-11-30 | MVP_A definition (RD-01, D-01a) | MVP_A is Phases 00 to 03. Phases 00 to 02 are an internal cut (A-MVP01) and not a release of MVP_A. AM-14 is the authoritative amendment. It supersedes the Phase 00, 01, 02 dependency shown for MVP_A in the MVP comparison table of `design.md`. The original table text is kept and carries a pointer to this entry. | Requirement 19.8 and the Phase 02 cleanup rule: Important and Critical Device cleanup waits for the Phase 03 baseline. Requirement 19.7 still holds for the internal cut. | Reviewer, via chat, 2026-11-30 |
| AM-15 | 2026-11-30 | Commit_Gates CG-08 and CG-09 (RD-03, D-03a) | Adopts Commit_Gate CG-08 (Node and Device lifecycle, including Device revocation) and CG-09 (annotation governance, contract X13) in addition to CG-01 to CG-07. Requirement 16.2 lists the minimum gates and says "at least", so the addition does not conflict with it. | Node and Device lifecycle changes and AI annotation proposals changed state without a gate that verifies them before commit. | Reviewer, via chat, 2026-11-30 |

### 2.1 Notes on dates

- AM-01 to AM-05: `2025-01-01` is a placeholder. It carries no real date and is not used for ordering.
- AM-06 to AM-08: the date was never recorded and cannot be established, so the cells read `date not recorded` (they showed the placeholder `2025-01-01` before task 19.4). In Appendix F of `requirements.md` these entries read `Date: not recorded`.
- AM-09 to AM-13: the date 2026-12-01 was recorded by the earlier task (17.4) and has not been verified against a clock. Classified as an unverified future date in [date-audit](./date-audit.md). It is later than the system date at the time of AM-14 (2026-11-30). See N-01 in [reviewer-remediation-plan](./reviewer-remediation-plan.md). The dates are unchanged here. Appendix F of `requirements.md` carries them as a `Date:` prefix in the Approver cell.
- AM-14 and AM-15 use the system clock date 2026-11-30, the day the Reviewer approved them via chat.

## 3. Pending entries

Reviewer decisions on DD-01 to DD-05 are recorded as AM-09 to AM-13 (task 17.4). AM-14 and AM-15 record the Reviewer remediation decisions RD-01 and RD-03 (task 19.1). AM-16 is reserved for RD-05 (verification deadline and INVALID transition). It is not created. Its proposed text is prepared in task 19.6. Later entries take the next unused identifier after AM-16.
