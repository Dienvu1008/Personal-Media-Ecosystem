# RD-05 Run-Liveness and Run-Termination Proposal (O-1)

| Field | Value |
|---|---|
| Title | RD-05 Run-Liveness and Run-Termination Proposal (O-1) |
| Status | Draft proposal for Reviewer decision. **Nothing in this document is adopted.** |
| Version | 0.2.0 |
| Last updated | 2026-11-30 |
| Linked requirements | [R11](../../.kiro/specs/personal-media-ecosystem/requirements.md) (11.1, 11.4, 11.5, 11.9), [R12](../../.kiro/specs/personal-media-ecosystem/requirements.md) (12.3, 12.8, 12.14) |
| Closes open item | O-1 of [rd-05-deadline-proposal.md](./rd-05-deadline-proposal.md) (section 12). Related: AM-16 (reserved, not created) |

## Revision history

| Version | Date | Change | Reviewer finding |
|---|---|---|---|
| 0.1.0 | 2026-11-30 | First proposal: run lease, terminal events TE-1 to TE-5, fence classes, options O-A to O-D, recommendation O-C1, decisions LD-1 to LD-6. | O-1 of the deadline proposal |
| 0.2.0 | 2026-11-30 | Task 21.3. Section 2.1: LF-3 and LF-5 restated, LF-8 to LF-10 added. Section 3.2: fence class F-CRED redefined as expiry only (no revocation by the Hub or the run controller). Section 8: new subsections 8.5 to 8.10 (fencing without the administrator credential: who issues run credentials, mechanism comparison, repository-type matrix, immutability, conditional commit, evidence). Section 9: new subsection 9.6 (a run that ends while VERIFIED) and a revised row P2 and P3 treatment. Section 12: recommendation extended. Section 13: consistency review expanded with 13.1 (agreement, conflict and gap, with document and section). Section 14.2: VERIFIED row. Section 15: LNT-17 to LNT-24. Section 16: A-LV04 revised, A-LV11 to A-LV15 and UC-LV03 to UC-LV05 added. Section 17: LD-1 to LD-6 updated, LO-7 to LO-11 added. Valid content of 0.1.0 is kept. Nothing is adopted. | LF-3, LF-5 |

## 1. Status and scope

This document is a proposal. It edits no other file, changes no state machine, no gate, no invariant and no test, and it creates no amendment. Every name, field, parameter and identifier in it is provisional. Every number is an Assumption (section 16) and none is measured.

The RD-05 transitions RUNNING to INVALID and TRANSFERRED to INVALID are approved in principle (D-05a) and depend on the phrase "the run ended". No document defines how the system knows that. The [deadline proposal](./rd-05-deadline-proposal.md) (section 7.2, O-1) and the [remediation plan](./reviewer-remediation-plan.md) (RD-05 guard 1, "writer-lease expired") name a writer lease or heartbeat without defining it. This proposal defines it, or gives options for it.

**Hard rule from the Reviewer, applied throughout:** a missing heartbeat alone is not evidence that a run ended. A run is treated as ended only after (a) an authoritative terminal event has been recorded for it, or (b) it has been fenced, and the fencing is itself recorded. A lease that expired is a reason to attempt fencing. It is never the evidence.

Another task (20.1) writes `rd-05-guard-comparison.md` in parallel. This proposal does not read or edit it. Section 14 states the effect on the guards in terms that either guard structure (G1 or G2) can use.

### 1.1 Terms

| Term | Meaning in this document |
|---|---|
| Run | One backup run. Its states are the Recovery_Point states ([domain-lifecycle, section 5.4](../02-architecture/domain-lifecycle.md)). It has no state variable of its own. |
| Worker | The backup-engine process that executes the run and holds the writer credential for it. It runs on the node that holds the repository writer lineage. |
| Run controller | The Backup_Subsystem component that records run state through CG-06. Proposed to be separate from the worker process (it may share the host). It is the only principal that records a terminal event, except the owner's cancel request and the operator declaration of section 10, which pass through the Governance_Kernel. |
| Run lease | A time-limited grant to one worker to keep writing for one run (section 6). Same mechanism and parameters as the node lease of [failover, section 8](../06-storage/failover.md#8-leases-clock-skew-and-expiry-requirement-1112), applied to a run. |
| Run fence token | The pair (lineage epoch, `run_seq`) attached to every repository write of a run (section 8). |
| Fence | An action after which writes carrying the run's token are rejected, or are known never to count. Classes are defined in section 3.2. |
| Live run | A run with a valid lease, not fenced, and with no terminal event. Only a live run is protected from invalidation by the principle "a live run is never invalidated". |
| Abandoned | The interim condition of [domain-lifecycle, section 5.5](../02-architecture/domain-lifecycle.md#55-recovery_point): an incomplete point whose termination is not recorded. Never counted. |
| Run credential | A writer-class credential (backup-architecture 4.1) that is scoped to one run and one lineage and that expires by itself. Defined in section 8.5. It is not a new credential class. |
| Run credential issuer | The Backup_Subsystem component on the Backup node that mints run credentials. Never on the Hub. It has no administrator power (section 8.5). |
| Write fence, decision fence | Defined in LF-4. A **prevented** write in this document means the write is refused by the receiver or by the provider without the cooperation of the worker. A worker that stops itself is **not** prevented. |

## 2. Evidence base and findings

| Source | What it establishes for this proposal |
|---|---|
| [failover, section 6](../06-storage/failover.md#6-epoch-attachment-and-rejection-of-stale-writes-requirement-114) | The Governance_Kernel attaches the epoch to every write. A receiver keeps the highest epoch seen, durably, rejects a lower one with a "stale-epoch rejection", audits the rejection, and never queues the write for replay. The sender quarantines it. A manifest carries the epoch. |
| failover, section 7 | Cloud object storage, a file share and an external disk are non-fenceable by default. A conditional write compares a version or tag and not an epoch. Enforcement on S3, GCS, Azure and S3-compatible providers is Unverified (UC-006) and treated as Not supported. A Gateway or Storage_Node that checks the epoch is the only accepted fence. Residual risk if the Gateway is stale (7.3). |
| failover, section 8 | Lease `L` = 60 s, renewal every 20 s, skew bound `E` = 5 s (A-F03 Medium, A-F04 Medium). Holder stops at `L − E` after the last acknowledged renewal request. A challenger may start only after `L + E` since the last renewal acknowledgement or the first failed contact. Durations use monotonic clocks, never wall-clock comparison. A node that drifts beyond `E` stops writing. Leases and epochs are both required (8.4). Manual promotion after isolation waits `L + E`. |
| failover, section 11 | One writer lineage per Backup_Repository. The host or Gateway admits one writer credential at a time. The manifest records lineage identifier and writer epoch. A writer change increases the lineage epoch, fences the old writer by credential revocation or demotion confirmation, and marks the old writer's unfinished point INVALID (11.3). |
| [backup-architecture, section 4](../07-backup-recovery/backup-architecture.md#4-credential-isolation-and-the-not-ransomware-resilient-label-requirements-123-124) | The writer credential can create objects and write a manifest and Recovery_Point record. It cannot delete, overwrite, truncate, change retention or prune. Rotating the writer or reader credential needs the administrator credential with step-up. The administrator credential is never on the Hub, a Device or a sync or replication component. Prune and compaction never run in a backup run. |
| backup-architecture, section 5.1 | Nine steps. The manifest is written last (step 9) and "held back until VERIFIED" (step 7). Objects are content-addressed and are not copied again if present. |
| backup-architecture, section 8 | Rule E0: no state before its evidence, and state and evidence are written together under CG-06 with an audit entry. Rule 7: a point whose run ended before COMMITTED is abandoned and never counted. |
| backup-architecture, section 11 | "Writer lineage conflict: the second run is rejected or queued." Clock error on the repository host raises an alert. |
| [governance-kernel, CG-04](../03-governance/governance-kernel.md#34-cg-04-promotion) | Promotion needs a strictly higher epoch and an attestation that the previous authority is fenced or powered off, or its demotion confirmation. A reachable authority that has not demoted is refused. A non-fenceable target is not the sole authoritative destination unless a Storage_Node or trusted Gateway enforces the epoch. |
| governance-kernel, CG-06 | Allowed transitions are the six listed. Condition 2: the latest VALIDATED point is never replaced or pruned because another point became INVALID (INV-028). Failure behavior: the point stays in its prior state. Section 4: the audit log is append-only and hash-chained, an entry that cannot be appended means the command is not committed (fail closed). |
| INV-022 | A stale primary never overwrites a promoted node. |
| INV-027 | A backup repository is not deletable through ordinary sync permissions. |
| INV-028 | A damaged or incomplete snapshot never replaces a previously verified point. Recovery behavior: mark the new point INVALID, alert, retry, keep the latest VALIDATED point. |
| INV-021 | No two conflicting write leases, including the receiver-side epoch check. |
| ADR-022, ADR-023 | ADR-022 Accepted, ADR-023 Proposed. Leases only on Storage_Nodes, manual promotion is the MVP default, "leases only, no epoch" is a rejected alternative (a late packet from a stopped holder could still be accepted), and a passive target that cannot enforce an epoch needs a fencing Gateway or Storage_Node in front. |
| [deadline proposal](./rd-05-deadline-proposal.md), 7.2, 9.1, 9.5, O-1 | The guards of both RD-05 transitions need "run-end evidence". The Backup_Subsystem "stops the run" at the verification deadline. A run-level ceiling `D_run` is mentioned. |

### 2.1 Findings

| ID | Finding | Consequence |
|---|---|---|
| LF-1 | No document defines a run heartbeat, a run lease or a termination record. The node lease of failover section 8 is held by Storage_Nodes for Authority_Domains, and the writer lineage is one such domain (failover 3.1). A run is not an Authority_Domain. | A run lease must be defined as a sub-grant under the lineage, without changing the node lease rules. |
| LF-2 | The lineage epoch changes only when the writer **changes** (failover 11.3, CG-04). A crashed or stalled run of the **same** writer on the **same** node does not change it. | A stale worker of the same writer identity carries the same lineage epoch and the same credential as its successor. The lineage epoch alone cannot reject it. A finer token is needed (section 8). |
| LF-3 | Fencing by credential revocation needs the administrator credential (backup-architecture 4.1: rotating the writer or reader class is an administrator action with step-up), which is never stored on the Hub, a Device or a sync or replication component (INV-027). Version 0.1.0 also left open who issues a self-expiring credential. Issuing a new writer credential for every run is, read literally, a rotation of the writer class and so an administrator action. A worker that has lost its lease or epoch must nevertheless be **prevented** from writing even if it keeps running. | Revocation by the Hub or the run controller is **excluded** as a fence. Prevention must come from (1) a receiver-side check of the run fence token, (2) run credentials that expire without revocation, issued by the Backup_Subsystem with writer-class power only, (3) write-once naming and (4) a conditional commit used only as a tripwire. Sections 8.5 to 8.10 compare them: what each guarantees, what it cannot guarantee, failure behavior and the evidence needed. Where no mechanism can prevent a write (passive share, plain disk), the guarantee is only the decision fence and the proposal says so. |
| LF-4 | Two kinds of fence exist and are often confused. The **decision fence** is the CG-06 record: once a run has a terminal event, CG-06 rejects every later transition for it. It needs no repository support. The **write fence** stops bytes arriving at the repository. It needs repository support. | On a non-fenceable repository the decision fence is available and the write fence is not. Counting depends only on the decision fence (rule E0). A stray late write can add objects and a stray manifest but cannot make a point count. |
| LF-5 | The VERIFIED state has no transition to INVALID except "the manifest write failed" (CG-06, domain-lifecycle 5.5). The deadline proposal adds transitions from RUNNING and TRANSFERRED only. A run that dies while VERIFIED, after step 8 and before the final audit write, has no invalidation path and no roll-forward path. | Analyzed in section 9.6. Decision LD-3 (section 17). A terminal event while VERIFIED needs either a new transition VERIFIED to INVALID or a rule that the point stays VERIFIED and closed. A resume by a successor run is a second, separate change. Any new transition needs an amendment and Reviewer approval (AM-16 is reserved and not created). |
| LF-6 | The rule "second run rejected or queued" (backup-architecture 11) means a next run cannot start while the previous run on the same lineage is unresolved. Termination of the previous run is therefore on the critical path of every next backup. | The time and the failure behavior of termination directly set the protection gap after a crash (section 9.3). |
| LF-7 | The owner's cancel is a request. If the worker does not acknowledge it, a cancel is indistinguishable from a missing heartbeat. | Cancel is not itself a terminal event (section 5). |
| LF-8 | The architecture has three credential classes and no runtime issuance mechanism. Node-trust section 6.4 and key-management list the target credential CR as issued by the target or provider and entered by the user at setup. Nothing says that a component may mint a credential later. | A run credential issuer is a **gap** (section 13.1, G-1). It is acceptable only if its power is bounded by a ceiling that the administrator set at setup, so that it cannot mint anything above writer class. |
| LF-9 | Immutability and delete-protection stop deletion and overwrite. They do not stop creation. A stale worker can still create objects and a manifest under a locked repository, and under an immutability lock those objects cannot be removed until retention ends. | Immutability is not a fence. It limits the damage of a stale write to cost (space and clutter) and never to loss (section 8.8). |
| LF-10 | Provider conditional writes compare a version or tag and not an epoch, and enforcement is Unverified (UC-006, UC-503, [cloud-storage, 5.2](../01-research/cloud-storage.md)). A conditional create on a manifest name gives mutual exclusion on that name. It does not say which writer is entitled. | A conditional commit is a tripwire and never the authority. The authority is the CG-06 record (section 8.9). |

## 3. Definitions that the rest of the proposal uses

### 3.1 Ended, live

- **Ended(R)** is true if and only if the run record of R holds exactly one **RunTerminated** audit entry (section 5), written by CG-06. No other fact makes a run ended. In particular a lease table, a heartbeat gap, a process list and a timer are not evidence by themselves.
- **Live(R)** is true if and only if R has a valid lease, has not been fenced, and has no RunTerminated entry.
- The two are not complements. A run with an expired lease that has not been fenced and has no terminal entry is **unresolved**. It is neither live nor ended. It is abandoned and never counted. This third state is the point of the hard rule.

### 3.2 Fence classes

The class is recorded in the terminal entry and shown to the user.

| Class | Definition | Needs | Stops a stale worker's bytes | Basis for ending a run |
|---|---|---|---|---|
| F-ENF | The repository receiver has durably recorded a token newer than the run's, has acknowledged it, and a probe write with the run's token was refused with "stale-epoch rejection". | A Storage_Node or Gateway that runs the check of failover section 6 in front of the repository. | Yes, at the receiver. | Allowed for automatic TE-4. |
| F-CRED | Every run credential of the run has **expired by itself** (the issuer's record shows the latest expiry time, and the controller measured at least the credential lifetime plus `E` and the provider skew margin since the last issue), the issuer has refused every later issue for the run, and, where the provider allows it, a probe write with the expired credential was refused. The proof is derived from the issuer's record and the elapsed monotonic time, and the probe is a check on it. No revocation is used. | Run credentials of writer class, minted by the run credential issuer (section 8.5), which is not the Hub and holds no administrator power. Provider behavior is Unverified (UC-LV01, UC-LV03). | Yes, at the provider, from the expiry time. A request already authorized before the expiry can still complete (residual risk in 8.7). | Allowed for automatic TE-4. A revocation at the provider is an administrator action outside the Hub. It is an operator action (section 10) and never a fence that this proposal relies on. |
| F-PROC | The supervisor on the worker's own host observed the worker exit (OS child wait status), or the host's boot identifier changed since the run started, so no earlier worker process can exist. | Worker is a child process of a supervisor on the same host, or the host exposes a boot identifier. | Stops all new sends. A packet already in flight is covered by `W`. | This is **evidence for TE-2**, not a fence. It needs no repository support. |
| F-DEC | The CG-06 decision fence only. The repository cannot reject the stale worker's writes. | Nothing. | No. | **Not** sufficient for automatic TE-4 (option O-C1). Needs the operator path (section 10), or window `W` and the extra rules of option O-C2. |

A fence is **established** only when its proof exists and is stored in the terminal entry (`fence_proof_ref`). A fence attempt that fails is audited and is not a fence.

## 4. Authoritative run termination

### 4.1 Who decides

| Question | Proposal |
|---|---|
| Who records that a run ended? | The run controller, through CG-06, in one audit entry. No worker, user, Device, Hub service, sync service or replication component can record it for a run except as section 5 and section 10 state. |
| On what record? | The RunTerminated entry (section 5) in the hash-chained audit log, with its evidence record. The run record is derived from it. The repository contents are never the record. |
| Can the worker report its own end? | Yes, as a **statement**, and only while it holds the current lease generation. The controller records it as TE-2 or TE-1 after checking the lease generation. A report from a worker with a stale generation is rejected and audited. It may be attached as late evidence by a correction entry (log rule 4.2 point 1), and it never changes the terminal entry. |
| Can the owner end a run? | The owner (the user or the Policy-assigned scheduler that requested the run) can request cancellation through a governed command. The request is a recorded fact. It is not a terminal event until the worker acknowledges the stop or a fence is established. |
| Can an operator end a run? | Only through the declaration command of section 10, with recorded evidence, subject to its limits. |
| What if the controller or the audit log is unavailable? | Nothing is recorded (fail closed, governance-kernel 4.2 rule 6). The run stays unresolved and abandoned. The worker stops itself at `L − E` because it cannot renew. |

### 4.2 Rules of the decision

1. **One terminal event per run.** A second entry for the same run is rejected with the original outcome returned. The operation is idempotent.
2. **No terminal event without its proof.** Each type has a predicate (section 5). A missing proof means the entry is rejected under rule E0 and the run stays abandoned.
3. **Terminal events are not reversible.** There is no transition out of INVALID or COMMITTED caused by a later report. A later report is evidence for the audit and the diagnosis only.
4. **The decision fence is atomic with the record.** The same CG-06 commit that records a terminal event closes the run: every later transition request for the run is rejected under LC-2.
5. **Lease and heartbeat state is input to fencing, not to the guards.** A guard reads the RunTerminated entry only. It never reads the lease table.
6. **Order of fence and record.** For TE-4, the fence is established and its proof stored **before** the entry is written. A recorded TE-4 therefore means "fenced", and a failed fence leaves no entry.

## 5. Terminal events, audit records and fields

### 5.1 Terminal events

| ID | Event | Meaning | Recorded when (predicate) | CG-06 effect |
|---|---|---|---|---|
| TE-1 | `run.completed` | The run reached COMMITTED and released its lease. | The manifest is durable, the audit write succeeds, the lease generation matches the current one, and the point's evidence chain RUNNING to VERIFIED to COMMITTED is complete. It is written in the **same entry** as the VERIFIED to COMMITTED transition. | VERIFIED to COMMITTED. Run closed. Validation later is a separate procedure, not part of the run. |
| TE-2 | `run.failed` | The run cannot complete and its worker has stopped writing. | One of: (a) a failure report from the worker with the current lease generation and a lease release; (b) F-PROC evidence (supervisor-observed exit, or a changed boot identifier); (c) the controller stopped the worker (deadline stop, stall stop) and the worker acknowledged and released the lease. Cause codes in 5.3. | RUNNING, TRANSFERRED or VERIFIED to INVALID (the VERIFIED case needs decision LD-3). |
| TE-3 | `run.cancelled` | The owner cancelled and the stop is confirmed. | A `run.cancel_requested` entry exists, and (a) the worker acknowledged the stop and released the lease, or (b) a fence was established (then the entry carries the fence class and the cause `cancel-fenced`). A cancel request alone is not TE-3. | As TE-2. |
| TE-4 | `run.lease_expired_fenced` | The lease expired with no word from the worker, and the run was fenced. | (a) The controller measured at least `L + E` of monotonic time since the last acknowledged renewal, or since its first failed contact after a restart; (b) a fence of class F-ENF or F-CRED was established and its proof is stored; (c) no other terminal entry exists. F-DEC alone does not meet (b) under O-C1. | As TE-2. |
| TE-5 | `run.declared_terminated` | An authorized user declared the run ended, with evidence. | The declaration command of section 10 passed its checks. | As TE-2, with cause `operator-declared`. |

### 5.2 Exact audit record fields

Every entry has the fields of the [audit entry](../03-governance/governance-kernel.md#41-audit-entry-fields) with the content below. The record is written at the Commit_Gate CG-06, command type `RecoveryPointTransition`, subtype `RunTerminated`.

| Field | Content for a RunTerminated entry | Required |
|---|---|---|
| `entry_id` | Unique entry identifier. | yes |
| `sequence` | Log position, no gaps. | yes |
| `command_id` | Stable operation identifier of the termination command (the idempotency key, derived from `run_id` and `terminal_event`). | yes |
| `actor` | The run controller identity. For TE-5 the declaring user identity **and** the run controller identity. For a worker report, the worker identity appears in `reported_by` and not here. | yes |
| `decision` | `allow` or `deny`, with the Policy rule identifier. | yes |
| `verification_result` | `pass` or `fail`, Commit_Gate `CG-06`, and the failed condition identifiers (LC-1 to LC-8 below) when `fail`. | yes |
| `timestamp` | UTC time of the append from the Governance_Kernel clock. Display and order of record only. No lease decision uses it. | yes |
| `outcome` | `committed`, `rejected` or `failed`. A rejected attempt is also an entry. | yes |
| `authority_epoch` | The lineage epoch presented with the command. | yes |
| `subject_refs` | `run_id`, `recovery_point_id`, `repository_id`, `lineage_id`, and `previous_validated_point_id` (V) when one exists. | yes |
| `evidence_ref` | Pointer to the RunTerminated evidence record below. | yes for `committed` |
| `prev_hash`, `entry_hash` | Hash chain, as for every entry. | yes |

The evidence record, referenced by `evidence_ref`:

| Field | Content | Required |
|---|---|---|
| `run_id` | Run identifier. | yes |
| `recovery_point_id` | The point of the run. | yes |
| `terminal_event` | `TE-1` to `TE-5`. | yes |
| `cause_code` | From the table in 5.3. | yes |
| `last_state` | Point state at the moment of termination (RUNNING, TRANSFERRED, VERIFIED or COMMITTED). | yes |
| `resulting_state` | COMMITTED (TE-1) or INVALID. | yes |
| `lineage_id`, `lineage_epoch` | Writer lineage identity and epoch of the run. | yes |
| `run_seq` | The run's fence sequence number (section 8). | yes |
| `lease_generation` | Generation of the run lease at the end. | yes |
| `lease_params` | `L`, renewal interval, `E` as in force at run start (copied into the run record at RUNNING, never changed for the run). | yes |
| `last_renewal_ack_seq` | Sequence number of the last acknowledged renewal. | yes |
| `monotonic_since_last_ack` | Controller-measured duration, in monotonic time, between the last acknowledged renewal (or the first failed contact) and the decision. Never a wall-clock difference. | TE-4, TE-5 |
| `reported_by` | Worker identity and its report digest, if the worker reported. | when present |
| `cancel_request_ref` | Entry identifier of `run.cancel_requested`. | TE-3 |
| `fence_class` | `F-ENF`, `F-CRED`, `F-PROC`, `F-DEC` or `none`. | yes |
| `fence_token` | The token value established at the receiver (lineage epoch, `run_seq'` with `run_seq' > run_seq`) or the credential identifier that expired or was revoked. | when a fence exists |
| `fence_proof_ref` | Reference to the probe result: probe time, the refusal result ("stale-epoch rejection" or provider refusal), receiver identity. | when a fence exists |
| `repository_fence_capability` | The repository's recorded capability for enforcing the token (`enforced`, `credential-expiry`, `none`), from its Capability_Descriptor, with the verification evidence reference. | yes |
| `progress_snapshot` | Objects written, objects verified, bytes written, manifest present (yes or no, with reference), time of last progress. | yes |
| `manifest_present` | `yes`, `no` or `unknown`, with a reference to the manifest found, if any (section 9.6). | yes |
| `cut_digest` | Digest of the Consistent_Cut (catalog revision, snapshot digest, manifest digest) as recorded when the point became VERIFIED. Required for a VERIFIED point. | when `last_state` is VERIFIED or later |
| `credential_expiry_ref` | For F-CRED: the issuer's record of the latest run credential, its expiry, the margins used (`E`, `E_p`) and the probe result if any. | when `fence_class` is F-CRED |
| `unverified_or_unwritten_refs` | Digest and count of manifest objects not written or not verified (the failed-object record of the deadline proposal is kept separately and referenced here). | yes |
| `attestation` | For TE-5 only: method (`powered-off`, `network-isolated`, `credential-revoked`, `process-killed`, `storage-fenced`, `other`), attesting user, time, free-text note reference (identifiers and references only, no content), and the step-up result. | TE-5 |
| `declaration_evidence_refs` | For TE-5: the list of evidence items the user attached or the system collected (last contact times, probe results, host status). | TE-5 |
| `previous_validated_check` | `previous_validated_point_id`, its state at the decision time, and the result of the check that it was neither changed nor un-pinned (INV-028). | yes |
| `alert_ref` | The alert raised for the failed run, or the alert cleared by this entry. | yes |
| `stray_write_scan_ref` | Reference to the post-termination stray-write scan task (section 9.2). | TE-4, TE-5 |
| `idempotency_key` | As `command_id`. | yes |

Condition identifiers used in `verification_result` (provisional):

| ID | Condition |
|---|---|
| LC-1 | The proof that the terminal event type requires is present. |
| LC-2 | The run has no earlier RunTerminated entry and no state later than the one claimed. |
| LC-3 | The requester is the run controller for this run (or the Governance_Kernel path for TE-5). |
| LC-4 | For TE-4: monotonic time since the last acknowledged renewal is at least `L + E`, and a fence of an allowed class is established with its proof. |
| LC-5 | For a worker-originated report: the lease generation is the current one. |
| LC-6 | For TE-3: a cancel request exists and its stop is confirmed or fenced. |
| LC-7 | The previous VALIDATED point is unchanged and un-pinned nowhere (INV-028). |
| LC-8 | The audit append succeeded (otherwise nothing is recorded). |

Other entries of the family (lease and fence events), each with the base fields and a short evidence record:

| Entry | Written when | Fields beyond the base |
|---|---|---|
| `RunLeaseGranted` | In the same commit as the RUNNING record. | `run_id`, `lease_generation`, `L`, renewal interval, `E`, `run_seq`, `lineage_epoch`, `repository_fence_capability`, `worker_identity`, `worker_host_boot_id`. |
| `run.cancel_requested` | The owner's governed cancel command is accepted. | `run_id`, `requested_by`, `reason_code`. |
| `RunFenceAttempted` | Each fence attempt, successful or not. | `run_id`, `fence_class`, `token`, `result`, `proof_ref`, `error_ref`. |
| `RunTerminationNotEstablished` | The fence window `F_try` (A-LV03) ended without proof, or no allowed fence class exists. | `run_id`, `reason_code`, `fence_class_attempted`, `monotonic_since_last_ack`, `alert_ref`. |
| `RunStrayWriteFound` | The scan finds a write for a run that is already terminal. | `run_id`, `object_refs`, `repository_ref`, `classification`. |

Individual lease **renewals are not audit entries.** At one renewal per 20 s a run of 24 hours would add 4,320 entries to a hash-chained log. Renewals live in the controller's lease table. The last acknowledged renewal is copied into the terminal entry. After a controller restart the table is treated as lost, and the waiting period `L + E` starts again from the first failed contact (the rule of failover 8.3). This only lengthens the wait.

### 5.3 Cause codes

| Terminal event | Cause codes |
|---|---|
| TE-1 | `committed` |
| TE-2 | `repository-full`, `source-unreadable`, `manifest-write-failed`, `worker-error-reported`, `process-exit-observed`, `host-restart-observed`, `stopped-for-verification-deadline`, `stopped-for-stall` |
| TE-3 | `owner-cancel-acknowledged`, `cancel-fenced` |
| TE-4 | `lease-expired-fenced` |
| TE-5 | `operator-declared` |

## 6. Writer lease and heartbeat semantics

The run lease reuses the mechanism, the parameters and the clock rules of failover section 8. It is a sub-grant under the repository's writer lineage, not a new authority domain. The failover document is not changed: a run is the activity of the node that already holds the lineage.

| Item | Proposal |
|---|---|
| Holder | The worker, on the node that holds the writer lineage. Devices hold no lease (failover 12). |
| Grantor and record keeper | The run controller, with the Governance_Kernel as the audit recorder. The grant is recorded in the RUNNING commit (`RunLeaseGranted`). |
| Duration, renewal, skew bound | `L` = 60 s, renewal every `L/3` = 20 s, `E` = 5 s, `L` above `4E`. Inherited values (A-LV01, from A-F03 and A-F04). The values in force at start are copied into the run record. |
| Lease generation | An integer that increases when a lease is re-granted to the same run (for example after a short loss and a successful renewal that the controller treats as a new grant). A report or a renewal with an old generation is rejected. A fenced run is never re-granted. |
| Heartbeat content | Each renewal request carries `run_id`, `lease_generation`, `run_seq`, a progress counter (objects written, objects verified, bytes) and the worker's host boot identifier. The progress counter is information. It does not extend or shorten the lease. |
| Holder rule | As failover 8.3. The worker treats the lease as valid until `L − E` after it **sent** its last acknowledged renewal request, using its monotonic clock. After that it stops writing, including the manifest, abandons in-flight writes, and does not resume until it renews or learns a higher token. It never resumes a run after the controller has recorded a terminal event. |
| Controller rule | The controller may begin to **attempt a fence** only after `L + E` of its own monotonic time since the last renewal acknowledgement it sent, or since its first failed contact after its own restart. The gap between the worker's stop and the controller's earliest attempt is `2E`, as in failover 8.3. |
| What the lease asserts | That the worker is alive and still in control of its writes. It does not assert progress. A worker that renews but makes no progress is **live** and is handled by the stall stop (below) and by the owner's cancel. It is not terminated by the lease rule. |
| Stall | A live run with no progress is stopped by the controller only through a stop command that the worker acknowledges (TE-2 cause `stopped-for-stall` or `stopped-for-verification-deadline`). If the worker does not acknowledge, the run is treated as having a missing heartbeat: the fence path applies. The stall threshold is a matter for the deadline proposal (`D_run`) and is not set here. |
| Commit-time check | The worker may write the final manifest (step 9 of backup-architecture 5.1) only while its lease is valid, and the transition VERIFIED to COMMITTED is accepted only if the controller still holds the same lease generation as current and the run has no terminal entry (LC-2, LC-5). A worker that has lost its lease at the moment of the manifest write may have written a manifest that will never count (section 9.2, class P3). |
| Clock rules | Durations only, monotonic. A clock step over `E` on the worker stops its writes until it renews (failover 8.5). The controller never compares a worker timestamp with its own wall clock. |
| Devices and other services | They never hold, renew or release a run lease. A sync or replication component cannot renew a run lease for a worker. |
| Cost | Three renewals a minute per live run, one record in a lease table, and no audit entry per renewal. |

## 7. Lease expiration behavior

| Step | What happens | What is recorded |
|---|---|---|
| 1. Last acknowledged renewal at time 0 | Worker valid until `L − E` (55 s). | Lease table only. |
| 2. At `L − E` with no acknowledgement | The worker **stops writing** by its own rule. | Nothing recorded by the controller yet. |
| 3. At `L + E` (65 s) | The controller marks the run **unresolved** (not ended). The run is abandoned for reporting. A warning is raised that the run has lost contact. It starts a fence attempt. | An alert with the age. No state change. No RunTerminated. |
| 4. Fence attempt, for up to `F_try` (A-LV03) | The controller attempts the fence classes that the repository supports, in the order F-PROC evidence (if the worker host can be queried), F-ENF, F-CRED. It retries with back-off. | One `RunFenceAttempted` entry per attempt. |
| 5a. A fence is established | The controller writes TE-4 (or TE-2 if F-PROC evidence is what was found). The point moves to INVALID under CG-06. The alert is updated. | RunTerminated with `fence_class` and `fence_proof_ref`. |
| 5b. No allowed fence can be established within `F_try` | The run stays unresolved and abandoned. The alert is raised at its higher level. The next-run block of section 9.3 stays in force. The operator path of section 10 is offered. | `RunTerminationNotEstablished`. |
| 6. A worker that reappears | It receives "stale token" or "run closed", stops, and its writes are rejected (section 8). It can add a late report as a correction entry. | Rejection entries and, if a stray write arrived, `RunStrayWriteFound`. |

The expiry of a lease changes no Recovery_Point state, releases no pin on the latest VALIDATED point, and makes no claim. Waiting costs time and no protection that existed.

## 8. Epoch and fencing for stale workers

### 8.1 The fence token

Every write that a worker sends to the repository carries the **run fence token**: the pair (`lineage_epoch`, `run_seq`).

- `lineage_epoch` is the Authority_Epoch of the Backup_Repository writer lineage (failover 3.1, 11). It increases only when the lineage writer changes (CG-04 and failover 11.3). It is unchanged by this proposal.
- `run_seq` is a new counter per lineage, issued by the Governance_Kernel in the RUNNING commit. It increases at every run start and at every fence. It is stored in the run record. It is **not** an Authority_Epoch: it is never issued by a promotion, and CG-04 does not change.
- Order: a token is newer than another if its `lineage_epoch` is higher, or the epoch is equal and `run_seq` is higher. The manifest records both (extending failover 11.1 point 2 and section 6 point 7).

Rejected alternative **E-2**, to raise the lineage epoch at every fence: it mixes run recovery with promotion. CG-04 would then need an attestation for every crashed run and would refuse some runs in practice. Confidence in rejecting E-2: Medium.

### 8.2 What a receiver does (fenceable repository)

The rules of failover section 6 apply to the token without change.

1. The receiver (the repository host or the Gateway) keeps the highest token seen for the lineage, durably, so a restart does not forget it.
2. A write with a token lower than the highest seen is rejected with "stale-epoch rejection". The result carries the highest token seen. The rejection is audited with the sender, the lineage and both tokens. It is never queued for replay by the receiver. The sender (if it is still alive) holds it as a quarantined write.
3. A token with a higher `lineage_epoch` is accepted only if the control path validated it through a signed record from the Governance_Kernel (failover 6 point 4). A higher `run_seq` in the same epoch is accepted only through the same signed path. The worker itself cannot raise a token.
4. An equal token from a sender that is not the run's recorded worker is rejected as an identity mismatch (failover 6 point 5).
5. **Fencing a run** is the controller's action of publishing a higher `run_seq` to the receiver and obtaining its acknowledgement. The old worker does not need to be reachable. A probe write with the old token must be refused. The probe result is the fence proof.
6. A new run starts by the same act: its RUNNING commit publishes `run_seq + 1`, which fences every older run on the lineage before the new worker writes.
7. A worker with a lower `lineage_epoch` (after a writer change, failover 11.3) is rejected by the same rule. It is the stale primary of INV-022, and its unfinished point is INVALID under failover 11.3.

### 8.3 Non-fenceable repositories

A cloud object store, a file share or an external disk cannot run the token check (failover 7.1). The proposal does not assume otherwise (UC-006 stays Unverified).

| Case | What is available | Consequence under option O-C1 (recommended) |
|---|---|---|
| Repository behind a Gateway or Storage_Node that runs the token check (failover 7.2, 7.3) | F-ENF | Automatic TE-4 allowed. The residual risk of failover 7.3 applies: a stale or compromised Gateway accepts a stale write. |
| Passive target whose provider can mint self-expiring, writer-scoped credentials under a ceiling set by the administrator, with the run credential issuer of section 8.5 on the Backup node (not the Hub) | F-CRED, from the credential expiry | Automatic TE-4 allowed after expiry plus margins. Needs UC-LV01 and UC-LV03 verified. |
| Passive target, worker is a child of a supervisor on the same host (the common single-Hub case) | F-PROC evidence | TE-2 with `process-exit-observed` or `host-restart-observed`. No fence needed and none claimed. |
| Passive target, worker on another node, partition, no run-scoped credentials | F-DEC only | **No automatic termination.** The run is unresolved, an alert is raised, the next run is held, and the operator path applies. |
| Bucket or disk with credentials held by more than one node | None. Not an allowed configuration (failover 7.2). | The Policy check rejects it. |

What a stale worker can do to a non-fenceable repository, given the credential classes of backup-architecture 4.1: it can **create** objects and **write** a manifest, a catalog snapshot and a Recovery_Point record. It cannot delete, overwrite, truncate, prune or change retention. Therefore a stray write can cost space, can leave a stray manifest and can confuse a diagnosis. It cannot damage the latest VALIDATED point or any earlier object. Counting depends on CG-06 (rule E0), so a stray manifest never makes a point count. This is the reason the decision fence is the primary protection and the write fence is the second.

Mitigations on any repository, still unadopted:

1. Manifests, catalog snapshots and Recovery_Point records are written under a path or name that includes `lineage_epoch`, `run_id` and `run_seq` (the epoch-named object idea of failover 7.1 point 5). A stray write is then attributable to a closed run and cannot overwrite the name of another run.
2. Content-addressed objects shared by several points are idempotent (failover section 4). A stray object write is harmless to correctness.
3. A post-termination stray-write scan (section 9.2) runs for each TE-4 and TE-5 and finds late writes within `W` and later on every recovery scan.
4. A repository that cannot enforce a token and cannot expire run-scoped credentials is shown in the protection view as "run termination by operator only".

### 8.4 Residual risks

| Risk | Where it remains | Limit |
|---|---|---|
| A late packet from a stopped worker is delivered after the fence (the reason "leases only" was rejected in ADR-022) | F-CRED and F-DEC repositories | Window `W` (A-LV04, Low). A late write can only create objects and a stray manifest. It cannot count. |
| The skew bound `E` is wrong in practice | Every lease decision | The decision fence and the token remain correct. A wrong `E` can only cause a premature fence attempt (a live but slow worker is stopped and its run is INVALID, costing a rerun) or an unnecessarily long wait. |
| A stale or compromised Gateway accepts a stale write | F-ENF | Failover 7.3 limits (one Gateway per target, versioning where verified). Counting is unaffected. |
| The Governance_Kernel or the Hub is compromised and records false TE-4 entries | CG-06 | It can only mark a run INVALID. It cannot change V (INV-028), cannot delete anything (credential isolation, INV-027) and each entry is audited. The effect is a denial of backups, not data loss. Confidence: Medium. |

### 8.5 Fencing without the administrator credential (LF-3)

**Requirement restated.** (R1) A worker that has lost its lease or its epoch is prevented from writing, even if it keeps running, paused, partitioned or compromised in its timing but not in its identity. (R2) No fence uses the Backup_Repository administrator credential, and no component on the Hub holds it or can obtain it (backup-architecture 4.1, INV-027, node-trust P4 and NT-02). (R3) The Hub holds no credential that writes to a Backup_Repository (node-trust P4 and test NT-02). (R4) Where a repository cannot enforce a fence, the document states what is guaranteed and what is not, and does not claim prevention.

**Who issues run credentials, and why that is not administrator power.**

| Item | Proposal |
|---|---|
| Issuer | The **run credential issuer**, a Backup_Subsystem component on the Backup node (the node that holds the writer lineage), separate from the worker process. It is the same trust domain as the writer credential today. It is never on the Hub. |
| What it holds | An **issuer grant**: a long-lived credential that allows only the minting of writer-scoped, short-lived credentials. The administrator creates the grant at repository setup, with step-up authentication and an audit entry (the same moment the writer credential is created today, backup-architecture 4.1). The grant is stored in the platform secret store of the Backup node (key-management section 4). |
| Ceiling | The provider-side or host-side policy of the grant is set by the administrator and the issuer cannot change it: permission set equal to the writer class (create, read back what the run wrote, write manifest and Recovery_Point record), no delete, no overwrite, no retention change, no prune, no issue of credentials above writer class, a path prefix limited to the lineage, and a maximum lifetime `T_c_max`. A credential minted under the grant cannot do anything that the writer credential of backup-architecture 4.1 cannot do. |
| Why it gains no administrator power | The grant cannot mint reader-with-delete, cannot mint administrator credentials, cannot change the ceiling and cannot change retention. Rotating or widening the grant is an administrator action with step-up. Compromise of the Backup node gives the attacker what a compromise of the node already gives today (the writer class). It gives no new capability on existing content. |
| Is the grant a fourth credential class? | **Open (decision LD-2, gap G-1).** Reading A: it is part of the writer class (a writer credential with a built-in expiry), so backup-architecture 4.1 and ADR-021 stay at three classes and gain a clarifying sentence. Reading B: it is a separate sub-class "writer issuer" and the class table is amended. The proposal recommends Reading A with a clarifying amendment, because the grant's power is a subset of the writer's. Confidence: Medium. Either reading needs an amendment and Reviewer approval. |
| Lifetime and renewal | A run credential has lifetime `T_c` = `L` (60 s, A-LV11) from the controller's acknowledgement of the renewal that requested it. It is issued with each lease renewal, never beyond `T_c_max`, and never after a terminal entry or a fence for the run. The worker holds at most two valid run credentials. |
| What the worker can do | Use the run credential to write. It cannot extend it, mint one, or change its scope. A worker whose lease lapsed cannot obtain a new credential, because the issuer asks the run controller whether the lease generation is current before it mints (section 8.5.1). |
| Where a provider cannot mint such credentials | The issuer is unavailable, F-CRED is unavailable, and the run falls back to the mechanisms of the matrix in 8.7. The repository is not rejected (decision LD-5). |
| Where the repository host is an Ecosystem component (a Storage_Node or a Gateway with its own accounts) | The host can enforce the token itself (M1) and also issue the credentials. M1 and M2 then coincide and the strongest guarantee applies. |

#### 8.5.1 Issue and expiry protocol

1. At RUNNING, the controller records `RunLeaseGranted` and instructs the issuer to mint credential 1 with expiry `t0 + T_c` (monotonic, issuer clock) and an issuer-side identifier.
2. At each renewal acknowledgement, the controller asks the issuer for the next credential. The issuer refuses if the run has a terminal entry, a fence attempt is open, or the lease generation is not current.
3. The issuer keeps a record per credential (`credential_id`, `run_id`, `run_seq`, issue time, intended expiry, provider-reported expiry if the provider returns one). The latest expiry is copied into the terminal entry as the fence proof (section 5.2, `fence_token`).
4. After a terminal event or when a fence attempt starts, the issuer issues nothing more. Existing credentials expire by themselves. **No revocation call is made.**
5. The fence is established when the latest expiry plus `E` plus the provider skew margin `E_p` (A-LV12) has passed in the controller's monotonic time. The probe is optional evidence.

### 8.6 Mechanisms compared

The fence token (section 8.1) is data. It prevents nothing unless one of the mechanisms below acts on it. Six mechanisms plus the decision fence are compared.

| ID | Mechanism | What it is |
|---|---|---|
| M1 | Receiver-side token check | A Gateway, Storage_Node or repository adapter that holds the highest token durably and rejects a lower one (failover 6, ADR-023 point 2). Fence class F-ENF. |
| M2 | Run credentials that expire by themselves | Section 8.5. Fence class F-CRED. |
| M3 | Monotonic `run_seq` plus lineage epoch | The token and its ordering rule (section 8.1). Used by M1 and by the audit. Alone it is only a label. |
| M4 | Write-once object naming | Every object the run creates that is not content-addressed (manifest, catalog snapshot, Recovery_Point record) is named with `lineage_id`, `lineage_epoch`, `run_seq` and `run_id`. The writer credential cannot overwrite (backup-architecture 4.1). A stale write therefore creates a name that no other run uses. Content-addressed objects are idempotent. |
| M5 | Conditional create at manifest commit | Where the target supports a conditional create ("create only if absent", S3 `If-None-Match`, GCS generation precondition 0, Azure `If-None-Match: *`, [cloud-storage 5.2](../01-research/cloud-storage.md)), the manifest is created conditionally, so that two creators of the same name cannot both succeed. Provider enforcement is Unverified (UC-006, UC-503) and is **never relied on**. |
| M6 | Process-level fence | The supervisor on the worker's host kills the process or observes its exit, or the host boot identifier changes (F-PROC). Local only. |
| M7 | Decision fence only | The CG-06 record closes the run. No repository help (F-DEC). |

#### 8.6.1 Guarantee, limit, failure behavior and evidence

| ID | Guarantees | Cannot guarantee | Failure behavior | Evidence needed |
|---|---|---|---|---|
| M1 | A write whose token is lower than the highest the receiver has seen is refused at the receiver, whether or not the worker is alive or reachable, including a write that was delayed in the network. The refusal is audited. This is the only mechanism that stops a delayed packet. | Anything about a path that bypasses the receiver (a second route to the same bucket, a copy of the credential used directly). A stale or compromised receiver accepts stale writes (failover 7.3). Provider-native enforcement is not claimed (UC-006). | The receiver cannot read its highest token after a restart: it refuses all writes until restored from its durable store (fail closed). The receiver is unreachable: the worker cannot write, the lease lapses, the run ends by TE-2 or by the operator path. The controller cannot publish the higher token: the fence is not established, no TE-4. | Receiver implementation test with stale, equal and higher tokens. Durability across a restart. A probe with the old token refused after the fence. A bypass test: no credential held by the worker reaches the target except through the receiver (UC-LV02). |
| M2 | A write request that starts after the latest run credential expired is refused by the provider or host. No revocation and no administrator credential is involved. The issuer never mints after a terminal entry or a fence start. | A request that was authorized before the expiry and completes after it (a long part upload). A worker that holds a credential minted by a still-valid lease cannot be stopped before expiry, so the guarantee starts at the expiry (at most `T_c` after the last issue). A compromised Backup node can mint for itself (the issuer is on the same node as the worker). Provider clock differences. | The issuer is down: no new credentials, the worker stops when its last credential expires. This fails safe for stale workers and fails closed for the run (the run ends or is held). The provider returns an expiry that differs from the issuer's record: the later value is used and the margin `E_p` grows. A provider minimum lifetime above `L` (UC-LV03): the window is that minimum and A-LV11 and A-LV04 change. | Provider test that a request after expiry is refused (UC-LV01). The provider minimum and maximum lifetime (UC-LV03). The maximum duration of one request and a multipart part. A clock-offset measure between provider and issuer (`E_p`). The ceiling probe: the minted credential cannot delete, overwrite or change retention (the probes of backup-architecture 4.2 run against a run credential). |
| M3 | A total order of writers: a later `run_seq` is newer. A stale token is recognizable in every audit entry, in every manifest and in a repository scan. | Prevention. It is a label. A receiver that does not check it accepts every write. A worker can write any token if it controls the writer credential (a stale worker uses its own old token, which is true and is recognized as old). | If the `run_seq` counter cannot be advanced (audit append fails), no run starts (fail closed, CG-06 section 4). | Counter test: strictly increasing across restart, restore and writer change. The manifest records both values (failover 11.1 point 2, extended). |
| M4 | A stale write cannot replace the name of another run's manifest, snapshot or Recovery_Point record. A stray manifest is attributable to a closed run. The writer credential already cannot overwrite (backup-architecture 4.1) so even a name collision is refused where the class is enforced. | That the stale worker cannot create a **new** object. Space and clutter cost. Loss of an object on a repository that cannot enforce the credential classes (label "not ransomware-resilient"): there a stale or malicious worker could overwrite a content-addressed object with other bytes. That is detected at the next verification (node-trust M17), not prevented. | A name collision is refused by the repository where the class is enforced. Where it is not, the next verification of the object by its checksum fails and the point that references it becomes INVALID. | Naming scheme test. Probe: the writer credential cannot overwrite an existing name (backup-architecture 4.2 condition (a)). A repository scan classifies a stray manifest as P4 (section 9.3). |
| M5 | Where the provider enforces it: exactly one creator of a given manifest name succeeds, and a second creator receives a refusal (HTTP 412 on S3). This stops a second manifest under the same name, including a double commit of one run. | Which creator is entitled. It compares existence, not a token or an epoch (LF-10). It protects only the name that was used. If the provider silently ignores the condition, both writes land. A stale worker that wins the race writes a name that nobody else wanted and gets no authority from winning. | A refusal (412 or equivalent) is treated as a lineage-conflict signal, audited, and sent to the controller. The run does not proceed to COMMITTED on a refusal. If the provider returns an unexpected result, the capability is marked Not supported and the mechanism is disabled for that repository. | A capability probe before first use and on a schedule: two concurrent creates of one name, expect exactly one success and one refusal. A provider-specific record per UC-006 and UC-503. A repository whose probe is missing, failed or old is treated as **Not supported**. |
| M6 | On the host that runs the worker: after the supervisor has killed or observed the exit of the worker, or after a reboot, no earlier process of the worker exists. No network packet from it can be sent after the observation (a packet in flight is a separate case). | Anything about a worker on another host, a paused VM that resumes, or a process that the supervisor cannot see. A packet already sent. | The supervisor cannot kill the process: no F-PROC, the fence path of M1 or M2 applies, or the operator path. | Platform tests (A-LV07). A kill test at every step of the run (LNT-12). |
| M7 | Counting is safe on every repository: no point counts without a COMMITTED entry (rule E0). The next run is held until the old run is closed. | Any prevention of bytes at the repository. A stale worker keeps writing and creates space cost, stray manifests and diagnostic noise. | The audit append fails: nothing is recorded, the run stays unresolved and abandoned. | The audit and CG-06 tests (LNT-05, LNT-06, LNT-14). |

### 8.7 What each repository type gets

| Repository type | Mechanisms that can apply | Guaranteed | **Not** guaranteed |
|---|---|---|---|
| Repository host or Gateway that is an Ecosystem component with its own accounts (Storage_Node, topologies B to F) | M1, M2 (host-minted), M3, M4, M6 | A stale write is refused at the receiver. A delayed packet is refused. Counting is safe. | A bypass path around the receiver (to be shown absent). Failure of the receiver itself (the Gateway residual risk, failover 7.3). |
| Cloud object store with a provider that can mint writer-scoped, expiring credentials under an administrator-set ceiling | M2, M3, M4, M5 (if the probe passes), M7 | A request that starts after the expiry is refused. Counting is safe. A stray write creates only new, run-named objects. | Prevention before the expiry (at most `T_c` after the last issue). A request that started before the expiry. A compromised Backup node that mints for itself. Conditional-write behavior (never relied on). |
| Cloud object store without such credentials, or without verified conditional writes | M3, M4, M7 (and M5 as a tripwire only if its probe passes) | Counting is safe. A stray write creates only new, run-named objects, provided the writer class is enforced. The run is held after a loss of contact until the operator declares (section 10). | Any prevention. The stale worker can create objects and a manifest until its credential is replaced by an administrator action. |
| SMB or NFS share, another node | M3, M4, M7 | Counting is safe. The next run is held. | Any prevention. The share cannot refuse a token. Operator path only. Writer class enforcement is not available on a plain share (label "not ransomware-resilient"), so even the "cannot overwrite" property of M4 is not guaranteed. |
| Local or external disk, worker is a child of a supervisor on the same host | M6, M3, M4, M7 | After the supervisor observes the exit or the boot identifier changes, no earlier process exists. | A worker that the supervisor cannot see. A paused process that resumes after the observation window (it has the same operating-system user rights as a new run). |
| Bucket or disk whose credentials are held by more than one node | None | Nothing. | Not an allowed configuration (failover 7.2). |

**Immutability and delete-protection (LF-9).** A provider feature or a separate host that refuses deletion and overwrite (object lock, retention, versioning, write-once media) is **not a fence**. It prevents the loss of existing content (INV-027, INV-028). It does not stop a stale worker from creating new objects, and under a lock an object that a stale worker created cannot be deleted before its retention ends, not even by the administrator in a compliance-style lock (the provider feature is Unverified, UC-007). Consequences: (1) a stale write costs space for up to the retention period of the object, (2) the lock is therefore best applied by the writer to objects that the run **commits**, which is a design choice that needs UC-007 evidence, and (3) the run-scoped name (M4) lets the user identify and, where deletion is allowed, remove stray objects later by an administrator action. None of this changes the fence classes.

### 8.8 Failure behavior common to all mechanisms

1. A fence that cannot be established is not a fence. The run is unresolved and abandoned, with the alert and the hold of section 10.2.
2. A fence mechanism that cannot be verified is treated as Not supported for automatic TE-4 (the same rule as UC-006 in failover 7).
3. No mechanism changes a Recovery_Point state by itself. Only CG-06 does, and only on a RunTerminated entry.
4. The administrator-credential path is never a fallback inside the Hub or the run controller. The operator may revoke or rotate a credential as a separate, audited administrator action outside the Hub. The proposal does not depend on it.

### 8.9 Manifest commit as an atomic compare-and-swap, where the target supports it

This section answers whether the manifest commit can be a compare-and-swap, in light of UC-006 to UC-008 and LF-10.

| Variant | Description | Assessment |
|---|---|---|
| CAS-1 Per-run manifest name, conditional create | The manifest is created under a run-scoped name with "create if absent". | Safe and cheap. Stops a double commit and a name overwrite. Gives no entitlement. Allowed where the capability probe passes. Otherwise the plain create is used and the name is still unique (M4). |
| CAS-2 Chain slot | The manifest name includes the digest of the previous point's manifest (V), so that two runs that both start from V compete for the same name and exactly one creates it. | Detects two writers on one lineage (a tripwire for the lineage-conflict rule of backup-architecture 11). **Not an authority**: if the stale worker wins the race, its manifest is valid in form but not in entitlement, and CG-06 refuses to count it. The successor sees a refusal and must be told by the controller what to do. The proposal does not recommend CAS-2 as a commit rule. It may be used as an alarm. |
| CAS-3 Mutable head pointer updated by compare-and-swap | A single object "latest point" is replaced only if its version equals the version the run read. | **Rejected.** It makes the repository the record of what counts, against rule E0 and CG-06. A stale write that wins before the fence moves the pointer to a point that will never count. It also needs overwrite permission, which the writer class does not have (backup-architecture 4.1). |

**Rule proposed:** the authority for "this manifest counts" is the CG-06 COMMITTED entry that names the manifest digest, the lineage epoch and `run_seq`. A conditional write is allowed only as CAS-1 (and CAS-2 as an alarm) where the capability probe has passed in the last probe age (A-LV13). A refusal never moves a state, and a missing refusal proves nothing.

**Gap, restore without the audit log (G-5 in section 13.1).** After a complete loss of the Hub (runbook 08), the repository alone cannot tell a counted manifest from a stray one: both name the same predecessor and both carry a token. The restore path would use the audit log backup (the Governance_Kernel state is itself protected, backup-architecture 8). Where it is lost, the manifests of one lineage are listed by `lineage_epoch`, `run_seq` and predecessor digest. A fork (two manifests with the same predecessor) is shown to the user for a decision and never resolved automatically. Evidence needed: a restore test with a deliberately planted stray manifest (LNT-22).

### 8.10 Evidence summary for LF-3

| Claim to be accepted | Evidence required | Status |
|---|---|---|
| A stale worker is refused at a Gateway or adapter | Receiver test, durability test, bypass test | Not available. Design only (UC-LV02) |
| A run credential cannot do more than the writer class | Ceiling probe against a minted credential | Not available (UC-LV01) |
| A provider refuses a request after the credential expired, within the stated margin | Provider tests, measured provider clock offset, minimum lifetime | Not available (UC-LV01, UC-LV03) |
| The issuer cannot gain administrator power | Review of the grant policy, credential inventory (backup-architecture 4.2 condition (b)) shows no administrator credential on any live system, and the Backup node secret store holds only the grant | Not available |
| Conditional create works on a given provider | Concurrent-create probe on that provider | Unverified (UC-006, UC-503, UC-LV04) |
| Immutability and the run-scoped naming together limit a stray write to cost | Lock test with a stray object (UC-007, UC-LV05) | Not available |
| Counting is safe on a repository with no fence | CG-06 and negative tests LNT-05, LNT-06 | Design only. No test run |

## 9. Crash recovery

### 9.1 When the recovery scan runs

1. At start of the backup-engine, the Hub or the node that holds the lineage, **before any run takes the writer slot**.
2. At every run start request (fence-then-start, section 9.3).
3. Periodically while any run is unresolved, at the interval of A-LV03.
4. After the repository becomes reachable again.
5. After a restore or a writer change (failover 11.3, 11.4).

The scan is **read-only on the repository**. It uses the reader credential. Its only writes are audit entries through CG-06. It never prunes, compacts, deletes or relabels repository content, and it never releases a pin.

### 9.2 What the scan does

| Step | Action |
|---|---|
| 1 | List the run records that have no RunTerminated entry and a state other than COMMITTED, VALIDATED and INVALID. For each, establish termination: collect F-PROC evidence if the worker host answers or its boot identifier changed, else attempt the fence of section 7. |
| 2 | For each run with an established termination, write the RunTerminated entry and let CG-06 move the point to INVALID (or complete the roll-forward chosen by decision LD-3 for class P3). |
| 3 | For each unresolved run, write or refresh `RunTerminationNotEstablished`, keep the point abandoned and keep the alert open. |
| 4 | Read the run-scoped paths of closed runs within the stray-write horizon and for every unresolved run. Compare the objects, manifests and snapshots found with the run record. Classify what is found (table below). Write `RunStrayWriteFound` for post-termination writes. |
| 5 | Check V: the latest VALIDATED point's manifest checksum and its pin are unchanged (LC-7, INV-028). If V is missing or changed, that is not a run-liveness matter. It raises its own high alert under the backup architecture. |

### 9.3 Classification of an orphaned partial point

| Class | What the scan finds | Name shown | Counts toward anything | After termination is established |
|---|---|---|---|---|
| P0 | State RUNNING. Some objects written. No complete object set. No manifest. | abandoned, partial | No | INVALID, cause as recorded. |
| P1 | State TRANSFERRED. Objects and snapshot written. No manifest. | abandoned, written not verified | No | INVALID. A rerun reuses its objects by content identity (backup-architecture 5.1 step 5). |
| P2 | State VERIFIED in the run record, manifest absent. | abandoned, verified not committed | No | INVALID (decision LD-3 sets the transition). |
| P3 | A manifest exists in the repository for the run, but no COMMITTED entry exists (the worker died after step 9 and before or during the audit write, or it was fenced and wrote anyway). | orphan manifest | No (rule E0: no state without evidence) | Default: INVALID with cause `orphan-manifest`, and no roll-forward. Option for decision LD-3: re-run the checks of step 8 under a **new** run controller commit and record COMMITTED only if the run was never fenced and the lease generation matched at the manifest time. |
| P4 | Objects or a manifest for a run that already has a RunTerminated entry, written after the entry (by a stale worker). | stray write | No | Reported by `RunStrayWriteFound`. Stray manifests are never counted and are eligible for the diagnostic retention under A-B04. |
| P5 | Repository content under the lineage that matches no run record, or names an unknown `run_id` or a lineage epoch that is not recorded. | unregistered content | No | An alert for a possible lineage violation (failover 11.1). Not removed by the scan. Reviewed by the user. |

Classes P2 and P3 are the VERIFIED-state cases analyzed in section 9.6.

Until a RunTerminated entry exists for the run, every class is **abandoned** and is never counted, pinned or used as a recovery source (CG-05 already refuses RUNNING, TRANSFERRED, VERIFIED and INVALID sources, and backup-architecture 9 refuses anything but COMMITTED for an emergency restore).

### 9.4 Protection of the previous VALIDATED point (INV-028, INV-027)

| Mechanism | How it protects V |
|---|---|
| Write protocol | A run writes only **new** objects and a new manifest under its own run-scoped name. It never edits an existing point (the enforcement point of INV-028). |
| Credential classes | The writer credential cannot delete, overwrite, truncate or change retention (backup-architecture 4.1). A stale worker holds only that credential. The scan holds only the reader credential. |
| CG-06 condition 2 | V is never replaced or pruned because another point became INVALID. The RunTerminated entry records `previous_validated_check` and condition LC-7 rejects the commit if V changed. |
| Pruning | Prune and compaction run only under the administrator action, one at a time, and never as part of a run or a scan (backup-architecture 4.1 rule 5). An abandoned point is not a pin and not a retention claim. Its objects are removed only when no retained point references them (backup-architecture 7.3). |
| Reporting | The protection view names V as the validated recovery source while any run is unresolved. No asset is reported backed up because of an unresolved run (INV-002). |

### 9.5 What the next run does (fence-then-start)

| Situation at the next run request | Behavior |
|---|---|
| No open run on the lineage | The run starts normally. `run_seq` is increased and published to the receiver (section 8.2 point 6). |
| An open run with a valid lease | The request is rejected or queued: writer lineage conflict (backup-architecture 11). |
| An open run with an expired lease | The scan runs first. If termination is established, the old run is closed and the new run starts with a higher `run_seq`. |
| An open run and termination not established | The new run **does not start**. It is queued. The alert states that backups are held, with the age of the latest COMMITTED and VALIDATED points (the protection gap, as for an unreachable repository in backup-architecture 11). The user is offered the operator path of section 10. |
| A new run on a different lineage in a different repository | Not blocked, because it has its own lineage. The protection claim of the held repository is unchanged. |

Cost of holding a run (LF-6): the protection gap grows by the time that termination takes. Under F-PROC or F-ENF this is the `L + E` wait of 65 s plus the fence time. Under "not established" it is unbounded until the operator acts. This is the price of keeping one writer lineage, and it is the cost that O-B and O-D accept in different forms (section 11).

### 9.6 A run that ends while its point is VERIFIED (LF-5)

**Nothing in this subsection is adopted. Any new transition, or any change to who may request VERIFIED to COMMITTED, needs an amendment and Reviewer approval. AM-16 is reserved for the RD-05 transitions and is not created here.**

#### 9.6.1 The window

The point is VERIFIED from the end of step 8 (every manifest object re-read and checked, Consistent_Cut confirmed, state and evidence written together under rule E0) until the manifest is durable and the COMMITTED entry is recorded (step 9). Within it there are three situations.

| Case | State of the repository | State of the record |
|---|---|---|
| V-a | No manifest written. | VERIFIED. |
| V-b | A manifest write started and failed, or is partial. | VERIFIED. A worker that is still alive reports `manifest-write-failed`. That is the existing transition VERIFIED to INVALID (CG-06, domain-lifecycle 5.5). |
| V-c | A complete manifest is durable. The audit write failed or never ran (class P3 of section 9.3). | VERIFIED. |

The terminal events that can reach the run in this window are TE-2 (crash, process exit, host restart), TE-3 (cancel acknowledged or fenced), TE-4 (fenced after lease expiry) and TE-5 (operator declaration). TE-1 is the success path and needs no change.

#### 9.6.2 Is VERIFIED to INVALID on a terminal event needed?

Current rules: VERIFIED goes to COMMITTED or to INVALID, and the only INVALID guard is "manifest write fails" ([domain-lifecycle 5.5](../02-architecture/domain-lifecycle.md#55-recovery_point), CG-06). The deadline proposal added INVALID transitions from RUNNING and TRANSFERRED only. Section 5.5 of domain-lifecycle describes abandoned points for RUNNING and TRANSFERRED and says nothing about VERIFIED.

| Question | Analysis |
|---|---|
| Does "manifest write fails" already cover a crash? | **No.** It is evidence that a write was attempted and failed. A crashed, fenced or cancelled run produces no such evidence, and in case V-c the manifest may exist. Reading "the manifest could not be written" as "the run is dead" would claim a fact that nobody established. The proposal does not stretch the guard. |
| What happens without a new transition? | The RunTerminated entry closes the run (decision fence), every later transition for it is refused (LC-2), and the point stays VERIFIED with a closed run. It is never counted (rule E0, CG-05 refuses it as a source). But it never reaches a terminal state: the lifecycle defines INVALID and VALIDATED as the terminal states, so a closed VERIFIED point is a permanent member of a non-terminal state with no retirement path. Pins and retention treat it as abandoned. Reports must keep naming it. |
| What does a new transition cost? | One guard alternative on an existing arrow (VERIFIED to INVALID), with the same guard as the two other RD-05 arrows: a RunTerminated entry of TE-2, TE-3, TE-4 or TE-5 exists. No new state. INVALID is irreversible, so a point whose complete manifest was durable (V-c) can never be counted later. The cost is a rerun that reuses the objects by content identity (backup-architecture 5.1 step 5). It never touches V (LC-7, INV-028). |
| Does it create a protection claim? | No. VERIFIED does not count either (INV-002, rule E0). INVALID is the same for reporting. |
| Effect of not deciding | The two RD-05 arrows would resolve the earlier states and leave VERIFIED as the only state a crashed run can be stuck in. That is the gap the Reviewer named. |
| Conclusion | **Needed for a clean lifecycle, not needed for safety.** Safety rests on rule E0 and the decision fence. The transition is a consistency and housekeeping matter, and it is a new transition that only the Reviewer can approve. |

#### 9.6.3 Whether a successor run may resume a VERIFIED point

Resume means: after the predecessor is ended, a later run writes the manifest of the predecessor's VERIFIED point and the point reaches COMMITTED, instead of the point becoming INVALID and a new point being built.

**Conditions that any resume would need (all, not some).**

| # | Condition | Reason |
|---|---|---|
| RC-1 | The same Consistent_Cut: the same catalog revision R, the same snapshot digest and the same manifest digest as recorded in the VERIFIED entry. | A different cut is a different point. Today the VERIFIED entry is not required to record the cut digest (gap G-4). |
| RC-2 | The same writer lineage and the same `lineage_epoch`. | A writer change marks the old writer's unfinished point INVALID (failover 11.3). A resume across it would write under a lineage that no longer admits that writer. |
| RC-3 | The predecessor is **ended** (a RunTerminated entry exists) and **fenced with a write fence** (F-ENF, F-CRED or F-PROC), not by F-DEC alone. | With F-DEC only, the predecessor can still write a different or second manifest (stray, class P4) after the successor commits. |
| RC-4 | The successor repeats step 8: it re-reads every manifest object and checks every checksum under the reader credential. | The earlier verification belongs to an earlier time. The repository may have changed. A COMMITTED entry needs fresh evidence (rule E0), not a quoted one. |
| RC-5 | The successor writes the manifest under **its own** run-scoped name (M4). A durable predecessor manifest (V-c) is either ignored (stray) or adopted only after its digest equals the expected digest and the receiver's audit shows it was accepted before the fence (F-ENF only). | A passive repository gives no trustworthy time for the predecessor's write. |
| RC-6 | The COMMITTED entry names both run identifiers and the evidence of both. | Provenance (rule E0, audit). |
| RC-7 | A new command or a new actor on the VERIFIED to COMMITTED arrow: today the run that verified requests it. | CG-06 condition on the requester. |
| RC-8 | The resume happens inside a bounded age of the VERIFIED entry (a parameter, not set here). | Limits staleness (A-LV14). |

**Risks of resuming.**

| Risk | Detail |
|---|---|
| Conflict with an existing rule | [domain-lifecycle 5.4](../02-architecture/domain-lifecycle.md#54-backup-run) states that a repeated run creates a new run identifier and a new Recovery_Point and **never reuses the earlier record**. A resume reuses it. This is a change of an existing statement, not only a new arrow (gap G-3). |
| Double commit and stray manifest | A fenced predecessor that can still write (a passive repository) can produce a second manifest for the same cut. Two manifests, one entitled, is the hardest case to explain to a user and to a restore from the repository alone (section 8.9, G-5). |
| Stale evidence | The verification was done by a worker that is gone. The point's objects could have been damaged or removed since (retention, ransomware, a failing disk). RC-4 removes this risk and also removes most of the saving, because re-verifying reads every object again. |
| Source drift | Not a risk for the cut itself, because the cut is fixed at catalog revision R. It is a risk for the claim "backed up as of R": a resumed commit at a later time still says R. The age bound limits it. |
| Authority confusion | A successor that holds a **new** token commits a point whose objects were written under an **older** token. The manifest then carries two tokens. Any later audit must explain it. |
| Cost of an error | A wrong resume produces a COMMITTED point that rests on evidence from another run. That is a protection claim made on weaker evidence, and the claim is the one thing that INV-002 and rule E0 protect. A wrong INVALID costs a rerun. |
| Test cost | Needs the fault set for the successor, the cut-identity check, the stray-manifest race and the two-run provenance record. |

#### 9.6.4 Options

| Option | Definition | New transition or rule | What it gives | What it costs |
|---|---|---|---|---|
| **L-1** | No change. A VERIFIED point whose run ended stays VERIFIED, closed by the RunTerminated entry, and is treated as abandoned. | None. | Nothing new to approve. Safety holds. | Permanent non-terminal state. No retirement path. Reports and cleanup need a special rule. Does not meet LF-5. |
| **L-2** | VERIFIED to INVALID when a RunTerminated entry of TE-2, TE-3, TE-4 or TE-5 exists for the run (the same guard as the other RD-05 arrows). No resume. The next run builds a new point and reuses the written objects. | One guard alternative on an existing arrow. Needs an amendment (AM-16 reserved, not created) and Reviewer approval. | A terminal state for every ended run. Same guard for all three arrows. Smallest change. The V-c manifest is classed P3 and is never counted. | A complete manifest in V-c is discarded and the point is rebuilt. |
| **L-3** | L-2, plus a successor run may resume a VERIFIED point under RC-1 to RC-8. | The arrow VERIFIED to COMMITTED gains a second requester. A rule change in domain-lifecycle 5.4 ("never reuses the earlier record"). A new command. Needs an amendment and Reviewer approval, larger than L-2. | Saves the transfer and part of the verification. | Most of the saving is lost to RC-4. Highest risk and highest test cost. Not supported by any evidence in the repository. |
| **L-4** | L-2, plus adoption of a **durable** predecessor manifest (case V-c) by the run controller, with no successor writing. The entry says COMMITTED only if the receiver's audit shows the manifest was accepted before the fence and its digest equals the digest in the VERIFIED entry. | As L-3. Applies only with F-ENF evidence. | Avoids the loss in V-c on a fenceable repository. | Needs the receiver audit as evidence, which does not exist. A single-case optimization. |

**Recommendation (not adopted): L-2, with a statement that resume (L-3, L-4) is not part of the first release.** Confidence: **Medium**. Reasons: (1) it closes the gap that the Reviewer named with the smallest change and the same guard as the other arrows, (2) INVALID costs a rerun and a lost window and no protection, because VERIFIED never counted, (3) resume conflicts with domain-lifecycle 5.4 and adds a protection claim built on another run's evidence, (4) the repository evidence needed to resume safely (a cut digest in the VERIFIED entry, a receiver audit of accepted writes, a fenced predecessor with a write fence) does not exist yet. L-4 may be reconsidered after F-ENF receivers exist and a rerun on a large cut is shown to be costly (A-LV14, LO-8).

**What L-2 requires in the evidence.** The RunTerminated entry records `last_state` = VERIFIED, `manifest_present` (yes, no, unknown) with a reference, and `cut_digest`. LC-1 to LC-8 apply unchanged. LC-7 shows V unchanged.

**Cancel and fence races in this window.** An owner's cancel request is not a terminal event (LF-7). A worker that already holds a valid lease may complete step 9 after a cancel request, and the commit-time check (LC-2, LC-5) decides: if COMMITTED was recorded first, the cancel is moot and a later TE-3 is refused (LNT-06). If the stop is acknowledged first, the entry is TE-3 and the point becomes INVALID (under L-2). Exactly one terminal entry exists in either order.

## 10. When termination cannot be established

### 10.1 Condition

Termination cannot be established when no RunTerminated entry can be written with its proof: the lease has expired, no F-PROC evidence is available, no fence of an allowed class can be established within `F_try`, and no declaration exists.

### 10.2 Required behavior (the "cannot establish" path)

1. The point **stays abandoned**: its state does not change, and it is never counted, pinned or reported as a backup. It is not made INVALID.
2. An **alert** is raised at the first failed fence attempt and escalated by age (A-LV05). It names the run, the repository, the fence classes tried and why they failed. It is not cleared until termination is recorded or the user records a decision.
3. The protection view shows "backup run status unknown" for that repository and the age of the latest COMMITTED and VALIDATED points. V stays the validated recovery source.
4. The next run on the same lineage is held (section 9.5).
5. The abandoned point's objects are not pruned and the retention clock for diagnosis (A-B04) does not start until the RunTerminated entry exists.
6. The scan keeps retrying the fence at the interval of A-LV03. A recorded failure of the audit log keeps everything unchanged.

### 10.3 The operator declaration command

An authorized user may declare that a run has ended. The command is `DeclareRunTerminatedCommand`, handled by the Governance_Kernel and executed through CG-06 as TE-5. It follows the pattern of the manual promotion command (failover 5.3, CG-04 condition 2).

**Preconditions checked:**

1. The requester is an authorized user with the administrator role and has passed the step-up authentication that Policy defines for it (A-LV06). It is not the Hub, a Device, a sync or replication component or the worker.
2. The run exists, has no RunTerminated entry, and its point is RUNNING, TRANSFERRED or (with LD-3) VERIFIED.
3. **Reachability check.** The Governance_Kernel tries to reach the worker and its host. If the worker answers and has not stopped, the command is **refused** even with an attestation, and the user is offered a governed stop (TE-3 or TE-2) instead. This is the rule of CG-04 condition 2.
4. An attestation with a method (`powered-off`, `network-isolated`, `credential-revoked`, `process-killed`, `storage-fenced`) and the evidence items. An attestation of `network-isolated` is accepted only after `L + E` of monotonic time since the last acknowledged renewal. `powered-off` needs no wait. This follows failover 8.4.
5. The audit append succeeds.

**What the command may do:**

| # | Effect |
|---|---|
| 1 | Record a TE-5 entry with the attestation, the attesting user, the evidence references, `fence_class` as `F-DEC` (or the real class if a fence was established as well) and the declared cause. |
| 2 | Let CG-06 move the run's point from RUNNING, TRANSFERRED or VERIFIED to INVALID, through the same guarded transition as the other terminal events. |
| 3 | Close the decision fence: every later transition request and every later worker report for this run is rejected. |
| 4 | Publish a higher `run_seq` to a receiver that can enforce it, so a later next run is fenced from the stale worker. |
| 5 | Release the hold on the next run (section 9.5). |
| 6 | Start the stray-write scan for the run, and keep the alert open for P4 findings until reviewed. |
| 7 | Clear the "termination not established" alert and raise the ordinary "run failed" alert. |

**What the command may not do:**

| # | Prohibition |
|---|---|
| 1 | It cannot move any point to VERIFIED, COMMITTED or VALIDATED, and cannot mark any asset as backed up. A declaration never produces a protection claim. |
| 2 | It cannot invalidate a COMMITTED or VALIDATED point. Invalidating a point that has evidence beyond the run stays excluded (deadline proposal 9.3). |
| 3 | It cannot declare a run ended while its worker is reachable and has not stopped (precondition 3), or while the run holds a valid lease and has made progress inside `L + E` (a live run is never invalidated). |
| 4 | It cannot delete, overwrite or prune repository content, change retention, release or alter the pin on V, rotate credentials, or use the administrator credential on the Hub. Revoking a credential at the repository is a separate, separately audited administrator action. |
| 5 | It cannot reuse or reset the `run_id`, edit or remove an earlier audit entry, or record a second terminal entry for the run. |
| 6 | It cannot be issued twice with different outcomes. A repeat returns the original outcome. |
| 7 | It cannot claim a fence it did not establish. `fence_class` is `F-DEC` and the entry says that the attestation is "a statement, not proof" (failover 5.3). |
| 8 | It does not change the Verification_Deadline, the retention or the tier of anything. |
| 9 | It cannot override a refusal caused by a failed audit append. |

If the attested worker later reappears, it is treated as a stale worker: its writes are rejected where the receiver can reject them, its late stray writes are classified P4, and nothing it writes counts (INV-022 by analogy for rejoin).

## 11. Options

| Option | Definition of "ended" | Fence use |
|---|---|---|
| **O-A** Terminal event only | A RunTerminated entry exists and was caused only by an explicit report: worker report, controller-observed exit, completion or owner cancel with acknowledgement. No lease, no fence. | None. |
| **O-B** Lease only | The lease expired. No event, no fence. | None. |
| **O-C** Terminal event plus lease and epoch fencing | A RunTerminated entry exists (TE-1 to TE-4). TE-4 needs expiry of the lease **and** an established fence. Variants: **O-C1** automatic TE-4 only for F-ENF and F-CRED, otherwise the operator path. **O-C2** also allows automatic TE-4 for F-DEC after the window `W` and the extra rules of 11.2. | Yes (section 8). |
| **O-D** Operator-declared | Only a user declaration (TE-5) ends a run. | Optional attestation. |

### 11.1 Comparison

Ratings are qualitative. They come from the structure of each option and not from measurement. Confidence in the comparison: Medium.

| Criterion | O-A terminal event only | O-B lease only | O-C1 event + lease + fence | O-C2 | O-D operator only |
|---|---|---|---|---|---|
| Meets the Reviewer's hard rule (no end from a missing heartbeat alone) | Yes | **No.** The lease expiry is the whole evidence. | Yes | Yes, with a weaker fence | Yes |
| Correctness of the guard (a point is INVALID only if its run cannot produce a later state) | High for runs that report. Nothing for runs that cannot. | Low. A paused or partitioned worker is declared ended and may still commit or write. | High. The decision fence is complete. The write fence is complete on F-ENF and F-CRED. | High for the decision fence. Write fence relies on cooperation and `W`. | Depends on the user's attestation. It is a statement and not proof. |
| False-positive termination (declared ended, still able to commit or write) | Very low. Caused only by a wrong report. | **High** under pause, skew above `E`, partition and a lost renewal. The late commit or late stray write then happens. | Very low under F-ENF and F-CRED. A live-but-slow worker can be fenced (a rerun is lost, nothing else). No late write is accepted. | Low. A late write can land within `W` on a passive target and cannot count. | Depends on the user. Reduced by the reachability check and the isolation wait. |
| False-negative termination (ended, not recognized) | **High.** A crash, a power loss and a partition give no event, so the point is abandoned until someone acts. | Very low. | Low. Bounded by `L + E` plus the fence time. High only when no allowed fence exists (then the operator path). | Lower than C1, since F-DEC also ends runs automatically. | Highest wait. Depends on a person. |
| Behavior under a partition (controller and worker cannot talk) | The run stays unresolved. No automation. | Ends the run at `L + E` regardless of the worker's state. The worker may still write. | Ends only if the fence works from the controller side (F-ENF, F-CRED). Otherwise unresolved with an alert. | Ends after `W`, with the weaker fence. | Operator waits `L + E` (isolation) then declares. |
| Behavior on non-fenceable repositories | Unaffected by fencing. No stale-worker control at all. | Unsafe. No receiver rejects the stale worker. | Automatic only through supervisor evidence, run-scoped credentials or a Gateway. Otherwise operator path. | Automatic with a recorded weaker class. | Works everywhere. |
| One writer lineage rule (failover 11) | Two writers possible after a crash that nobody records. A next run may be held forever. | A next run may start while the old worker still writes. Violates "one writer at a time" without enforcement. | Next run starts only after a fence or an event. Holds the rule on enforced repositories and holds it by the operator elsewhere. | The next run starts after `W`. The rule is held by assumption on passive targets. | Held by the operator. |
| Alignment with credential isolation (backup-architecture 4.1, INV-027) | Neutral | Neutral | Needs a fence without the administrator credential on the Hub (LF-3): Gateway token or self-expiring run credentials. | Same | Operator uses the step-up path. |
| Cost | Lowest. Needs only reporting. | Low. A lease table and renewal traffic. | Highest of the automatic options: lease table, token issue and publish, receiver-side durable highest token, probe, run-scoped credential support, recovery scan, stray-write scan, about 5 audit entries per run, more tests. | As C1 plus the window and extra scanning. | Lowest build cost, highest human cost. |
| Effect on RPO after a crash | Unbounded (until noticed and resolved) | About `L + E` | About `L + E` plus fence time. Unbounded only when no fence exists. | About `L + E + W` | Hours or days, by user availability |

### 11.2 Extra rules of O-C2

If the Reviewer chooses O-C2, these rules are required:

1. The automatic TE-4 on F-DEC waits `L + E + W` of controller monotonic time.
2. The next run writes its manifest, snapshot and Recovery_Point record under a path that includes the new `run_seq` (mitigation 1 of section 8.3), so a stray write cannot collide with it.
3. The entry is labelled `fence_class = F-DEC` and the protection view states "terminated without a write fence".
4. The run is not terminated this way if the worker's host is reachable and has not stopped (as precondition 3 of the operator command).

## 12. Recommendation (not adopted)

**Recommend O-C1: an authoritative terminal event combined with lease and epoch fencing, with automatic TE-4 only for F-ENF and F-CRED, supervisor evidence (F-PROC) as TE-2, and O-D retained as the fallback through the "cannot establish" path.**

Confidence: **Medium** for the structure, **Low** for the parameter values and for the claim that passive repositories can support F-CRED.

Reasons:

1. It is the only option that meets the hard rule and also ends runs that cannot report (O-A cannot, O-B does not meet the rule, O-D alone is slow).
2. It makes "ended" depend on a record and a fence, so a run that is paused, partitioned or skewed cannot later commit. The decision fence achieves this on every repository. The write fence is added where the repository supports it.
3. It keeps the risk on the cheap side. A wrong termination costs a rerun (INVALID costs time and no protection, because no point before COMMITTED counted, INV-002). A missed termination costs a held backup and an alert, not data.
4. It does not require the administrator credential on the Hub (LF-3) and does not weaken credential isolation (INV-027).
5. It matches the architecture already accepted: leases with `L`, `E` and monotonic clocks (ADR-022), epoch rejection (failover 6), the Gateway as the fence for passive targets (failover 7), the rule that a reachable authority is refused (CG-04), and the manual path with attestation.

**Fencing mechanisms (LF-3), recommended combination, not adopted.** Use all of M3, M4 and M7 on every repository (they cost little and keep counting safe). Add M1 where an Ecosystem component fronts the repository. Add M2 where the provider can mint writer-scoped expiring credentials under an administrator-set ceiling, with the issuer on the Backup node. Add M6 for a local worker. Use M5 only as CAS-1 or as an alarm, and only after its probe passes. Never use credential revocation by the Hub or the run controller. Preference when several apply: M1, then M2, then M6, then the operator path. Confidence: Medium for the combination, Low for M2 on any named provider (UC-LV01, UC-LV03).

**The VERIFIED state (LF-5), recommended, not adopted.** Option L-2 of section 9.6.4 (VERIFIED to INVALID on a RunTerminated entry, no resume). Confidence: Medium. It needs an amendment and Reviewer approval.

What this recommendation costs: a per-lineage `run_seq`, a receiver-side durable token check on the Gateway, a lease table, a recovery scan, five audit entry types, and the decision to hold the next run when no fence is possible. It leaves a household with a **passive repository on another node** with an operator step after some failures. That is the honest result of non-fenceability, and the alternative (O-C2) accepts a weaker guarantee silently.

Which option fits which deployment (all unadopted):

| Deployment | Likely path under O-C1 |
|---|---|
| Single Hub, repository on a local disk or external disk, worker is a child process of the supervisor | F-PROC evidence gives TE-2 for every crash. No repository fence needed. |
| Repository behind a Gateway or Storage_Node (topologies B to F) | F-ENF. Automatic TE-4. |
| Cloud off-site copy, provider supports minting expiring writer-scoped credentials | F-CRED through the issuer on the Backup node. Automatic TE-4 after expiry and margins. Unverified (UC-LV01). |
| Cloud off-site copy, run-scoped credentials not available | The run for that copy is held after a loss of contact until the operator declares. This copy is a secondary Replica or off-site copy and not the sole authoritative destination (failover 7.2), so the local repository's protection is not delayed. |
| Remote worker, passive share, partition | Operator path (section 10). |

## 13. Consistency with the existing architecture

| Item | Result | Note |
|---|---|---|
| Failover lease `L` = 60 s, renewal 20 s, `E` = 5 s, `L` above `4E` | **Consistent.** Reused. | A-LV01 inherits A-F03 and A-F04 and their Medium confidence. The run lease is a sub-grant. Failover is not changed. |
| Monotonic clocks, no wall-clock comparison across nodes | **Consistent.** | Lease durations and `monotonic_since_last_ack` use monotonic time. The audit timestamp is the order of record only. |
| Failover 6 (epoch, stale-epoch rejection, audit, no replay) | **Consistent**, with an addition. | The token adds `run_seq` to the epoch (LF-2). Rejection, durability and audit rules are the same. |
| Failover 7 (non-fenceable targets) | **Consistent.** | No cloud target is treated as fenceable. F-ENF needs a Gateway. UC-006 stays Unverified. |
| Failover 8.4, 11.3, CG-04 (attestation, reachable authority refused) | **Consistent.** | The operator command copies the reachability check and the isolation wait. The lineage epoch is unchanged. |
| One writer lineage per Backup_Repository (failover 11) | **Consistent and strengthened.** | The next run does not start until the previous one is ended (section 9.5). |
| Backup-architecture 4.1 and 4.2, INV-027 (credential isolation) | **Consistent only if** fencing uses a Gateway token or self-expiring run credentials. | Fencing by credential revocation from the Hub conflicts with the rule that the administrator credential is never on the Hub (LF-3). |
| Backup-architecture 5.1 (steps 7 to 9) | **Consistent.** | The commit-time lease check is added around step 9. No step is changed. The orphan manifest (P3) arises from step 9 followed by a failed audit write. |
| Backup-architecture 8 (rule E0, rule 7) | **Consistent.** | The terminal entry is evidence written with the state. Abandoned stays the interim treatment. |
| Backup-architecture 11 (writer lineage conflict, unreachable repository) | **Consistent.** | The held next run is the same behavior as a queued second run. |
| Governance-kernel CG-04 | **Not changed.** | `run_seq` is not an Authority_Epoch. A promotion is not needed to recover a crashed run. |
| Governance-kernel CG-06 | **Needs the changes of section 14.** | The deadline proposal already proposes condition 5 (only the run controller requests the INVALID transitions). |
| Audit log (append-only, hash chain, fail closed) | **Consistent.** | Renewals are not logged. A failed append records nothing. |
| INV-022, INV-021 | **Consistent.** | The stale worker is the stale primary. It is rejected, and its writes are quarantined or classified. |
| INV-027 | **Consistent.** | No new deletion capability. The scan holds a reader credential only. |
| INV-028 | **Consistent.** | Sections 9.4 and 14. LC-7 checks V on every terminal entry. |
| INV-002 | **Consistent.** | No point counts before COMMITTED. A terminal event never creates a claim. |
| Devices hold no leases (failover 12) | **Consistent.** | |
| ADR-022 "leases only, no epoch" rejected | **Consistent.** | O-B is the rejected pattern applied to runs. |
| ADR-022 and ER-18 (automatic action needs split-brain prevention) | **Consistent in spirit.** | Automatic termination is limited to cases with a fence. Others need a person. |
| Deadline proposal, section 3.2 rule 4 (clock-skew alert defers deadline-based transitions) | **Compatible.** | Lease decisions use monotonic time and are not deferred by a wall-clock alert. A node whose drift exceeds `E` stops itself (failover 8.2). The deadline-based transition stays deferred as proposed. |

### 13.1 Detailed review: agreement, conflict and gap

Each line states the existing document and section, what it says as read for this review, and the result. Result codes: **A** agreement, **C** conflict (the proposal or the existing text must change, or a reading must be chosen), **G** gap (the existing documents are silent). Identifiers C-n and G-n are provisional and feed section 17.

#### 13.1.1 Agreement

| # | Document and section | Point | Result |
|---|---|---|---|
| A-1 | [failover 8](../06-storage/failover.md#8-leases-clock-skew-and-expiry-requirement-1112) (8.2 to 8.5) | `L` = 60 s, renewal 20 s, `E` = 5 s, monotonic durations, holder stops at `L − E`, challenger waits `L + E`, leases and epochs both required. | A. Reused for the run lease unchanged. |
| A-2 | failover 6 | Highest epoch kept durably, stale write rejected, audited, never replayed, sender quarantines. | A. The token check of M1 is this rule with `run_seq` added. |
| A-3 | failover 7 (7.1 to 7.3) | Cloud, share and external disk are non-fenceable by default. Conditional writes not relied on. Gateway is the accepted fence, with its residual risk. | A. M5 is a tripwire only. M1 is limited to Gateway and Storage_Node. |
| A-4 | failover 11.1, 11.2 | One writer lineage per repository. The manifest records lineage identifier and epoch. | A. Strengthened by the held next run (section 9.5). |
| A-5 | [backup-architecture 4.1](../07-backup-recovery/backup-architecture.md#41-three-credential-classes) | Writer: create, manifest, read back. Cannot delete, overwrite, truncate, change retention or prune. Administrator never on the Hub. | A for M1 to M4, M6, M7. Run credentials are bounded to the writer class (section 8.5). The conflict for issuance is C-1. |
| A-6 | backup-architecture 5.1 | Manifest last, held until VERIFIED, objects written once by content identity and reused. | A. The rerun after L-2 reuses written objects. |
| A-7 | backup-architecture 8 (evidence table, rules E0 and 7) | No state before its evidence. A run that ended before COMMITTED is abandoned and never counted. | A. The RunTerminated entry is evidence written with the state. |
| A-8 | backup-architecture 11 | Writer lineage conflict: second run rejected or queued. | A. Held next run. |
| A-9 | [governance-kernel](../03-governance/governance-kernel.md) CG-04 (3.4) | Promotion needs a higher epoch and an attestation or a demotion confirmation. A reachable, non-demoted authority is refused. A non-fenceable target is not the sole authoritative destination. | A. The lineage epoch is untouched. `run_seq` is not an Authority_Epoch. The operator command copies the reachability check. |
| A-10 | governance-kernel CG-06 (3.6) and section 4 | Six allowed transitions. The previous VALIDATED point is never replaced. Failed transition leaves the prior state. Audit is append-only and fails closed. | A for LC-2, LC-7, LC-8. The change needed is in C-3. |
| A-11 | [ADR-021](../11-decisions/ADR-021.md) (point 3) | Writer, reader and administrator classes. Administrator never on the Hub, a Device or a sync or replication component. Prune never as a side effect of a run. | A. The scan holds a reader credential. The issuer holds writer-class power only. Class count is the subject of G-1. |
| A-12 | [ADR-022](../11-decisions/ADR-022.md) (points 2, 6, alternatives) | Epoch on every write, receiver rejects lower. Leases with `L`, `E`. "Leases only" rejected. | A. O-B is that rejected pattern. The conflict about who holds a lease is C-2. |
| A-13 | [ADR-023](../11-decisions/ADR-023.md) (points 1, 2, 4) | The receiver enforces the epoch. A non-fenceable passive target is reachable only through a Gateway or Storage_Node that checks the epoch. | A. M1 is the only accepted write fence on passive targets. |
| A-14 | INV-022 (`docs/03-governance/invariants.yaml`) | A stale primary never overwrites a promoted node. | A. A stale worker is the stale primary. |
| A-15 | INV-027 | A backup repository is not deletable through ordinary sync permissions. | A. No revocation, delete or prune by the Hub. No new deletion capability. |
| A-16 | INV-028 | A damaged or incomplete snapshot never replaces a verified point. | A. LC-7 is its check on every terminal entry. |
| A-17 | [node-trust](../08-security/node-trust.md) (4.4, section 5 P4, section 10 NT-02, NT-03) | The Hub holds no credential that writes to a Backup_Repository. The Backup node holds the writer credential. The two credentials are separate. | A. The issuer and the run controller sit on the Backup node, not the Hub. |
| A-18 | [key-management](../08-security/key-management.md) (4.3, 6.4) | Credentials live in the platform secret store, scoped per Target and per node, never in the Catalog or a log. | A. The issuer grant is stored the same way. |
| A-19 | [cloud-storage](../01-research/cloud-storage.md) 5.1 and 5.2 | Provider conditional writes compare ETag or generation, not an epoch. UC-006 to UC-008 are Unverified. | A. Nothing here depends on them. |

#### 13.1.2 Conflict

| # | Document and section | Point | Why it conflicts | Handling in the proposal |
|---|---|---|---|---|
| C-1 | backup-architecture 4.1 (class table) and ADR-021 point 3, against run credentials | Rotating the writer class is an administrator action with step-up. A fresh credential for each run is a rotation of the writer credential when read literally. | A component on the Backup node that mints writer credentials would be doing an administrator action without step-up. | Read the issuer grant as a bounded sub-capability of the writer class, created by the administrator at setup, with a ceiling that the issuer cannot change (section 8.5). Needs a clarifying amendment (LD-2, G-1). Not adopted. |
| C-2 | ADR-022 point 6 and failover 8.1 ("leases only on Storage_Nodes", the lease is held per Authority_Domain) | The run lease is held by a worker process. | A worker is not a Storage_Node and a run is not an Authority_Domain. Read literally, a run lease is a new kind of lease. | Treat the run lease as a sub-grant held by the Backup node for its lineage and exercised by the worker, with the node as the lease holder of record and `E`, `L` inherited. Clarification needed in ADR-022 or failover 8 (LD-1, G-2). Not adopted. |
| C-3 | domain-lifecycle 5.5 (transition table, line "VERIFIED to INVALID: manifest write fails") and 5.5 text on RUNNING and TRANSFERRED, CG-06 | No INVALID arrow from RUNNING or TRANSFERRED. The only INVALID arrow from VERIFIED has the guard "manifest write fails". | A crash, a fence or a cancel in the VERIFIED window has no arrow. D-05a approves the RUNNING and TRANSFERRED arrows in principle. VERIFIED is not covered. | Option L-2 (section 9.6). Needs an amendment and Reviewer approval. AM-16 is reserved, not created. |
| C-4 | failover 11.3 and 7.3, tests FT-B-07, FT-C-07, FT-D-07, FT-E-07, FT-F-01 | The old writer is fenced by "credential revoked at the repository" or by demotion confirmation. Credentials of an old Gateway or node are "revoked at promotion". | For a Backup_Repository, revocation is an administrator action (backup-architecture 4.1) and the administrator credential is never on a live system. A promotion that revokes the credential automatically would require it. For a Replica share or bucket the revoked credential is a node credential (CR) and the issue is different. | The proposal never relies on revocation. It reads "revoked" in failover 11.3 as an administrator action outside the Hub, or as the expiry of a credential (M2). The ambiguity in failover 11.3 and 7.3 is reported (G-6). |
| C-5 | failover 11.3 ("the old writer's unfinished Recovery_Point is marked INVALID") and domain-lifecycle 5.5 | On a writer change the unfinished point is marked INVALID, from any state. | The transition table has no such arrow from RUNNING or TRANSFERRED, and from VERIFIED only on a failed manifest write. The two documents disagree. | Supports L-2: the architecture already intends INVALID for an unfinished point in the writer-change case. The change is recorded as the same amendment. |
| C-6 | domain-lifecycle 5.4 ("a repeated run creates a new run identifier and a new Recovery_Point and never reuses the earlier record") | Applies to any later run. | A resume of a VERIFIED point (options L-3, L-4) reuses the earlier record. | Resume is **not** recommended. If chosen, it needs a change to 5.4 (G-3). |

#### 13.1.3 Gap

| # | Document and section | What is missing | Needed for | Handling |
|---|---|---|---|---|
| G-1 | backup-architecture 4.1, ADR-021, node-trust 4.2 and key-management 4.2 (target credential CR "issued by the Target or provider, entered by the user at Target setup") | A runtime issuance mechanism for a credential, who holds the issuer grant, and whether it is a writer-class sub-capability or a fourth class. | M2 (F-CRED). | Section 8.5. Decision LD-2. Open item LO-7. |
| G-2 | ADR-022 point 6, failover 8, domain-lifecycle 5.4 | Definition of a run lease, run controller and worker. No heartbeat or termination record exists. | The whole proposal. | Sections 4 to 7. Decision LD-1. |
| G-3 | domain-lifecycle 5.4 and 5.5, CG-06 | Who may request VERIFIED to COMMITTED (only the run that verified, by implication), and whether another run may. | L-3, L-4 only. | Section 9.6.3 RC-7. Not needed under L-2. |
| G-4 | backup-architecture 8 (VERIFIED evidence: re-read results and cut check result) | A digest that identifies the Consistent_Cut (catalog revision, snapshot digest, manifest digest) in the VERIFIED evidence. | Any resume. Also useful for L-2 diagnostics. | `cut_digest` field (section 5.2). Not adopted. |
| G-5 | backup-architecture 8, runbook 08 (complete site loss), failover 11 | How a restore with a lost audit log distinguishes a counted manifest from a stray one that names the same predecessor. | M4, M5, any stray write. | Section 8.9. Listing by `lineage_epoch`, `run_seq` and predecessor digest. Forks shown to the user. Test LNT-22. Open item LO-9. |
| G-6 | failover 7.3, 11.3, tests FT-* | Who revokes a credential and with which authority, for a Gateway or a Backup_Repository writer. | Reading C-4. | Open item LO-10. |
| G-7 | backup-architecture 13 (open item 2) and domain-lifecycle section 6 | Retirement of abandoned points. This proposal gives the termination record. The cleanup of the record of an abandoned point is a separate matter. | Closure of O-1 and of the lifecycle open point. | Section 14.3. |
| G-8 | backup-architecture 4.2 and 7.3, UC-007 | Whether immutability retention on an object that a stale worker created can be shortened, and who pays for it. | M2 and M4 with immutability (LF-9). | Section 8.7. UC-LV05. Open item LO-11. |
| G-9 | governance-kernel CG-06 conditions | A per-run requester rule and the new condition set LC-1 to LC-8. | The RunTerminated entry. | Section 14.3. Not adopted. |


### 14.1 What changes in the meaning of "run-end evidence"

The remediation plan's guard 1 reads: "terminal outcome of failed, cancelled by its owner via a governed command, or writer-lease expired". Under this proposal each alternative has a precise meaning, and the third alternative is narrowed because a lease expiry is not evidence.

| Plan wording | Proposed meaning |
|---|---|
| terminal outcome of failed | A TE-2 entry (worker report with the current lease, supervisor-observed exit or boot change, or acknowledged controller stop). |
| cancelled by its owner via a governed command | A TE-3 entry. The request alone is not enough. The stop is acknowledged or fenced. |
| writer-lease expired | A TE-4 entry: the lease expired **and** a fence of class F-ENF or F-CRED is established and recorded. A lease expiry alone does not satisfy the guard. |
| (not in the plan) | A TE-5 entry: operator-declared, with recorded evidence. |

**Proposed text for guard 1 of RUNNING to INVALID** (replaces the parenthetical "a live run is never invalidated" by a definition):

> A RunTerminated entry of type TE-2, TE-3, TE-4 or TE-5 exists for the run, written by the run controller through CG-06. The run is not live: it has no valid lease and an established fence, or it has a recorded terminal event. A missing heartbeat or an expired lease without an established fence is not run-end evidence.

Guard 2 ("a run-end audit entry exists and names the cause") is the same entry: the cause code is a field of the evidence record. Guard 3 ("no later state evidence") is condition LC-2.

### 14.2 Effect on each transition and on both guard structures

| Transition or rule | Effect |
|---|---|
| RUNNING to INVALID | Guard is the RunTerminated entry above and nothing else. |
| TRANSFERRED to INVALID, alternative (a) "run-end evidence" (G1 and G2) | The same entry. |
| TRANSFERRED to INVALID, alternative (c) in G2, "deadline passed and the Backup_Subsystem stopped the run" | "Stopped" means TE-2 with `stopped-for-verification-deadline` (the worker acknowledged and released the lease) or a fence established after a failed stop. A deadline passing with the run not stoppable does **not** satisfy (c). The point stays abandoned and the cannot-establish path applies. |
| TRANSFERRED to INVALID in G1, conjunct "the deadline has passed" | Unchanged. The run-end alternative still needs its entry. |
| VERIFIED to INVALID | Gap LF-5, analyzed in section 9.6. Today only "the manifest write failed". Option L-2 (recommended, not adopted) lets a TE-2, TE-3, TE-4 or TE-5 entry with `last_state` VERIFIED also satisfy this arrow, with no resume. Without it (option L-1) the point stays VERIFIED with a closed run and class P2 is abandoned permanently. Any new transition needs an amendment and Reviewer approval. AM-16 is reserved and not created. The Verification_Deadline plays no part in this arrow: the point has passed it. |
| VERIFIED to COMMITTED by a successor run | Not proposed. Options L-3 and L-4 would need a second requester on the arrow and a change to domain-lifecycle 5.4 (conflict C-6). |
| A live run is never invalidated | Defined: live means a valid lease and no fence and no terminal entry. A run whose lease is valid but makes no progress is live and can only be ended through a stop that the worker acknowledges. |
| CG-06 requester rule (deadline proposal 9.5, condition 5) | The same, plus: TE-5 is requested through the Governance_Kernel by an authorized user and recorded with the run controller as co-actor. |
| CG-06 failure behavior | "A point whose transition to INVALID cannot be recorded stays in its prior state and is abandoned" is retained. Section 10.2 gives the exact behavior. |
| Abandoned treatment (domain-lifecycle 5.5) | Preserved. It now covers a defined interim: from the end of the lease to the RunTerminated entry, and indefinitely if termination cannot be established. |
| NT-1 (deadline proposal 9.4) | The TRANSFERRED point of NT-1 becomes INVALID when its run is ended by the entries above. A deleted object makes it unable to reach VERIFIED, and the recorded failed-object evidence alone is the alternative (b) of the guard under G2. |
| INV-028 | No change to its text. The check LC-7 is the enforcement of "previous VALIDATED point protected" on each terminal entry. |

### 14.3 Documents that would be affected if adopted (none edited here)

| Document | Effect |
|---|---|
| [domain-lifecycle.md](../02-architecture/domain-lifecycle.md) | The guard text of the two RD-05 rows (or three, with LD-3) refers to the RunTerminated entry. Section 5.4 gains the run-level data: `run_seq`, `lease_generation`, `fence_class`. The open point in section 6 is closed as the deadline proposal says. |
| [governance-kernel.md](../03-governance/governance-kernel.md) | CG-06 evidence rows use "RunTerminated entry". New conditions LC-1 to LC-8. A new command `DeclareRunTerminatedCommand` and `run.cancel_requested` in the command catalogue, and a new audit entry family. |
| [failover.md](../06-storage/failover.md) | Section 11.1 gains `run_seq` in the token and in the manifest record. No change to sections 6, 7 or 8. |
| [backup-architecture.md](../07-backup-recovery/backup-architecture.md) | Section 5.1 step 9 (commit-time lease check), section 8 (rule 7 and the INVALID row), section 10 (new negative tests), section 11 (new row for an unresolved run), section 12.1 (A-LV01 to A-LV08), section 13 (O-1 closed). |
| [subsystem-separation.md](../02-architecture/subsystem-separation.md) | Contract X6: events for the run end. |
| [recovery-test-plan.md](./recovery-test-plan.md) | Group A: the tests of section 15 and the fault set additions (worker pause, worker kill, partition between controller and worker, repository without a token check). |
| [assumptions-log.md](./assumptions-log.md), [unverified-claims-index.md](./unverified-claims-index.md), [amendment-log.md](./amendment-log.md) | Register A-LV01 to A-LV08 and UC-LV01 and UC-LV02. Add the scope of AM-16 or a second amendment (decision LD-1). |
| [rd-05-deadline-proposal.md](./rd-05-deadline-proposal.md) | Open item O-1 closed or replaced by the chosen option. Section 7.2 "run liveness" paragraph points here. |

## 15. Negative tests

Provisional identifiers `LNT-01` to `LNT-16`. The Scenario_Catalog assigns final ones. They are in addition to NT-1 to NT-3 and the provisional NT-4 to NT-12 of the deadline proposal. Common checks for all of them: the repository contents of V are byte-identical before and after (a checksum over V's manifest and objects), the audit log shows each decision with its failed condition identifiers, no asset is reported backed up from the point, and the protection view names V as the validated recovery source (INV-028, INV-002).

| # | Test | Setup | Action | Expected result |
|---|---|---|---|---|
| LNT-01 | A missing heartbeat alone does not end a run. | A live run. The controller stops receiving renewals (the worker is paused). The controller also cannot reach the repository to fence. | `L + E` and then a long time pass. | The run is unresolved and abandoned. No RunTerminated entry. The point stays RUNNING. `RunTerminationNotEstablished` and an alert are recorded. CG-06 rejects an INVALID request with LC-1 and LC-4 failed. |
| LNT-02 | A stale worker is rejected on a fenceable repository. | Repository behind a Gateway. Worker W1 with token (E, n). The controller fences with (E, n+1). | W1 resumes and writes an object and a manifest with (E, n). | Both are refused with "stale-epoch rejection". The rejection is audited with both tokens. Nothing is stored. The receiver does not queue them. W1 holds them as quarantined writes. |
| LNT-03 | A worker with a lower lineage epoch is rejected. | The lineage writer was moved (failover 11.3), epoch E+1. The old writer W0 still runs with (E, n). | W0 writes. | Rejected as stale. W0's unfinished point is INVALID with the recorded cause. W0 cannot commit. (INV-022 by analogy.) |
| LNT-04 | No automatic termination on a non-fenceable repository. | Passive share, worker on another node, no run-scoped credentials, partition. | Lease expires. | No fence of an allowed class. After `F_try`: `RunTerminationNotEstablished`, alert, point abandoned, next run held. No automatic TE-4. |
| LNT-05 | A stray write after termination never counts. | A TE-5 was recorded for run X on a passive repository. The old worker then writes a complete manifest for X. | The recovery scan runs. Then CG-06 receives VERIFIED and COMMITTED requests for X. | The manifest is classed P4, `RunStrayWriteFound` is recorded. CG-06 rejects the requests (LC-2). The point stays INVALID. V byte-identical. |
| LNT-06 | Late commit versus fence race. | Worker sends the VERIFIED to COMMITTED request while the controller records a TE-4 for the same run. Run it in both orders. | Both requests arrive. | Exactly one terminal entry exists. If the commit was recorded first, TE-4 is rejected (LC-2). If TE-4 was first, the commit is rejected. No run is both COMMITTED and INVALID. |
| LNT-07 | A cancel request alone is not a terminal event. | The owner cancels. The worker does not acknowledge. | The request is recorded. | `run.cancel_requested` exists. The run is not ended. After lease expiry and an established fence, the entry is TE-3 with cause `cancel-fenced`. A cancel never invalidates without the stop or the fence. |
| LNT-08 | A live run cannot be invalidated. | Valid lease, no progress. | The controller (or a user) requests INVALID. | Rejected with LC-1. The point stays RUNNING. |
| LNT-09 | Only the permitted principals record a terminal event. | Points in each state. | The Hub, a Device, a sync service, a replication component, a user without the declaration command and the worker with a stale generation each try to record TE-2 to TE-5. | All rejected and audited. The worker with the **current** generation may only report its own failure and the controller records it. |
| LNT-10 | The declaration command refuses a reachable, running worker. | A run with a reachable worker host that has not stopped. | An administrator issues `DeclareRunTerminatedCommand` with an attestation. | Refused (precondition 3). The user is offered a governed stop. |
| LNT-11 | The declaration waits and has limits. | A partition. Run unresolved. | The administrator declares with `network-isolated` before `L + E`, then after. The administrator also tries to declare a COMMITTED point, and without the step-up. | Before `L + E`: refused. After: accepted, TE-5, point INVALID, V unchanged. COMMITTED point: refused. Without step-up: denied. The declaration never produces VERIFIED, COMMITTED or VALIDATED. |
| LNT-12 | Crash on a single Hub with a local repository. | A worker killed with a signal during each step (FS-4 extended). Also a host restart. | The supervisor or the boot identifier gives the evidence. | TE-2 with `process-exit-observed` or `host-restart-observed`. The point becomes INVALID. The next run starts with a higher `run_seq`. V untouched. |
| LNT-13 | The next run is held while termination is not established. | Run A unresolved. | A new run is requested on the same lineage. | The new run does not start. It is queued. An alert states the protection gap. It starts only after a RunTerminated entry exists for A. A run on another lineage is not held. |
| LNT-14 | Idempotency of the terminal entry. | A TE-2 is recorded. | The same command is sent again, and a TE-4 for the same run is sent. | The repeat returns the original outcome and creates no second state change. The TE-4 is rejected (LC-2). |
| LNT-15 | Skew and clock steps. | The worker clock steps beyond `E`. The controller clock steps. | Renewals continue. | The worker stops its writes and does not resume until it renews (failover 8.5). The controller never shortens `L + E` because of a wall-clock difference. A clock step of the controller alone does not cause TE-4. |
| LNT-16 | Fail closed and credential isolation. | The audit append fails at the terminal entry. Separately: a fence attempt uses the Hub's writer credential to revoke a credential, and a scan uses a writer credential to prune. | The terminal commit is attempted. | Nothing is recorded, the point stays abandoned (LC-8). The revocation by the Hub and the prune are denied and audited. Repository contents unchanged. |

Added in version 0.2.0 (same common checks):

| # | Test | Setup | Action | Expected result |
|---|---|---|---|---|
| LNT-17 | A stale worker that keeps running is prevented by a run credential that expires, with no revocation. | Provider that mints writer-scoped expiring credentials. The worker is paused past `L + E`, then resumed with its last credential. | The worker writes an object and a manifest after the credential's expiry. | Both are refused by the provider. The issuer minted nothing after the fence start. The audit shows no revocation call and no administrator credential use. The entry is TE-4 with `fence_class` F-CRED and `credential_expiry_ref`. (A request that began before the expiry is a separate, recorded residual case.) |
| LNT-18 | Run credentials cannot exceed the writer class. | A minted run credential. | It tries to delete, overwrite, truncate, change retention, prune, and mint another credential. | All refused and audited. The probes of backup-architecture 4.2 pass against a run credential. |
| LNT-19 | The Hub cannot mint, revoke or rotate. | The Hub principal and the run controller. | Each tries to revoke a repository credential, mint a credential above writer class, or use the issuer grant. | All denied and audited. The issuer grant is not readable from the Hub. |
| LNT-20 | A conditional create is a tripwire and never the authority. | A provider with the conditional-create probe passed, and one with it failed. A stale and a current worker create the same manifest name. | Both create. | Passed provider: the second creator is refused, the controller is alerted, CG-06 decides which counts. Failed provider: the mechanism is marked Not supported, both names are unique by M4, and no state changes because of the write. In both cases a stale manifest never counts. |
| LNT-21 | Immutability does not fence. | A repository with a lock on committed objects. | A stale worker creates objects and a manifest after the fence. | The creates succeed on a repository without a token check or an expired credential, are recorded as P4, never count, and V is byte-identical. On a repository with M1 or M2 they are refused. |
| LNT-22 | Restore with a lost audit log and a planted stray manifest. | Two manifests with the same predecessor, one counted and one stray. The audit log is unavailable. | The repository is listed for a restore. | The fork is detected and shown to the user. Nothing is chosen automatically. No stray manifest is restored as COMMITTED without a decision. |
| LNT-23 | A run that ends while VERIFIED (cases V-a, V-b, V-c). | Run killed, fenced, cancelled and declared after VERIFIED, before, during and after the manifest write. | The terminal entry is recorded. | Without an approved L-2 arrow: CG-06 leaves the point VERIFIED and closed, abandoned, never counted. With it: the point becomes INVALID and `manifest_present` is correct. In every case V is unchanged, no resume occurs, and the next run builds a new point that reuses the objects. |
| LNT-24 | A VERIFIED point is not resumed. | A VERIFIED point whose predecessor is fenced. A successor run is started. | The successor requests VERIFIED to COMMITTED for the predecessor's point. | Rejected (LC-2, requester rule). The successor creates a new point. A stray predecessor manifest is classed P3 or P4 and never counts. |

Cadence (proposed): once per fence class that exists in the deployment, repeated on every change to the lease parameters, the token check, the recovery scan or the guards of the two RD-05 transitions, and before each phase exit that includes the Backup_Subsystem. A test passes only if its expected result holds. A run that fails for another reason does not satisfy the test.

## 16. Assumptions and unverified claims

### 16.1 Assumptions

| Identifier | Statement | Confidence | Basis | Revisit when |
|---|---|---|---|---|
| A-LV01 | The run lease uses `L` = 60 s, renewal 20 s, `E` = 5 s and `L` above `4E`, as the node lease does. | Medium | Inherited from A-F03 and A-F04 (both Medium). No measurement. A run lease needs no different values because a run is the activity of a node that already holds a lease. | Lease traffic and clock-skew tests exist. |
| A-LV02 | A renewal needs one small control message every 20 s per live run, and the controller keeps the lease table in memory with no audit entry per renewal. | Medium | Arithmetic from A-LV01. A run of 24 hours has 4,320 renewals. | The control path load is measured. |
| A-LV03 | The fence attempt window `F_try` and the scan interval are chosen between 10 and 60 minutes, with back-off. | Low | No source. The value only sets how long the controller retries before it declares "not established". | Observed repository and host recovery times. |
| A-LV04 | The quiescence window `W` after a Gateway fence, or after a credential expiry, is 5 minutes. A write sent before the fence is delivered or lost within `W`. Under F-CRED the window starts at the latest credential expiry (plus `E` and `E_p`), not at the fence attempt. | Low | No source. It depends on provider propagation and network delay. Revised in 0.2.0. | Provider tests (UC-LV01). |
| A-LV05 | A "termination not established" alert escalates by age, at the first failed attempt, after 1 hour and after 24 hours. | Low | No source. | Health model thresholds set (as A-F06). |
| A-LV06 | The declaration command needs the administrator role and a step-up authentication. | Low | The attestation is a statement, not proof (failover 5.3), and a wrong declaration only costs a rerun. The step-up follows the pattern of other sensitive commands (CG-07 condition 1). | The Policy for step-up is defined. |
| A-LV07 | The worker is a child process of a supervisor on its host, or the host exposes a boot identifier, so that process exit and host restart are observable and reliable on every platform that runs backup. | Medium | Standard operating-system behavior. Not tested on the target platforms. | Platform tests for Windows, Linux and the NAS platforms. |
| A-LV08 | A repository host or Gateway can store the highest token durably before it accepts a write, as a Storage_Node does for epochs (failover 6 point 2). | Medium | The same capability that failover 6 already requires of every Storage_Node. | Gateway implementation exists. |
| A-LV09 | A stray write by a stale worker on a passive repository can create objects and a manifest but cannot delete or overwrite, because the writer credential cannot (backup-architecture 4.1). | Medium | Holds only if the repository carries and enforces the credential classes. A repository labelled "not ransomware-resilient" because it cannot enforce condition (a) of 4.2 gives no such guarantee. | The probes of backup-architecture 4.2 run. |
| A-LV10 | A wrong termination costs only a rerun and a lost window, because a point that is not VERIFIED counts toward nothing (INV-002). | Medium | Rule E0 and CG-06 condition 3. | None. It follows from the rules. |

Added in version 0.2.0:

| Identifier | Statement | Confidence | Basis | Revisit when |
|---|---|---|---|---|
| A-LV11 | A run credential has a lifetime `T_c` = `L` = 60 s, renewed with the lease. | Low | Chosen to align the credential with the lease. No provider limit was checked. Some providers may set a minimum lifetime above `L` (UC-LV03). | Provider limits are known. |
| A-LV12 | The provider skew margin `E_p` between the issuer clock and the provider's enforcement clock is at most 5 s. | Low | No source. The same value as `E`, by assumption. | A clock-offset measure per provider. |
| A-LV13 | The probe age limit for a conditional-create capability equals the probe age limit of backup-architecture 4.2 (A-B02). | Low | Reuse for simplicity. | Probe cadence is set. |
| A-LV14 | The age limit of a VERIFIED point before it must be re-verified or abandoned is a parameter, not set here. A rerun that reuses written objects costs less than a full run. | Low | No measure of rerun cost exists. | Backup runs are measured. |
| A-LV15 | The run credential issuer, the run controller and the worker run on the Backup node and the Hub holds none of their credentials. | Medium | node-trust P4, NT-02 and backup-architecture 4.1 already say the Hub holds no write credential. | The deployment topologies are validated. |

For a repository labelled "not ransomware-resilient" because it cannot refuse deletion by the writer credential, A-LV09 does not hold. In that case a stale worker with the writer credential is a larger risk than in section 8.3 (the credential is able to damage content). The recommendation does not change, and the operator path should then prefer credential revocation (administrator action) before the next run.

### 16.2 Unverified claims proposed for registration (not registered)

| Identifier | Statement | Confidence |
|---|---|---|
| UC-LV01 | A passive object-storage or share target supports writer credentials that expire on their own (or can be revoked by a component that is not the Hub), and a write with an expired credential is refused within the window `W`. | Low |
| UC-LV03 | A provider can mint writer-scoped credentials under an administrator-set ceiling with a lifetime as short as `T_c`, and a request that starts after the expiry is refused. A provider-enforced minimum lifetime may be longer than `L`. | Low |
| UC-LV04 | A conditional create (create only if absent) on a manifest name is honored on each provider the Ecosystem uses, including S3-compatible providers. Related: UC-006, UC-503. | Low |
| UC-LV05 | Objects that a stale worker created under an immutability lock can be handled (identified, retained or removed) without breaking credential isolation. Related: UC-007. | Low |
| UC-LV02 | A Gateway in front of a passive target can apply the run fence token to every write with no bypass path, including a late write that was already in flight (this is the claim of failover 7.1 point 3 applied to `run_seq`). Related: UC-006. | Low |

## 17. Decisions requested and open items

### 17.1 Decisions

Every decision is open. None is adopted. A decision that adds or changes a transition, a credential class or a lease rule needs an amendment and Reviewer approval (AM-16 is reserved, not created). Version 0.2.0 updates LD-1 to LD-6.

| # | Decision | Recommended | Why | Changed in 0.2.0 |
|---|---|---|---|---|
| LD-1 | Choose the option for run termination: O-A, O-B, O-C1, O-C2 or O-D. Also decide how the run lease is described in ADR-022 point 6 and failover 8.1 (conflict C-2): a sub-grant held by the Backup node for its lineage and exercised by the worker. | O-C1 (Medium). Describe the run lease as a sub-grant. | Section 12. C-2 and G-2 of section 13.1. | Adds the lease-holder clarification. O-C1 now requires the fence mechanisms of section 8.6 and states that F-CRED means expiry only. |
| LD-2 | (a) Approve the per-lineage counter `run_seq` and the fence token (lineage epoch, `run_seq`) issued in the RUNNING commit, instead of raising the lineage epoch per fence (E-2). (b) Approve the **run credential issuer** and its bounded grant (section 8.5), and decide between Reading A (writer-class sub-capability, three classes kept, clarifying amendment) and Reading B (a separate sub-class, class table amended). (c) Decide whether to include the mechanisms M1 to M7 as the allowed fences, with revocation by the Hub or the run controller excluded. (d) Decide whether these need their own amendment or are part of AM-16. | (a) Approve. (b) Reading A. (c) Approve M1, M2, M3, M4, M6, M7 and M5 as a tripwire only. (d) AM-16 for `run_seq`, a separate amendment for the issuer grant, because it touches credential classes (backup-architecture 4.1, ADR-021). | LF-2, LF-3, section 8, C-1, G-1. The issuer is the only way to get a write fence on a passive cloud target without the administrator credential on the Hub. Confidence: Medium for the structure, Low for any provider (UC-LV01, UC-LV03). | Extended to resolve LF-3. |
| LD-3 | Decide the VERIFIED gap (LF-5): choose among L-1 (no change, VERIFIED stays closed), L-2 (VERIFIED to INVALID on a run-end entry, no resume), L-3 (successor resume) and L-4 (adoption of a durable predecessor manifest on a fenceable repository). | **L-2.** Resume (L-3, L-4) is not part of the first release. | Section 9.6. INVALID costs a rerun that reuses objects. Resume conflicts with domain-lifecycle 5.4 (C-6), re-verifies most of the data, and rests a protection claim on another run's evidence. Failover 11.3 already says an unfinished point is INVALID on a writer change (C-5). Needs an amendment and Reviewer approval (AM-16 reserved, not created). Confidence: Medium. | Reworked. 0.1.0 offered only a roll-forward yes or no. |
| LD-4 | Approve the operator declaration command and its limits (section 10.3), and its step-up requirement. Confirm that the attestation method `credential-revoked` means an administrator action outside the Hub (C-4, G-6). | Approve | Gives the cannot-establish path an exit that does not weaken the guards. | Adds the clarification of `credential-revoked`. |
| LD-5 | Decide whether a repository that supports no write fence (no M1, no M2, no M6) may be a **primary** Backup_Repository, or only an off-site copy (with run termination by operator only). Decide how the protection view states the guarantee of section 8.7: "counting is safe, writes are not prevented". | Allow, labelled | Local external disks are the common case. F-PROC covers them when the worker is local. Counting stays safe on every repository (section 8.7). | Now refers to the repository-type matrix. |
| LD-6 | Approve the parameters (A-LV03, A-LV04, A-LV05, A-LV11 to A-LV14) as starting values or replace them. | Starting values, to be measured | Low confidence. | Adds A-LV11 to A-LV14 and the revised A-LV04. |

### 17.2 Open items

| # | Item | Owner | Status |
|---|---|---|---|
| LO-1 | The Gateway design: how a Gateway in front of a passive target stores and applies the highest token, and its failover (a second Gateway at promotion). Includes proof that there is no bypass path (UC-LV02). | Storage architecture owner | Open |
| LO-2 | Verification of provider support for self-expiring, writer-scoped credentials, their minimum lifetime and their refusal after expiry (UC-LV01, UC-LV03). | Research owner | Open |
| LO-3 | The stall threshold and the run-level ceiling `D_run`. This proposal gives the mechanism to stop a live run (acknowledged stop) and does not set a threshold. | Deadline proposal owner | Open |
| LO-4 | Whether the lease table needs to survive a controller restart (this proposal chooses no, and lengthens the wait instead). | Backup architecture owner | Open |
| LO-5 | How the protection view and the alert text word "run status unknown", for the owner of the product wording. | Observability owner | Open |
| LO-6 | Whether a run executed by a remote worker needs its own host boot identifier protocol on every platform (A-LV07). | Platform owners | Open |
| LO-7 | The issuer grant: the exact policy ceiling per provider and per Ecosystem-hosted repository, where the grant is stored, and the credential inventory entry that shows the administrator credential is still absent from every live system. | Security architecture owner | New in 0.2.0 |
| LO-8 | Cost of a rerun after L-2 on a large cut, to decide whether L-4 is worth reconsidering (A-LV14). | Backup architecture owner | New in 0.2.0 |
| LO-9 | Restore from a repository whose audit log is lost: how forks are listed and shown (G-5, LNT-22). | Backup architecture owner | New in 0.2.0 |
| LO-10 | Who revokes a credential, and under which authority, in failover 7.3, 11.3 and tests FT-B-07 to FT-F-01, given the administrator rule (C-4, G-6). | Storage architecture owner | New in 0.2.0 |
| LO-11 | Objects created by a stale worker under an immutability lock: retention, cost and removal (G-8, UC-LV05, UC-007). | Research owner | New in 0.2.0 |
### 17.3 What this proposal did not do

- It did not edit any other file, including `rd-05-guard-comparison.md`, which task 20.1 writes.
- It did not create AM-16 or any entry in the amendment, assumptions or unverified-claims logs.
- It did not set a deadline, a stall threshold or any final parameter value.
- It did not adopt any fence mechanism, credential issuer, credential class change, transition, lease rule or resume behavior. Each is a proposal that needs an amendment and Reviewer approval where it changes an existing rule.
- Version 0.2.0 was written under task 21.3 and recorded in the [change register](./change-register.md) as one row. The register is the only other file touched.
- It did not test any lease, fence or recovery behavior. Every claim about behavior under failure comes from reading the documents listed in section 2 and from reasoning. Confidence is stated per section above.
