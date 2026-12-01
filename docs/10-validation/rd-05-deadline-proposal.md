# RD-05 Verification-Deadline Decision Proposal

| Field | Value |
|---|---|
| Title | RD-05 Verification-Deadline Decision Proposal |
| Status | Draft, for Reviewer approval (decision D-05a) |
| Version | 0.1.0 |
| Last updated | 2026-11-30 |
| Linked requirements | [R12](../../.kiro/specs/personal-media-ecosystem/requirements.md) (12.8, 12.9, 12.10, 12.11, 12.14, 12.15, 12.27) |

## 1. Status and scope

This document is a proposal. It changes no state machine, no gate, no test and no other document. The amendment AM-16 in section 10 is **not created**. The [amendment log](./amendment-log.md) reserves the identifier AM-16 for this decision (section 3 of that log). The remediation plan called the amendment AM-15, but AM-15 now records CG-08 and CG-09, so this proposal uses AM-16.

The Reviewer has approved the following **in principle** (D-05a):

- Two guarded transitions, RUNNING to INVALID and TRANSFERRED to INVALID, and no others.
- The abandoned-run treatment of [domain-lifecycle, section 5.5](../02-architecture/domain-lifecycle.md#55-recovery_point) is preserved as the interim condition between the end of a run and the transition.
- Only the Backup_Subsystem, through Commit_Gate CG-06 ([governance kernel, section 3.6](../03-governance/governance-kernel.md)), executes the two transitions.

The Reviewer has **not** approved a deadline value. This document gives none. It gives a formula, its parameters, and options for each parameter. Every number in it is an Assumption with a source and a confidence, and none is measured.

What the Reviewer is asked to decide is listed in section 12. The effect on each document is in section 11.

### 1.1 Terms

| Term | Meaning in this document |
|---|---|
| Verification_Deadline | The point in time by which a run must have recorded VERIFIED for its Recovery_Point. Defined in section 3. It is a new term and is **not** the validation deadline of tier-table row 11, which runs from COMMITTED to VALIDATED. |
| Run-end evidence | A durable, audited run-end record that names a cause (section 7.2). |
| Failed-object record | The list of manifest objects that could not be verified, each with a cause code (section 6). |

## 2. Evidence base and what the sources do and do not say

| Source | What it establishes for this decision |
|---|---|
| [domain-lifecycle, section 5.5](../02-architecture/domain-lifecycle.md#55-recovery_point) | INVALID is reachable only from VERIFIED (manifest write fails) and COMMITTED (validation fails or the validation deadline passes). A run that ends before VERIFIED stays RUNNING or TRANSFERRED and is treated as abandoned. The open point in section 6 names the gap. |
| [backup-architecture, section 5](../07-backup-recovery/backup-architecture.md#5-consistent_cut-requirements-125-1210) | Step 8 re-reads **every manifest object** and matches its checksum, and the cut check runs. Step 3 builds the manifest from the Catalog at revision R, so the byte count to re-read is known before step 5 starts. |
| backup-architecture, section 7.5 | INVALID and abandoned points are kept for diagnosis (A-B04, 14 days, Low) and never count toward any claim. |
| backup-architecture, section 8 | Rule E0: no state without evidence. Rule 7: an incomplete point is abandoned and never counted. |
| backup-architecture, section 10, NT-1 | A deleted manifest object makes the point stay TRANSFERRED. |
| backup-architecture, section 11 | A clock error on the repository host raises an alert and uses the repository's own time and a monotonic check. |
| backup-architecture, section 13, item 2 | The retirement of abandoned points is open and tracked in domain-lifecycle section 6. |
| [validation-policy](../07-backup-recovery/validation-policy.md), sections 3.4, 5.1, 4.4 rule 7 | The validation deadline runs from COMMITTED. A check that cannot run is not a pass. A plan that cannot finish in time is reported as a capacity gap and is not shortened silently. The VERIFIED re-read may supply the verify-read results for check 3. |
| governance-kernel CG-06 | Allowed transitions are the six listed. Additional condition 2 protects the latest VALIDATED point (INV-028). Condition 3: an asset counts as backed up only from VERIFIED and is reported as backed up from COMMITTED. |
| INV-002 | An asset cannot be marked backed up before integrity verification succeeds. |
| INV-024 | A point cannot be marked valid until restore validation succeeds. |
| INV-028 | A damaged or incomplete snapshot must not replace a previously verified point. Recovery behavior: mark the new point INVALID, alert, retry the run, keep the latest VALIDATED point. |
| [Tier table](../06-storage/storage-architecture.md#62-the-tier-table), row 11 | Validation deadlines 14 days, 7 days and 72 hours, and maximum verification ages 180, 60 and 30 days (A-111, Low). Row 15: RPO 24 hours, 4 hours and 1 hour (A-115, Low). |
| [Capacity_Model](./capacity-performance-model.md), F-10, F-13, F-17 | F-13 gives the initial backup time (write). F-17 includes a checksum-read term `B / disk`. **The model publishes no standalone verify-read figure.** Section 4.3 derives one from its inputs. |

Two findings from this reading, stated before the options because they shape them:

1. **Nothing in the current documents defines a deadline for reaching VERIFIED.** Every deadline in them runs from COMMITTED. There is no number to inherit, so the value must come from a formula or a decision.
2. **The VERIFIED re-read covers every manifest object, on every run.** Step 8 does not say that a result may be reused by content identity (reuse is stated only for check 3 of validation, by INV-024 and validation-policy section 3.3). If the re-read really is the whole manifest each run, the verify-read time of a run is close to the first-run figure in section 4.3, and a Critical RPO of 1 hour cannot be met on Large and Very Large libraries. That is a finding for the Reviewer. This proposal does not change step 8. It sizes the deadline against the text as written (parameter `B_reread`, section 4.2) and flags the point as open item O-2.

## 3. Question 1: the precise definition of the verification deadline

**Proposed definition.** The Verification_Deadline of a run is the instant, measured on the repository host clock with the monotonic check of backup-architecture section 11, at which the Backup_Subsystem stops waiting for the Recovery_Point to reach VERIFIED. It is computed once, when the point is recorded TRANSFERRED, and stored in the run record with its inputs. It is never recomputed, extended or shortened for that run.

A point reaches VERIFIED in time only if the **evidence** of VERIFIED (every manifest object matched, cut check passed) has a recorded timestamp less than or equal to the deadline. Evidence recorded after the deadline does not qualify (precedence rule, section 7.4).

The deadline has no meaning for RUNNING. A run in RUNNING has its own liveness rule (section 7.2) and no deadline, because the time to write depends on source availability and the writer lineage and not on the Backup_Subsystem alone.

### 3.1 Formula (all parameters are options in section 4)

```
D_V = min( D_cap , max( D_min , k × T_verify ) )
T_verify = B_reread / R_read
Verification_Deadline = t_TRANSFERRED + D_V
```

| Symbol | Meaning | Source of the value |
|---|---|---|
| `t_TRANSFERRED` | The recorded time of the TRANSFERRED state (the event of Question 2). | Run record, written under CG-06 |
| `B_reread` | Bytes that the VERIFIED guard requires to re-read. Under the text of step 8 it is the total size of the manifest objects. | Manifest, known at step 3 |
| `R_read` | Sustained read rate of the repository read path. Local repository: the effective disk rate of F-10. Remote repository: the lower of the WAN downlink and the disk rate. | Benchmark result when one exists, else the Capacity_Model input of the hardware tier |
| `k` | Safety multiple of the estimated verify-read time. | Option (section 4.1) |
| `D_min` | Floor. | Option (section 4.1) |
| `D_cap` | Cap. | Option (section 4.1) |

### 3.2 Rules that follow from the definition

1. **Never silent.** If `k × T_verify` exceeds `D_cap`, the cap applies and the Backup_Subsystem records a **verification capacity gap** in the run record and the protection view before the run enters verification. This follows validation-policy section 4.4 rule 7. The run is not shortened and the cap is not raised without a decision.
2. **Not a target.** The deadline is an upper bound at which the system gives up. It is not a promise that verification will take that long.
3. **No pause.** The clock keeps running while the repository is unreachable. Pausing would let an unreachable repository keep a point TRANSFERRED indefinitely.
4. **Clock skew.** While a clock-skew alert for the repository host is open (backup-architecture section 11), CG-06 does not accept a transition whose guard depends on the deadline. The point stays TRANSFERRED and uncounted until the alert clears or the user records a decision.

## 4. Question 3: configurability, and the parameter options

### 4.1 Options for each parameter

Every value below is an **Assumption** offered for approval. None is a recommendation of a final number. The recommendation column names the option proposed for approval as a starting policy, to be revised when benchmark data exist.

| Parameter | Option | Description | Basis | Confidence | Recommended |
|---|---|---|---|---|---|
| `k` | K1 | 2 | Margin of 2 over the estimate. The rate-only spread between the base and high case of A-CM16 is 0.8 / 0.5 = 1.6, so 2 leaves 25% headroom. | Low | |
| `k` | K2 | 3 | The same spread 1.6 leaves a margin of 1.9 for contention, retries and one failed read. | Low | **Yes** |
| `k` | K3 | 5 | Tolerates a slow or busy repository. Delays the INVALID decision for runs that are stalled. | Low | |
| `D_min` | F1 | 15 minutes | A small run (a few hundred MB) finishes well inside it. A retry back-off can exceed it. | Low | |
| `D_min` | F2 | 1 hour | Covers a retry budget with back-off and a short repository restart. | Low | **Yes** |
| `D_min` | F3 | 6 hours | Tolerates an overnight repository restart. Delays the decision for tiny runs. | Low | |
| `D_cap` | C1 | The validation deadline of the highest Protection_Tier in the run scope (tier-table row 11: 14 days, 7 days, 72 hours) | Reuses existing Assumption A-111 and introduces no new number. A point is validated under the highest tier of any asset in it (validation-policy section 5.1). | Low | **Yes** |
| `D_cap` | C2 | One value for all tiers | Simpler. Standard runs get a cap that is too short or Critical runs one that is too long. | Low | |
| `D_cap` | C3 | The tier RPO (tier-table row 15) | Ties the cap to the protection promise. A cap of 1 hour for Critical is shorter than the verify-read time of any library above Small on most hardware tiers (section 4.3). | Low | |
| `r` (retry budget per object) | R1 | 2 attempts | Fast failure. | Low | |
| `r` | R2 | 3 attempts, each from the repository, with back-off | Matches the bounded repair retries of A-133 (3 attempts, Low). | Low | **Yes** |
| `r` | R3 | 5 attempts | Tolerates a flaky link or a spinning-up disk. | Low | |

Proposed constraint between parameters: `D_min` must be at least the total back-off time of one object's retry budget `r`, so that the deadline cannot pass in the middle of the budget of a single object.

### 4.2 `B_reread`

| Option | Description | Recommended |
|---|---|---|
| B1 | The whole manifest, as step 8 reads today. | **Yes, as the sizing basis.** It is the only reading the current text supports. |
| B2 | Only objects not present in an earlier VALIDATED point, with reuse by content identity as in INV-024 for validation. | No. It changes step 8 and the VERIFIED guard. It is open item O-2 for a separate decision. |

If B2 is later adopted, only the value of `B_reread` changes. The formula and the guards do not.

### 4.3 Figures from the Capacity_Model (read only)

The Capacity_Model has no standalone verify-read figure. This table is **derived**, as `(orig + db) / (disk_MBps × 1e6 × eta_disk)`, which is the checksum-read term `B / disk` of F-17, from `capacity_model.py` run read-only on 2026-11-30 (functions `storage` and `rates`, no file written). It is the first-run time of one full re-read of the manifest, for one backup copy, on a local repository, with no other load. Source assumptions: A-CM15, A-CM16, A-CM28, A-CM30. Confidence: **Low**, because every input is a Low-confidence estimate and the high case uses the library sizes of the high assumptions.

| Library_Scenario | HT-1, base | HT-1, high | HT-3, base | HT-3, high | HT-5, base | HT-5, high |
|---|---|---|---|---|---|---|
| Small | 0.87 h | 3.23 h | 0.35 h | 1.29 h | 0.04 h | 0.16 h |
| Medium | 3.65 h | 13.4 h | 1.46 h | 5.35 h | 0.18 h | 0.67 h |
| Large | 17.4 h | 64.6 h | 6.95 h | 25.8 h | 0.87 h | 3.23 h |
| Very Large | 86.9 h | 323 h | 34.8 h | 129 h | 4.35 h | 16.2 h |

Worked use of the formula with K2 (`k` = 3), F2 (`D_min` = 1 h) and C1 (cap by highest tier), on HT-3:

| Scenario, case | `T_verify` | `3 × T_verify` | Cap, Critical (72 h) | Cap, Important (7 d) | Cap, Standard (14 d) | Result |
|---|---|---|---|---|---|---|
| Small, base | 0.35 h | 1.05 h | 72 h | 168 h | 336 h | `D_V` = 1.05 h for every tier. |
| Large, base | 6.95 h | 20.9 h | 72 h | 168 h | 336 h | `D_V` = 20.9 h for every tier. |
| Large, high | 25.8 h | 77.5 h | 72 h | 168 h | 336 h | Critical: capped at 72 h, **capacity gap recorded**. Important and Standard: 77.5 h. |
| Very Large, base | 34.8 h | 104 h | 72 h | 168 h | 336 h | Critical: capped at 72 h, **capacity gap recorded**. Others: 104 h. |
| Very Large, high | 129 h | 388 h | 72 h | 168 h | 336 h | Critical and Important: capped, **capacity gap recorded**. Standard: capped at 336 h, capacity gap recorded. |

Reading the table: the figures use a full manifest re-read per run (B1). Where the cap binds, the design as written cannot promise that a run verifies inside the tier's own validation window. That is the same kind of capacity gap that the validation policy already names (section 4.4 rule 7). It is reported and is not hidden.

### 4.4 Configurability

| Option | Description | Recommended |
|---|---|---|
| G-fixed | The parameters are fixed in the design. | No. Every value is Low confidence and must change when benchmarks arrive. |
| G-policy | `k`, `D_min`, `r` and the choice of `D_cap` are Policy values, changed only through the governed Policy change path of the Governance_Kernel, with an audit entry. | **Yes** |
| G-free | Any user or process may change them at run time. | No. A shortened deadline is a way to invalidate a point at will, and a lengthened one is a way to keep a failed point alive. |

Proposed rules under G-policy:

1. The values in force at `t_TRANSFERRED` are copied into the run record. A later change applies to later runs only.
2. `k` must be at least 1. `D_min` must be above zero. `D_cap` may not be infinite and may not exceed the C1 value of the highest tier in scope. A value outside these bounds is rejected at the Policy change.
3. Lowering `D_cap` or `k` is a change that shortens a deadline. It takes effect only for later runs, and the change is shown in the protection view. (This mirrors the cooling-period idea of backup-architecture section 4.1 rule 3 without adding a new number.)
4. No user, administrator, Device or other subsystem can set the deadline of a single run, extend it, or invalidate a single point by editing it.

## 5. Question 2: the event from which the deadline is calculated

| Option | Anchor | For | Against | Recommended |
|---|---|---|---|---|
| E1 | The recorded TRANSFERRED time | The deadline covers only what the Backup_Subsystem controls (the re-read and the cut check). The anchor is a durable audited record written under CG-06. `B_reread` and `R_read` apply directly. | A stalled RUNNING run has no deadline and depends on the liveness rule (section 7.2). | **Yes** |
| E2 | The recorded RUNNING time (run start) | One deadline for the whole run. | The write time depends on the source Replicas and the writer lineage. The formula would need a transfer estimate (F-13) and a verify estimate. A run waiting for a writer lineage could expire before it starts. | |
| E3 | The first verification attempt | Measures the verification itself. | If verification never starts, no deadline runs. The anchor is set by the component that is being timed, so a stall postpones it. | No |

Recommendation E1. If the Reviewer wants a ceiling on RUNNING as well, section 7.2 gives an optional run-level ceiling with the same structure. It is not recommended as a default, because it needs a write-time estimate that the evidence base does not support beyond F-13.

## 6. Question 4: do media or object types need different deadlines?

| Option | Description | Recommended |
|---|---|---|
| T1 | One deadline per run, scaled by bytes. | **Yes** |
| T2 | T1, with the cap set by the highest Protection_Tier in the run scope (parameter option C1). | **Yes**, combined with T1 |
| T3 | A deadline per media type (photo, video, audio, document, sidecar, derived) or per object type. | No |

Rationale:

- A Recovery_Point is one unit. VERIFIED requires **every** manifest object (step 8 of section 5.1). A per-type deadline would let one type be verified and another expire inside one point, and the point would then need partial states. The lifecycle has none, and a partial verification must never count (INV-002).
- Different media types differ mostly in size. Videos need a longer time than photos because they have more bytes, and `B_reread` already includes that. The formula therefore treats a 4 GB video and four thousand 1 MB photos the same way, by bytes.
- Per-object overhead (many small objects) is an effect that the formula omits. It is covered by `k` and `D_min`. If measurements show that small objects are slower than the byte rate predicts, the right change is a per-object term in `T_verify` and not a per-type deadline. That is recorded as open item O-3.
- Tier differences are handled once, at the cap, in the way validation-policy section 5.1 already treats a mixed-tier point (highest tier).

Confidence: Medium. The reasoning follows from the lifecycle structure and does not depend on measured values.

## 7. Question 5: behavior when the deadline expires without sufficient evidence

### 7.1 Principle

Insufficient evidence is never converted into VERIFIED, and it is not evidence that the data is bad. The Backup_Subsystem records the two cases differently. A point that did not reach VERIFIED never counts as a backup (INV-002), so invalidating it costs a rerun and loses no protection claim that existed. A rerun reuses objects already in the repository by content identity (backup-architecture section 5.1, step 5).

### 7.2 Behavior

| Situation at the deadline | Behavior | Cause code recorded |
|---|---|---|
| Re-read finished for every object and the cut check passed, with the evidence recorded at or before the deadline | The transition to VERIFIED is accepted. The deadline did not expire. | none |
| Re-read incomplete, run still live (slow or stalled verification) | The Backup_Subsystem **stops the run**, writes a run-end audit entry with the cause, and records the counts of verified objects and the list of unverified objects. The guard of TRANSFERRED to INVALID is then met. | `verification-deadline-expired-incomplete` |
| Repository unreachable or unreadable at the deadline | Same as above. Unreachability is not a pass (validation-policy section 3.4). Objects are listed as unverified. They are **not** listed as failed. | `verification-deadline-expired-incomplete` |
| Failure of the audit write or of CG-06 at the moment of expiry | The gate fails closed (rule E0). The point stays TRANSFERRED and is treated as abandoned. It is uncounted, unpinned and is not a protection claim. The transition is retried, idempotently, when the audit write succeeds. An alert is raised through the local alert path. | applied later, with the original expiry time recorded |
| Clock-skew alert open | The transition is deferred (section 3.2, rule 4). | applied after the alert clears or the user records a decision |

Run liveness (applies to RUNNING and TRANSFERRED): a run is **live** only while its writer lease or run heartbeat is valid. The documents mention the run record and the writer lineage but do not define a heartbeat or a lease duration. This proposal reuses the term and defines no number. It is open item O-1, and the guard needs it. Option for a run-level ceiling, not recommended as default: a ceiling `D_run = max(D_min, m × T_xfer)` on RUNNING, with `T_xfer` from F-13 and `m` an option for approval, applied only to end a run whose lease is still valid but which makes no progress. Without O-1 no guard can rely on "the run ended".

### 7.3 What is recorded when it expires

The evidence record required before CG-06 accepts the transition contains: the run identifier, the point identifier, the pinned catalog revision R, `t_TRANSFERRED`, the stored parameters and `D_V`, the expiry time, the number of manifest objects verified and not verified, the unverified-object list (or a digest over it and the exceptions, as backup-architecture section 8 already allows for re-read results), the cause code and the alert reference.

### 7.4 Precedence rule

If the evidence for VERIFIED is complete and its timestamp is at or before the deadline, VERIFIED wins even if the transition is recorded later. If the evidence is complete only after the deadline, the point is INVALID or about to become INVALID, and VERIFIED is not accepted. INVALID is terminal, and there is no late promotion. This keeps the rule testable by timestamps and does not depend on which writer is faster.

### 7.5 What the product may say

| State | Wording |
|---|---|
| TRANSFERRED, deadline running | "Data written, not yet verified." (unchanged) |
| INVALID, cause deadline | "Failed. Verification did not finish in time. The previous validated point remains the recovery source." |
| INVALID, cause failed objects | "Failed. Objects could not be verified. The previous validated point remains the recovery source." |

## 8. Question 6: retry exhaustion, failed-object recording and invalidation

Three different facts, in this order:

| Step | Fact | Scope | Recorded by | Effect |
|---|---|---|---|---|
| 1 | **Retry exhaustion.** An object was re-read `r` times from the repository (option `r`, section 4.1) and still has no matching result. | One object | The verify step of the run | The object enters the failed-object record. The point does not change state. |
| 2 | **Failed-object recording.** The object is written to the failed-object record with a cause code and the number of attempts. | One list per run | The run record, durable and audited | It is the **evidence** that CG-06 needs. Without it, no transition is accepted. |
| 3 | **Invalidation.** The point moves to INVALID. | The whole Recovery_Point | The Backup_Subsystem through CG-06 only | Terminal. The latest VALIDATED point stays unreplaced and unpruned (INV-028). |

Cause codes of the failed-object record:

| Code | Meaning |
|---|---|
| `missing` | The object listed in the manifest is not in the repository (NT-1). |
| `checksum-mismatch` | The re-read bytes did not match the recorded checksum on every attempt. |
| `unreadable-after-retries` | The repository returned an error or timed out on every attempt. The bytes are not known to be wrong. |
| `unverified-at-deadline` | Not attempted or not finished when the deadline passed. Used only by the deadline path, and not counted as failed. |

Rules:

1. One recorded failed object is enough to make the point unable to reach VERIFIED. Every manifest object is required.
2. Retry exhaustion alone does not invalidate. The record must exist first, and the guard of section 9 must hold.
3. A recorded object is never retried inside the same point after the record is written. A new attempt is a new run and a new point (domain-lifecycle section 5.4). There is no INVALID to TRANSFERRED or RUNNING transition.
4. Retry exhaustion for `unreadable-after-retries` is not reported as corruption. A repair or an alert follows under the replication document and the runbooks, not under this transition.
5. A retry that succeeds before the budget is exhausted leaves no record and no state change.

### 8.1 Guard structure options

The remediation plan (RD-05) listed for TRANSFERRED to INVALID: (1) run-end evidence, or retry budget exhausted with the failed-object list; (2) the NT-1 failed re-read evidence; (3) the deadline for reaching VERIFIED has passed. Read literally, all three must hold.

| Option | Guard for TRANSFERRED to INVALID | For | Against | Recommended |
|---|---|---|---|---|
| G1 | As written in the plan: (a) run-end evidence **or** failed-object record with retries exhausted, **and** (b) the Verification_Deadline has passed. | Minimal change to what the Reviewer approved in principle. One clear rule: a point is not invalidated before its deadline. | A point whose run has ended, or whose objects definitively failed, stays TRANSFERRED until the deadline. The wait can last days (up to 72 hours for Critical, up to 14 days for Standard under C1). No further evidence can arrive in that time. The 14-day diagnostic retention clock (A-B04) starts late. | |
| G2 | (a) run-end evidence, **or** (b) failed-object record with retries exhausted, **or** (c) the Verification_Deadline has passed and the run was stopped by the Backup_Subsystem (section 7.2). | The deadline is used only where evidence could still arrive. After a run end or a recorded definitive failure the point becomes INVALID at once, which gives a faster alert and a faster NT-1 result. | Changes the plan's guard 3 from a conjunct to the third alternative. Needs approval. A wrongly concluded run end invalidates a point early (mitigated: INVALID costs a rerun, and the run-end evidence must come from the recorded lease state, O-1). | **Yes** |

Recommendation G2, confidence **Medium**. The deciding argument: the deadline exists to bound the wait for evidence. When the evidence cannot change (the run ended, or an object is recorded as failed), waiting has no effect on the outcome and only delays the alert. If the Reviewer prefers the approved text without change, G1 is a safe fallback. Under G1 the amendment text in section 10 changes in one clause (marked below).

The RUNNING to INVALID transition has no deadline in either option. Its guard is run-end evidence only, and a live run is never invalidated.

## 9. Proposed exact changes

All changes below are **proposals**. None has been applied.

### 9.1 Proposed state table (domain-lifecycle, section 5.5)

Add these two rows to the transition table, after the row `RUNNING | TRANSFERRED`, and after the row `TRANSFERRED | VERIFIED`:

```
| RUNNING | INVALID | Run ended without completion | The run's writer lease or heartbeat is no longer valid, or the run has a terminal outcome of failed, or the run was cancelled by its owner through a governed command (a live run is never invalidated). A run-end audit entry exists and names the cause. No evidence of a later state exists. The transition is performed only by the Backup_Subsystem through CG-06. The most recent VALIDATED point is not replaced or pruned because of this (INV-028). |
| TRANSFERRED | INVALID | Run ended, or verification failed definitively, or the Verification_Deadline passed | Any one of: (a) run-end evidence as for RUNNING to INVALID; (b) a failed-object record with the cause codes of the run and the retry budget of each listed object exhausted; (c) the Verification_Deadline of the run has passed and the Backup_Subsystem has stopped the run and recorded the unverified objects. No VERIFIED evidence with a timestamp at or before the deadline exists. The transition is performed only by the Backup_Subsystem through CG-06. The most recent VALIDATED point is not replaced or pruned because of this (INV-028). |
```

Under option G1 the guard of the TRANSFERRED row reads: "(a) run-end evidence, or (b) a failed-object record ... exhausted; **and** (c) the Verification_Deadline of the run has passed."

Change the guard of the existing row `RUNNING | TRANSFERRED` by adding at its end: "The Verification_Deadline of the run is computed and recorded at this transition (section 5.5.1)."

Add after the table a new subsection **5.5.1 Verification_Deadline** that holds the definition of section 3.1 of this proposal and the parameter list by reference to the [backup architecture](../07-backup-recovery/backup-architecture.md) assumptions A-B05 to A-B09 (section 10.3 below). The six states do not change. The initial and terminal states do not change.

### 9.2 Proposed diagram

Replace the diagram of section 5.5 with:

```mermaid
stateDiagram-v2
    [*] --> RUNNING
    RUNNING --> TRANSFERRED
    TRANSFERRED --> VERIFIED
    VERIFIED --> COMMITTED
    COMMITTED --> VALIDATED
    COMMITTED --> INVALID
    VERIFIED --> INVALID
    RUNNING --> INVALID
    TRANSFERRED --> INVALID
    VALIDATED --> [*]
    INVALID --> [*]
```

Only the two lines `RUNNING --> INVALID` and `TRANSFERRED --> INVALID` are added.

### 9.3 Proposed replacement of the rule "Failures before VERIFIED"

Replace the bullet in section 5.5 with:

> **Failures before VERIFIED.** A run that cannot complete moves its Recovery_Point to INVALID through the guarded transitions RUNNING to INVALID and TRANSFERRED to INVALID (AM-16). Until the Backup_Subsystem records that transition through CG-06, the point is **abandoned**: the Backup context never counts it, never pins it and never uses it as a protection claim. The abandoned treatment is the interim condition between the end of a run and the transition, and applies without exception if the transition cannot be recorded. Only the Backup_Subsystem through CG-06 performs the transitions. No user, administrator, Device or other subsystem can request them. Invalidating a COMMITTED or VALIDATED point by hand stays excluded.

Replace the bullet "No skipping" with the same text plus: "RUNNING and TRANSFERRED have an outgoing transition to INVALID. They have none to COMMITTED."

In the section "Open points" of domain-lifecycle (section 6) replace the first bullet with: "Closed by AM-16 (2026-11-30): guarded transitions from RUNNING and TRANSFERRED to INVALID. The six states are unchanged. Open: run liveness (O-1) and the byte basis of the re-read (O-2)."

### 9.4 Proposed change to NT-1 (backup-architecture, section 10)

Replace the **Expected result** cell with this text (new text marked here only in this proposal; it is not marked in the target):

> The re-read of step 8 in section 5.1 cannot find the object. The guard of the transition to VERIFIED is false, and the point never reaches VERIFIED or COMMITTED. The object is written to the failed-object record with the cause `missing`, and no asset is reported backed up because of the point. An alert is raised. The latest VALIDATED point is untouched (INV-002, INV-017, INV-028). **Then the point becomes INVALID through CG-06 when the guard of TRANSFERRED to INVALID holds: at once after the retry budget of the object is exhausted and the record is written (option G2), or when the Verification_Deadline has passed (option G1). Until then the point stays TRANSFERRED and is abandoned.**

Replace the **Setup** cell's last clause with: "One object that the manifest lists is then deleted from the Backup_Repository (or was never written), and the run is live."

The core assertion of NT-1 (never VERIFIED, never counted as backed up, V untouched) is unchanged. The text after "Then" is the one addition the remediation plan called for, extended by the choice between G1 and G2.

Proposed new negative tests, with provisional identifiers NT-4 to NT-12. The Scenario_Catalog assigns final identifiers (backup-architecture section 10 does not assign identifiers):

| # | Test | Setup | Action | Expected result |
|---|---|---|---|---|
| NT-4 | A live run is not invalidated. | A run is in RUNNING with a valid lease and no progress for a long time. | CG-06 receives RUNNING to INVALID from the Backup_Subsystem. | Rejected. The point stays RUNNING. The audit shows the rejection and its reason. |
| NT-5 | Only the Backup_Subsystem through CG-06 can invalidate. | Points in RUNNING, TRANSFERRED, COMMITTED and VALIDATED. | A user, an administrator credential, a Device, the Hub, a sync service and a replication component each request INVALID on each point. | All rejected and audited. No state changes. A request for COMMITTED or VALIDATED is also rejected. |
| NT-6 | RUNNING to INVALID with run-end evidence. | A run ends (process killed, repository full, cancelled by its owner through a governed command). | CG-06 receives RUNNING to INVALID with the run-end entry. | Accepted once. The point is INVALID, with the cause. A repeat of the request returns the original outcome and creates no second state change. The point never counted as a backup of any asset. |
| NT-7 | No transition without evidence. | A run ended but the run-end audit entry is missing, or a TRANSFERRED point has no failed-object record and its deadline has not passed. | CG-06 receives TRANSFERRED to INVALID. | Rejected (rule E0). The point stays abandoned and uncounted. |
| NT-8 | Deadline with incomplete evidence. | A live run is TRANSFERRED. The repository is slowed so that verification is incomplete when `t_TRANSFERRED + D_V` passes (test clock injected). | The deadline passes. | The Backup_Subsystem stops the run. The point becomes INVALID with the cause `verification-deadline-expired-incomplete`. Unverified objects are listed as `unverified-at-deadline` and not as failed. The point is never VERIFIED. V is untouched. |
| NT-9 | Deadline race, evidence on time. | The last object matches at a time before the deadline and the VERIFIED transition is recorded after it. | The deadline passes before the transition is recorded. | The transition to VERIFIED is accepted. A later INVALID request is rejected. |
| NT-10 | Deadline race, evidence late. | The last object matches after the deadline. | CG-06 receives TRANSFERRED to VERIFIED. | Rejected. The point is INVALID or becomes INVALID. There is no late promotion and no reversal. |
| NT-11 | Retry exhaustion, recording and invalidation order. | One object returns an error on every attempt (FS-style fault) and one object is `missing`. | The verify step runs. | Each object is written to the failed-object record with its cause code and attempt count before CG-06 accepts the transition. A transient error that succeeds within the budget leaves no record. Under G2 the point becomes INVALID after the records. Under G1 it becomes INVALID at the deadline. In both, the point is never retried in place. |
| NT-12 | Parameters and clock. | The Policy is changed after `t_TRANSFERRED`. A clock-skew alert is opened for the repository host. A Policy change sets `D_cap` above the C1 value or `k` below 1. | The deadline would pass. | The in-flight run keeps the parameters stored at `t_TRANSFERRED`. The out-of-bounds Policy change is rejected. While the alert is open, CG-06 defers the deadline-based transition. A manifest of zero bytes gets `D_min`. No deadline is a literal in the code or the configuration of the run. |

Common checks for NT-4 to NT-12 (the checks of section 10 of the backup architecture also apply): the repository contents of V are byte-identical before and after. The audit log shows the cause, the evidence and the alert and no state change on V. The reporting of section 8 shows no asset as backed up from the failed point. The protection view still names V as the validated recovery source (INV-028).

### 9.5 Proposed change to CG-06 (governance-kernel, section 3.6)

Add two rows to the evidence table, after `RUNNING to TRANSFERRED` and after `TRANSFERRED to VERIFIED`:

```
| RUNNING to INVALID | The run has ended: its writer lease or heartbeat is no longer valid, it has a terminal outcome of failed, or its owner cancelled it through a governed command. A run-end audit entry names the cause. No evidence of a later state exists. |
| TRANSFERRED to INVALID | Any one of: run-end evidence as above; a failed-object record in which every listed object has exhausted its retry budget; or the Verification_Deadline of the run has passed and the run was stopped and the unverified objects recorded. No VERIFIED evidence with a timestamp at or before the deadline exists. |
```

(Under option G1: "...; and the Verification_Deadline of the run has passed.")

Add an additional condition after condition 4:

> 5. A transition to INVALID from RUNNING or TRANSFERRED is accepted only when it is requested by the Backup_Subsystem run controller for its own run. A command from any other principal, and any request to invalidate a COMMITTED or VALIDATED point outside the two guarded transitions of this table, is rejected and audited. The transitions are idempotent and are not reversible. The deadline-based guard is deferred while a clock-skew alert for the repository host is open.

Change the sentence "Failure behavior" to: "...the Recovery_Point stays in its prior state, or moves to INVALID where the table says so. A point whose transition to INVALID cannot be recorded stays in its prior state and is abandoned. The asset's reported backup status does not improve."

Contract X6 (Recovery_Point lifecycle events, Backup to Governance) gains an `RecoveryPointInvalidated` event with the cause code, in the table of the subsystem separation document (row X6). That row currently lists `RecoveryPointCommitted` and `RecoveryPointValidated`.

### 9.6 Proposed changes to the backup architecture

| Location | Proposed change |
|---|---|
| Section 7.5 | Replace "Points that are INVALID or abandoned" with: "Points that are INVALID are kept for diagnosis for a short period (A-B04), counted from the time of the INVALID record, and are then eligible for pruning. A point that is abandoned and not yet INVALID is kept at least until the transition is recorded. Neither counts toward any protection claim, retention pin or compliance state." |
| Section 8, table, INVALID row, evidence column | Add: "or the run ended before VERIFIED, or verification failed definitively, or the Verification_Deadline passed (AM-16)". |
| Section 8, rule 7 | Replace with: "**Abandoned points.** A point whose run has ended before COMMITTED is abandoned until CG-06 records the transition to INVALID, and is never counted. See AM-16." |
| Section 5.1, step 8 | Add: "The Verification_Deadline of the run applies to steps 8 and 9 (domain-lifecycle section 5.5.1)." |
| Section 11 | Row "Repository full": replace "The point is abandoned." with "The point is abandoned until the run end is recorded and the point moves to INVALID." Add a row: "Verification deadline missed: the run is stopped, the unverified objects are recorded, the point becomes INVALID, and the latest VALIDATED point is kept." |
| Section 12.1 | Add assumptions A-B05 to A-B09 (section 10.3 below). |
| Section 13, item 2 | Mark as closed by AM-16. Add open items O-1 to O-3. |

## 10. Proposed AM-16 (NOT CREATED)

> **Status: proposal only.** This entry is not in the amendment log, and the log has not been edited. The date and the approver are to be filled in by the Reviewer's decision.

### 10.1 Exact proposed log row

```
| AM-16 | 2026-11-30 | Recovery_Point state machine, domain-lifecycle section 5.5 and Commit_Gate CG-06 (RD-05, D-05a) | Adds two guarded transitions to the Recovery_Point state machine: RUNNING to INVALID and TRANSFERRED to INVALID. The six states, the initial state and the terminal states are unchanged. INVALID stays terminal. No transition from COMMITTED or VALIDATED is added and no manual invalidation is allowed. Only the Backup_Subsystem, through Commit_Gate CG-06, can perform the transitions, with the evidence recorded and audited. The abandoned-run treatment is preserved as the interim condition between the end of a run and the transition. The Verification_Deadline of a run is computed once at the TRANSFERRED record as min(D_cap, max(D_min, k x B_reread / R_read)) from the recorded TRANSFERRED time. Its parameters are Assumptions A-B05 to A-B09 and are changed only through the governed Policy path. The most recent VALIDATED point is never replaced or pruned because of these transitions (INV-028). `design.md` has no such transition, so this entry authorizes the deviation (R25.4). Requirements 12.8 to 12.11, 12.14 and 12.15 and invariants INV-002, INV-024 and INV-028 are unchanged. | Requirement 12 defines no outcome for a run that ends before VERIFIED, and the design leaves such a point in RUNNING or TRANSFERRED (consistency review CR-13). The transitions give the Backup_Subsystem a recorded, evidence-based end state for a failed run and keep INV-002 and INV-028 intact. | Pending. Reviewer decision D-05a (not yet given) |
```

Under option G1, replace the sentence "Only the Backup_Subsystem..." unchanged and add after the deadline sentence: "A TRANSFERRED point is invalidated only after its Verification_Deadline has passed."

### 10.2 Proposed text for section 3 of the log ("Pending entries")

Replace the last sentences of section 3 with: "AM-16 records RD-05 (verification deadline and INVALID transition) and is created when the Reviewer gives decision D-05a. Later entries take the next unused identifier after AM-16."

### 10.3 Proposed assumptions (registered in the backup architecture and the [assumptions log](./assumptions-log.md) only after approval)

| Identifier | Statement | Confidence | Source and basis | Revisit condition |
|---|---|---|---|---|
| A-B05 | The Verification_Deadline is `min(D_cap, max(D_min, k × B_reread / R_read))` from the recorded TRANSFERRED time, with `k` = 3 (option K2). | Low | Capacity_Model rate spread A-CM16 (0.8 / 0.5 = 1.6) and the figures in section 4.3. | Benchmark results for repository read rates and the verification time of a real run. |
| A-B06 | `D_min` = 1 hour (option F2), and at least the total back-off time of one object's retry budget. | Low | Reasoned from a retry budget with back-off. No measurement. | Observed retry and back-off times. |
| A-B07 | `D_cap` is the validation deadline of the highest Protection_Tier in the run scope (tier-table row 11). | Low | Inherits A-111, which is Low. | Any change to A-111, and the first capacity gap reported by a real run. |
| A-B08 | The retry budget per object is 3 attempts from the repository (option R2). | Low | Same figure as the repair retries of A-133, which is also a guess. | Observed rate of transient read errors. |
| A-B09 | `B_reread` is the whole manifest (option B1) until O-2 is decided. | Medium | Follows from step 8 of backup-architecture section 5.1. | Decision on reuse by content identity at VERIFIED. |

### 10.4 What approval would also need to record

If approved, the Reviewer's reply records: the choice of guard option (G1 or G2), the option for each of `k`, `D_min`, `D_cap`, `r` and `B_reread`, the choice of configurability (G-policy), and the date. Each chosen option replaces "recommended" in the table above and becomes the value in A-B05 to A-B09. This proposal never hardcodes a value: the options are the Reviewer's input.

## 11. Effect on affected documents

No document is edited by this task. The edits would be made after approval, in the order of the remediation plan.

| Document | Effect | Section |
|---|---|---|
| [domain-lifecycle.md](../02-architecture/domain-lifecycle.md) | Diagram, table (two rows), rules "Failures before VERIFIED" and "No skipping", new section 5.5.1, section 5.4 run outcome table unchanged in meaning, open point in section 6 closed. | 5.4, 5.5, 6 |
| [governance-kernel.md](../03-governance/governance-kernel.md) | CG-06 evidence table (two rows), additional condition 5, failure behavior sentence. The CG-06 row of the revocation table stays valid (revocation changes no Recovery_Point). | 3.6 |
| [subsystem-separation.md](../02-architecture/subsystem-separation.md) | Contract X6 gains the event `RecoveryPointInvalidated`. | contract table row X6, and the event list at about line 147 |
| [backup-architecture.md](../07-backup-recovery/backup-architecture.md) | Sections 5.1 (step 8), 7.5, 8 (INVALID row, rule 7), 10 (NT-1 and NT-4 to NT-12), 11 (two rows), 12.1 (A-B05 to A-B09), 13 (item 2 closed, O-1 to O-3). | as listed in 9.6 |
| [validation-policy.md](../07-backup-recovery/validation-policy.md) | Add one sentence in section 5.1 "Deadline start" that the validation deadline is a different deadline from the Verification_Deadline. No value changes. | 5.1 |
| [recovery-test-plan.md](./recovery-test-plan.md) | Group A: NT-1 pass criteria gain the INVALID outcome. New rows NT-4 to NT-12 with faults and cadence. New fault ids for a slow repository, an unreachable repository, and a killed run. Same repeat rule as NT-1 (every change to the VERIFIED guard, before phase exits that include the Backup_Subsystem). | group A, fault table |
| [scenario-catalog.md](./scenario-catalog.md) | SC-NT-01 expected outcome gains the INVALID sentence. SC-NT-03 text "INVALID or abandoned" is consistent and stays. New scenarios for NT-4 to NT-12 take the next identifiers, for example SC-NT-04 onward after checking the node-trust set NT-01 to NT-04 mentioned in section 7 of the catalog. | section 7 |
| [assumptions-log.md](./assumptions-log.md) | Register A-B05 to A-B09 in the A-B family. | section for A-B, A-R, A-VP |
| [amendment-log.md](./amendment-log.md) | Add AM-16 and edit the pending-entries text. | sections 2 and 3 |
| [invariants.yaml](../03-governance/invariants.yaml) and invariant-catalog | **No change to any statement.** INV-002, INV-024 and INV-028 hold with the transitions. The recovery behavior of INV-028 already says "Mark the new point INVALID". The enforcement point (CG-06 additional condition 2) is unchanged. The fitness function FF-028 and the negative test of INV-028 gain inputs from NT-4 to NT-12. Whether `fitness-functions.md` needs a wording change is not established here and is checked when the edit is made. | none |
| [final-report.md](./final-report.md) and [consistency-review.md](./consistency-review.md) | CR-13 and RD-05 move from open to approved and applied. Rows C-05 and G-03 are re-checked after the edit. | RD-05, CR-13 |
| [reviewer-remediation-plan.md](./reviewer-remediation-plan.md) | The RD-05 section says AM-15. The identifier is AM-16 now. The text of that section is also the source of guard (3). It is updated to match the approved option. | RD-05 |
| `.kiro/specs/personal-media-ecosystem/design.md` | The state machine in its Data Models section is unchanged and gains a pointer to AM-16 (the treatment AM-14 used for the MVP table). | Recovery_Point diagram |
| [traceability-matrix.md](./traceability-matrix.md) | Rows 12.8 to 12.11, 12.14 and 12.15: no new target document. Row 12.27 gets the new negative tests. | 12.x |
| [risk-register.md](./risk-register.md) | Not edited here. The verification capacity gap (section 4.3, O-2) is a candidate risk entry. | |
| [domain-model.md](../02-architecture/domain-model.md), [glossary.md](../02-architecture/glossary.md), runbooks | Not searched for a copy of the Recovery_Point state list in this task. Check for a state list or an "abandoned" definition at edit time. A new glossary term Verification_Deadline is proposed. | |

Documents not affected: the tier table (row 11 keeps its meaning and is only referenced as a cap), the capacity model, the requirements document.

## 12. Decisions requested and open items

| # | Decision for D-05a | Recommended option | Confidence |
|---|---|---|---|
| 1 | Definition of the Verification_Deadline (section 3) | The proposed definition, from the recorded TRANSFERRED time (E1) | Medium |
| 2 | Formula with parameters `k`, `D_min`, `D_cap` | K2, F2, C1, with `B_reread` = B1 | Low (all parameter values) |
| 3 | Guard structure | G2 (G1 as fallback) | Medium |
| 4 | Retry budget `r` | R2 (3 attempts) | Low |
| 5 | Configurability | G-policy, parameters stored per run | Medium |
| 6 | Types and tiers | T1 with the T2 cap | Medium |
| 7 | Behavior at expiry with insufficient evidence | Section 7.2: stop the run, record unverified objects, INVALID with a distinct cause, fail closed if the gate cannot write | Medium |
| 8 | AM-16 | Create with the text of section 10, after the options above are chosen | n/a |

| Open item | Description | Owner |
|---|---|---|
| O-1 | Define run liveness: the writer lease or heartbeat, its interval and its expiry. No document defines it. Both transitions depend on "the run ended". Candidate: reuse the lease concept of the failover document, with parameters registered as Assumptions. | Reviewer, backup-architecture owner |
| O-2 | Decide whether the VERIFIED re-read may reuse results by content identity (option B2). Under the text as written, the full manifest is re-read on every run, which conflicts with the Critical RPO of 1 hour on Large and Very Large libraries (section 4.3). | Reviewer |
| O-3 | Whether the formula needs a per-object overhead term. Decide after the first benchmark of many small objects. | Benchmark plan owner |

Wording and numbers in this document that came from other documents are cited to them. The derived figures of section 4.3 come from a read-only run of `capacity_model.py` and are Assumptions with Low confidence.
