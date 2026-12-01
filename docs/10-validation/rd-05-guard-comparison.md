# RD-05 Guard Comparison: G1 and G2

| Field | Value |
|---|---|
| Title | RD-05 Guard Comparison: G1 and G2 |
| Status | Draft, decision support for Reviewer decision D-05a. Changes no state machine and no other document. |
| Version | 0.1.0 |
| Last updated | 2026-11-30 |
| Linked requirements | [R12](../../.kiro/specs/personal-media-ecosystem/requirements.md) (12.8, 12.9, 12.10, 12.11, 12.14, 12.15, 12.27) |

## 1. Status, scope and Reviewer decision

This document compares two guard structures for the two proposed RD-05 transitions, RUNNING to INVALID and TRANSFERRED to INVALID. It edits no state machine, no gate, no test and no other file. Every predicate, test identifier and wording below is a proposal.

**Reviewer decision recorded for this task.**

| Guard structure | Standing | Source |
|---|---|---|
| **G1** | **Baseline.** The guard structure of the RD-05 section of the [remediation plan](./reviewer-remediation-plan.md): TRANSFERRED to INVALID needs all of (1) run-end evidence, or retry budget exhausted with the failed-object list; (2) failed re-read evidence recorded; (3) the verification deadline has passed. RUNNING to INVALID needs a terminal run outcome with a run-end audit entry. | Reviewer |
| **G2** | **Not adopted.** Needs further justification. It is the alternative recommended in section 8.1 of the [deadline proposal](./rd-05-deadline-proposal.md). | Reviewer |

Consequences for how this document reads: G1 is the reference case. G2 is analysed for its additional exposure, and nothing here argues that G2 is adopted. The comparison does not choose a deadline value, a retry budget or a liveness rule. Those are open (section 8).

**Difference from the deadline proposal.** Section 8.1 of the [deadline proposal](./rd-05-deadline-proposal.md) wrote G1 as "(run-end evidence or failed-object record) and deadline passed", with no separate failed re-read conjunct. The Reviewer's G1 has three conjuncts, including (2). This document uses the Reviewer's G1. The difference matters (scenario S5b, question Q-1).

**Run liveness.** The run-liveness proposal (`rd-05-run-liveness-proposal.md`, task 20.3) is being written in parallel and does not exist yet when this document is written. It is referenced here by name only, is not linked and is not edited. Section 6 lists what this comparison requires of it. Nothing here assumes its content.

## 2. Terms and predicates

### 2.1 Primitive predicates

| Predicate | Meaning | Source or owner |
|---|---|---|
| `S(p) = x` | The recorded state of Recovery_Point `p` is `x`. A transition is applied only if `S(p)` equals its from-state at the moment of the atomic write (compare-and-set, requirement H1). | CG-06 |
| `Live(r)` | Run `r` has a valid writer lease or heartbeat and has no terminal outcome. | **Open: run-liveness proposal** |
| `Term(r, c)` | Run `r` has a terminal outcome with cause `c`, where `c` is one of `failed`, `cancelled-by-owner`, `lease-expired`, `deadline-stop`. `deadline-stop` exists only under G2. | Run record |
| `RunEnd(r)` | `Term(r, c)` holds for some `c`, and a run-end audit entry exists that names `c` and the run identifier. | Rule E0 |
| `NoLater(p)` | No evidence of VERIFIED or a later state exists for `p`. | Run record |
| `FL(r)` | A failed-object record for `r` is durable and audited, lists at least one manifest object with a cause code, and every listed object has used its full retry budget. | Deadline proposal, section 8 |
| `FRR(r)` | The failed re-read evidence of NT-1 for `r` is recorded: the re-read of at least one manifest object failed (cause `missing`, `checksum-mismatch` or `unreadable-after-retries`). | NT-1 |
| `DP(r)` | The Verification_Deadline of `r` has passed. It is `t_TRANSFERRED + D_V`, stored in the run record at the TRANSFERRED record, and evaluated on the repository host with the monotonic check of [backup-architecture](../07-backup-recovery/backup-architecture.md) section 11. | Deadline proposal, section 3 (proposal, no value adopted) |
| `OTV(r)` | Complete VERIFIED evidence for `r` exists (every manifest object matched, cut check passed) with a recorded timestamp at or before the deadline. | Deadline proposal, section 7.4 |
| `BS(r)` | The requesting principal is the Backup_Subsystem run controller for run `r`, acting through CG-06. | CG-06, AM-16 proposal |
| `Stopped(r)` | The Backup_Subsystem has stopped run `r` after `DP(r)`, `Term(r, deadline-stop)` and its run-end entry are recorded, and the unverified objects are listed. | G2 only |

### 2.2 Transition guards

The RUNNING to INVALID guard is the same in G1 and G2. The two structures differ only in the TRANSFERRED to INVALID guard.

```
RUNNING -> INVALID (G1 and G2):
    S(p) = RUNNING  and  RunEnd(r)  and  NoLater(p)  and  BS(r)

TRANSFERRED -> INVALID, G1 (Reviewer baseline):
    S(p) = TRANSFERRED  and  BS(r)
    and  ( RunEnd(r)  or  FL(r) )          -- conjunct (1)
    and  FRR(r)                            -- conjunct (2)
    and  DP(r)                             -- conjunct (3)

TRANSFERRED -> INVALID, G2 (not adopted):
    S(p) = TRANSFERRED  and  BS(r)  and  not OTV(r)
    and  (  RunEnd(r)                      -- (a)
         or FL(r)                          -- (b)
         or ( DP(r) and Stopped(r) ) )     -- (c)
```

Observations that follow directly from the predicates:

1. **G1 implies G2.** G1 requires `(RunEnd or FL)`, which is G2 (a) or (b). `FRR(r)` means at least one object failed to re-read, so `OTV(r)` cannot hold, and `not OTV(r)` is true. Every state in which G1 allows INVALID is also a state in which G2 allows it. G2 allows more. G2 never allows less.
2. **In G1, conjuncts (2) and (3) are conjunctive on top of (1).** The deadline can only delay the transition. It can never cause it alone.
3. **In G2, the deadline is an alternative path (c).** It is the only path in either structure that begins with the Backup_Subsystem ending a run that was live.
4. **G1 as written does not say who stops a live run or what happens to a run that stays live after the deadline.** G2 (c) does (`Stopped`).

The common precondition `not OTV(r)` is stated in the deadline proposal's G2 text. G1 does not need it because `FRR(r)` excludes `OTV(r)`.

### 2.3 Principle P-LIVE

**P-LIVE: a live run cannot be invalidated.** Formally, no accepted transition to INVALID may exist with `Live(r)` true at the instant of acceptance, where the run's ability to still write, re-read or record evidence defines "live".

P-LIVE is stated for the run, not only for the lease. A run whose process is alive but which the Backup_Subsystem has not yet fenced is live. Section 5 shows how each guard satisfies P-LIVE and where it needs the run-liveness proposal.

### 2.4 Required hardening (not part of G1 or G2, needed by both)

The guards above are necessary but are not enough on their own. Section 5 shows that both structures also need the following. They are conditions on the implementation of CG-06, not changes to G1 or G2. Each is a finding or question for the Reviewer in section 8.

| ID | Requirement |
|---|---|
| H1 | **Compare-and-set.** CG-06 applies a transition and its audit entry atomically, and only if the point is still in the from-state. INVALID has no outgoing transition. |
| H2 | **Run identity.** Every request, every run-end entry and every evidence record carries the run identifier and an epoch. CG-06 rejects evidence whose epoch differs from the epoch of the request. |
| H3 | **Fencing.** `RunEnd(r)` is valid only after the writer of `r` can no longer write to the repository or record evidence (for example, the repository rejects the old epoch). Provided by the run-liveness proposal, if it provides it. |
| H4 | **Monotonic time.** `DP(r)` is evaluated as monotonic elapsed time since the stored `t_TRANSFERRED`, on the repository host. It is deferred while a clock-skew alert for that host is open. |
| H5 | **On-time precedence.** If `OTV(r)` holds, INVALID is rejected even if VERIFIED has not been recorded yet, and VERIFIED is then recordable from the evidence (deadline proposal, section 7.4). |
| H6 | **Idempotency.** A repeated request returns the original outcome and creates no second state change. |

## 3. Scenario table

Common premises. Point `V` is the latest VALIDATED point and is untouched in every row (INV-028). A TRANSFERRED point is never counted as a backup of any asset (INV-002, CG-06 condition 3). "Abandoned" is the existing interim treatment of [domain-lifecycle, section 5.5](../02-architecture/domain-lifecycle.md#55-recovery_point): the point of an ended run is never counted, pinned or used as a protection claim. `D_V` has no adopted value, so the table uses `t_T` for the TRANSFERRED time and `D_V` for the deadline length.

The wording column is proposed wording for the protection view. It reuses the wording of section 7.5 of the [deadline proposal](./rd-05-deadline-proposal.md) where that exists. Wording marked **new** is not in any document and is proposed here.

| # | Scenario and premise | Approach | Resulting state | Evidence recorded | Reported to the user |
|---|---|---|---|---|---|
| S1 | **Normal run completion.** Every object matches and the cut check passes at a time at or before `t_T + D_V`. | G1 | TRANSFERRED to VERIFIED, then the existing path. No INVALID guard is evaluable, because the state is no longer TRANSFERRED (H1). | Re-read results for every manifest object, cut check result, VERIFIED audit entry. | "Data written, not yet verified." until VERIFIED. Reported as backed up from COMMITTED ("backed up, not yet validated"). |
| S1 | (same) | G2 | Same as G1. `OTV(r)` makes INVALID unreachable (H5). | Same. | Same. |
| S2 | **Definitive verification failure.** An object is `missing` or has `checksum-mismatch` on every attempt. The run records the failure and finishes. The deadline has not passed. | G1 | TRANSFERRED, abandoned. `FL`, `FRR` and `RunEnd` hold, `DP` does not. Becomes INVALID when `DP` holds. | Failed-object record with cause codes and attempt counts, the re-read failure (NT-1), run-end entry, alert. | Before the deadline: **new** "Verification failed for N objects. This run is not counted. The previous validated point remains the recovery source." (state label stays TRANSFERRED). After the deadline: "Failed. Objects could not be verified. The previous validated point remains the recovery source." |
| S2 | (same) | G2 | INVALID as soon as the record is durable and audited (path (a) or (b)). | Same as G1, plus the INVALID audit entry with cause. | "Failed. Objects could not be verified. The previous validated point remains the recovery source." (existing wording). |
| S3 | **Retry exhaustion without a known cause.** One object returns an error or timeout on every attempt (`unreadable-after-retries`). The bytes are not known to be wrong. Other objects may still be unverified. | G1 | TRANSFERRED until `DP(r)` holds. A run still re-reading other objects stays live, so P-LIVE needs `FL` to be written when the run halts verification (section 5.3, Q-2). | Failed-object record with cause `unreadable-after-retries`, attempt count, alert. No claim of corruption. | Same limited wording as S2 before the deadline, with the cause stated as "could not be read", not "damaged" (deadline proposal, section 8, rule 4). |
| S3 | (same) | G2 | INVALID once `FL(r)` holds, which has the same P-LIVE question for a run that is still verifying other objects. | Same plus INVALID audit entry. | "Failed. Objects could not be verified." with the cause "could not be read". |
| S4 | **Deadline expiration.** The run is live and slow. `DP(r)` is true. No object has failed. Verification is incomplete. | G1 | **No transition.** `RunEnd` and `FL` are false. The point stays TRANSFERRED and the run stays live. The deadline alone does nothing. | The deadline and its stored parameters (recorded at `t_T`). No expiry evidence is written, because G1 defines no expiry action. | "Data written, not yet verified." The view can mark the point overdue. That mark is a view, not a state. |
| S4 | (same) | G2 | INVALID through path (c): the Backup_Subsystem stops the run, records `deadline-stop`, then records INVALID. | Run-end entry with cause `verification-deadline-expired-incomplete`, count of verified and unverified objects, unverified list (`unverified-at-deadline`, not counted as failed), alert, INVALID audit entry. | "Failed. Verification did not finish in time. The previous validated point remains the recovery source." |
| S5a | **Crashed run, died in RUNNING.** The process ends. The lease lapses. No object write is in flight. | G1 | RUNNING to INVALID when `RunEnd` is recorded. Interim: RUNNING and abandoned. | Run-end entry with cause (`lease-expired` or `failed`), no later-state evidence. | Interim: "Run ended without completion. Not counted." (**new**). After: "Failed. The run ended before the data was written. The previous validated point remains the recovery source." (**new**). |
| S5a | (same) | G2 | Same as G1. The RUNNING guard is identical. | Same. | Same. |
| S5b | **Crashed run, died in TRANSFERRED** before or during the re-read, no object failed. | G1 | **TRANSFERRED, abandoned, indefinitely, on the literal reading.** `RunEnd` holds and `DP` eventually holds, but `FRR(r)` has no evidence: nothing failed, the run just stopped. The point is not counted, and no end state is ever recorded. See Q-1. | Run-end entry, unverified list if the supervisor writes one. No re-read failure. | Interim wording as S5a. The point stays in the view as abandoned. No "Failed" wording is justified by the state. |
| S5b | (same) | G2 | INVALID once the run-end entry is durable (path (a)). | Run-end entry, unverified list, INVALID audit entry. | "Failed. The run ended before verification. The previous validated point remains the recovery source." (**new**) |
| S5c | **Unreachable run.** A network partition or a stalled host: the controller sees no heartbeat but the writer process may still be alive and may still reach the repository. | G1 | RUNNING: RUNNING to INVALID once the lease expires and `RunEnd` is recorded. TRANSFERRED: no INVALID without `FRR` and `DP`, so a lapsed lease alone never invalidates. | Run-end entry with cause `lease-expired`. For TRANSFERRED, a lapsed lease is not failed re-read evidence. | "Run status unknown. Not counted." while the lease question is open (**new**). After INVALID, as S5a. |
| S5c | (same) | G2 | RUNNING: same as G1. TRANSFERRED: INVALID at lease expiry (path (a)), without any positive evidence of failure. | Run-end entry with cause `lease-expired`, INVALID audit entry. | As S5b. Wrong if the run was alive and finished (section 5.2, 5.4). |

Reading the table:

- G1 and G2 give the same result for S1, S5a and the RUNNING half of S5c.
- G1 gives a later INVALID than G2 for S2 and S3, by the remaining time to the deadline.
- G1 gives **no end state** for S4 and S5b on the literal reading. G2 gives one, but by a different route in each case (a stop, and a run-end entry).
- G2 invalidates the TRANSFERRED point of an unreachable run (S5c) on the loss of heartbeat alone.

## 4. Time spent not counted and not terminal

Under G1 an ended run that has failed definitively (S2, S3) waits for the deadline. The wait is up to `D_V`. With the proposal's cap option C1 that can be up to 72 hours (Critical), 7 days or 14 days (Standard). Those values are the proposal's Assumptions and are not adopted. During the wait:

- The point is abandoned: not counted, not pinned, not a protection claim (INV-002, CG-06 condition 3). No protection claim is lost, because a TRANSFERRED point never supported one.
- The diagnostic retention clock of [A-B04](../07-backup-recovery/backup-architecture.md) (14 days) has not started if it starts at the INVALID record. Under G1 it starts later.
- The alert for the failure has already been raised from the failure record (NT-1 says an alert is raised). The alert does not depend on the state, so G1 does not delay the alert. It delays the terminal state and the final wording.
- The repeat run is a new run and a new point in both structures. No state is reused.

Under G1 a point can also stay TRANSFERRED with no end state (S4, S5b). Section 8 treats this as a finding.

## 5. Premature invalidation analysis

### 5.1 Definition

A transition to INVALID is **premature** if it is accepted while any of these holds:

| Kind | Condition |
|---|---|
| P1 | The run is live (P-LIVE violated). |
| P2 | Qualifying VERIFIED evidence exists, or would be recorded on time (`OTV` true, or an on-time result still in flight). |
| P3 | The evidence behind the guard is wrong: it belongs to another run or epoch, was written by a stale writer, or came from a wrong clock reading. |

The cost of a premature INVALID is bounded and is stated plainly. INVALID is terminal, so the point cannot be promoted later. The run's work on that point is lost and the next run must create a new point (reusing objects already in the repository by content identity, which the next run re-reads at VERIFIED). No protection claim is lost, because a TRANSFERRED or RUNNING point supports none. INV-002 is not violated and `V` is untouched (INV-028). A premature INVALID does cost a wasted run and a false "Failed" report. The opposite error, never reaching an end state, is not premature but is also recorded (section 8).

Neither structure can invalidate a VERIFIED, COMMITTED or VALIDATED point. The only from-states are RUNNING and TRANSFERRED, and CG-06 additional condition 5 of the proposal rejects any other request.

### 5.2 Summary

| Vector | RUNNING to INVALID (G1 and G2) | TRANSFERRED to INVALID, G1 | TRANSFERRED to INVALID, G2 |
|---|---|---|---|
| Live run (P1) | Held, if `RunEnd` implies the writer is fenced (H3, D1 to D4). | Held, by three conjuncts. Needs a halted verify step for path `FL` (Q-2) and D1 to D4 for `RunEnd`. | Held for path (a) and (b) on the same conditions. Path (c) ends the run first. It depends on a working stop (D3). Held only if the stop is complete before INVALID. |
| Race with on-time VERIFIED (P2) | H1 and H5 needed. | `FRR` excludes `OTV`, so a successful on-time run cannot satisfy G1. Residual: failed record written while the same run still completes. | `not OTV` and H1 needed. Exposure through path (a) when a crash follows complete verification (RG-N08, RG-N22). |
| Clock skew (P3) | Lease expiry is clock-based (D5). Same in both. | `DP` is a conjunct. A fast clock cannot invalidate without `FRR` and `RunEnd` or `FL`. A slow clock delays. | `DP` is on path (c) alone. A fast clock can stop a verifying run early. Paths (a) and (b) are not deadline-based. |
| Slow but live writer | Held while the heartbeat is valid. Fails if heartbeat starvation looks like death and the worker is not fenced. | Same for `RunEnd`. Deadline passage adds no exposure. | Path (c) stops a slow but live verifier at `D_V` by design. Path (a) as G1. |
| Stale writer after INVALID | Rejected by H1 and H2. Repository writes need H3. | Same. | Same. |
| Net | Same as G2 for the RUNNING row. | **Smallest exposure.** Subset of G2. | **Larger exposure.** Superset of G1. |

"Held" means that, under the stated hardening, no accepted transition violates the kind named. It does not mean tested. Nothing has been run.

### 5.3 The principle P-LIVE: how it holds, and where it depends on the liveness proposal

#### RUNNING to INVALID (both)

The guard is `RunEnd(r)`. `RunEnd(r)` requires a terminal outcome (`failed`, `cancelled-by-owner` or `lease-expired`) and an audit entry. `Live(r)` is defined as a valid lease and no terminal outcome. So `Live(r)` and `RunEnd(r)` cannot both be true by definition, and a request made while `Live(r)` holds fails the guard (RG-N01).

This holds only as far as the definition of `Live(r)` is correct. Four points depend on the run-liveness proposal (`rd-05-run-liveness-proposal.md`), none of which any existing document defines:

| ID | What this comparison needs from the liveness proposal | If missing |
|---|---|---|
| D1 | A definition of the writer lease or heartbeat: who issues it, who renews it, and where it is recorded. | `Live(r)` has no definition. P-LIVE is stated but cannot be tested. |
| D2 | An expiry rule with a margin larger than the longest pause a healthy writer can have (a long IO stall, a pause for repository contention). | A slow but live writer is declared dead. Section 5.5. |
| D3 | Fencing: after expiry or stop, the old writer cannot write objects, record evidence or request transitions (H3). | A partitioned writer continues. Section 5.6. |
| D4 | Who writes the run-end entry when no process remains, and how that entry names the epoch. | No `RunEnd` for a crash. The point stays abandoned forever (S5a, S5b). |
| D5 | The clock behind lease expiry, and its behavior under skew. | Skew changes `Live(r)`. Section 5.4. |

Without D1 to D5, both structures **state** P-LIVE and cannot **show** it for the RUNNING transition. This is the main dependency. It is the same for G1 and G2.

#### TRANSFERRED to INVALID, G1

G1 needs `(RunEnd or FL)`, `FRR` and `DP`. P-LIVE holds along two routes:

- **Via `RunEnd`:** as for RUNNING (D1 to D5), plus the evidence `FRR` and the time `DP`. A lapsed lease alone cannot invalidate. This is where G1 is safer than G2.
- **Via `FL`:** the retry budget of each listed object is used up and the record is durable. `FL` does not by itself require that the run has stopped. A run may have recorded one failed object and still be re-reading the others, so it is live. Invalidating at that moment cuts off nothing that could still succeed, because every manifest object is required for VERIFIED (one failed object blocks it permanently, and a recorded object is never retried inside the same point). But the literal principle says a live run cannot be invalidated. To keep P-LIVE literally true, the `FL` route has to carry the condition that the run's verify step has halted and recorded its own terminal outcome `failed` (the run ends itself). This is a clarification of G1, not a change to the Reviewer's text, and it is question Q-2. With it, the `FL` route reduces to `RunEnd` with cause `failed`.

G1 never stops a run. It does not need the stop control of the liveness proposal, only its detection of an ended run.

#### TRANSFERRED to INVALID, G2

Paths (a) and (b) are as G1, minus conjuncts (2) and (3). They need the same D1 to D5 and the same Q-2, and they have no `FRR` and no `DP` as additional protection.

Path (c) is the only place where the Backup_Subsystem ends a run that was live. P-LIVE holds only if the sequence is: (1) stop the run, (2) the old writer is fenced and acknowledges or can no longer act (H3), (3) the run-end entry `deadline-stop` is written, (4) then, and only then, INVALID. If step 4 can happen before step 2 completes, the transition invalidated a live run. G2 therefore depends on the liveness proposal for a **stop and fence** operation (D3), not only for detection. G1 does not.

### 5.4 Clock skew

| Question | G1 | G2 |
|---|---|---|
| Which guard terms read a clock? | `DP` (conjunct 3), and `RunEnd` if its cause is `lease-expired` (D5). | `DP` (path (c) only), and `RunEnd` for `lease-expired` in paths (a) and the RUNNING guard. |
| Effect of a clock that runs fast (or jumps forward) on the repository host | `DP` becomes true early. It still needs `(RunEnd or FL)` and `FRR`. A healthy live run with no failure is not invalidated. A run with a real failure is invalidated earlier than the deadline, which is not premature in the sense of P1 to P3 because no later evidence could succeed (a recorded failure is permanent). | `DP` becomes true early. Path (c) stops a healthy, on-time verifier. **This is a P1 and P2 hazard** (a run that would have verified in time is ended and invalidated). |
| Effect of a clock that runs slow (or jumps back) | The deadline passes late. A wait that is longer. Not premature. | Path (c) fires late. Not premature. |
| Mitigation | H4: monotonic elapsed time since the stored `t_T`, on the repository host, and deferral while a skew alert is open (deadline proposal, section 3.2, rule 4). | Same. Needed more, because the deadline is a path on its own. |
| Residual | Undetected skew of the lease clock (D5) can still produce a false `lease-expired`. | The same, plus undetected skew larger than the margin between the estimate and `D_V`. The margin is the parameter `k` of the proposal, a Low-confidence Assumption that is not adopted. |
| Effect on the stored deadline | `D_V` is fixed at `t_T` and never recomputed (deadline proposal, section 3), so a later Policy change does not move it. | Same. |

Paths that do not read a clock: G2 (b) and G1's `FL` conjunct. These can be skewed only through the timestamps used by H5, which compare an evidence time to the deadline. H5 uses the same monotonic base as H4.

### 5.5 A writer that is slow but live

| Phase | G1 | G2 |
|---|---|---|
| RUNNING, heartbeat valid | Rejected (`RunEnd` false). RG-N01. | Same. |
| RUNNING, heartbeat starved (the writer is busy and misses a renewal) | If the lease margin (D2) is smaller than the stall, `lease-expired` is recorded. The writer is live in fact. Held only if the writer is fenced (H3) and the cost is accepted: INVALID, wasted run. This is a **P1 hazard in both**, and the same one. | Same. |
| TRANSFERRED, verifier slow, heartbeat valid, deadline passed | **Nothing happens.** No `RunEnd`, no `FL`. The verifier may finish after the deadline. Whether VERIFIED is then accepted is not defined by G1 (question Q-4). | Path (c): the verifier is stopped at `D_V` by design. That is the intended use of the deadline and it ends a live run. It is not a violation of P-LIVE only if the stop is complete first (section 5.3). It is premature in the sense P1 if `D_V` is set too small for the repository. The size of `D_V` is an open parameter. |
| TRANSFERRED, verifier slow, with a recorded failed object for another object | Waits for `DP`. Not premature. | Invalidated at once, after the verify step halts (Q-2). |

The slow-but-live case is where the structures differ most. G1 never ends a slow verifier. G2 ends it by design at the deadline.

### 5.6 A stale worker writing after invalidation

A "stale worker" is a writer or verifier of run `r` that continues after `r`'s point became INVALID (a partitioned or paused process that resumes).

| Stale action | Outcome under both structures | Depends on |
|---|---|---|
| Requests RUNNING to TRANSFERRED or TRANSFERRED to VERIFIED for the point | **Rejected.** INVALID has no outgoing transition and CG-06 applies a transition only if the point is in the from-state (H1). The audit records the rejection. | H1. No dependency on the liveness proposal. |
| Writes a late run-end entry or a late VERIFIED evidence record | **Rejected** if the epoch is not the epoch of the current run-end record (H2). | H2. |
| Writes objects to the Backup_Repository | Content-addressed objects with no state. They count toward nothing. The next run re-reads every manifest object at VERIFIED, so reuse by content identity cannot carry unverified bytes into a point. Whether the repository **refuses** the write depends on fencing. | D3, H3. If not fenced, orphan objects accumulate until pruning. |
| Writes the manifest of the invalidated point | **Open.** A manifest in the repository for an INVALID point could be read by a restore tool that scans the repository without the Catalog. Section 8 of the backup architecture says the manifest is written as the final atomic step of the run, with the audit entry for the state change. How a repository scan treats a manifest whose point is INVALID is not stated. | D3, H3, and a rule that a manifest counts only with its COMMITTED record. Not established here. |
| Heartbeat arrives after expiry | Does not revive the run. `Term` is recorded and the epoch is closed (H2). | D1, D2. |

G2 adds no stale-worker exposure of its own, except that path (c) creates a stale worker deliberately (the run is stopped). A stop that is not fenced is a stale worker by construction.

### 5.7 Races

| Race | G1 | G2 |
|---|---|---|
| **VERIFIED vs INVALID** requested at the same time | Exactly one wins (H1). `FRR` holds only if an object failed, so a point with complete on-time evidence is not invalidated by G1. If a failed object is recorded and VERIFIED is still requested, VERIFIED is rejected by its own guard. | Exactly one wins (H1). With `not OTV(r)` and H5, an on-time VERIFIED evidence blocks INVALID even if VERIFIED has not yet been recorded. Without H5 the race is real. |
| **Crash after complete verification, before the VERIFIED record** | INVALID rejected (`FRR` false). The point stays TRANSFERRED and abandoned (a gap, S5b analogue), but no complete evidence is thrown away. | Path (a) would invalidate on the run end, **unless** `not OTV(r)` is enforced. With it, INVALID is rejected and VERIFIED can be recorded from the evidence (H5). Without it, a **P2** premature INVALID. |
| **Heartbeat vs lease expiry** | Evaluated at CG-06 acceptance. A heartbeat recorded first rejects INVALID. One recorded after expiry does not revive the run. | Same. |
| **Failed record vs a successful retry** | `FL` requires an exhausted budget. A retry that succeeds leaves no record. A record is final (a recorded object is never retried in the same point). | Same. |
| **Stop vs completion at the deadline** | No stop in G1. | Verifier finishes at the instant of the stop. `OTV` decides, by recorded timestamp. A result recorded after the deadline is not accepted. If the stop and the completion are not ordered by H1, a P2 or P1 outcome is possible. |
| **Duplicate or replayed request** | Idempotent (H6). | Same. |

### 5.8 Conclusion on premature invalidation

1. **Neither structure can invalidate a VERIFIED, COMMITTED or VALIDATED point, and neither can replace or prune `V`.**
2. **G1 cannot invalidate a live run that is healthy and has no recorded failure.** It needs positive failure evidence (`FRR`) and elapsed time in addition to a run end. Its remaining P1 hazard is the false run end (starved heartbeat, partition), which it shares with G2.
3. **G2 can invalidate a TRANSFERRED point on a run end alone, on a recorded failure alone, and on the deadline.** Each is correct if its precondition holds (the run really ended, the failure is real, the deadline has really passed with a complete stop). The extra exposure is that each precondition can be wrong in a way G1's extra conjuncts would catch: lease loss alone (S5c), skew (section 5.4), and a crash after complete verification (RG-N08).
4. **Both depend on the run-liveness proposal** for `Live(r)`, expiry, fencing and the run-end entry (D1 to D5). Without it neither one shows P-LIVE. G2 depends on it more (the stop operation).
5. **G1 trades premature risk for a delayed or missing end state.** S4 and S5b on the literal reading never reach INVALID. That is a risk of the other kind, recorded in section 8.

Confidence: **Medium** for points 1 to 3 (they follow from the predicates). **Low** for the sizes involved (`D_V`, lease margin, skew), because none is measured or adopted.

## 6. What this comparison requires of the run-liveness proposal

The following is a list of requirements placed on the proposal named `rd-05-run-liveness-proposal.md`. It is not a summary of that document, which this task has not seen and does not edit.

| Requirement | Used by |
|---|---|
| Definition of `Live(r)`, the lease or heartbeat, and its record (D1). | Both structures, RUNNING and TRANSFERRED. |
| Expiry margin larger than the longest healthy pause (D2). | P1 under both. |
| Fence at expiry and at stop, with an epoch (D3, H2, H3). | Stale worker, unreachable run (S5c), G2 path (c). |
| A run-end entry for a run with no process (D4). | S5a, S5b. |
| Clock source and skew behavior of the lease (D5). | Section 5.4. |
| A distinction between **dead** and **unreachable** (the controller cannot tell). | S5c. Both structures treat loss of heartbeat as end of run, so the fence must make that safe. |
| Behavior of a live run that is past the Verification_Deadline. | G1 S4 (no action), G2 S4 (stop). |

## 7. Negative tests

All identifiers are provisional (`RG-N`). They are not added to the scenario catalog, the recovery test plan or the backup architecture. A test of the shared set must pass under both structures. Each G1-only and G2-only test pins the difference.

### 7.1 Shared

| ID | Setup | Action | Expected result |
|---|---|---|---|
| RG-N01 | A run is in RUNNING with a valid lease and no progress for a long time. | CG-06 receives RUNNING to INVALID from the Backup_Subsystem. | Rejected and audited. The point stays RUNNING. (P-LIVE.) |
| RG-N02 | Points in RUNNING, TRANSFERRED, VERIFIED, COMMITTED and VALIDATED. | A user, an administrator, a Device, the Hub, a sync service and a replication component each request INVALID on each point. | All rejected and audited. No state changes. A request for VERIFIED, COMMITTED or VALIDATED is rejected under any requester, including the Backup_Subsystem. |
| RG-N03 | A run was killed. No run-end audit entry has been written yet. | CG-06 receives RUNNING to INVALID. | Rejected (rule E0). The point stays RUNNING and abandoned. It is accepted only after the entry exists. |
| RG-N04 | A point is INVALID after a run end. The old worker resumes. | The old worker requests RUNNING to TRANSFERRED, TRANSFERRED to VERIFIED, and records a late VERIFIED evidence. | All rejected and audited. The point stays INVALID. No asset becomes counted. |
| RG-N05 | The lease expires. A heartbeat is recorded after the expiry was recorded. | The heartbeat is processed. | The heartbeat is rejected for that epoch. The run is not revived. The earlier INVALID stands. |
| RG-N06 | A heartbeat is recorded before CG-06 evaluates the INVALID request. | CG-06 evaluates the request. | Rejected. The run is live. |
| RG-N07 | The final object matches at a time before the deadline. VERIFIED is requested and an INVALID request arrives concurrently. | Both reach CG-06 at the same time. | Exactly one outcome is recorded. If the on-time evidence is complete, VERIFIED is accepted and INVALID is rejected, in either arrival order. |
| RG-N08 | A run verified every object on time and then crashed before VERIFIED was recorded. | The run end is recorded and INVALID is requested. | INVALID rejected, because on-time VERIFIED evidence exists. VERIFIED is recordable from the evidence. No complete evidence is discarded. |
| RG-N09 | The repository host wall clock is moved forward beyond `t_T + D_V` while monotonic elapsed time is below `D_V`. | The deadline-dependent guard is evaluated. | The deadline guard is false, or deferred with a clock-skew alert. No INVALID results from the jump. |
| RG-N10 | A request carries run `r1` and epoch `e1`. The run-end evidence belongs to run `r2` or epoch `e2`. | CG-06 evaluates the request. | Rejected. Evidence is bound to the run and epoch of the request (H2). |
| RG-N11 | The same valid INVALID request is replayed. | CG-06 receives it twice. | One state change, one INVALID audit entry. The second returns the original outcome. |
| RG-N12 | A transient read error is followed by a successful read within the retry budget. | The verify step finishes. | No failed-object record, no state change, no INVALID. |
| RG-N13 | An INVALID point exists. A later run is started for the same scope. | The next run runs. | A new run identifier and a new point. No transition leaves INVALID. `V` is untouched. |

### 7.2 G1 only

| ID | Setup | Action | Expected result |
|---|---|---|---|
| RG-N14 | The run ended and `DP(r)` holds, but no object failed (S5b). | INVALID is requested for a TRANSFERRED point. | **Rejected on the literal G1** (`FRR` false). The point stays TRANSFERRED and abandoned. This test records the behavior of Q-1. It would change if the Reviewer reads (2) as "failed or incomplete re-read evidence". |
| RG-N15 | `FL` and `FRR` hold and the run has ended. The deadline has not passed. | INVALID is requested. | Rejected. The point stays TRANSFERRED and abandoned. Accepted once `DP` holds. |
| RG-N16 | `DP(r)` and `FRR` hold. One listed object has attempts left in its budget. | INVALID is requested. | Rejected (`FL` false, no run end). |
| RG-N17 | `DP(r)` holds and the run is live and slow, with no failure (S4). | INVALID is requested. | Rejected. No automatic stop and no state change. |
| RG-N18 | `DP(r)`, `FRR` and `FL` hold. The failed-object record names run `r2`, not the request's run `r1`. | INVALID is requested for `r1`. | Rejected (H2). |
| RG-N19 | Only the lease lapsed on a TRANSFERRED point (S5c). | INVALID is requested. | Rejected until `FRR` and `DP` hold. |

### 7.3 G2 only

| ID | Setup | Action | Expected result |
|---|---|---|---|
| RG-N20 | `DP(r)` holds, the run is live and no stop was recorded (S4). | INVALID is requested by path (c). | Rejected. A stop and its run-end entry must come first. |
| RG-N21 | A stop was sent. The old verifier has not acknowledged the fence and can still write. | INVALID is requested. | Rejected until the fence holds (H3). The point stays TRANSFERRED. |
| RG-N22 | The run ended after complete on-time verification. | INVALID is requested by path (a). | Rejected (`not OTV` false). Same as RG-N08, and G2 is the structure for which it is essential. |
| RG-N23 | A clock-skew alert for the repository host is open and `DP(r)` is true. | Path (c) is requested. | Deferred. The point stays TRANSFERRED until the alert clears or a recorded user decision. |
| RG-N24 | The lease of an unreachable run lapsed. The worker is still alive and verifying (S5c). | INVALID is requested by path (a). | Accepted only if the worker is fenced. If it is not fenced, rejected. This test cannot pass without the liveness proposal. |
| RG-N25 | `FL` holds for one object and the verify step is still reading others (Q-2). | INVALID is requested by path (b). | Rejected until the verify step has halted and recorded its terminal outcome. |
| RG-N26 | The stop is sent at the instant the last object matches, with the match recorded at or before `t_T + D_V`. | Stop and VERIFIED race at CG-06. | VERIFIED is accepted, because `OTV(r)` holds. The stop is ignored. A match recorded after the deadline is not accepted and the point is INVALID. |

## 8. Findings for the Reviewer

| ID | Finding |
|---|---|
| F-1 | **G1 can leave a point without an end state.** Conjunct (2) needs failed re-read evidence. A run that dies in TRANSFERRED before it finds any failure (S5b), and a run that is stopped or slow with only unverified objects (S4), produce no such evidence. On the literal text, the point stays TRANSFERRED and abandoned and nothing invalidates it. The abandoned treatment keeps it uncounted, so the protection claim is safe. The record never closes, which is the gap that backup-architecture section 13 item 2 names for abandoned points. |
| F-2 | **G1 delays INVALID after a definitive failure** until `DP(r)`. The wait is bounded by `D_V`, and the failure alert is not delayed. |
| F-3 | **G2 invalidates a TRANSFERRED point on loss of heartbeat alone** (S5c, path (a)). It is safe only with the liveness fence. G1 asks for failure evidence as well. |
| F-4 | **G2 path (c) is the only path that ends a live run.** It needs a stop operation that no existing document defines. |
| F-5 | **A crash after complete verification** is safe in G1 and safe in G2 only with `not OTV(r)` and H5. |
| F-6 | **The manifest of an INVALID point** that a stale writer manages to write is not covered by any current text (section 5.6). Both structures. |

Open questions (the comparison cannot settle them):

| ID | Question | Why it matters |
|---|---|---|
| Q-1 | Does G1 conjunct (2) mean "failed re-read evidence" strictly, or "failed or incomplete re-read evidence", including a recorded list of unverified objects? | Decides whether S4 and S5b ever reach INVALID under G1. |
| Q-2 | On the `FL` route, must the run have halted its verify step and recorded its own terminal outcome before INVALID is accepted? | Needed for P-LIVE to hold literally when a failed object is recorded while the run still verifies others. |
| Q-3 | Between a recorded failure and INVALID (G1), may the view say "Verification failed" while the state label is TRANSFERRED? | Decides the wording under G1 for S2 and S3 and whether the label and the wording can disagree. |
| Q-4 | Under G1, if a run past its deadline completes with all objects matched, is VERIFIED accepted (no precedence rule) or rejected (H5 applied to a late result)? | G1 as written is silent. |
| Q-5 | What further justification would the Reviewer need for G2? This comparison offers the exposure analysis (section 5), not a case for adoption. | G2 is not adopted. |

## 9. Consistency with the existing documents

All statements below are about the **proposed** guards, not about edited text. No document was edited.

### 9.1 NT-1 ([backup-architecture](../07-backup-recovery/backup-architecture.md) section 10)

NT-1 today says the point "stays TRANSFERRED" after the re-read cannot find a deleted object, "never reaches COMMITTED", no asset is reported backed up, an alert is raised and `V` is untouched.

| Aspect | G1 | G2 |
|---|---|---|
| Core assertion (never VERIFIED, never counted, alert, `V` untouched) | Unchanged. | Unchanged. |
| "Stays TRANSFERRED" | True until `DP(r)` holds, then false. | True only until `FL` and the halt are recorded, then false. |
| Edit to NT-1 | One added sentence is needed in both. G1: "the point becomes INVALID when the verification deadline has passed". G2: "the point becomes INVALID once the failed-object record is written". | Same need, different clause. |
| NT-1 as a test | A check at any time before the deadline still reads true. The test must name the observation time. | The check must be made after the record is written. |

NT-1 conjunct (2) of G1 ("the failed re-read evidence of NT-1") is the evidence NT-1 produces. The deadline proposal's phrase "or was never written" in the NT-1 setup is covered by cause `missing`.

### 9.2 Invariants

| Invariant | Statement (short) | G1 | G2 |
|---|---|---|---|
| INV-002 | An asset cannot be marked backed up before integrity verification succeeds. | Holds. INVALID is not a counting state. A TRANSFERRED point counts for nothing. The TRANSFERRED to VERIFIED guard is unchanged. | Holds on the same grounds. |
| INV-024 | A recovery point cannot be marked valid until restore validation succeeds. | Holds. The two transitions go to INVALID. They never produce VERIFIED, COMMITTED or VALIDATED. INV-024 concerns the COMMITTED to VALIDATED transition and is not touched. | Holds. |
| INV-028 | A damaged or incomplete snapshot must not replace a previously verified recovery point. Recovery behavior: mark the new point INVALID, alert, retry the run, keep the latest VALIDATED point. | Holds. `V` is not replaced or pruned. The "mark INVALID" step happens, later than in G2 by up to `D_V`, and for S4 and S5b possibly never (F-1). | Holds and matches the recovery behavior most directly: INVALID right after the failure is known. |

Neither adds a transition from COMMITTED or VALIDATED, and neither changes the statement of any invariant.

### 9.3 CG-06 ([governance-kernel](../03-governance/governance-kernel.md) section 3.6)

- CG-06 today allows six transitions with their evidence. The two RD-05 transitions are not in it. Both structures need two evidence rows and an additional condition that only the Backup_Subsystem run controller may request the transitions (the deadline proposal, section 9.5). This comparison does not edit CG-06.
- **Additional condition 1** (only listed transitions, no skipping) is kept: the two new ones would be listed, and there is still no transition from RUNNING or TRANSFERRED to COMMITTED.
- **Additional condition 2** (`V` is never replaced or pruned because another point became INVALID) is the enforcement point of INV-028 and holds in both.
- **Additional condition 3** (an asset counts as backed up only from VERIFIED and is reported from COMMITTED) is not affected. INVALID is never a counting state.
- **Failure behavior** (the point stays in its prior state if the gate cannot record). Both structures fail closed: if the INVALID record cannot be written, the point stays in its prior state and is abandoned.
- H1 (compare-and-set) and H2 (run and epoch) are conditions of the gate's implementation. CG-06 does not state them today.

### 9.4 Abandoned-run treatment

The treatment of [domain-lifecycle, section 5.5](../02-architecture/domain-lifecycle.md#55-recovery_point) ("Failures before VERIFIED") and backup-architecture section 8 rule 7 is preserved by both. It becomes the interim condition between the end of a run and the recorded transition, and applies without exception whenever the transition cannot be recorded.

| Aspect | G1 | G2 |
|---|---|---|
| Length of the interim condition after a definitive failure | Until `DP(r)`. | Until the record is written. |
| Points that never leave it | S4 and S5b on the literal reading (F-1). | None, provided the run end or the stop is recorded. |
| Counting, pinning and protection claims during the interim | None. | None. |
| Backup architecture section 13 item 2 (retirement of abandoned points) | Partly closed. Points with a failure record and a deadline end in INVALID. S4 and S5b stay open. | Closed for any run with a recorded end. |

### 9.5 Six states

Both structures preserve the six Recovery_Point states, RUNNING, TRANSFERRED, VERIFIED, COMMITTED, VALIDATED and INVALID. The initial state (RUNNING) and the terminal states (VALIDATED, INVALID) are unchanged. Neither adds a state, a partial state or a "verifying" or "failed" state. "Overdue" and "failed, not yet invalid" are views of the protection view and never states.

### 9.6 CG-06 and amendments

The remediation plan names the amendment **AM-15** for RD-05. The [amendment log](./amendment-log.md) now records AM-15 for CG-08 and CG-09 and reserves **AM-16** for RD-05. This document uses AM-16 as the reserved identifier and does not create it.

## 10. Summary for decision D-05a

| Question | G1 (baseline) | G2 (not adopted) |
|---|---|---|
| Invalidates a live, healthy run? | No. | No, except by the stop at the deadline (path (c)), by design. |
| Invalidates on loss of heartbeat alone? | RUNNING yes (after lease expiry). TRANSFERRED no. | RUNNING yes. TRANSFERRED yes. |
| Needs the liveness proposal for | Detecting a run end (D1 to D5). | Detecting a run end and for a stop and fence. |
| Time to INVALID after a definitive failure | Until the deadline. | At once. |
| End state for a crash in TRANSFERRED, no failure | **None on the literal text** (Q-1). | At once. |
| End state for a live run past the deadline | None. The run continues. | INVALID after the stop. |
| Exposure to clock skew | Lower: deadline is a conjunct. | Higher: deadline is a path. |
| Can ever allow INVALID in a state G1 forbids | n/a | Yes (G1 implies G2). |
| Edits required in NT-1 | One sentence. | One sentence. |
| Six states preserved | Yes. | Yes. |

What this document does not establish: the value of `D_V`, `k`, `D_min`, the retry budget or the lease margin; any behavior of the run-liveness proposal; any test result. None of the negative tests has been executed. Every figure that appears in the deadline proposal is a Low-confidence Assumption and is not adopted.
