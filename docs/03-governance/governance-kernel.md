# Governance Kernel and Commit Gates

| Field | Value |
|---|---|
| Title | Governance Kernel and Commit Gates |
| Status | Draft |
| Version | 0.2.1 |
| Last updated | 2026-11-30 |
| Linked requirements | [R16](../../.kiro/specs/personal-media-ecosystem/requirements.md) (16.1, 16.2, 16.9, 16.10), [R29](../../.kiro/specs/personal-media-ecosystem/requirements.md) (29.1), [R15](../../.kiro/specs/personal-media-ecosystem/requirements.md) (15.11), [R14](../../.kiro/specs/personal-media-ecosystem/requirements.md) (14.5), [R2](../../.kiro/specs/personal-media-ecosystem/requirements.md) (2.5) |

## 1. Purpose and scope

The Governance_Kernel is the single path through which every cross-aggregate state change passes. It checks Policy and Invariants deterministically, applies the change, verifies it, commits it and records an audit entry. AI components and synchronization transports may propose changes. They never commit them (principle "AI proposes; deterministic systems decide and enforce").

This document defines:

- the seven pipeline stages (section 2),
- the Commit_Gates and their pass conditions (section 3),
- the audit entry and the audit log (section 4).

The Invariant catalog (INV-001 to INV-028), the `invariants.yaml` schema and the Fitness_Functions are separate documents in this directory. This document refers to Invariants by identifier only. The Invariant text is in Appendix C of the requirements.

The Governance_Kernel is the `governance-kernel` module in layer 5 (Governance and Policy). It runs in the same process as the Domain_Core, so the Commit stage can use one local transaction (see the architecture-style decision in the design document).

## 2. Pipeline stages

A command moves through the stages in this order: command, policy, decision, execution, verification, commit, audit. A command that fails at any stage never reaches a later stage, except that every outcome (rejected, failed or committed) reaches the audit stage.

```mermaid
flowchart LR
    CMD[Command] --> POL[Policy]
    POL -->|deny| AUD[Audit]
    POL -->|allow| DEC[Decision]
    DEC --> EXE[Execution]
    EXE --> VER[Verification]
    VER -->|fail| AUD
    VER -->|pass| COM[Commit]
    COM --> AUD
```

| # | Stage | Input | Output | Failure behavior |
|---|---|---|---|---|
| 1 | Command | Caller intent, actor identity, stable operation ID, current Authority_Epoch for the target Authority_Domain | Validated command envelope | A malformed command, a missing operation ID or a missing or stale epoch is rejected before Policy. The rejection is audited (outcome `rejected`). No state changes. |
| 2 | Policy | Command envelope, current Policy, actor authorization | Allow or deny decision with the Policy rule that decided | A denied command is audited (outcome `rejected`) and never reaches Decision. A conflicting-writer command (two writers for one Authority_Domain) is denied here. A Policy that assigns write authority for one domain to more than one node is rejected here before activation (section 2.1). If Policy cannot be evaluated, the command is denied (fail-closed). |
| 3 | Decision | Allowed command, current domain state | Planned state change: the exact mutations, the Commit_Gate to apply, and the pre-commit state it expects | If the planned change cannot be computed or the expected pre-commit state no longer holds, the command is rejected (outcome `rejected`) and audited. Nothing is applied. |
| 4 | Execution | Planned state change | Applied change that is not yet durable or visible to readers | A partial execution is rolled back. Nothing is reported committed. The failure is audited (outcome `failed`). |
| 5 | Verification | Applied change, the Commit_Gate named in the plan | Verification result: pass or fail, with the evidence the gate checked (checksum, referential check, state-machine guard) | A failed check halts the command before Commit. The applied change is rolled back and the state remains the pre-commit state. The failure is audited (outcome `failed`). |
| 6 | Commit | Verified change | Durable state transition and any events for other subsystems (X3, X5, X7, X9, X14) | Commit is atomic. Readers never see a partial commit. If the durable write fails, the change is rolled back and audited as `failed`. Events are emitted only after the commit is durable. |
| 7 | Audit | Result of the last stage reached, whether rejected, failed or committed | Appended audit entry (section 4) | An audit write failure blocks reporting success (fail-closed). A command that is otherwise ready to commit is rolled back if its audit entry cannot be appended. A rejected or failed command is reported to the caller as failed, and the audit failure is raised as a health alert. |

Rules that apply to all stages:

1. **Idempotence.** The operation ID makes a retried command return the original outcome. A retry never produces a second state change (supports INV-006).
2. **Epoch token.** Every write command carries the Authority_Epoch of its Authority_Domain (contract X8). A command with an epoch lower than the highest seen for that domain is rejected at the command stage (supports INV-019, INV-021, INV-022).
3. **Gate selection.** The Decision stage names exactly one Commit_Gate for each planned change. A change that touches several gate subjects (for example an ingest that assigns a tier) runs each gate, and all gates must pass.
4. **No bypass.** No module outside the Governance_Kernel commits a change that a Commit_Gate covers. A Fitness_Function checks this at design review.
5. **Determinism.** Policy, Decision and Verification use no AI output as a decision input. An AI proposal (contract X13) enters as a command and is decided by Policy.

### 2.1 Policy-activation check: one writer per Authority_Domain (Requirement 2.5)

The stage 2 row denies a command from a second writer at run time. A separate check keeps a Policy that names two writers from ever becoming active. The rule is defined in [operating-modes.md section 7](../02-architecture/operating-modes.md#7-one-writer-per-authority_domain-requirement-25). This section places it in the pipeline and does not change it.

| Item | Definition |
|---|---|
| Where it is evaluated | At the Policy stage (stage 2), on the command that submits or changes a Policy. It runs before the Policy becomes the current Policy, so no Decision is ever made under a conflicting Policy. It is not a Commit_Gate. It does not run at the Verification stage. |
| Condition | For each Authority_Domain (Catalog, media objects, each Backup_Repository writer lineage), the Policy marks exactly one node as writer. A standby, Replica holder or Read_Model host is not a writer. If the Policy assigns write authority for the same domain to more than one node, the check fails. |
| Rejection outcome | The Policy is rejected before activation. The rejection names the Authority_Domain and the nodes in conflict. No state changes. If the check cannot be evaluated, the Policy is rejected (fail-closed). |
| Audit record | An entry with outcome `rejected`, `decision` = `deny` with the rule identifier of this check, and `verification_result` = `not_run`. `subject_refs` lists the domain and the conflicting nodes. |
| Previous Policy | The previous valid Policy stays in force. |
| Handover | Moving authority between nodes is a promotion that raises the Authority_Epoch through CG-04. A Policy never expresses a handover as two writers. |

Relation to the gates: the check only reads the Policy and has no data subject, so it fits no gate. CG-04 (Promotion) and CG-08 (Node and Device lifecycle) are cross-referenced and their conditions are unchanged. CG-04 condition 3 requires that Policy assigns the target its role, and this check is why that Policy has one writer per domain. The Commit_Gate catalog in section 3 is unchanged and has no new id.

Reviewer proposal (not adopted): if the Reviewer wants this check enforced as a gate, it would need a new Commit_Gate with its own id and an amendment, as for CG-08 and CG-09 (AM-15). This document does not add it.

## 3. Commit_Gates

A Commit_Gate is a named check that the Verification stage runs before Commit. Each gate lists the conditions it verifies. A gate passes only if every condition holds. A failed condition produces outcome `failed` with the identifier of the failed condition in the audit entry.

| Gate ID | Gate | Triggering command | Contract |
|---|---|---|---|
| CG-01 | Ingest | `IngestCommand` | X2 |
| CG-02 | Tier assignment | `AssignTierCommand` (also run inside CG-01) | X3 |
| CG-03 | Deletion and purge | `DeleteCommand`, `PurgeCommand` | X9 |
| CG-04 | Promotion | `PromoteCommand` (Authority_Epoch change) | X8 |
| CG-05 | Restore | `RestoreCommand`, `RestoreReconcile` | X11 |
| CG-06 | Recovery_Point state change | `RecoveryPointTransition` | X6 |
| CG-07 | Privacy_Class change | `ChangePrivacyClassCommand` | X14 |
| CG-08 | Node and Device lifecycle | `EnrollNodeCommand`, `DrainNodeCommand`, `CancelDrainCommand`, `DecommissionNodeCommand`, `ReplaceNodeCommand`, `RevokeNodeCommand`, `EnrollDeviceCommand`, `RevokeDeviceCommand`, `RecordExceptionCommand` | X8, X12 (replica effects use X3, X4) |
| CG-09 | Annotation governance | `AnnotationProposalCommand`, and user accept or dismiss of a proposal | X13 |

CG-08 and CG-09 were adopted by amendment AM-15 (Requirement 16.2 lists seven minimum gates and says "at least"). Section 3.8 defines CG-08, section 3.9 defines CG-09, and section 3.10 states how Device revocation, decommissioning and replacement relate to CG-08 and to CG-01 to CG-07.

### 3.1 CG-01 Ingest

Purpose: admit a new Media_Revision to the catalog only when its bytes are intact and a protection policy is assigned.

Conditions verified:

1. The staged bytes are complete and the checksum matches the checksum in the `IngestOffer` (supports INV-008).
2. The operation ID has not already produced a committed revision. A repeat returns the earlier result and creates no duplicate Replica (INV-006).
3. The new revision is stored as an Original that is immutable. Its Media_Source and Provenance_Status are recorded, and Provenance_Status is not `camera-original` unless the evidence available at ingest establishes it (INV-001).
4. The asset is not merged with another asset solely because the content checksums match (INV-012).
5. A Protection_Tier is assigned in the same commit, through CG-02 (INV-016).
6. A Privacy_Class is recorded (default per Policy).
7. The first Replica record exists in state "not yet verified". The gate does not mark any Replica healthy (INV-013).

Failure behavior: the revision is not added to the catalog. The staged bytes stay on the Hub and the Device keeps its copy. An Ingest_Receipt remains transport acknowledgement only. No Protection_Receipt is issued.

### 3.2 CG-02 Tier assignment

Purpose: give an asset a defined Protection_Tier and change it only in ways that keep protection at or above the policy.

Conditions verified:

1. The tier is one of the defined Protection_Tiers (Standard, Important, Critical), or the asset takes the default assignment from Policy.
2. The assignment record carries the asset reference, tier, time and the command that made it (`assigned_by_command`).
3. A change to a lower tier does not reduce the verified Replica count below the new tier's minimum, and it needs an explicit user command or a recorded exception. A change that lowers the tier never deletes a Replica by itself.
4. A change to a higher tier creates the replication obligation. The asset is not reported fully protected until the new tier's target is met with verified copies (INV-025).
5. A tier that Policy does not allow for this asset class is rejected.

Failure behavior: the previous tier assignment stays in force.

### 3.3 CG-03 Deletion and purge

Purpose: make deletion deliberate, reversible within retention, and unable to damage independent backups.

Conditions verified for `DeleteCommand` (move to Trashed):

1. The actor is authorized to delete the asset.
2. A Tombstone is created with the asset reference, revision reference, Authority_Epoch and deletion time. The Tombstone commits before any Replica removal (Property 25).
3. Deletion is not propagated into an independent Backup_Repository. Backup retention is not changed by a synchronization delete (INV-007, INV-015, INV-020, INV-027).
4. Removal of a Replica does not reduce the verified Replica count below the Protection_Tier minimum, except through an explicit user purge command or a recorded exception (INV-014).

Conditions verified for `PurgeCommand` (Trashed to Purged):

1. The command is an explicit user purge command, or a retention expiry defined in Policy.
2. The asset is in state Trashed, and any retention window of Policy has ended or the user has explicitly waived it.
3. For a crypto-erasure purge, the key destruction makes the target content unrecoverable without destroying any other asset that shares the Stored_Object or key (Property 26). If that cannot be shown, the purge falls back to retention-based behavior and the fallback is disclosed to the user.
4. Recovery_Points are not rewritten. Purged content remains in earlier Recovery_Points until their own retention ends, and the user is told so.
5. The audit entry records the purge, the actor and the scope.

Failure behavior: the asset stays in its prior state (Active or Trashed), no Replica is removed, and the user is told which condition failed.

### 3.4 CG-04 Promotion

Purpose: change the authoritative writer of an Authority_Domain without two writers and without losing a newer state.

Conditions verified:

1. The resulting Authority_Epoch is strictly greater than the previous epoch for the domain (Property 27).
2. A recorded attestation shows that the previous authority is fenced or powered off, or the previous authority confirmed its demotion. If the previous authority is reachable and has not confirmed demotion, the promotion is refused (INV-021).
3. The target node has the capability the role needs, and Policy assigns it that role. A NAS has no inherent authority (INV-019).
4. The target node's storage health is known and not critical (INV-026).
5. The target node holds a verified, current copy of the authoritative state, or the gap is disclosed and the user accepts it.
6. A non-fenceable Storage_Target is not made the sole authoritative write destination unless a Storage_Node or trusted gateway enforces the epoch ahead of it.

Failure behavior: the authority and epoch are unchanged. A node that later rejoins with a lower epoch has its post-promotion writes quarantined for review (INV-022).

### 3.5 CG-05 Restore

Purpose: bring content back from a Recovery_Point or a trash state without overwriting newer data and without trusting damaged data.

Conditions verified:

1. The source is a Recovery_Point in state VALIDATED, or in state COMMITTED for an emergency restore. An emergency restore is labelled unvalidated and the user confirms it. No source in state RUNNING, TRANSFERRED, VERIFIED or INVALID is accepted.
2. Each restored object is read from a verified source and matches its manifest checksum. A corrupted Replica is never the source (INV-018, INV-023).
3. The restore target is an isolated location or a reconciliation area. Restore does not overwrite a newer Media_Revision. Conflicts go through `RestoreReconcile` and need the user to choose when the rule is not deterministic.
4. The restored catalog records and the restored objects form a consistent set (INV-017).
5. A restore of an asset with a Tombstone is allowed only through an explicit user command, and the Tombstone is updated in the same commit.
6. A restore from Trashed is allowed only within the retention window.
7. Restored data keeps its Privacy_Class. Hidden and Vault assets do not appear on ordinary surfaces after restore (INV-005).

Failure behavior: the catalog and the live data are unchanged. Content already written to the isolated location is kept for diagnosis and is not made visible.

### 3.6 CG-06 Recovery_Point state change

Purpose: allow each Recovery_Point transition only with the evidence that the state names. The states and transitions are in the Recovery_Point state machine of the design document.

Conditions verified, by transition:

| Transition | Evidence required |
|---|---|
| RUNNING to TRANSFERRED | All manifest objects and the catalog snapshot are written to the Backup_Repository. |
| TRANSFERRED to VERIFIED | Every manifest object was re-read from the repository and matched its checksum, and the manifest and catalog snapshot form a Consistent_Cut: same catalog revision and every referenced object present (INV-002, INV-017). |
| VERIFIED to COMMITTED | The manifest was written durably as the final atomic step of the run. |
| COMMITTED to VALIDATED | The tier's validation procedure succeeded: catalog snapshot restored to an isolated location and passing integrity and referential checks, a stratified sample restored through the production restore path with checksum match, and every referenced object has a verify-read result within the tier's maximum verification age (INV-024). |
| COMMITTED to INVALID | Validation failed or the validation deadline passed. |
| VERIFIED to INVALID | The manifest write failed. |

Additional conditions for every transition:

1. Only the transitions in the table are allowed. A skipped state is rejected.
2. A damaged or incomplete snapshot never replaces a previously verified Recovery_Point. The most recent VALIDATED point is never replaced or pruned because another point became INVALID (INV-028).
3. An asset counts as backed up only from state VERIFIED, and is reported as backed up from state COMMITTED. A TRANSFERRED point is never counted as a backup of any asset (INV-002).
4. A point is advertised as a validated recovery source only in state VALIDATED.

Failure behavior: the Recovery_Point stays in its prior state, or moves to INVALID where the table says so. The asset's reported backup status does not improve.

### 3.7 CG-07 Privacy_Class change

Purpose: apply a change of Privacy_Class (Normal, Hidden, Vault) to every surface that reads the asset, or to none.

Conditions verified:

1. The actor is the owner or is authorized by Policy. A change to or from Vault needs the step-up authentication that Policy defines.
2. The change is recorded on the asset and a `PrivacyClassChanged` event is prepared for AI, Search and Backup (X14).
3. For a change to Hidden or Vault, the asset is excluded from gallery, search, timeline, map view, AI pipeline and unencrypted backup (INV-005, INV-011).
4. For a change to Hidden or Vault, queued AI jobs for the asset are cancelled, and AI results that arrive later are discarded (INV-011).
5. For a change to Vault, the Backup and replication paths for the asset are encrypted. If an encrypted path is not available, the change is rejected.
6. A change away from Hidden or Vault does not make earlier AI-derived data visible until the user confirms.

Failure behavior: the previous Privacy_Class stays in force. If a consumer cannot apply the change, the stricter class remains in effect for that consumer until it does.

### 3.8 CG-08 Node and Device lifecycle

Purpose: change the membership or trust state of a Storage_Node or Device only in ways that keep protection at or above the policy and never create a second writer.

Triggering commands: `EnrollNodeCommand`, `DrainNodeCommand`, `CancelDrainCommand`, `DecommissionNodeCommand`, `ReplaceNodeCommand`, `RevokeNodeCommand`, `EnrollDeviceCommand`, `RevokeDeviceCommand`, `RecordExceptionCommand` (defined in [node and device lifecycle](../06-storage/node-device-lifecycle.md), sections 3 to 7).

Contracts: X8 (Authority_Epoch) and X12 (access revocation). Replica effects use the existing X3 and X4.

Conditions verified, by command group:

| Group | Conditions |
|---|---|
| Enroll (node or Device) | The one-time token is valid and unused. The node identity key was generated by the node. Mutual authentication succeeded. The user confirmed the fingerprint. The Capability_Descriptor and the full failure-domain declaration are recorded, with every claim Declared. A Policy role is assigned. No scope is granted before commit (INV-004, INV-010, INV-026). |
| Drain and decommission | The verified-Replica count of every affected asset stays at or above its tier minimum, or a recorded exception exists. A Replica is removed only after its replacement is verified. The node holds no authority at the current epoch, otherwise CG-04 must have promoted first. The last verified Replica of any object is never removed. The check runs at start, at each removal and at commit (INV-014, INV-020, INV-022). |
| Replace | The old and the new node are linked. The new node is enrolled under a new identity. Replicas are restored from verified sources or a VALIDATED Recovery_Point. The new failure-domain declaration is recorded and not inherited. An abort leaves the old node untouched. |
| Revoke (node or Device) | The actor is authorized. Revocation is immediate at the Hub and is recorded for propagation. It is never refused by the Replica rule. It triggers repair and a key-rotation request. A revoked identity is never reactivated (INV-010). |

Failure behavior: the node or Device stays in its previous state. A refusal lists each blocked object with R, M and the count. Nothing is retried silently. An audit entry is written. An audit failure blocks the commit (fail-closed).

Not covered here: the ingest commit (CG-01 only reads the Device state), tier change (CG-02), purge (CG-03), promotion (CG-04) and restore (CG-05).

### 3.9 CG-09 Annotation governance (X13)

Purpose: allow an AI annotation proposal to become a Catalog annotation only when it is current, permitted and does not override user-confirmed data.

Triggering command: `AnnotationProposalCommand` (contract X13). The user's accept or dismiss of a proposal also runs this gate.

Preconditions (checked at the Command and Policy stages):

1. The envelope is valid and the AI_Provenance is complete.
2. `processing_node` matches the assignment and is Active.
3. AI is enabled for the task.
4. The asset's Privacy_Class is Normal (INV-011).
5. For T-FACE and T-PERSON, a consent is in force.
6. The model version is current, or Policy allows older results.

Conditions verified at the gate:

1. No targeted field is user-confirmed (INV-003).
2. `source_revision` equals the asset's current Media_Revision (INV-009).
3. The field belongs to the annotation set the task may write.
4. The value is within the type and length limits.
5. The field version still matches.
6. The change never touches the Original (INV-001).

Enforcement: the stage order of [AI architecture](../09-ai/ai-architecture.md), section 7.3. The result is stored as an annotation with `author = ai` and review status `unreviewed`.

Failure behavior: the proposal is rejected and audited. A proposal that targets user-confirmed data is kept as a non-applied suggestion (A-A08). A stale, policy or verification failure is discarded. An execution failure rolls back. An audit failure blocks the commit.

Non-duplication: CG-07 handles Privacy_Class changes and the cancellation of AI jobs. CG-09 only reads the Privacy_Class.

### 3.10 Device revocation, decommissioning and replacement (decision D-03a)

Decision D-03a keeps Device revocation inside CG-08. It does not get a separate gate. This section fixes what the three terms mean for a Device and how CG-08 relates to the other gates.

#### 3.10.1 What the existing Device lifecycle defines

The Device lifecycle ([node and device lifecycle](../06-storage/node-device-lifecycle.md), section 6) has the states Enrolling, Active, Revoked and Rejected. It has two commands, `EnrollDeviceCommand` and `RevokeDeviceCommand`. It has **no Device decommission command, no Device replacement command and no Decommissioned state for a Device**. Those exist only for a Storage_Node (lifecycle sections 3 and 7). [Device identity](../08-security/device-identity.md), section 4.5, treats a replaced phone as a new Device and says the old entry is revoked by the user or left Active until the user retires it.

| Term | For a Storage_Node (defined) | For a Device (existing definition) |
|---|---|---|
| Revocation | `RevokeNodeCommand`, security action, Active or Draining to Revoked. | `RevokeDeviceCommand`, Active to Revoked. Security action or user removal. Terminal. |
| Decommissioning | `DecommissionNodeCommand` after a drain, terminal Decommissioned. | **Gap. Not defined.** |
| Replacement | `ReplaceNodeCommand` with a Replacement record. | **Gap. Not defined.** A replaced Device is a new Device (device-identity section 4.5). |

#### 3.10.2 Gap and minimal definition (flagged for Reviewer confirmation)

**Proposed, not approved. Reviewer confirmation needed (D-03b).** The proposal adds no state, no command and no gate condition. It only names two uses of the commands that already exist.

| Term | Minimal definition for a Device | Why no new mechanism is needed |
|---|---|---|
| Device decommissioning | The orderly retirement of a working Device by its owner, for example a phone that is sold. It is `RevokeDeviceCommand` with the reason recorded as `retired by user` in the audit entry. The Device ends in the existing Revoked state. | A Device holds no Replica, role or authority (lifecycle section 6, failover section 12). There is nothing to drain, so a drain step adds no safety. The refusal rule of lifecycle section 5 has no object to evaluate. |
| Device replacement | A new Device enrolled by `EnrollDeviceCommand`, and the old Device revoked or left Active by the user. No link record, no restore step and no Replacement state. | Content already ingested is deduplicated by operation identifier and checksum (INV-006). No Replica moves, and no failure-domain declaration applies to a Device. |

Until the Reviewer confirms, this document treats Device decommissioning and Device replacement as undefined for a Device, and the minimal definition above as a proposal. If the Reviewer prefers a separate Decommissioned state for a Device, that is a change to the Device lifecycle and to the Device state machine, and it needs its own amendment.

#### 3.10.3 Revocation preserves identity and audit history

1. A revoked Device identity is **never reactivated**. No command moves a Device out of Revoked. The same hardware enrolls again through `EnrollDeviceCommand` as a new Device with a new key pair and a new identifier (INV-010, lifecycle section 6.2 point 6, device-identity section 2 rule 6).
2. The registry entry of a revoked Device, its fingerprint on the revocation list and every audit entry that names it **are kept**. Revocation adds an audit entry. It never deletes or rewrites an earlier entry (section 4.2, rule 1). Audit retention follows section 4.4.
3. Revocation removes access, not data. Committed Originals and their Protection_Receipts stay (INV-014).
4. The identity stays in the registry only as Revoked, so a later request with its old credential is refused and the refusal is audited.

#### 3.10.4 Relation to CG-01 to CG-07 (no overlap)

CG-08 changes the trust state of a Device or node. The other gates change data, tiers, authority or classes. Each row shows what the other gate owns and what CG-08 does not do.

| Gate | Owns | Relation to Device revocation in CG-08 |
|---|---|---|
| CG-01 Ingest | The decision to admit a Media_Revision. Condition checks that the Device is Active at commit. | **CG-01 reads the Device state and never writes it.** CG-08 writes Revoked. An ingest that commits after the revocation committed fails CG-01 on its Active check (device-identity DI-10). CG-08 does not evaluate any ingest condition. Operations the Hub confirmed before the revocation keep their result. |
| CG-02 Tier assignment | The Protection_Tier of an asset. | Revoking a Device assigns and changes no tier. Revoking a Storage_Node may lower the verified count, which is reported as under-replication and repaired. It is not a tier change, and no tier is lowered to hide it. |
| CG-03 Deletion and purge | Tombstones, deletion and purge. | Revocation deletes nothing and creates no Tombstone. The effect that a revoked Device counts as having acknowledged all Tombstones is a rule of the deletion lifecycle, not a CG-03 condition that CG-08 checks. |
| CG-04 Promotion | The Authority_Epoch change. | A Device never holds authority, so Device revocation never needs CG-04. A node that holds authority cannot be drained or decommissioned until CG-04 has promoted. `RevokeNodeCommand` for an authority holder does not promote. The user promotes through CG-04 afterwards. |
| CG-05 Restore | Restoring content from a Recovery_Point or trash. | Revocation restores nothing. A node replacement restores Replicas through the repair path and verified sources, not through `RestoreCommand`. Restore after a loss that includes a revoked identity does not bring the identity back. |
| CG-06 Recovery_Point state | Recovery_Point transitions. | Revocation does not change a Recovery_Point. A Recovery_Point is never deleted by a decommission. |
| CG-07 Privacy_Class change | Privacy_Class changes and AI job cancellation. | Revocation does not change a Privacy_Class. The key-rotation request that follows a revocation is a request to the key management design and is not a Privacy_Class change. |

The rule for the Decision stage (section 2, rule 3) still applies. A command that touches several gate subjects runs each gate. For example, a node replacement that moves authority runs CG-08 and CG-04.

## 4. Audit entries and audit log

### 4.1 Audit entry fields

Each audit entry records one outcome of one command. The five fields required by Requirement 16.9 are marked "R16.9".

| Field | Type | Required | Content |
|---|---|---|---|
| `entry_id` | identifier | yes | Unique identifier of the entry. |
| `sequence` | integer | yes | Position in the log. It starts at 1 and increases by 1 with no gaps. |
| `command_id` (R16.9, command identity) | identifier | yes | The stable operation ID and command type. |
| `actor` (R16.9) | identifier | yes | The user, Device, Storage_Node or system component that issued the command. |
| `decision` (R16.9) | enumeration | yes | `allow` or `deny`, with the Policy rule identifier. |
| `verification_result` (R16.9) | enumeration | yes | `pass`, `fail` or `not_run` (when the command was denied before Verification), with the Commit_Gate ID and the failed condition identifiers when `fail`. |
| `timestamp` (R16.9) | UTC time | yes | Time the entry was appended, from the Governance_Kernel's clock. |
| `outcome` | enumeration | yes | `committed`, `rejected` or `failed`. |
| `authority_epoch` | integer | yes for write commands | Epoch presented with the command. |
| `subject_refs` | list | yes | Asset, revision, Recovery_Point or node references that the command affects. |
| `evidence_ref` | reference | no | Pointer to the verification evidence. |
| `prev_hash` | digest | yes | `entry_hash` of the previous entry. The first entry uses a fixed genesis value. |
| `entry_hash` | digest | yes | Digest over all other fields of this entry, including `prev_hash`. |

Rules for the content of an entry:

- An entry contains identifiers and references, not media bytes, key material or file content. A Vault asset appears by reference only.
- Free-text user data (captions, names) is not copied into the log.
- The timestamp is the order-of-record only within one log. Ordering across nodes uses the Authority_Epoch and `sequence`.

### 4.2 Append-only and tamper-evident log

1. **Append-only.** The log has one operation, append. The Governance_Kernel offers no update or delete operation on entries. A correction is a new entry that refers to the earlier `entry_id`.
2. **Hash chain.** Each entry stores `prev_hash` and `entry_hash`. The digest algorithm is an Assumption to be set in an ADR (a SHA-2 or SHA-3 family digest is expected). Changing, removing or reordering an entry breaks the chain from that entry onward.
3. **Verification.** A verification procedure recomputes the chain from the first retained entry and checks that `sequence` has no gaps. The procedure runs on a schedule set by Policy, after restore, and on demand. A break raises a high-severity health alert and the Governance_Kernel records a `log_integrity_failure` entry in a new segment. The alert names the first failing `sequence`.
4. **Segments.** The log is stored in segments. A segment is closed at a size or time limit from Policy. The first entry of a new segment stores the `entry_hash` of the last entry of the previous segment, so the chain crosses segments.
5. **Storage separation.** The log is stored on the Hub's authoritative storage and is included in each Recovery_Point (as part of the catalog snapshot), so a restore brings back the log. A copy in a Recovery_Point is an independent witness of the earlier chain.
6. **Fail-closed.** If an entry cannot be appended, the command is not reported committed (stage 7 of section 2).
7. **Access.** Reading the log needs an administrator role. No role can write to it except the Governance_Kernel itself. Observability reads it read-only.

Limits of this design. Tamper-evidence detects changes. It does not prevent them, and it does not detect the removal of the newest entries together with the matching storage state, or a full rewrite of the log by someone who controls the Hub and can recompute every hash. Recovery_Point copies of the log narrow this gap because they hold earlier chain heads that the live log must match.

### 4.3 External anchoring

The MVP does not require external anchoring of the log. No third-party timestamping service, public ledger or off-site witness is needed for any MVP acceptance criterion. Anchoring of chain heads to an external witness can be added after the MVP. It needs an ADR and does not change the entry format, because `entry_hash` is already the value to anchor.

### 4.4 Retention rule

1. Audit entries are kept for as long as the longer of: the retention period set in Policy (default 7 years, an Assumption with low confidence, to be confirmed by the user at setup), or the life of the asset that the entry refers to plus the retention of the oldest Recovery_Point that contains the asset.
2. Entries are never deleted one by one. Expiry removes a whole closed segment, oldest first, and only when every entry in it is past its retention.
3. Before a segment is removed, the Governance_Kernel appends a `segment_retired` entry in the current segment. It records the sequence range, the last `entry_hash` of the retired segment and the retirement time. The chain stays checkable because later entries keep their `prev_hash` values and the retired segment's last hash is recorded.
4. Entries about a purge (CG-03) are kept for the same period as other entries. They contain references only, so they do not hold purged content.
5. A segment is not removed while a Recovery_Point restore, an open repair or a dispute that the user has flagged refers to it.
6. The retention period and the segment limits are Policy values. Their defaults are Assumptions and are recorded in the assumptions log.

## 5. Traceability

| Requirement | Where addressed |
|---|---|
| 16.1 | Section 2 (stages, inputs, outputs, failure behavior) |
| 16.2 | Section 3 (gates CG-01 to CG-09 and their conditions; CG-08 and CG-09 added by AM-15) |
| 29.1, 15.11 | Sections 3.8 and 3.10 (CG-08, Device lifecycle and revocation) |
| 14.5 | Section 3.9 (CG-09, annotation governance) |
| 16.9 | Section 4.1 (audit entry fields) |
| 16.10 | Sections 4.2 to 4.4 (append-only, tamper-evident, retention, no external anchoring in the MVP) |

## 6. Open items

- The digest algorithm for the audit hash chain, and the default segment size and retention values, are Assumptions to be confirmed by an ADR and recorded in the assumptions log.
- Step-up authentication for Vault changes (CG-07) depends on the security design in `docs/08-security`.
- The Protection_Tier values and retention windows that CG-02 and CG-03 refer to come from the tier table in `docs/06-storage`.
- **D-03b (Reviewer confirmation):** the Device lifecycle defines no Device decommissioning and no Device replacement. Section 3.10.2 proposes a minimal definition that reuses `RevokeDeviceCommand` and `EnrollDeviceCommand`. It is not approved.
- Invariant references in this document are by identifier. They are linked to `invariants.yaml` when that file exists.
