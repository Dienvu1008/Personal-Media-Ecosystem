# Node and Device Lifecycle

| Field | Value |
|---|---|
| Title | Node and Device Lifecycle |
| Status | Draft |
| Version | 0.1.1 |
| Last updated | 2026-11-30 |
| Linked requirements | [R29](../../.kiro/specs/personal-media-ecosystem/requirements.md) (29.1, 29.2, 29.3, 29.4, 29.5), [R10](../../.kiro/specs/personal-media-ecosystem/requirements.md) (10.9, 10.14, 10.15) |

## 1. Scope and reading rules

This document defines how a Storage_Node and a Device join, change and leave the Ecosystem without lowering data protection. It gives the lifecycle states (sections 2 and 6), the Governance_Kernel commands that move a node or Device between states (sections 3 and 6), how a new node is authenticated and what trust it receives (section 4), the refusal rule for a removal that would fall below the Protection_Tier minimum (section 5), the hardware replacement procedure with a new failure-domain declaration (section 7) and the Data_Preservation_Guarantee for node replacement and for each Operating_Mode transition (section 8).

It builds on these documents and does not repeat them:

- [Storage architecture](./storage-architecture.md): node roles, Capability_Descriptor, tier table (section 6), failure-domain declaration (section 7) and recorded exceptions (section 7.4).
- [Replication, integrity and storage health](./replication-integrity-health.md): the last-verified-Replica rule (section 7), verified-source repair (section 6) and the priority repair queue (section 8.4).
- [Authority, failover and split-brain prevention](./failover.md): manual promotion (section 5.3), rejoin quarantine (section 9) and Backup_Repository lineage (section 11).
- [Operating modes](../02-architecture/operating-modes.md): the mode transitions and their guarantee (section 4).
- [Governance Kernel and Commit Gates](../03-governance/governance-kernel.md): the command pipeline and audit entries.

Conventions:

- A command named here is a Governance_Kernel command. It passes the pipeline stages command, policy, decision, execution, verification, commit and audit. A rejected or failed command is also audited.
- The node trust model (Requirement 15.3) is written in the security documents, which are planned (`docs/08-security/node-trust.md`) and not yet linked. This document states what the lifecycle needs from that model (section 4) and leaves the definition of node classes and trust scopes to it. Items that depend on it are marked **Pending node trust model**.
- Every numeric value is an **Assumption** with an identifier (`A-Lnn`) and a confidence level. Section 10 lists them.
- This document is design only. It specifies behavior, not code.

## 2. Storage_Node lifecycle states

```mermaid
stateDiagram-v2
    [*] --> Enrolling
    Enrolling --> Rejected: authentication or declaration fails, or enrollment token expires
    Enrolling --> Active: authenticated, declaration recorded, trust granted per node trust model
    Active --> Draining: drain requested
    Draining --> Active: drain cancelled, nothing removed that the tier still needs
    Draining --> Decommissioned: no Replica, role or authority remains, gate passed or exception recorded
    Active --> Revoked: lost, stolen or compromised
    Draining --> Revoked: lost, stolen or compromised
    Rejected --> [*]
    Decommissioned --> [*]
    Revoked --> [*]
```

`Rejected` and the cancel transition from Draining to Active are additions to the design diagram. `Rejected` records a failed enrollment so the audit log shows why the node never became Active. The cancel transition lets the user stop a drain; it deletes nothing, because a drain only removes a Replica after its replacement verifies (section 5.3).

| State | Meaning | What the node may do | Counts toward Replica count |
|---|---|---|---|
| Enrolling | Identity is being authenticated and the declaration recorded. | Nothing. No read, write or decrypt scope. | No |
| Active | Authenticated, trusted for the scopes its Policy roles need. | Roles assigned by Policy (storage-architecture section 2). | Yes, for Replicas in state HEALTHY |
| Draining | Being emptied. Existing Replicas are still served and still counted until each is replaced. | Serves reads and repair-source requests. Takes no new placements. Writes only the handover of authority it already holds. | Yes, until a Replica is removed |
| Decommissioned | Emptied and retired in good order. Terminal. | Nothing. Its credentials and trust are withdrawn. | No |
| Revoked | Withdrawn for security reasons. Terminal. | Nothing. Every channel rejects it. | No, from the moment of revocation |
| Rejected | Enrollment did not complete. Terminal. | Nothing. | No |

A terminal state is never left. Hardware that returns after Decommissioned or Revoked enrolls again as a new node with a new identity (section 4). A node that is only offline is not in a lifecycle state of its own. It stays Active, the health model reports it as unreachable, and its Replicas stop counting as verified after the offline grace of the replication document (section 8.1, A-137).

## 3. Storage_Node commands

| Command | From state | To state | Gate | Result when the gate fails |
|---|---|---|---|---|
| `EnrollNodeCommand` | none | Enrolling, then Active | Section 4 (authentication, declaration, trust grant) | Node ends Rejected. No scope was granted. |
| `DrainNodeCommand` | Active | Draining | Section 5 (refusal rule), checked as a preview at start and again at each removal | Node stays Active. The refusal names the blocked objects. |
| `CancelDrainCommand` | Draining | Active | None beyond Policy validity | Not applicable |
| `DecommissionNodeCommand` | Draining | Decommissioned | Section 5, and the end conditions of section 3.2 | Node stays Draining. |
| `ReplaceNodeCommand` | Active, or unreachable Active | The old node ends Decommissioned or Revoked, a new node ends Active | Section 7 | The Replacement record is Aborted. Nothing is removed from the old node. |
| `RevokeNodeCommand` | Active or Draining | Revoked | Authorization only. It is a security action and the refusal rule does not apply (section 3.4). | Not applicable |
| `RecordExceptionCommand` | Not a state change | An exception record | Storage-architecture section 7.4 and the limits of section 5.4 | No exception exists. The gate keeps refusing. |

Every command writes an audit entry with the node identifier, the command, the outcome, the Authority_Epoch where authority changed, and for gate decisions the list of objects that were counted and the list that blocked the command.

### 3.1 Drain

`DrainNodeCommand` moves an Active node to Draining and starts the removal of its Replicas, roles and authority in this order.

1. **Preview.** The kernel evaluates the refusal rule (section 5) for every Stored_Object that has a Replica on the node and reports the result. If any object blocks the command, the command is refused and the node stays Active, unless a recorded exception covers it.
2. **Stop new placement.** The node receives no new Replicas and no new role from this point.
3. **Hand over authority.** If the node holds an Authority_Domain, authority moves first, by a new Authority_Epoch, under the manual promotion command of failover section 5.3. A draining node that is reachable confirms its own demotion. The drain does not continue past this step while the node still holds authority. A Policy that would leave a domain without an authority is rejected (operating-modes section 4.1).
4. **Move Replicas.** For each Stored_Object, a new Replica is created on another node, verified and only then is the old Replica removed (section 5.3). Order follows the priority repair queue, so assets nearest their minimum move first.
5. **Hand over other roles.** A Backup_Repository host hands the repository over under failover section 11.3. A Witness role is reassigned by Policy before the node leaves, and the topology must still meet the witness rules of failover section 10.1.
6. **Report.** The drain reports progress and the Time_At_Risk it adds, which is zero when each removal follows a verified replacement.

If no placement exists for an object (no other node has room, or none is independent enough), the drain stops at that object, lists it, and waits. It never removes the Replica to make progress.

### 3.2 Decommission

`DecommissionNodeCommand` completes a drain. It is accepted only when all of these hold.

1. The node holds no Replica that the kernel still needs, no Authority_Domain and no role that Policy still assigns to it.
2. The refusal rule holds for the node's remaining Replicas, or an exception covers them (section 5).
3. No Backup_Repository on the node is the only holder of a Recovery_Point (failover section 11.3). Recovery_Points are never deleted by a decommission (operating-modes section 4.2, rule 2).

At commit the kernel withdraws the node's credentials and trust, closes its channels, removes it from the Policy and records the final audit entry. Bytes left on the node's media after a drain are not Replicas and are not counted. The kernel does not erase the media. It tells the user that the media still hold copies and what is on them, so the user can erase them or keep them as a salvage source (section 7.4).

### 3.3 Decommissioning an unreachable node

A node that has failed cannot be drained. `DrainNodeCommand` is still the first step, and the kernel evaluates it against the Replicas that count as verified now. Replicas on an unreachable node past its offline grace do not count, so removing the node does not lower the verified count and the refusal rule does not block it. One case is blocked. If the node is the only known holder of any Replica of a Stored_Object (no verified Replica of that object exists elsewhere), the command is refused unless an exception is recorded. The node may come back, or the object may be recoverable from the disk. Removing the node would abandon that last copy (design decision, see also the last-verified-Replica rule in the replication document, section 7).

### 3.4 Revoke

`RevokeNodeCommand` is the response to a node that is lost, stolen or suspected of compromise.

1. It takes effect at once. Trust and credentials are withdrawn, every node and Hub rejects the node's channel, and the node's Replicas stop counting as verified at the moment of revocation.
2. It cannot be refused by the Replica rule. A security action must not wait for spare capacity. The consequence is handled afterwards: the affected assets show as under-replicated, the alert and Time_At_Risk of the replication document (section 8) apply, and the priority repair queue restores the count from verified sources.
3. If the node held authority, the user promotes another node under failover section 5.3. A revoked node cannot confirm demotion, so the promotion needs the recorded attestation that the node is lost or fenced. Receivers also reject the old epoch, so a stolen node that is powered on later cannot write to any other node.
4. A revoked node is never rejoined and never reconciled. The rejoin quarantine of failover section 9 does not apply, because the node is not allowed back.
5. Revocation does not delete data on other nodes (INV-014). Whether data on the stolen node stays protected depends on encryption at rest (tier-table row 10) and on key rotation for the keys that node held. Key rotation is defined in the key management document (planned, `docs/08-security`). **Pending node trust model.**

## 4. Enrollment, authentication and trust (Requirement 29.2)

A new node starts with no trust. It gains scopes only through authentication, a recorded declaration and a Policy role. The steps below apply to `EnrollNodeCommand`. The authentication method and the definition of node classes and trust scopes belong to the node trust model. **Pending node trust model.**

### 4.1 Enrollment steps

| Step | Behavior | If it fails |
|---|---|---|
| 1. Initiate | The user starts enrollment on an Active Hub, or on the first node when none exists (Mode A to B). The kernel issues a one-time enrollment token bound to the intended role set and valid for a short period (A-L01). | No token, no enrollment. |
| 2. Identity | The new node generates its own key pair. The private key never leaves the node. The node presents the public key and the token. | Token reuse, expiry or mismatch of role set rejects the enrollment. |
| 3. Mutual authentication | The Hub and the node authenticate each other over the encrypted channel that all nodes use (tier-table row 14). | Failed authentication rejects the enrollment. |
| 4. Human confirmation | The Hub shows the node's key fingerprint. The user confirms that it matches the one shown on the new node. This guards against a different device answering at the same address. | No confirmation, no enrollment. |
| 5. Record descriptor | The node's Capability_Descriptor is recorded. Every capability starts Unverified unless a test record exists (storage-architecture section 3.1). | A node that reports no descriptor cannot receive a role that needs a capability. |
| 6. Record declaration | The failure-domain declaration of storage-architecture section 7.1 is recorded, with all six dimensions filled. Each claim starts Declared. The Hub marks a claim Verified only where it holds the accepted evidence of section 7.2 of that document, for example distinct volume and machine identities reported by the node. | An incomplete declaration, with any dimension left blank, keeps the node in Enrolling. |
| 7. Assign roles | Policy assigns the roles. A role is never implied by a device type, and enrollment never grants authority (operating-modes sections 2 and 6). A Policy that gives write authority for one domain to two nodes is rejected (operating-modes section 7). | The node stays Active with no roles, or is not made Active. |
| 8. Grant trust | The kernel grants the read, write and decrypt scopes that the assigned roles need and that the node trust model allows for the node class. | A scope outside the node class is not granted. |
| 9. Commit | The node moves to Active. The audit entry lists the identity fingerprint, the roles, the scopes and the declaration. | The node ends Rejected. |

### 4.2 What trust a new node receives

- A node is Enrolling with no scope until step 9. Active does not mean authoritative.
- The first scope is the least needed by its roles. A Replica node receives write scope for object bytes and read scope for verification and repair. It receives decrypt scope only where its role needs it and the node trust model allows it. Vault content follows the Vault rules, and key custody is not granted by node role alone (storage-architecture section 6.3, rule 3).
- A Replica written by the new node is HEALTHY only after verification (INV-013). A new node adds to the count only as Replicas verify.
- A Device never receives a Storage_Node role by enrolling. It is a client and holds no lease (failover section 12).
- A node enrolled on hardware that was a node before is a new node. It receives a new identity and a new declaration. The old identity stays Decommissioned or Revoked.

## 5. Refusal rule below the tier minimum (Requirement 29.3)

> **The Governance_Kernel refuses `DrainNodeCommand` and `DecommissionNodeCommand` if the command would reduce the verified Replica count of any asset below the minimum of its Protection_Tier, unless a recorded exception exists.**

### 5.1 Evaluation

For a node N and each Stored_Object that has a Replica on N:

1. Let `R` be the number of verified Replicas of the object on nodes other than N. A Replica on another node that is itself Draining counts only until it is removed, so the kernel evaluates the removal of several nodes together and not one at a time.
2. Let `M` be the tier minimum for each asset that uses the object (tier-table row 1, minimum value). If several assets share the object, the highest `M` applies.
3. The command is **refused** for that object when `R < M` and N holds a Replica that counts today as verified. It would reduce the count below the minimum.
4. The command is also refused when `R = 0`, whatever `M` is. This is the last-verified-Replica rule ([replication document, section 7](./replication-integrity-health.md#7-the-last-verified-replica-rule-requirement-109)) and no exception removes it.
5. Backup copies and Recovery_Points are not Replicas and do not raise `R` (replication document, section 7).

A refusal lists, for each blocked object: the object, the asset and its tier, `R`, `M` and the count at the time of evaluation. The refusal is not retried silently (replication document, section 7.2, rule 5).

### 5.2 What the rule does not check

The rule is about the verified Replica count. A removal can also weaken spread, for example by taking away the only Replica at a second site. This does not cause a refusal. The preview shows the compliance state of each affected asset before and after, derived from Verified claims only (storage-architecture section 7.3), so the user sees the loss of spread before confirming. The rule does not refuse a removal that leaves an asset at or above the minimum count.

### 5.3 Check at start and at execution

The check runs three times, as the last-verified-Replica rule requires (replication document, section 7.2).

1. At `DrainNodeCommand`, as the preview.
2. For each Replica removal during the drain, against the Replica set at that moment. A Replica set that changed in between fails the check. Removals of Replicas of one object are serialized.
3. At `DecommissionNodeCommand`, for the Replicas still on the node.

A Replica is removed only after its new Replica is verified. The drain adds a Replica first and removes second. If a placement fails, the old Replica stays.

### 5.4 Recorded exceptions

An exception is the only way to proceed with a removal that the rule refuses. It uses the record of storage-architecture section 7.4 (identifier, scope, claim, reason, residual risk, approver, expiry and review action) and is issued by `RecordExceptionCommand`.

| Tier | May the exception cover a Replica count below the minimum? | Expiry limit (tier-table row 18) |
|---|---|---|
| Standard | Yes, for the minimum. Never to zero verified Replicas. | 90 days |
| Important | Only down to 2 verified Replicas. The count may not fall below 2 by exception. | 60 days |
| Critical | No. The Replica count and the backup requirement may not be excepted. | Not applicable |

Rules:

1. An exception names the node, the objects or assets it covers and the command it allows. An exception for one drain does not cover another command.
2. No exception allows the removal of the last verified Replica of an object (section 5.1, step 4).
3. While an exception is active, the compliance report marks the covered assets as counted by exception and shows the residual risk. They are not reported as fully protected (storage-architecture section 7.4, rule 2). Time_At_Risk is measured as normal.
4. At expiry the review action runs: restore the count or renew the exception, within the limit above.
5. For a Critical asset the way forward is to add a node first (section 3.1) and drain after, or to lower the tier by `AssignTierCommand`, which has its own gate (CG-02, governance-kernel section 3.2).

## 6. Device lifecycle (Requirement 29.1)

A Device is a client of the Hub or authority node. It is never a Storage_Node, a lease holder or an authority (failover section 12).

```mermaid
stateDiagram-v2
    [*] --> Enrolling
    Enrolling --> Rejected: authentication fails, pairing is not confirmed or token expires
    Enrolling --> Active: authenticated, trust granted per node trust model
    Active --> Revoked: lost, stolen or removed by the user
    Revoked --> [*]
    Rejected --> [*]
```

| State | Meaning |
|---|---|
| Enrolling | Pairing in progress. No sync session, no read scope. |
| Active | Paired. May open sync and ingest sessions within its scopes. |
| Revoked | Withdrawn. Terminal. It cannot open a session (INV-010). |
| Rejected | Pairing did not complete. Terminal. |

### 6.1 `EnrollDeviceCommand`

1. **Initiate.** The user starts pairing on an Active Hub. The Hub issues a one-time pairing token valid for the period of A-L01.
2. **Identity and authentication.** The Device generates its own key pair, presents the public key and token, and the Hub authenticates it over the encrypted channel. The same fingerprint confirmation as for a node (section 4.1, step 4) applies.
3. **Trust.** The Device receives the scopes of its Policy role and its node class under the node trust model: ingest, sync and read of the content the user permits. It receives no decrypt scope for Vault content by default. **Pending node trust model.**
4. **Record.** The Hub records the Device identity, its Maximum_Offline_Period (deletion lifecycle document, section 3) and its scopes. The audit entry names the Device.
5. **Result.** The Device is Active. Enrolling a Device does not change any Replica count and has no Protection_Tier effect. The Device's local assets are protected only when a Protection_Receipt exists ([device synchronization and ingestion](../05-synchronization/device-sync-and-ingestion.md)).

### 6.2 `RevokeDeviceCommand`

1. The Hub marks the Device Revoked. The effect is immediate at the Hub and takes effect at every Storage_Node once the revocation reaches it (A-L02). An open session ends at its next checkpoint boundary, and the Device may not open another (INV-010).
2. A revoked Device that reconnects stays excluded. It is not treated as an old Device that must reconcile ([offline operation](../05-synchronization/offline-versioning-migration.md), section 3.2, row on Device pairing or revocation).
3. Revocation removes no committed data from the Hub or from any node. Originals that the Device ingested and that have a Protection_Receipt stay protected. Content that exists only on the revoked Device and was never ingested is not protected by the Ecosystem, and the user is told which items had no Protection_Receipt at the time of revocation, when the Hub knows them.
4. Keys and tokens that the Device held are withdrawn. Where the Device held decrypt scope for any content, the key management design decides what is rotated. **Pending node trust model.**
5. A revoked Device counts as having acknowledged all Tombstones, so it no longer blocks Tombstone expiry (deletion lifecycle document, section 4, rule 4).
6. A revoked identity is never reactivated. The same hardware enrolls again under `EnrollDeviceCommand` as a new Device, and its upload of content already in the Catalog is deduplicated by operation identifier and checksum (INV-006).

## 7. Hardware replacement (Requirement 29.5)

`ReplaceNodeCommand` replaces a node that has failed or that the user is swapping. It is a plan, not a state. It links an old node and a new node and runs the steps below. Its record has the states Planned, Enrolling, Restoring, Verified, Retiring, Completed and Aborted. An abort leaves the old node's Replicas, roles and credentials untouched.

### 7.1 Procedure

| Step | Behavior | Rule |
|---|---|---|
| 1. Plan | The user names the old node and the new hardware. The kernel records whether the old node is reachable and lists the objects that the old node held. | The list is the target of the restore. |
| 2. Enroll the new node | `EnrollNodeCommand` runs in full (section 4). The new node is a new identity. | It does not inherit the old node's trust, descriptor or declaration. |
| 3. New failure-domain declaration | The user declares all six dimensions for the new node: disk, host, power, site, administrative credential and provider account where it applies. Every claim starts Declared. The kernel records evidence for the claims it can verify (storage-architecture section 7.2). | The old node's claims are not copied. A replaced disk or host is a component change, and the claims that depended on it revert to Declared (storage-architecture section 7.2, rule 2). |
| 4. Roles and authority | Policy assigns the old node's roles to the new node. If the old node held an Authority_Domain, authority moves by a new Authority_Epoch under failover section 5.3. | A failed node cannot confirm demotion. The user records the attestation that it is powered off or fenced. If it is reachable and has not confirmed, the promotion is refused. |
| 5. Restore Replicas | For each object on the list, a Replica is created on the new node from a **verified source** and is verified. Sources, in order: a verified Replica on another node, then a VALIDATED Recovery_Point (replication document, sections 6.2 and 6.4). | A copy read from the old node's salvaged disk is a source only after its checksum verifies. Verification makes it a new Replica. It is not trusted because it was the old node's. |
| 6. Count | The restore proceeds by the priority repair queue. The Replica count of each object returns to its pre-failure value only as the new Replicas reach HEALTHY. | The restore does not create an unverified Replica. Objects with no verified source are reported as unrecoverable, and the user is told. They are not marked healthy. |
| 7. Compliance | The kernel re-evaluates every affected asset using Verified claims only. Where the new node's claims are Declared, spread requirements may show below target or below minimum, and the report says which claims were not counted. | A replacement that lowers compliance is not refused. It is reported, and the user may verify the claims or record an exception (storage-architecture section 7.4). |
| 8. Retire the old node | When the restore reaches the pre-failure count, `ReplaceNodeCommand` retires the old node: `DecommissionNodeCommand` if it is intact, `RevokeNodeCommand` if it is lost, stolen or suspected of compromise. A failed but trusted node is decommissioned as in section 3.3. | A swap of a working node follows add first, remove second. The old node is drained after the new node's Replicas verify, so the count is never below the pre-swap value. |
| 9. Complete | The Replacement record is Completed and the audit entry lists the old and new identity, the objects restored, the sources used, the unrecoverable objects and the new declaration. | |

### 7.2 Order for a failed node

1. The failed node's Replicas stop counting as verified after the offline grace. The affected assets are under-replicated, so the alert and the Time_At_Risk clock apply as soon as the count is below the minimum (replication document, section 8). Replacement shortens that time. It does not wait for new hardware to start repair from other nodes: the repair queue already creates Replicas on surviving nodes when capacity exists.
2. If surviving nodes have room, the user may choose to repair first and add the new node afterwards, which is a normal `EnrollNodeCommand` and a Policy change, not a replacement.
3. If the failed node was the only holder of an object's Replica, the restore uses a VALIDATED Recovery_Point, or the salvaged disk after verification, or reports the object as lost.

### 7.3 Failure-domain declaration for the new node

The declaration record is the one of storage-architecture section 7.5. For the new node it also records:

| Field | Content |
|---|---|
| Replaces | Identifier of the old node |
| What changed | Which dimensions differ from the old node (for example same site, new host and disk) |
| Independence from the surviving Replicas | For each dimension, whether the new node differs from the nodes that hold the object's other Replicas. A new node placed in the same host, power circuit, site or credential set as another Replica gives no independence in that dimension. |
| Status per claim | Declared or Verified, with evidence identifier and expiry, as for any declaration |

### 7.4 Salvaged media

Disks from a decommissioned or failed node may still hold Replicas. They are an optional source for step 5. They are never mounted back as a node by copying files. A salvaged disk joins only through enrollment of a node that presents it as storage, and every object on it is verified before it counts. An object on it that no Catalog entry explains is quarantined and never deleted automatically (Property 20, INV-014).

## 8. Data_Preservation_Guarantee (Requirement 29.4)

The guarantee is the one defined for mode transitions: **no Original and no committed metadata is lost or made unreachable** (operating-modes section 4.2). This section applies it to the lifecycle commands, so the mode transitions and node replacement use one rule set.

### 8.1 Mode transitions and the commands they use

| Transition | Lifecycle commands used | Guarantee in terms of these commands |
|---|---|---|
| A to B | `EnrollNodeCommand` (Hub), `EnrollDeviceCommand` | The Device keeps its local copy until the Hub verifies every Original. Authority moves by a new epoch. |
| B to C | `EnrollNodeCommand` for each added node | Nothing is removed. New nodes add Replicas that count only after verification. |
| C to D | `EnrollNodeCommand` for NAS, Storage_Target hosts or Witness, then Policy | Existing Replicas stay. New roles add copies. |
| D to C | `DrainNodeCommand`, `DecommissionNodeCommand` | The refusal rule of section 5 applies. Authority held by a leaving node is handed over first. |
| C to B | `DrainNodeCommand`, `DecommissionNodeCommand` | The Hub holds a verified copy of every Original and the Catalog before any other node leaves. The refusal rule applies to each node. |
| B to A | `DrainNodeCommand` on the Hub, with user confirmation | The Hub's copy is kept until the Device verifies its copy. The user is told the count falls and Time_At_Risk grows. A tier minimum of 2 or more is excepted only through section 5.4. |

The preconditions, procedures and common rules of each transition (verified before removed, backups stay, authority moves by epoch, rollback, audit) are in [operating modes, section 4](../02-architecture/operating-modes.md#4-mode-transitions-requirements-24-294) and apply without change.

### 8.2 Node replacement

| Case | Guarantee |
|---|---|
| Replace a working node (swap) | The old node's data stays on it until every Replica of every object verifies on the new node (or on others, to at least the pre-swap count). The Catalog and Backup_Repository roles move under their own handover rules. No object is below its pre-swap verified count at any time. |
| Replace a failed node | Nothing on the surviving nodes or in Recovery_Points is deleted or altered. The count is restored from verified sources. An object whose only source was the failed hardware is reported as unrecoverable. The guarantee cannot restore a copy that no source holds. It guarantees that the procedure loses nothing further and does not hide the loss. |
| Replace a lost or stolen node | As for a failed node, plus section 3.4. Data on the stolen node is protected only by encryption at rest and key rotation. |
| Replace a node with a different role set | The roles move by Policy, with the one-writer-per-domain check. A role is never left without a holder during the replacement. |

### 8.3 Rollback

A failed or aborted lifecycle command returns the system to the state before it. A partial Replica on the new node is marked and left for cleanup. It is not used as a source until it verifies (operating-modes section 4.2, rule 4).

## 9. Failure and edge cases

| Case | Behavior |
|---|---|
| The new node loses power in the middle of the restore | The Replacement record stays Restoring. Verified Replicas stay. Unverified ones are discarded or re-verified on restart. The old node is not retired. |
| The drain target node goes offline during a drain | The drain pauses. Replicas already moved stay. Its remaining Replicas stop counting after the offline grace. The user may wait, or continue under section 3.3. |
| A second node fails during a restore | The verified count is recomputed. The refusal rule applies to any further removal. The priority queue moves the assets nearest or below their minimum first. |
| An old node returns after `ReplaceNodeCommand` completed | It is Decommissioned or Revoked and has no trust. It is rejected at the channel. Its media can enter only as salvage (section 7.4). |
| Two drains at once | The refusal rule evaluates both together (section 5.1, step 1). Two drains that each pass alone but together breach the minimum are refused. |
| A tier is raised during a drain | The new minimum applies to the next removal check. A removal already completed stays. The kernel stops further removals that now breach the new minimum. |
| The user tries to enroll a node with a blank declaration dimension | The node stays Enrolling until the declaration is complete (section 4.1, step 6). |
| Enrollment token reused or expired | The enrollment is Rejected and audited. A new token is needed. |

## 10. Assumptions

| ID | Assumption | Value | Confidence | Revisit when |
|---|---|---|---|---|
| A-L01 | Validity of the one-time enrollment or pairing token | 15 minutes | Low | The pairing flow is prototyped and the time a user needs is measured |
| A-L02 | Time for a revocation to reach every reachable Storage_Node | 60 seconds | Low | The benchmark plan measures control-channel latency in a multi-site setup |
| A-L03 | A drain with no progress is reported as stalled to the user | 24 hours | Low | Drain throughput is measured in the Capacity_Model |

The offline grace of 4 hours (A-137) and the tier values (A-101 to A-119) are defined in the replication and storage architecture documents and are used here unchanged. The Reviewer decision on DD-01 on the tier table applies to this document through them.

## 11. Open items

| Item | Owner | Reason |
|---|---|---|
| Node trust model: node classes, trust scopes, authentication method, key rotation after revocation | Security documents (`docs/08-security`, planned) | Sections 3.4, 4 and 6. Requirement 15.3. |
| **Closed (2026-11-30).** The Commit_Gate for the node and Device lifecycle is **CG-08**, in [governance kernel](../03-governance/governance-kernel.md) section 3.8 (adopted by AM-15). Section 5 defines the refusal conditions it enforces. | Governance document owner | Device revocation stays inside CG-08 (D-03a). **Open, flagged for Reviewer (D-03b):** this document defines no Device decommissioning and no Device replacement. Kernel section 3.10.2 proposes a minimal definition. |
| Registration of A-L01 to A-L03 | Assumptions log owner | Section 10. See the [assumptions log](../10-validation/assumptions-log.md). |
| Revocation latency for an offline Device and for a Storage_Node that is unreachable | Security documents | A revocation reaches an offline party only when it reconnects. The Hub rejects it then (section 6.2). |

## 12. Requirement coverage

| Requirement | Where addressed |
|---|---|
| 29.1 States and commands for node enroll, drain, decommission and replace, and for Device enroll and revoke | Sections 2 and 3 (node), section 6 (Device), section 7 (replace) |
| 29.2 Authentication and trust of a new node, using the node trust model | Section 4, with the dependency on the node trust model in sections 1 and 11 |
| 29.3 Refusal below the tier minimum unless a recorded exception exists | Section 5 |
| 29.4 Data_Preservation_Guarantee per mode transition and node replacement | Section 8 |
| 29.5 Replacement restores Replica count from verified sources and records the new Failure_Domain declaration | Section 7 |
