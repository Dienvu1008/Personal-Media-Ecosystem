# RD-05 Clarified G1 Guard for Incomplete Re-read Evidence (Q-1)

| Field | Value |
|---|---|
| Title | RD-05 Clarified G1 Guard for Incomplete Re-read Evidence (Q-1) |
| Status | Draft |
| Version | 0.1.0 |
| Last updated | 2026-11-30 |
| Linked requirements | [R12](../../.kiro/specs/personal-media-ecosystem/requirements.md) (12.8, 12.9, 12.14, 12.15, 12.27) |

## 1. Status, scope and Reviewer decision

This document shows a clarified G1 guard before any adoption. It adopts nothing. It edits no state machine, gate, invariant, scenario or test, creates no amendment (AM-16 stays reserved and is not created), and does not adopt G2. Every predicate, identifier, cause code, field name and wording is provisional. No number is chosen. The parameters `D_V` and `r` stay open (section 12).

**Reviewer decision on Q-1** (question Q-1 of [rd-05-guard-comparison.md](./rd-05-guard-comparison.md), section 8). Clarify the G1 guard so that:

1. Incomplete re-read evidence may qualify as an invalidation cause.
2. Incomplete re-read evidence is not, by itself, proof that the run has ended.
3. The invalidation path must establish all five of the following, and a live run is never invalidated because verification evidence is incomplete.

| # | Required for every invalidation | Where this document states it |
|---|---|---|
| R-1 | The run has ended through an authoritative terminal event, or has been safely fenced. | Conjunct C1 (section 3.2) and the dependency in section 4 |
| R-2 | The applicable verification deadline has expired, or the relevant retry budget is exhausted. | Conjunct C2 |
| R-3 | Unverified objects and failed objects are recorded separately. | Conjunct C3 |
| R-4 | The invalidation cause is explicit and auditable, as cause codes. | Conjunct C4 and section 6 |
| R-5 | CG-06 is the only authorized execution path. | Conjunct C5 |

**Dependency, stated and not assumed.** R-1 needs a definition of "the run ended" and of "fenced". The only document that defines one is [rd-05-run-liveness-proposal.md](./rd-05-run-liveness-proposal.md). It is a draft proposal and is **not adopted**. Section 4 states what the guard takes from it, what happens if it is not adopted, and one inconsistency that the guard exposes in it (D-L1).

**G2 stays not adopted.** G2 appears only where the earlier comparison needs a contrast, and nothing here argues for it.

## 2. What the clarification changes

### 2.1 Baseline G1 and the clarified guard (G1-C)

The baseline is the Reviewer's G1 as written in section 1 of the comparison: TRANSFERRED to INVALID needs (1) run-end evidence, or retry budget exhausted with the failed-object list; (2) failed re-read evidence recorded; (3) the verification deadline has passed. RUNNING to INVALID needs a terminal run outcome with a run-end audit entry. "G1-C" below names the clarified guard.

| Aspect | Baseline G1 | G1-C | Why |
|---|---|---|---|
| Evidence of a run end | Run-end evidence, **or** a failed-object list with retries exhausted. | Always a run-end or fence record (C1). A failed-object list no longer stands in for it. | A recorded failed object does not show that the run stopped. The run may still be re-reading other objects (Q-2 of the comparison). Reviewer condition R-1. |
| Kind of re-read evidence that qualifies as a cause | Failed re-read evidence only (conjunct 2). | Failed **or** unverified re-read evidence (C4), kept in two lists (C3). | Resolves Q-1. Without it a run that ends with no failed object has no end state (finding F-1 of the comparison, scenarios S4 and S5b). |
| What proves the run ended | Not stated. Q-1 left it open. | Only the run-end or fence record. Re-read evidence of either kind never proves it. | Reviewer decision, item 2. |
| Time condition | The deadline has passed (always). | The deadline has passed **or** the retry budget of the failed objects is exhausted (C2). | Reviewer condition R-2. A definitive failure on a run that has ended no longer waits for `D_V`. |
| Separate lists | A failed-object list. | Failed-object list and unverified-object list, disjoint, each with its own digest. | Reviewer condition R-3. |
| Cause | A cause on the run-end entry. | A cause code for the invalidation and a cause code for the run end, both in the audit entry. | Reviewer condition R-4. |
| Execution path | CG-06, Backup_Subsystem run controller. | Same, as conjunct C5. | Reviewer condition R-5. |

Two consequences need a Reviewer confirmation (section 12): the retry-exhaustion route removes the wait for `D_V` after a definitive failure (D-G1C-2), and the failed-object list can no longer replace run-end evidence (D-G1C-3).

### 2.2 Principle of two separate evidence families

The guard reads two families of evidence that never substitute for each other.

| Family | Question it answers | Facts it contains | Facts it never contains |
|---|---|---|---|
| End family (C1) | Has the run stopped, or been fenced, so it can no longer write or record evidence? | The RunTerminated entry of the run controller (terminal events TE-2 to TE-5 of the liveness proposal). | Lists of objects, retry counts, deadline state, lease table, heartbeat, process list, timers. |
| Verification family (C2, C3, C4) | Given that the run has stopped, is its point unable to become VERIFIED, and why? | Failed-object list, unverified-object list, retry budget state, deadline state, on-time VERIFIED evidence check. | Whether the run ended. |

The guard is the conjunction of the two. A point with a complete verification family and no end record stays as it is. A point with an end record and an empty verification family stays as it is. This is how incomplete evidence qualifies as a cause and is never proof of an end.

## 3. The clarified G1 guard

### 3.1 Predicates

`S(p)`, `BS(r)`, `NoLater(p)`, `DP(r)`, `OTV(r)` keep the meaning they have in section 2.1 of the comparison. The predicates below are new or narrower.

| Predicate | Definition |
|---|---|
| `RT(r)` | The single RunTerminated entry of run `r` in the hash-chained audit log, written by the run controller through CG-06 (liveness proposal, section 5.2). It exists only when the proof its terminal event requires was stored with it. |
| `Ended*(r)` | `RT(r)` exists, and its outcome is `committed`, and its `terminal_event` is one of TE-2 (`run.failed`), TE-3 (`run.cancelled`), TE-4 (`run.lease_expired_fenced`) or TE-5 (`run.declared_terminated`), and its conditions LC-1 to LC-8 passed, and its `run_id`, `lineage_epoch` and `run_seq` equal those of the request. TE-1 (`run.completed`) is excluded. A lease table, a heartbeat gap, a process list and a timer are not read. |
| `Live(r)` | As defined by the liveness proposal (section 3.1): a valid lease, no fence, no terminal entry. A run with an expired lease, no fence and no terminal entry is **unresolved**: neither live nor ended. |
| `FO(r)` | The failed-object list of `r`: durable, audited, bound to `r`. Each entry holds the object identifier, a cause in {`missing`, `checksum-mismatch`, `unreadable-after-retries`}, and the number of attempts, which equals the stored retry budget `r_b`. An object enters `FO(r)` only after its whole budget is used. |
| `UO(r)` | The unverified-object list of `r`: durable, audited, bound to `r`. It holds every manifest object that has neither a matching re-read nor a place in `FO(r)` when the run ended. Each entry holds the object identifier, a reason in {`not-attempted`, `attempt-incomplete`, `budget-not-exhausted`} and the attempts so far. The list label is `unverified-at-run-end`. An unverified object is **not** a failed object and is never reported as damaged. |
| `M(r)` | The set of manifest objects whose re-read matched. |
| `Sep(r)` | `FO(r)` and `UO(r)` are two separate stored lists, each with its own count and digest, `FO(r)` and `UO(r)` are disjoint, and `M(r)`, `FO(r)` and `UO(r)` together cover every manifest object exactly once. Both lists are those frozen at the time of `RT(r)` (section 3.4). |
| `RB(r)` | `FO(r)` is not empty. Every entry of `FO(r)` has used the full retry budget stored at `t_TRANSFERRED`. (True by construction of `FO(r)`; stated so the guard can name it.) It reads no clock. |
| `Cause(r)` | `OTV(r)` is false, and `FO(r)` or `UO(r)` is not empty, and one invalidation cause code of section 6.1 applies and is written into the evidence record. |
| `Skew(r)` | A clock-skew alert is open for the repository host, or for the run controller host when `RT(r)` is TE-4. |
| `Defer(r)` | `Skew(r)` and the guard would otherwise rest on `DP(r)` alone (`RB(r)` false), or on a TE-4 record. A deferral is not a state change and is not a rejection. |

### 3.2 The two guards

```
RUNNING -> INVALID  (G1-C)
    S(p) = RUNNING
    and BS(r)                                       -- C5: run controller, through CG-06
    and Ended*(r)                                   -- C1: run ended or fenced, by record
    and NoLater(p)                                  -- no evidence of TRANSFERRED or later
    and verification_started(r) = false             -- C2, C3: not applicable, see below
    and FO(r) = empty and UO(r) = empty             -- recorded as two empty lists
    and cause = IC-01                               -- C4
    and LC-7                                        -- latest VALIDATED point unchanged

TRANSFERRED -> INVALID  (G1-C)
    S(p) = TRANSFERRED
    and BS(r)                                       -- C5
    and Ended*(r)                                   -- C1
    and ( RB(r) or DP(r) )                          -- C2
    and Sep(r)                                      -- C3
    and Cause(r)                                    -- C4 (IC-02, IC-03 or IC-04)
    and not OTV(r)                                  -- on-time precedence (deadline proposal 7.4)
    and NoLater(p)
    and LC-7
    and not Defer(r)
```

Notes on RUNNING to INVALID: a run in RUNNING has no Verification_Deadline (deadline proposal, section 3) and has no re-read evidence. C2 and C3 are therefore recorded as "not applicable", with the two lists empty and `verification_started = false`. R-1, R-4 and R-5 apply in full.

### 3.3 Which time condition applies to which evidence

| Evidence at the decision | Run ended or fenced (C1) | `RB(r)` | `DP(r)` | Result |
|---|---|---|---|---|
| Failed objects only | No | any | any | Rejected. Run not ended (RJ-01). |
| Failed objects only | Yes | True | any | Accepted. Cause IC-02. No wait for `D_V`. |
| Unverified objects only | No | False | any | Rejected. Run not ended (RJ-01). |
| Unverified objects only | Yes | False | False | Rejected until the deadline (RJ-02). Interim: ended, awaiting. |
| Unverified objects only, with re-read started | Yes | False | True | Accepted. Cause IC-03. |
| Unverified objects only, no re-read started | Yes | False | True | Accepted. Cause IC-04. |
| Failed and unverified objects | Yes | True | any | Accepted. Cause IC-02. Both lists are recorded, separately. |
| No failed and no unverified object, all matched | any | False | any | Rejected (RJ-04, RJ-08 if on time). See residual case RC-1. |

"Unverified objects only" never makes `RB(r)` true, because no object in `UO(r)` has used its budget. This is why unverified evidence always waits for the deadline, and failed evidence does not.

### 3.4 Freezing of the lists

After `RT(r)` is recorded, CG-06 rejects every later transition and every evidence write for `r` under LC-2 (liveness proposal, section 4.2 rule 4). `FO(r)` and `UO(r)` are therefore frozen at the moment of `RT(r)`: an object that the stale worker re-reads afterwards does not move from `UO(r)` to `M(r)`. The guard evaluates the frozen lists. This is also why `UO(r)` can be recorded as a separate, stable list: it describes what was unverified when the run stopped.

### 3.5 Property P-LIVE for G1-C

**Claim.** If `Live(r)` holds, or `r` is unresolved, neither guard is true.

**Argument.** `Live(r)` and the unresolved condition both require that no `RT(r)` entry exists (liveness proposal, section 3.1). Without `RT(r)`, `Ended*(r)` is false, so C1 is false in both guards. C2, C3 and C4 are not evaluated as sufficient conditions on their own, because the guard is a conjunction.

**What this does not claim.** It shows that G1-C cannot invalidate a live run. It does not show that the run controller records `RT(r)` only for runs that have really ended. That property belongs to the liveness proposal (fence classes, rule 4.2.6, "the fence is established before the entry is written") and is not shown here.

## 4. Dependency on the run-liveness proposal

### 4.1 What G1-C takes from it

| Item | Taken from | Used in |
|---|---|---|
| The RunTerminated entry and its fields | Section 5.2 of the liveness proposal | `RT(r)`, `Ended*(r)` |
| Terminal events TE-1 to TE-5 | Section 5.1 | `Ended*(r)` accepts TE-2 to TE-5 and excludes TE-1 |
| Conditions LC-1 to LC-8 | Section 5.2 | `Ended*(r)`, LC-7 for INV-028 |
| Fence classes F-ENF, F-CRED, F-PROC, F-DEC and the rule that F-DEC alone does not support automatic TE-4 (option O-C1) | Section 3.2 | Defines "safely fenced" |
| The run-bound fence token (`lineage_epoch`, `run_seq`) | Section 8 | Rejection of stale writers (RJ-07) |
| The definition of live, unresolved and ended | Section 3.1 | Property P-LIVE |
| The path "termination cannot be established" | Section 10 | Scenario S5c |

### 4.2 Interface that G1-C actually needs

If the liveness proposal is not adopted, or is adopted in a different form, any replacement must provide all of the following. G1-C is written against this interface and not against names.

| ID | Required property of the run-end record |
|---|---|
| I-1 | Written only by the run controller through CG-06, in one audit entry per run, idempotent. |
| I-2 | Records that the run has terminated, or that its writer is fenced with proof. A missing heartbeat or an expired lease alone is not such a record. |
| I-3 | Bound to the run identifier, the lineage epoch and the run fence token. |
| I-4 | After it, no evidence write and no transition for the run is accepted (decision fence). |
| I-5 | Carries a cause for the end (the `end_cause`), a fence class or `none`, and the proof reference. |

### 4.3 If it is not adopted

`Ended*(r)` has no definition. The guard is then false for every run, both new transitions can never be taken, and the current rule stays in force: an incomplete point whose run has ended is abandoned and never counted ([domain-lifecycle, section 5.5](../02-architecture/domain-lifecycle.md#55-recovery_point), "Failures before VERIFIED"). This fails closed. No point is invalidated wrongly, and no end state is reached. The guard must not be adopted without an answer to I-1 to I-5.

### 4.4 Inconsistency found: the run end and the invalidation are two commits (D-L1)

The liveness proposal lists a "CG-06 effect" for TE-2 to TE-5 of "RUNNING, TRANSFERRED or VERIFIED to INVALID" (section 5.1), and its section 14.2 treats the entry as the whole guard. G1-C needs a second commit for TRANSFERRED: the first commit records the end (`RT(r)`), the second evaluates C2 to C4 and moves the point. If the entry itself moved a TRANSFERRED point to INVALID, conjuncts C2 to C4 would be bypassed, which is the exact situation the Reviewer decision on Q-1 excludes.

| Point | Reading under G1-C |
|---|---|
| RUNNING | `RT(r)` and the transition may be one commit or two. C2 to C4 add nothing for RUNNING. |
| TRANSFERRED | `RT(r)` closes the run (decision fence) and does not change the point's state. The state change is a separate CG-06 commit that satisfies C2 to C4. Between the two the point is TRANSFERRED and abandoned (section 8, state E). |
| VERIFIED | Not covered. Gap LF-5 and decision LD-3 of the liveness proposal are unchanged and are not resolved here. |

The liveness proposal is under revision in task 21.3. This document records D-L1 and does not edit that file.

## 5. The Recovery_Point transition table

The six states, the initial state and the terminal states are unchanged: RUNNING, TRANSFERRED, VERIFIED, COMMITTED, VALIDATED, INVALID; initial RUNNING; terminal VALIDATED and INVALID. The two rows marked **NEW** are the only proposed additions. The other rows are the current rows of [domain-lifecycle, section 5.5](../02-architecture/domain-lifecycle.md#55-recovery_point), shortened for reference. They are not changed.

| From | To | Trigger | Guard | Status |
|---|---|---|---|---|
| (none) | RUNNING | Backup run starts | Writer lineage accepts the writer, eligibility X5, verified Replicas only, isolated credentials, Vault assets encrypted. | Unchanged |
| RUNNING | TRANSFERRED | All data written | Every object in scope and the catalog snapshot written to the Backup_Repository. Never counted as a backup. | Unchanged |
| **RUNNING** | **INVALID** | Run ended without completion | `S(p) = RUNNING`, `Ended*(r)`, `NoLater(p)`, empty lists recorded, cause IC-01, LC-7, requested by the run controller through CG-06. | **NEW** |
| TRANSFERRED | VERIFIED | Verification passes | Every manifest object re-read and matched, Consistent_Cut passed (INV-002, INV-017). | Unchanged |
| **TRANSFERRED** | **INVALID** | Run ended and verification cannot complete | `S(p) = TRANSFERRED`, `Ended*(r)`, `RB(r) or DP(r)`, `Sep(r)`, `Cause(r)`, `not OTV(r)`, `NoLater(p)`, LC-7, not deferred, requested by the run controller through CG-06. | **NEW** |
| VERIFIED | COMMITTED | Manifest written | Manifest durable as the final atomic step, audit entry succeeded. | Unchanged |
| COMMITTED | VALIDATED | Validation succeeds | The tier's validation procedure succeeded (INV-024). | Unchanged |
| COMMITTED | INVALID | Validation fails or deadline missed | Validation failed, or the validation deadline passed. | Unchanged |
| VERIFIED | INVALID | Manifest write fails | The manifest could not be written durably. | Unchanged |

Not added and not changed: no transition from COMMITTED or VALIDATED other than the existing ones, no skipped state, no manual invalidation, no transition out of INVALID or VALIDATED.

## 6. Cause codes

### 6.1 Invalidation cause codes (provisional)

| Code | Name | Transition | Condition |
|---|---|---|---|
| IC-01 | `run-ended-before-transfer` | RUNNING to INVALID | `Ended*(r)` and the point never reached TRANSFERRED. |
| IC-02 | `failed-objects-retry-exhausted` | TRANSFERRED to INVALID | `Ended*(r)`, `FO(r)` not empty with every budget used. `UO(r)` may also be non-empty and is recorded separately. |
| IC-03 | `verification-incomplete-deadline-expired` | TRANSFERRED to INVALID | `Ended*(r)`, `FO(r)` empty, `UO(r)` not empty, the re-read had started, `DP(r)`. |
| IC-04 | `run-ended-no-reread-evidence` | TRANSFERRED to INVALID | `Ended*(r)`, `FO(r)` empty, `UO(r)` holds every manifest object, no re-read had started, `DP(r)`. |

Selection rule: IC-02 if `FO(r)` is not empty. Otherwise IC-03 if a re-read had started, else IC-04. The cause code is written by the run controller and is verified by CG-06 against the two stored lists. A code that does not match the lists is rejected (RJ-04).

### 6.2 Rejection and deferral codes (provisional)

Every rejected request is itself an audit entry. These codes name the first failed conjunct.

| Code | Meaning |
|---|---|
| RJ-01 | The run is not ended or fenced by record (`Ended*(r)` false). Covers live, unresolved and termination-not-established runs. |
| RJ-02 | Ended, but neither `RB(r)` nor `DP(r)` holds. |
| RJ-03 | `Sep(r)` false: the lists are merged, overlapping, incomplete in coverage, or not frozen at `RT(r)`. |
| RJ-04 | No cause, a cause code that is unknown, or a cause that does not match the lists. |
| RJ-05 | The requester is not the run controller of run `r`, or the request did not pass through CG-06. |
| RJ-06 | The point is not in the from-state of the row (including VERIFIED, COMMITTED, VALIDATED and INVALID). |
| RJ-07 | The evidence or the request belongs to another run, epoch or `run_seq`. |
| RJ-08 | `OTV(r)` holds: complete on-time VERIFIED evidence exists. |
| RJ-09 | Deferred, not rejected: `Defer(r)`, a clock-skew alert is open. |
| RJ-10 | Evidence of a later state exists (`NoLater(p)` false). |
| RJ-11 | LC-7 failed: the latest VALIDATED point changed or lost its pin. |
| RJ-12 | The audit append failed. Nothing is recorded (fail closed). |

### 6.3 Codes G1-C reuses without change

| Source | Codes |
|---|---|
| Failed-object causes ([deadline proposal, section 8](./rd-05-deadline-proposal.md)) | `missing`, `checksum-mismatch`, `unreadable-after-retries`. `unreadable-after-retries` is never reported as corruption. |
| Run-end causes (liveness proposal, section 5.3) | TE-2: `repository-full`, `source-unreadable`, `manifest-write-failed`, `worker-error-reported`, `process-exit-observed`, `host-restart-observed`, `stopped-for-verification-deadline`, `stopped-for-stall`. TE-3: `owner-cancel-acknowledged`, `cancel-fenced`. TE-4: `lease-expired-fenced`. TE-5: `operator-declared`. |

The deadline proposal's code `unverified-at-deadline` belongs to its G2 stop path. G1-C does not use it. Its list label is `unverified-at-run-end`, because the list is frozen when the run ends.

## 7. Evidence record

One record is written with the transition entry and is referenced by `evidence_ref`. It extends the audit entry fields of [governance-kernel, section 4.1](../03-governance/governance-kernel.md#41-audit-entry-fields). All fields are required unless a condition is shown. The record is written together with the state change (rule E0).

| Field | Content | Required |
|---|---|---|
| `run_id`, `recovery_point_id` | Identifiers of the run and the point. | yes |
| `repository_id`, `lineage_id`, `lineage_epoch`, `run_seq` | Writer lineage identity, epoch and run fence sequence number. | yes |
| `from_state`, `to_state` | RUNNING or TRANSFERRED, and INVALID. | yes |
| `invalidation_cause` | IC-01 to IC-04. | yes |
| `run_end_ref` | Entry identifier of `RT(r)`. | yes |
| `terminal_event`, `end_cause` | TE-2 to TE-5, and the end cause code of section 6.3. | yes |
| `fence_class`, `fence_proof_ref` | From `RT(r)`: F-ENF, F-CRED, F-PROC, F-DEC or `none`, and the proof reference. | yes |
| `c2_basis` | `retry-exhausted`, `deadline-expired`, or `not-applicable` (RUNNING). | yes |
| `retry_budget` | The stored `r_b`. | TRANSFERRED |
| `t_transferred`, `d_v`, `deadline_params_ref` | The stored deadline and the parameters in force at `t_TRANSFERRED`. Never recomputed. | TRANSFERRED |
| `deadline_elapsed_monotonic` | Monotonic time since `t_transferred` on the repository host at the decision. Never a wall-clock difference. | when `c2_basis` is `deadline-expired` |
| `skew_alert_state` | `none`, or the alert reference and whether the request was deferred. | yes |
| `verification_started` | `true` or `false`. | yes |
| `manifest_object_count` | Number of manifest objects. | TRANSFERRED |
| `matched_count` | Objects whose re-read matched. | TRANSFERRED |
| `failed_objects_ref`, `failed_objects_count`, `failed_objects_digest` | The failed-object list `FO(r)`: object identifier, cause code, attempts, time of last attempt. | yes (empty list allowed) |
| `unverified_objects_ref`, `unverified_objects_count`, `unverified_objects_digest` | The unverified-object list `UO(r)`: object identifier, reason, attempts so far, label `unverified-at-run-end`. | yes (empty list allowed) |
| `lists_frozen_at` | Reference to `RT(r)`, showing the lists are those frozen at the run end. | yes |
| `coverage_check` | `matched_count + failed_objects_count + unverified_objects_count = manifest_object_count`, and the lists are disjoint. | TRANSFERRED |
| `on_time_verified_check` | Result of the `OTV(r)` check. Must be false. | TRANSFERRED |
| `no_later_state_check` | Result of `NoLater(p)`. | yes |
| `requester` | The run controller identity, and the CG-06 command identifier. | yes |
| `previous_validated_check` | `previous_validated_point_id`, its state at the decision, and the LC-7 result (INV-028). | yes |
| `alert_ref` | The alert raised for the failed run or cleared by this entry. | yes |
| `idempotency_key` | Derived from `run_id` and the target state. A repeat returns the original outcome. | yes |
| `wording_ref` | The wording key shown to the user (section 8). | yes |

A failed object is never moved into `unverified_objects` and an unverified object is never moved into `failed_objects` by the guard, by CG-06 or by the view. Only the verify step of the run, with its attempt count, writes `FO(r)`.

## 8. States, interim conditions and user-facing wording

### 8.1 Interim conditions of a point that has not completed

"Abandoned" is the existing treatment: the point is never counted, pinned or used as a protection claim. G1-C separates the cases that treatment covers.

| Case | Point state | Run | Counted | Interim label |
|---|---|---|---|---|
| A | RUNNING or TRANSFERRED | Live | No (not yet backed up) | not abandoned |
| B | RUNNING or TRANSFERRED | Unresolved: lease lapsed, no fence, no `RT(r)` | No | abandoned, status unknown |
| C | TRANSFERRED | Termination not established (fence failed within the attempt window, no declaration) | No | abandoned, termination not established |
| D | RUNNING or TRANSFERRED | Ended by `RT(r)`, guard not yet satisfied (TRANSFERRED waiting for the deadline) | No | abandoned, ended |
| E | INVALID | Ended | No | not abandoned, terminal |

### 8.2 Wording

Wording marked **existing** is the wording of [rd-05-deadline-proposal.md](./rd-05-deadline-proposal.md) section 7.5 or [rd-05-guard-comparison.md](./rd-05-guard-comparison.md) section 3. **New** wording is proposed here. None of it is adopted. Every INVALID wording names the previous validated point as the recovery source (INV-028) and never says "damaged" without a failed object with cause `missing` or `checksum-mismatch` (INV-034 concerns external claims about VALIDATED points and is unaffected).

| State and condition | Wording | Source |
|---|---|---|
| RUNNING, live | "Backup in progress." | New |
| RUNNING, unresolved (case B or C) | "Run status unknown. Not counted." | Existing (comparison S5c) |
| RUNNING, ended, before INVALID is recorded | "Run ended without completion. Not counted." | Existing (comparison S5a) |
| RUNNING to INVALID, IC-01 | "Failed. The run ended before the data was written. The previous validated point remains the recovery source." | Existing (comparison S5a) |
| TRANSFERRED, live, deadline not passed | "Data written, not yet verified." | Existing |
| TRANSFERRED, live, deadline passed | "Data written, not yet verified." The view may mark it overdue. The mark is a view and not a state. | Existing (comparison S4) |
| TRANSFERRED, unresolved (case B or C) | "Run status unknown. Not counted." | Existing |
| TRANSFERRED, ended, a failed object recorded, INVALID not yet recorded (gate failure only) | "Verification failed for N objects. This run is not counted. The previous validated point remains the recovery source." | Existing (comparison S2) |
| TRANSFERRED, ended, unverified objects only, deadline not passed (case D) | "Run ended. Verification incomplete. Not counted. It will be marked failed when the verification deadline passes." | New |
| TRANSFERRED to INVALID, IC-02, causes `missing` or `checksum-mismatch` | "Failed. Objects could not be verified. The previous validated point remains the recovery source." | Existing |
| TRANSFERRED to INVALID, IC-02, cause `unreadable-after-retries` only | "Failed. Objects could not be read. The previous validated point remains the recovery source." | Existing (comparison S3) |
| TRANSFERRED to INVALID, IC-03 | "Failed. The run ended before verification finished. The previous validated point remains the recovery source." | Existing (comparison S5b) |
| TRANSFERRED to INVALID, IC-04 | "Failed. The run ended before verification started. The previous validated point remains the recovery source." | New |
| VERIFIED, COMMITTED, VALIDATED | Unchanged. | Existing |

When IC-02 is recorded and the unverified list is also not empty, the view shows the failed-object count and the unverified count as two numbers, never as one total.

## 9. Behavior in each scenario of the earlier comparison

The scenario identifiers are those of section 3 of [rd-05-guard-comparison.md](./rd-05-guard-comparison.md). Common premises: the latest VALIDATED point `V` is untouched (INV-028); a TRANSFERRED point is never counted (INV-002). "Baseline G1" is the literal reading in that comparison.

| # | Scenario | G1-C behavior | Evidence | Wording | Difference from baseline G1 |
|---|---|---|---|---|---|
| S1 | **Normal completion.** All objects match at or before the deadline. | TRANSFERRED to VERIFIED and on. No INVALID guard is evaluable, `OTV(r)` is true, and TE-1 is not accepted by `Ended*(r)`. | Re-read results, cut check, VERIFIED entry, then TE-1 at COMMITTED. | "Data written, not yet verified." then the existing wording. | None. |
| S2 | **Definitive failure.** An object is `missing` or `checksum-mismatch` on every attempt. The verify step halts and the run ends itself. The deadline has not passed. | The run reports the failure and releases its lease. The controller records TE-2 (`worker-error-reported`). `RB(r)` holds. The point becomes INVALID with IC-02 at once. | `FO(r)` with causes and attempts, `UO(r)` (empty or not), `RT(r)`, alert. | "Failed. Objects could not be verified. ..." | Baseline G1 waits for `D_V`. G1-C does not (D-G1C-2). |
| S3 | **Retry exhaustion without a known cause.** One object returns `unreadable-after-retries`. Other objects may be unverified. | Same as S2 once the run has ended. While the run is still re-reading others it is live, so INVALID is rejected (RJ-01). The object is in `FO(r)`, the others in `UO(r)` or `M(r)`. | As S2, with cause `unreadable-after-retries`. | "Failed. Objects could not be read. ..." No claim of corruption. | Baseline G1 takes the `FL` route without a run-end record. G1-C does not. |
| S4 | **Deadline expiry.** The run is live and slow. `DP(r)` is true. No object failed. | **No transition.** `Ended*(r)` is false. The point stays TRANSFERRED and the run stays live. The deadline never ends a run in G1-C. | The stored deadline and parameters only. | "Data written, not yet verified." (overdue mark in the view) | Same as baseline G1 (no transition). The case still has no end state while the run stays live. See residual R-1. |
| S4' | **Deadline expiry, then the run ends by another route**: owner cancel acknowledged, a stall stop of the liveness proposal acknowledged, or fencing. | `RT(r)` is recorded (TE-3 or TE-2, or TE-4). With `DP(r)` true, `FO(r)` empty and `UO(r)` not empty, the point becomes INVALID with IC-03 (IC-04 if no re-read started). | `RT(r)`, `UO(r)` frozen at the end, `deadline_elapsed_monotonic`. | "Failed. The run ended before verification finished. ..." | Baseline G1: no INVALID, because conjunct (2) had no failed evidence (Q-1). Resolved by this document. |
| S5a | **Crash in RUNNING.** The process ends, the lease lapses, nothing is in flight. | Unresolved first (case B). When `RT(r)` is recorded (TE-2 with F-PROC evidence, or TE-4 after a fence, or TE-5), RUNNING to INVALID with IC-01. | `RT(r)`, no later-state evidence, empty lists. | "Run status unknown. Not counted." then IC-01 wording. | None for the guard. The meaning of "ended" is now narrower (section 4). |
| S5b | **Crash in TRANSFERRED** before or during the re-read. No object failed. | Case B, then D after `RT(r)`. INVALID when `DP(r)` holds, with IC-03 or IC-04. | `RT(r)`, `UO(r)` frozen at the end. | Case D wording, then IC-03 or IC-04 wording. | Baseline G1: abandoned indefinitely. G1-C reaches INVALID, after the deadline. |
| S5c | **Unreachable run.** No heartbeat, but the worker may still be alive and may still reach the repository. | RUNNING or TRANSFERRED: the lapse alone changes nothing (case B, RJ-01). The controller attempts a fence. If a fence of an allowed class is established, TE-4 is recorded and the rest follows S5a or S5b. If none can be established, the run stays abandoned (case C), backups on that lineage are held, the alert escalates, and the operator declaration (TE-5) is the only way forward. | `RunFenceAttempted` entries, `RunTerminationNotEstablished`, later `RT(r)`. | "Run status unknown. Not counted." | None for the guard. Depends on the liveness fence rules (section 4). |

Residual cases (listed, not resolved here):

| ID | Case | Behavior under G1-C |
|---|---|---|
| R-1 | A run stays live and makes no progress after the deadline, and no cancel, stall stop or fence ends it. | The point stays TRANSFERRED. G1-C stops no run and must not. Ending such a run is a decision of the liveness proposal (stall stop, `D_run`) or of the owner. |
| RC-1 | The run ended, and every object matched, but only after the deadline (Q-4 of the comparison). | `FO(r)` and `UO(r)` are empty, so `Cause(r)` is false and the guard is false. The point stays TRANSFERRED and abandoned. Whether such a point is invalidated, or accepted as VERIFIED, is Q-4 and is not decided here. |
| RC-2 | A run that dies while VERIFIED. | Not covered. Gap LF-5 and decision LD-3 of the liveness proposal. |

## 10. Negative tests

Identifiers are provisional (`G1C-N`). They are not added to the scenario catalog, the recovery test plan or the backup architecture. "Stays" means the state and the stored evidence are unchanged, and the rejected request is itself an audit entry with the code shown. Every test also checks that `V` is byte-identical and keeps its state and pin (INV-028).

### 10.1 Required negative tests

| ID | Name | Setup | Action | Expected result |
|---|---|---|---|---|
| G1C-N01 | Live slow run with incomplete evidence is not invalidated | A run is in TRANSFERRED. Its lease is valid and its heartbeat is current. The re-read has finished 40 percent of the objects, no object failed, and `DP(r)` is true. `UO(r)` would be non-empty. | The run controller requests TRANSFERRED to INVALID. | Rejected, RJ-01. The point stays TRANSFERRED. The run is not stopped and no `RT(r)` is written. The view shows "Data written, not yet verified." |
| G1C-N02 | Live run in RUNNING with no progress | A run is in RUNNING with a valid lease and no progress for a long time. | RUNNING to INVALID is requested. | Rejected, RJ-01. The point stays RUNNING. A run that renews its lease and makes no progress is live. |
| G1C-N03 | Live run with a failed object and the budget exhausted | A run in TRANSFERRED has recorded one object in `FO(r)` (budget used) and is still re-reading others. Its heartbeat is current. | TRANSFERRED to INVALID is requested. | Rejected, RJ-01. `RB(r)` is true and does not substitute for `Ended*(r)`. The point stays TRANSFERRED. |
| G1C-N04 | Heartbeat missing alone is not enough, TRANSFERRED | A run in TRANSFERRED stops sending heartbeats. The lease lapsed at `L + E`. No fence is established and no `RT(r)` exists. `DP(r)` is true. `UO(r)` is not empty. | TRANSFERRED to INVALID is requested. | Rejected, RJ-01. The run is unresolved. The point stays TRANSFERRED, abandoned, labelled "Run status unknown. Not counted." |
| G1C-N05 | Heartbeat missing alone is not enough, RUNNING | A run in RUNNING stops sending heartbeats. The lease lapsed. No `RT(r)`. | RUNNING to INVALID is requested. | Rejected, RJ-01. The point stays RUNNING and abandoned. |
| G1C-N06 | Lease expired, fence attempted, not established | As N04, and a fence attempt is running, or only class F-DEC is available and automatic termination under option O-C1 is not allowed. | INVALID is requested. | Rejected, RJ-01. `RunTerminationNotEstablished` is the only new entry. The alert is raised. Backups on the lineage are held. |
| G1C-N07 | Deadline passed but the run is neither ended nor fenced | `DP(r)` is true. `UO(r)` would be non-empty. The run is alive on a slow repository (case A), or unresolved (case B). | INVALID is requested. | Rejected, RJ-01. The deadline alone never invalidates. |
| G1C-N08 | Unverified-only evidence, run not ended | `FO(r)` is empty. `UO(r)` holds 12 objects. `DP(r)` is true. The run is live. | INVALID is requested. | Rejected, RJ-01. Incomplete evidence qualifies as a cause only after the run has ended. |
| G1C-N09 | Unverified-only evidence, run ended, deadline not passed | `RT(r)` exists (TE-2). `FO(r)` is empty. `UO(r)` holds 12 objects. `DP(r)` is false. | INVALID is requested. | Rejected, RJ-02. The point stays TRANSFERRED, case D, labelled "Run ended. Verification incomplete. Not counted. ..." It becomes INVALID with IC-03 when `DP(r)` holds (positive test G1C-P03). |
| G1C-N10 | Unverified objects are not recorded as failed | An object was attempted twice with a budget of three and the run ended. | The verify step or the run controller tries to write the object into `FO(r)`. | Rejected. An entry in `FO(r)` needs the full budget. The object is in `UO(r)` with reason `budget-not-exhausted`. `RB(r)` stays false. |
| G1C-N11 | Merged lists | A request carries one combined list of "objects not verified" with both failed and unverified objects. | INVALID is requested. | Rejected, RJ-03. The two lists must be stored separately with separate digests. |
| G1C-N12 | Lists do not cover the manifest | `matched_count + failed_objects_count + unverified_objects_count` is not the manifest object count, or an object is in both lists. | INVALID is requested. | Rejected, RJ-03. |
| G1C-N13 | Failed-object-only evidence, run not ended | `FO(r)` holds one object, budget used. `UO(r)` is empty. The run is unresolved. | INVALID is requested. | Rejected, RJ-01. |
| G1C-N14 | Failed-object-only evidence, run ended, budget not exhausted | `RT(r)` exists. One object has two of three attempts and no verdict. `DP(r)` is false. | INVALID is requested. | Rejected, RJ-02 (and RJ-04, because no cause qualifies: the object is unverified, not failed). The point stays TRANSFERRED, case D. |
| G1C-N15 | Stale worker writes after INVALID | A point became INVALID with `RT(r)` recorded. The old worker resumes (partition ended, pause ended). | The worker requests RUNNING to TRANSFERRED and TRANSFERRED to VERIFIED, writes late VERIFIED evidence, sends a late heartbeat, and sends a late report with an old lease generation. | All rejected and audited (RJ-06, RJ-07). The point stays INVALID. The heartbeat does not revive the run. No asset becomes counted. |
| G1C-N16 | Stale worker writes objects and a manifest after the run end | As N15, on a repository that cannot enforce the token (class F-DEC). | The worker writes objects and a manifest under the run's names. | The repository may accept the bytes (the writer credential can create objects). CG-06 accepts no state for them. `RunStrayWriteFound` is written by the scan. The manifest is never counted (rule E0). The point stays INVALID. `V` and all earlier objects are unchanged (the writer credential cannot delete or overwrite). |
| G1C-N17 | Stale worker changes the lists after the run end | `RT(r)` exists and the point is TRANSFERRED, case D. The old worker finishes re-reading 5 of the 12 unverified objects and reports success. | The worker submits the results, then INVALID is requested. | The results are rejected (LC-2, RJ-07). `UO(r)` stays the frozen list of 12. The guard evaluates the frozen lists. |
| G1C-N18 | Clock-skew alert open, deadline route | `RT(r)` exists. `FO(r)` is empty. `UO(r)` is not empty. `DP(r)` is true. A clock-skew alert for the repository host is open. | INVALID is requested. | Deferred, RJ-09. No state change and no INVALID entry. The point stays TRANSFERRED. Applied after the alert clears or a recorded user decision, with the original expiry time in the evidence record. |
| G1C-N19 | Wall clock jumped forward | The repository host wall clock is moved beyond `t_TRANSFERRED + D_V`. Monotonic elapsed time is below `D_V`. The run has ended and `UO(r)` is not empty. | INVALID is requested. | Rejected, RJ-02 (and the skew alert is raised). `DP(r)` reads monotonic time. No INVALID results from the jump. |
| G1C-N20 | Clock-skew alert open, TE-4 record | `RT(r)` is TE-4. A skew alert for the run controller host is open. | INVALID is requested. | Deferred, RJ-09. The fence decision depended on durations that the alert puts in doubt. |
| G1C-N21 | Invalidation outside CG-06, by principal | Points exist in RUNNING and TRANSFERRED with valid evidence. | A user, an administrator, a Device, the Hub, a sync service, a replication component, and a worker each ask to mark a point INVALID. | All rejected and audited, RJ-05. No state changes. |
| G1C-N22 | Invalidation outside CG-06, by direct write | As N21. | A service writes the INVALID state straight into the run record, or a repository-side tool writes an INVALID marker. | No code path exists that changes the state other than CG-06. A state without its CG-06 audit entry and evidence record is not honoured (rule E0). The protection view reads the state derived from the audit entries and raises an alert for the mismatch (the alert is proposed). |
| G1C-N23 | Invalidation by the owner's cancel request | The owner cancels a run. The worker has not acknowledged and no fence exists. | INVALID is requested. | Rejected, RJ-01. A cancel request is not a terminal event. It qualifies after the stop is acknowledged or a fence is established (TE-3), and then the RUNNING or TRANSFERRED row applies. |
| G1C-N24 | Attempt to invalidate a VERIFIED point through these rows | A point is VERIFIED. A valid `RT(r)` and non-empty lists are forged or valid for the run. | Either new row is requested, by the run controller. | Rejected, RJ-06. The only INVALID transition from VERIFIED is the unchanged "manifest write fails" row. |
| G1C-N25 | Attempt to invalidate a COMMITTED point through these rows | A point is COMMITTED. | Either new row is requested, by any principal including the run controller. | Rejected, RJ-06. The point stays COMMITTED. The only INVALID transition from COMMITTED is the unchanged validation row. |
| G1C-N26 | Attempt to invalidate a VALIDATED point through these rows | A point is VALIDATED, and is the latest VALIDATED point. | Either new row is requested, by any principal. | Rejected, RJ-06. VALIDATED has no outgoing transition. |
| G1C-N27 | Evidence from another run or epoch | The `RT(r2)` or the lists belong to run `r2`, or to an older `run_seq` or `lineage_epoch`. | INVALID is requested for `r1`. | Rejected, RJ-07. |
| G1C-N28 | No cause, or a cause that does not match the lists | The request has no `invalidation_cause`, or says IC-02 with `FO(r)` empty, or says IC-04 with matched objects. | INVALID is requested. | Rejected, RJ-04. |
| G1C-N29 | On-time VERIFIED evidence exists | Every object matched at or before the deadline. The run crashed before VERIFIED was recorded. `RT(r)` exists. | INVALID is requested. | Rejected, RJ-08 (and RJ-04, as no list is non-empty). VERIFIED is recordable from the evidence. Complete evidence is not discarded. |
| G1C-N30 | Completed run | A run reached COMMITTED, TE-1 is recorded. | Either new row is requested. | Rejected. `Ended*(r)` excludes TE-1, and the from-state is wrong (RJ-06). |
| G1C-N31 | Audit append fails | All conjuncts hold. The audit log cannot append. | The request is made. | Nothing is recorded, RJ-12. The point stays in its state and is abandoned. The request is retried idempotently when the log can append. |
| G1C-N32 | Previous VALIDATED point changed | All conjuncts hold. `V` has changed or lost its pin. | The request is made. | Rejected, RJ-11. A separate high alert is raised under the backup architecture. |
| G1C-N33 | Replay and retry after INVALID | A valid request was applied once. | The same request is replayed. A repeat run is started for the same scope. | The replay returns the original outcome with no second state change and no second entry. The repeat run has a new run identifier and a new point. No transition leaves INVALID. |
| G1C-N34 | Late complete verification | The run ended. Every object matched, with the last match recorded after the deadline. | INVALID is requested. | Rejected, RJ-04. `FO(r)` and `UO(r)` are empty, so no cause qualifies. The point stays TRANSFERRED. This test records residual RC-1 (Q-4). |

### 10.2 Positive companions

These show the guard can be satisfied. Each result is checked against the evidence record of section 7.

| ID | Setup | Action | Expected result |
|---|---|---|---|
| G1C-P01 | RUNNING. The worker reports a failure with the current lease generation and releases the lease. `RT(r)` is TE-2. | RUNNING to INVALID is requested. | Accepted once. IC-01. Both lists empty, `verification_started = false`. |
| G1C-P02 | TRANSFERRED. The verify step finds `missing` on every attempt, halts, reports. `RT(r)` is TE-2. `DP(r)` is false. | TRANSFERRED to INVALID is requested. | Accepted. IC-02, `c2_basis = retry-exhausted`. `FO(r)` and `UO(r)` stored separately. |
| G1C-P03 | As G1C-N09, and the deadline passes. No skew alert is open. | The request is repeated. | Accepted. IC-03, `c2_basis = deadline-expired`, `deadline_elapsed_monotonic` recorded. |
| G1C-P04 | The worker is killed before the re-read starts. F-PROC evidence gives TE-2 (`process-exit-observed`). `DP(r)` is true. | The request is made. | Accepted. IC-04. `UO(r)` holds every manifest object. |
| G1C-P05 | Unreachable worker, a fence of class F-ENF is established, TE-4 is recorded, `DP(r)` is true, `UO(r)` is not empty. | The request is made. | Accepted. IC-03. `fence_class = F-ENF` and `fence_proof_ref` stored. |
| G1C-P06 | Operator declares the run terminated (TE-5) with evidence. A fence was not possible. Point is TRANSFERRED with `FO(r)` not empty. | The request is made. | Accepted. IC-02. `end_cause = operator-declared`. |
| G1C-P07 | As G1C-N18, and the skew alert clears. | The deferred request is applied. | Accepted. The original expiry time is in the evidence record. |

## 11. Consistency check

### 11.1 NT-1 ([backup-architecture, section 10](../07-backup-recovery/backup-architecture.md#10-negative-tests-for-the-recovery_point-lifecycle-requirement-1227))

NT-1 today says: a run has reached TRANSFERRED, a listed object is deleted or never written, the run attempts VERIFIED. The re-read cannot find the object, the guard to VERIFIED is false, the point stays TRANSFERRED, never reaches COMMITTED, no asset is reported backed up, an alert is raised, and the latest VALIDATED point is untouched (INV-002, INV-017, INV-028). The text names no INVALID transition. It is not edited here.

| Aspect of NT-1 | Under G1-C | Consistent? |
|---|---|---|
| Re-read cannot find the object | The object enters `FO(r)` with cause `missing` after its full budget. | Yes. "Or was never written" is cause `missing`. |
| Guard to VERIFIED is false | Unchanged. | Yes. |
| "The point stays TRANSFERRED" | True while the run is live (the run has not halted its verify step) and until `RT(r)` is recorded. After the run has ended and reported, the point becomes INVALID with IC-02 at once. | Yes at the observation time of the original test. The sentence needs a time reference (edit E-BA-4). |
| "Never reaches COMMITTED", "no asset reported backed up", alert raised, `V` untouched | Unchanged. The alert comes from the failure record and is not delayed by the state change. | Yes. |
| Failed re-read evidence | The failed re-read evidence of NT-1 is `FO(r)`. Under G1-C it is a cause, and the run-end record still has to exist. A run that records `missing` and goes on re-reading is live, and the point stays TRANSFERRED. | Yes. This is the stated Reviewer decision. |

NT-1 as a test: one phase before the run end (point stays TRANSFERRED, alert raised) and one phase after (point INVALID, IC-02). Both phases are consistent with the invariants cited by NT-1.

### 11.2 Abandoned-run treatment

| Existing text | Under G1-C |
|---|---|
| domain-lifecycle 5.5, "Failures before VERIFIED": an incomplete point whose run has ended is treated as abandoned and never counted. A later cleanup is assumed. | Kept as the interim treatment. Section 8.1 splits it into cases B, C and D. The guard ends the interim for cases that satisfy C1 to C5. Case C (termination not established) stays abandoned with an alert and is never made INVALID without `RT(r)`. |
| backup-architecture 8, rule 7: a point whose run ended before COMMITTED is abandoned and never counted. | Kept. A point also counts as abandoned from the lapse of the lease to `RT(r)` (liveness proposal). |
| backup-architecture 7.5 and A-B04: INVALID and abandoned points are kept 14 days for diagnosis. | The retention clock starts at the INVALID record (deadline proposal 9.6). An abandoned point is kept at least until the transition is recorded. |
| backup-architecture 13, item 2: no INVALID transition from the states before VERIFIED, so the record of an abandoned point stays in its last state. | Closed only for the runs that satisfy the guard. Residual R-1, RC-1 and RC-2 stay open. |
| backup-architecture 3, pin rule: if the point is INVALID or abandoned the pin moves to the latest earlier COMMITTED-or-later point containing the asset. | Unchanged. Neither state counts toward a pin. |

### 11.3 Invariants

| Invariant | Statement (short) | Result under G1-C |
|---|---|---|
| INV-002 | An asset cannot be marked backed up before integrity verification succeeds. | Holds. INVALID is not a counting state. The TRANSFERRED to VERIFIED guard is unchanged. Neither new row produces VERIFIED or COMMITTED. |
| INV-024 | A recovery point cannot be marked valid until restore validation succeeds. | Holds. Both rows go to INVALID only. The COMMITTED to VALIDATED transition is untouched. |
| INV-028 | A damaged or incomplete snapshot must not replace a previously verified recovery point. | Holds. Condition LC-7 and CG-06 additional condition 2 keep `V` unchanged. "Mark the new point INVALID" happens only for runs that have ended. It happens after the retry budget is exhausted or the deadline has passed, and never for a live run. Cases R-1, RC-1 and RC-2 stay without an end state. They are uncounted, so `V` is safe. |
| INV-021, INV-022, INV-027 | One write lease, a stale primary never overwrites, repository not deletable through sync permissions. | Not changed. They are the basis of the fence and credential rules used by C1. |

### 11.4 CG-06 evidence table (proposed rows)

Current CG-06 ([governance-kernel, section 3.6](../03-governance/governance-kernel.md#36-cg-06-recovery_point-state-change)) has six rows and four additional conditions. G1-C would add the following, in the same table form.

| Transition | Evidence required (proposed text) |
|---|---|
| RUNNING to INVALID | The run has ended or been fenced: a RunTerminated entry of type TE-2, TE-3, TE-4 or TE-5 exists for the run, written by the run controller, bound to the run and epoch of the request. No evidence of TRANSFERRED or a later state exists. The evidence record names the invalidation cause IC-01 and holds two empty lists. |
| TRANSFERRED to INVALID | The run has ended or been fenced, as above. The retry budget of the failed objects is exhausted, or the Verification_Deadline of the run has passed. The failed-object list and the unverified-object list are recorded separately and cover the manifest with the matched objects. At least one of the two lists is not empty. No VERIFIED evidence with a timestamp at or before the deadline exists. The evidence record names the invalidation cause IC-02, IC-03 or IC-04. |

| Additional condition (proposed) | Text |
|---|---|
| 5 | A transition to INVALID from RUNNING or TRANSFERRED is accepted only when the Backup_Subsystem run controller requests it for its own run through CG-06. A request from any other principal, and any request to invalidate a VERIFIED, COMMITTED or VALIDATED point under these two rows, is rejected and audited. The transitions are idempotent and not reversible. |
| 6 | Incomplete or failed verification evidence is never evidence that a run ended. A run that is live, or whose lease has lapsed without an established fence and without a RunTerminated entry, is not invalidated. |
| 7 | The deadline-based and TE-4-based parts of the guard are deferred while a clock-skew alert is open for the host that measures them. |

Failure behavior stays as the existing sentence with one addition: a point whose transition to INVALID cannot be recorded stays in its prior state and is abandoned.

### 11.5 Other consistency points

| Point | Result |
|---|---|
| Six states and terminal states | Unchanged. |
| Rule E0 (no state before its evidence, state and evidence together) | Applied: the transition and the evidence record are one CG-06 commit. |
| Credential isolation (backup-architecture 4) | Not used by the guard. The fence uses only what the liveness proposal states, and the administrator credential is not placed on a live system. |
| Reader and writer credential classes and stale writes | The writer credential cannot delete or overwrite. A stale worker can add objects and a manifest. It cannot make a point count and cannot reach `V`. |
| Deadline proposal (not adopted) | G1-C replaces its text for G1 in sections 8.1 and 9.5 (`failed-object record ... exhausted` as an alternative to run-end evidence). Its stop path and `unverified-at-deadline` belong to G2 and are not used. |
| Guard comparison | Q-1 is resolved by this document. Test RG-N14 ("run ended, no failed object, rejected") is superseded for G1-C: the point becomes INVALID after the deadline (IC-03). RG-N16 and RG-N19 stay valid under C1. |

## 12. Open dependencies and decisions requested

### 12.1 Open dependencies

| ID | Dependency | Effect while open |
|---|---|---|
| OD-1 | **Run liveness.** Adoption, or an equivalent that meets I-1 to I-5 (section 4). | Without it the guard is false for every run (section 4.3). Fail closed. |
| OD-2 | **Parameters.** The Verification_Deadline `D_V` and its cap, the minimum `D_min`, the retry budget `r_b` and its back-off, the lease and fence parameters `L`, `E`, `F_try`, `W`. See [rd-05-parameter-evaluation.md](./rd-05-parameter-evaluation.md) and [rd-05-deadline-proposal.md](./rd-05-deadline-proposal.md). No value is chosen or adopted. Every figure in those documents is an Assumption, mostly Low confidence. | The guard is stated symbolically. A test cannot be given numeric expected times until they are set. |
| OD-3 | D-L1: the liveness proposal couples the run-end entry with the state change. G1-C needs two commits for TRANSFERRED (section 4.4). | The revision of the liveness proposal (task 21.3) must resolve it. |
| OD-4 | Q-4 of the comparison: a run that completes verification after the deadline (residual RC-1). | The point stays TRANSFERRED and abandoned. |
| OD-5 | LF-5 and LD-3 of the liveness proposal: a run that dies while VERIFIED (RC-2). | Not touched. |
| OD-6 | A stop or stall rule for a live run that makes no progress (residual R-1). | G1-C stops no run. |
| OD-7 | The treatment of a stray manifest of an INVALID point (finding F-6 of the comparison). | Not touched. |
| OD-8 | Amendment vehicle. AM-16 is reserved and not created. | No adoption path exists until the Reviewer decides. |

### 12.2 Decisions requested

| ID | Decision | Recommendation |
|---|---|---|
| D-G1C-1 | Accept the reading of Q-1: incomplete (unverified) evidence qualifies as an invalidation cause, never proves the run ended. | Accept. It follows the Reviewer instruction. |
| D-G1C-2 | Confirm that after a run has ended with exhausted failed objects, INVALID is recorded without waiting for `D_V`. | Accept. Reviewer condition R-2 says "or". Impact: a faster end state and wording than baseline G1. |
| D-G1C-3 | Confirm that a failed-object list does not replace the run-end record. | Accept. It is needed for "a live run is never invalidated". |
| D-G1C-4 | Confirm that unverified objects wait for the deadline and have no retry-budget route. | Accept. By definition they have used no full budget. |
| D-G1C-5 | Decide how OD-1 to OD-8 are scheduled before any adoption. | Reviewer. |

Confidence: **Medium** that the guard satisfies the five conditions R-1 to R-5 (it is a conjunction and each is a named conjunct). **Low** for the behavior of any numeric timing, because no parameter is chosen and nothing was run.

## 13. Edits that would be made if adopted (none made)

No file named below was edited by this task. Line numbers are those of the files on 2026-11-30 and would change. Each edit also needs a version bump and a new `Last updated` date, a link check, and an amendment record. The amendment is not created here (AM-16 reserved).

### 13.1 domain-lifecycle.md (section 5.5 and section 6)

| ID | Location | Edit |
|---|---|---|
| E-DL-1 | State diagram (lines 289 to 299) | Add `RUNNING --> INVALID` and `TRANSFERRED --> INVALID` after `VERIFIED --> INVALID`. |
| E-DL-2 | Transition table, after the RUNNING to TRANSFERRED row (line 304) | Insert the RUNNING to INVALID row of section 5 with its guard: "The run has ended or been fenced (a RunTerminated entry of type TE-2 to TE-5 exists for the run), no evidence of a later state exists, the evidence record names cause IC-01 and holds two empty lists, and the Backup_Subsystem run controller requests it through CG-06. A missing heartbeat or an expired lease alone does not satisfy this guard." |
| E-DL-3 | Transition table, after the TRANSFERRED to VERIFIED row (line 305) | Insert the TRANSFERRED to INVALID row with the guard of section 3.2 in words: run ended or fenced; retry budget of the failed objects exhausted, or the Verification_Deadline passed; the failed-object list and the unverified-object list recorded separately; no on-time VERIFIED evidence; a cause code; requested by the run controller through CG-06. State that incomplete re-read evidence is a cause and is not evidence that the run ended. |
| E-DL-4 | Rule "Failures before VERIFIED" (line 316) | Replace by: a run that ends before VERIFIED leaves its point abandoned until the guarded transition to INVALID is recorded. A live run and a run whose lease lapsed without a recorded end are never invalidated. Cases that the guard does not cover (live run past the deadline, late complete verification, run that dies while VERIFIED) stay abandoned and uncounted. |
| E-DL-5 | Rule "No skipping" (line 315) | No change. Add nothing. Still true. |
| E-DL-6 | Section 5.4 (line 260 on) | Add run-level data only if the liveness proposal is adopted: `run_seq`, `lease_generation`, `fence_class`. |
| E-DL-7 | Section 6, completeness check (line 373) | Mark the open point (no INVALID from RUNNING or TRANSFERRED) as closed by the adopted amendment, with the residual cases R-1, RC-1 and RC-2 listed as open. |
| E-DL-8 | Header | Version and `Last updated`. |

### 13.2 backup-architecture.md

| ID | Location | Edit |
|---|---|---|
| E-BA-1 | Section 7.5 (line 205) | Replace "Points that are INVALID or abandoned are kept for diagnosis for a short period (A-B04)" with: INVALID points are kept for diagnosis for a short period counted from the INVALID record. An abandoned point that is not yet INVALID is kept at least until the transition is recorded. Neither counts toward any protection claim, retention pin or compliance state. |
| E-BA-2 | Section 8, INVALID row (line 220) | Evidence column: add "or the run ended before VERIFIED, or its verification could not complete after the run ended, with the cause code (IC-01 to IC-04)". Wording column: use the wording of section 8.2 of this document. Add the two lists to the evidence ("failed objects, unverified objects, recorded separately"). |
| E-BA-3 | Section 8, rule 7 (line 230) | Replace by: a point whose run ended before COMMITTED is abandoned until CG-06 records INVALID, and is never counted. Incomplete verification evidence does not show that a run ended. |
| E-BA-4 | Section 10, NT-1 (line 268) | Add: "While the run is live, the point stays TRANSFERRED. When the run has ended and the failed object has used its retry budget, the point becomes INVALID with cause IC-02." Add a time reference to the check. |
| E-BA-5 | Section 10, after NT-3 (line 270) | Add negative tests from section 10 of this document, with the next free NT identifiers at adoption time. This document reserves none. |
| E-BA-6 | Section 5.1, step 8 | Add: the verify step records failed objects and unverified objects as two separate lists, writes a failed object only after its whole retry budget, and halts and reports when a failed object is recorded. |
| E-BA-7 | Section 11, row "Repository full" (line 285) | Replace "The point is abandoned." with "The point is abandoned until the run end is recorded and the point moves to INVALID." Add a row for an unresolved run and for termination not established. |
| E-BA-8 | Section 12.1, A-B04 (line 301) | Say the 14 days run from the INVALID record. Add assumption rows for `D_V` and the retry budget only after the Reviewer selects values. None is added now. |
| E-BA-9 | Section 13, item 2 (line 320) | Mark closed for runs that satisfy the guard. Add open items OD-4 to OD-7. |
| E-BA-10 | Section 14, header | Coverage rows for 12.8, 12.14, 12.15, 12.27 point to the new sections. Version and `Last updated`. |

### 13.3 governance-kernel.md (section 3.6, CG-06)

| ID | Location | Edit |
|---|---|---|
| E-GK-1 | Evidence table, after RUNNING to TRANSFERRED | Insert the RUNNING to INVALID row of section 11.4. |
| E-GK-2 | Evidence table, after TRANSFERRED to VERIFIED | Insert the TRANSFERRED to INVALID row of section 11.4. |
| E-GK-3 | Additional conditions, after condition 4 | Insert conditions 5, 6 and 7 of section 11.4. |
| E-GK-4 | Failure behavior sentence | Add: "A point whose transition to INVALID cannot be recorded stays in its prior state and is abandoned." |
| E-GK-5 | Section 4 (audit entries) | Add the evidence record fields of section 7 for the `RecoveryPointTransition` entries of these two rows. The RunTerminated family and `DeclareRunTerminatedCommand` belong to the liveness proposal and would be added only if it is adopted. |
| E-GK-6 | Header | Version and `Last updated`. |

### 13.4 Scenario and test documents

| ID | File and location | Edit |
|---|---|---|
| E-SC-1 | `scenario-catalog.md`, section 7 (after SC-NT-03, line 121) | Add scenarios for: live slow run not invalidated, missing heartbeat alone, unverified-only after run end, failed-only after run end, stale worker after INVALID, skew deferral, non-CG-06 attempts, attempts against VERIFIED, COMMITTED and VALIDATED. Next free SC-NT identifiers. |
| E-SC-2 | `scenario-catalog.md`, section 10 (coverage check) | Update the count of SC-NT scenarios for requirement 31.6. |
| E-SC-3 | `scenario-catalog.md`, SC-NT-01 (line 119) | Add the time reference to the expected result, as E-BA-4. |
| E-TP-1 | `recovery-test-plan.md`, section 4, fault set (after FS-7, line 65) | Add faults: worker pause with lease lapse, worker kill before re-read, worker kill mid re-read, partition between controller and worker, repository without a token check, clock jump, repository host with a skew alert. |
| E-TP-2 | `recovery-test-plan.md`, section 5, Group A (after NT-3, line 77) | Add Group A tests from section 10 of this document, each with its fault, environment, repeat rule and expected result. Repeat on every change to either new guard row and before each phase exit that includes the backup subsystem. |
| E-TP-3 | `recovery-test-plan.md`, section 12 and 13 | Register the assumptions and open items OD-1 to OD-8 once the Reviewer chooses parameters. |
| E-TM-1 | `traceability-matrix.md` | Add rows for R12 criteria 12.8, 12.14, 12.15, 12.27 pointing to the new sections and tests. |
| E-VD-1 | `amendment-log.md`, `assumptions-log.md`, `unverified-claims-index.md` | Record the amendment (AM-16 or a successor, the Reviewer decides) and the parameters as Assumptions. Not done here. |
| E-VD-2 | `rd-05-guard-comparison.md`, `rd-05-deadline-proposal.md` | Annotate Q-1 as answered and mark RG-N14 and the G1 text of section 8.1 as superseded by the adopted guard. Not done here. |

## 14. Requirement coverage

| Requirement | Where covered |
|---|---|
| 12.8 One state, no state before evidence | Sections 3, 7 and 11.5 (rule E0, evidence written with the state) |
| 12.9 Six states and evidence | Section 5 |
| 12.14 Failed or late validation, deadline | Sections 3.3, 6 and 9 |
| 12.15 A damaged point never replaces a verified point | Section 11.3 (INV-028), tests G1C-N32 |
| 12.27 Negative tests | Section 10 |

Sources used: [rd-05-guard-comparison.md](./rd-05-guard-comparison.md), [rd-05-run-liveness-proposal.md](./rd-05-run-liveness-proposal.md), [rd-05-deadline-proposal.md](./rd-05-deadline-proposal.md), [domain-lifecycle.md](../02-architecture/domain-lifecycle.md), [backup-architecture.md](../07-backup-recovery/backup-architecture.md), [governance-kernel.md](../03-governance/governance-kernel.md), [invariants.yaml](../03-governance/invariants.yaml). No external source was used.
