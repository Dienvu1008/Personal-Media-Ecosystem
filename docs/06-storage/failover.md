# Authority, Failover and Split-Brain Prevention

| Field | Value |
|---|---|
| Title | Authority, Failover and Split-Brain Prevention |
| Status | Draft |
| Version | 0.2.0 |
| Last updated | 2026-11-30 |
| Linked requirements | [R11](../../.kiro/specs/personal-media-ecosystem/requirements.md) (11.1 to 11.17) |

## 1. Scope and reading rules

This document defines who may write, how write authority moves between nodes, and how the design stops two nodes from accepting conflicting writes. It builds on the roles, Capability_Descriptors and topologies A to F of the [storage architecture](./storage-architecture.md), the role and Policy rules of the [operating modes](../02-architecture/operating-modes.md) and the authority assignment of the [domain model](../02-architecture/domain-model.md#41-authoritative-data-assignment).

Terms (Authority_Domain, Authority_Epoch, Split_Brain, Fenceable, Witness, Operating_Mode) are defined in the [glossary](../02-architecture/glossary.md).

Conventions:

- Every numeric value is an **Assumption** with an identifier (`A-F01` and following) and a confidence level. Section 14 lists them. None is measured yet. Each is revised when the benchmark plan provides data.
- "Verified" for a capability has the meaning of the [storage architecture, section 3.1](./storage-architecture.md#31-capability_descriptor). An Unverified capability is treated as Not supported.
- This document is design only. It specifies behavior, not code.
- Invariants this document relies on: INV-019 (write authority needs an explicit transition), INV-021 (no two conflicting write leases, including the receiver-side epoch check formerly numbered INV-031), INV-022 (a stale primary never overwrites a promoted node), INV-014 (node failure never deletes verified Replicas elsewhere). They are defined in `docs/03-governance/invariants.yaml`.

## 2. Mechanisms in one place

| Mechanism | What it is | What it prevents | What it cannot do |
|---|---|---|---|
| Authority_Epoch | A number per Authority_Domain that only increases. Carried on every write command. | A stale holder's write being accepted by any receiver that has seen a higher epoch. | It does not stop a stale holder from writing to a receiver that has not yet seen the new epoch, or to a receiver that cannot enforce epochs. |
| Fencing | Making the previous authority unable to write: power off, network isolation, credential revocation, or epoch enforcement at every receiver. | The previous authority writing after promotion. | A claim of fencing without a record is not fencing. |
| Lease | A time-limited grant of the authority role to one node. Renewed by the holder. | An isolated holder writing forever. A holder that cannot renew stops by itself. | Leases rely on bounded clock rate drift. They never replace the epoch check. |
| Quorum | A majority of voters (Storage_Nodes holding a vote, plus a Witness) agreeing on a promotion and its epoch. | Two partitions each promoting themselves. | Quorum needs at least three voters. It does not fence a minority holder. |
| Witness | A voter that stores no media and holds no authority. | The tie in a two-node deployment. | It does not hold data. It adds one more thing that can fail. |
| Manual attestation | A recorded human statement that the previous authority is powered off or isolated, or the previous authority's own confirmation of demotion. | Promotion while the old authority is still writing. | A false attestation. The record names the operator so that the error is traceable. |

The Governance_Kernel owns every authority transition. Storage_Nodes enforce epochs when they receive writes. No other component grants or moves authority (INV-019).

## 3. Authority model (Requirement 11.1)

Authority is per Authority_Domain, not per node. Different domains may have different holders. A Policy names the holder of each domain. A Policy that names two holders for one domain is rejected before activation ([operating modes, section 7](../02-architecture/operating-modes.md#7-one-writer-per-authority_domain-requirement-25)). A NAS has no inherent authority and holds authority only through Policy.

### 3.1 Authoritative node per Authority_Domain

| Authority_Domain | Holder | Standby or other nodes | Epoch scope |
|---|---|---|---|
| Catalog (assets, revisions, tier, Privacy_Class, Tombstones, audit log) | The single Catalog authority node. | The Catalog standby receives consistent Catalog revisions and cannot write until promoted. | One Catalog Authority_Epoch. |
| Security (identity: Device identities, credentials, revocation list) | The node holding the identity store epoch. Assumed to be the Catalog authority node in single-Hub topologies (domain model, confidence medium). | Standby copy, same rule as Catalog. | Identity Authority_Epoch. In single-Hub topologies it advances together with the Catalog epoch. |
| Media objects (Stored_Object bytes and Replica records) | Each Storage_Node writes only its own local Replicas, under a placement decision from the Governance_Kernel. The Policy names the node that issues placement decisions (the media object authority). | Replica nodes accept writes only for placements assigned to them under the current media-objects epoch. | Media-objects Authority_Epoch. |
| Backup_Repository writer lineage (one domain per repository) | The single backup writer of that repository. | Any other node is a reader or a restore source. | Repository lineage epoch (section 11). |
| Security (keys) | The key custodian of the key-management document. The Policy names it. | None writes. | **Proposed, pending Reviewer decision** (see section 3.1.1). Whether this domain carries an Authority_Epoch is not decided. |
| Sync_Session, Device_Sync_State | The node running the session. | Not an Authority_Domain. Loss costs time, not data. | None. |
| Read_Models (indexes, caches, projections) | Never an authority. | Any node hosts them. | None. |

#### 3.1.1 Open question: epoch for Security (keys)

Requirement 11.1 requires the authoritative node of each Authority_Domain to be named, and the Policy does that for the key custodian. Requirement 11.4 requires an Authority_Epoch on every write command, and the [glossary](../02-architecture/glossary.md) defines an Authority_Domain as having one write authority under an epoch. The earlier statement "Not epoch-based" for this domain contradicted that definition. The requirements do not say how custody of keys moves or what an epoch would mean for key material, so this document does not choose. The options are:

| Option | Meaning | Consequence |
|---|---|---|
| (a) Security (keys) is not an Authority_Domain | Custody is a Policy assignment. Key material is never written by more than one custodian because it is not replicated in plaintext. | The domain-model and glossary rows for Security (keys) change to say so. No epoch. |
| (b) Security (keys) has a Key Authority_Epoch | A custodian change is an authority transition that increments a key epoch. Receivers reject key operations that carry a lower epoch. | The epoch scope, the promotion rules and the effect on wrapped keys and Vault keys need a design. |

**Proposed, pending Reviewer decision.** If a Reviewer adopts either option, an amendment is required. Until then this document states only that one custodian exists, that no other node writes key material, and that no epoch rule for keys is defined. Section 4 keeps the consistency statement for keys, which does not depend on the epoch.

### 3.2 Authoritative node per operation type

An operation type is a class of write command. The table names who may commit it. The holder column refers to the domain's current holder under the current epoch.

| Operation type | Authority_Domain | Who may commit | Epoch checked by |
|---|---|---|---|
| Create or change a Media_Asset or Media_Revision, tier assignment, Privacy_Class change, accept an AI annotation | Catalog | Catalog authority | The Catalog standby and every node that stores the Catalog |
| Commit an ingest (Hub accepts staged content) | Catalog, then media objects | Catalog authority (the Hub that holds the Catalog epoch) | As above. Replicas written by the placement under the media-objects epoch |
| Issue Ingest_Receipt | None. Transport acknowledgement. | The Hub that staged the content | Not epoch-checked. It is not evidence of protection |
| Issue Protection_Receipt | Catalog | Catalog authority | Catalog standby, the Device rejects a receipt with an older receipt revision |
| Delete command, Tombstone | Catalog | Catalog authority. The Tombstone carries the Authority_Epoch | Every node that applies the Tombstone |
| Place or write a Replica | Media objects | The receiving Storage_Node, under a placement decision of the media object authority | The receiving node, and the Gateway for passive targets |
| Remove a Replica, purge | Media objects | The node that holds the Replica, only on a Governance_Kernel command that passed its gates | The receiving node |
| Repair a Replica | Media objects | The node that holds the damaged Replica, from a verified source | The receiving node |
| Write a Recovery_Point | Backup_Repository writer lineage | The repository's one writer | The repository host or Gateway |
| Restore into a live system | Catalog and media objects | Only through an authority transition (section 11.4) | Every receiver, with the new epoch |
| Update Device identity, revoke a credential | Security (identity) | Identity store holder | Every node that stores the identity store |
| Policy change that moves authority | All | The Governance_Kernel, as a promotion command | Every node |

### 3.3 Authority per Operating_Mode

| Operating_Mode | Authority picture | Failover available |
|---|---|---|
| Mode A Standalone Device | The Device is its own authority. No other node exists. | None |
| Mode B Primary Media Hub | One Hub holds Catalog and media-objects authority. Devices are clients. | Manual only, to a standby if one is enrolled. Otherwise none |
| Mode C Multi-Node Storage | Policy names the holders. Catalog standby exists. | Manual, semi-automatic, and automatic if a Witness or quorum exists |
| Mode D NAS/Distributed Storage Ecosystem | As Mode C, plus passive targets behind Gateways. | As Mode C |

## 4. Consistency model per Authority_Domain (Requirement 11.17)

| Authority_Domain | Model | Meaning |
|---|---|---|
| Catalog | **Strongly consistent** within the domain. The holder commits one revision order. The standby is a follower of that order. | A write is acknowledged to the caller only after the holder commits it under the current epoch. A standby may lag. It never serves as the latest state to a write path. Reads from a standby are labelled with the catalog revision they reflect. |
| Security (identity) | **Strongly consistent**, same rule as Catalog. | A revocation is effective when the holder commits it. Nodes that have not yet received it are bounded by the staleness limit in the security design. |
| Security (keys) | **Strongly consistent** at the custodian. Not replicated in plaintext. | Single custodian. |
| Media objects (Replicas) | **Eventually consistent**, content-addressed. | Objects are immutable by content identity, so replicas converge by transfer and scrub without merge. Replica state is verified before it counts. |
| Backup_Repository writer lineage | **Strongly consistent** within one lineage (single writer, append-only history). | A Recovery_Point is visible in order. A second lineage is rejected. |
| Device-local assets not yet ingested | **Conflict-resolved**. | The Device is authoritative for its own not-yet-ingested assets. After ingest commit the Hub owns the shared Catalog entry. Edits made on two Devices to the same revision are resolved by the sync conflict rules (conflict-resolved, never silently merged). |
| Device-local caches and projections | **Eventually consistent**, never authoritative. | They name their source of truth and a staleness limit. |
| Read_Models | **Eventually consistent**, rebuildable. | The source of truth wins on disagreement. |

The Catalog and the media-object domains are separate on purpose. A Catalog write is serialized by one holder. Object bytes need no ordering because the content identity makes writes idempotent.

## 5. Failover modes (Requirement 11.2)

Failover is the transfer of an Authority_Domain from one node to another by a promotion command. Every mode ends in the same command and increments the epoch. The modes differ in who decides.

**MVP default: promotion is manual** ([ADR-022](../11-decisions/ADR-022.md), decision 4). Semi-automatic and automatic promotion are defined here as the design target. Automatic failover is a later phase, after manual promotion is proven (ADR-022, future item F-01). The rules for the three modes below apply whichever mode a release enables.

### 5.1 Definitions

| | Manual | Semi-automatic | Automatic |
|---|---|---|---|
| Who decides | An operator. | The system proposes. An operator confirms. | The system decides and executes. |
| Trigger conditions | The operator chooses to promote: planned maintenance, or a failure the operator has seen. | Holder unreachable for the detection time (A-F01), plus the evidence listed under required confirmations. The system raises a promotion proposal and an alert. | Same detection as semi-automatic, plus a quorum vote and fencing success. |
| Required confirmations | (1) A recorded attestation that the previous authority is fenced or powered off, or the previous authority's confirmation of demotion (11.9). (2) The Governance_Kernel finds the previous authority unreachable or demoted. If it is reachable and has not demoted, the command is refused (11.10). | Everything in Manual, with the operator's confirmation of the proposal. The proposal shows the standby's catalog revision lag and the data loss window it implies. | (1) A quorum of voters agrees that the holder is lost and agrees on the new epoch. (2) The fencing action succeeded, or lease expiry plus the skew margin has passed (section 8). (3) The standby has caught up to its replication bound (A-F02), or the Policy accepts the stated loss window. |
| Permitted Operating_Modes | A, B (to an enrolled standby), C, D. | B (with a standby), C, D | C and D only (topology B with a Witness is Operating_Mode C), and only with three or more voters |
| Permitted topologies | A (restore only, section 11), B to F | B (with the Witness variant or operator on call), C to F | C to F with three or more voters. B only with a Witness (two nodes plus the Witness are three voters). Never B without a Witness, and never A |
| Data outcome | No acknowledged commit is lost if the old authority demoted cleanly. If it was powered off, commits that were not replicated are not on the new authority. They are found at rejoin (section 9). | Same as Manual. | Same as Manual. Unreplicated commits on the old holder are quarantined at rejoin (section 9). |

### 5.2 Rules that apply to all modes

1. A promotion increments the Authority_Epoch of exactly the domain or domains it names. The new epoch is strictly greater than every epoch the cluster has seen.
2. The new holder records the old holder's last known epoch and catalog revision as the promotion baseline.
3. Promotion is audited as an `AuthorityTransitioned` event with the mode, the confirmations, the operator or voters, and the baseline.
4. If any required confirmation is missing, the Governance_Kernel refuses. It does not fall back to a weaker mode.
5. **Two nodes and no Witness: automatic promotion is disabled** (Requirement 11.11). This is topology B without a Witness. Topology B with a Witness has three voters and may use automatic promotion (section 10), subject to the MVP default above. The system may still raise a proposal for semi-automatic or manual promotion.
6. A planned switchover (maintenance) uses the manual mode with the old authority's demotion confirmation. This is the preferred path because no data loss window exists.
7. A failed promotion leaves the old epoch in force. No node holds two epochs for one domain.

### 5.3 Manual promotion command (Requirements 11.9, 11.10)

| Step | Behavior |
|---|---|
| 1. Request | The operator names the domain, the target node and one of: an attestation, or a demotion confirmation. |
| 2. Reachability check | The Governance_Kernel tries to reach the previous authority. It also shows the operator the target's last reported applied Catalog revision, its revision lag and time lag, and the data loss window they imply, as in [catalog-replication, section 4](./catalog-replication.md#4-reconciliation-after-promotion-requirement-283). |
| 3a. Previous authority reachable | It must confirm demotion. If it has not confirmed demotion, the command is **refused**, even if an attestation is supplied. The operator first demotes it, or isolates it so that it is no longer reachable and then attests. |
| 3b. Previous authority not reachable | An attestation is required. It records who attested, when, and by which method (powered off, network isolated, credentials revoked, or storage fenced). |
| 4. Epoch increment | The epoch for the domain becomes previous + 1 (or a higher value if the cluster has seen one). |
| 5. Publish | The new epoch and holder address are sent to every reachable node. A node records the highest epoch seen. |
| 6. Open for writes | The new holder accepts writes only after step 5 reached the quorum or, in the two-node case, the standby's own record. |
| 7. Audit | Event recorded with the attestation or confirmation. |

**Proposed, pending Reviewer decision: target health and catalog-currency checks.** Requirements 11.9 and 11.10 define the two gates of the manual command (attestation or demotion confirmation, and refusal if the previous authority is reachable and has not demoted). Requirements 11.3 and 11.4 do not require a health check of the promotion target or a catalog-currency check, and no approved document says whether such checks would refuse a promotion or only warn. The acceptance check F-02 expects them. Two options, not adopted: (a) both checks are informational and appear in the step 2 display only (the current text); (b) a target that is unhealthy, or whose Catalog lag exceeds the maximum lag of [catalog-replication, section 3.5](./catalog-replication.md#35-maximum-lag), is refused unless the operator records an explicit acceptance of the loss window, which makes the checks a third gate. Option (b) adds a rule and needs a Reviewer decision and, if adopted, an amendment. What counts as a healthy target is also undefined.

The attestation is a statement, not proof. The design reduces the harm of a false statement with the epoch check (section 6) and rejoin quarantine (section 9).

## 6. Epoch attachment and rejection of stale writes (Requirement 11.4)

1. The Governance_Kernel attaches the current Authority_Epoch of the target domain to every write command. A command without an epoch is malformed and rejected before Policy.
2. A Storage_Node keeps, per Authority_Domain, the highest epoch it has seen. It stores it durably, so that a restart does not forget it.
3. When a Storage_Node receives a write whose epoch is lower than the highest it has seen for that domain, it **rejects the write** and returns the normalized result "stale-epoch rejection". The rejection includes the highest epoch seen and, if known, the current holder address.
4. When a write carries a higher epoch than the node has seen, the node accepts the epoch only if it is validated by the control path (a signed epoch record from the Governance_Kernel). The node stores the new epoch before it applies the write. A node never lowers its recorded epoch.
5. Equal epoch from a node that is not the holder of that epoch is rejected as an identity mismatch. The epoch record names the holder.
6. A rejected stale write is audited with the sender, the domain and the two epochs. It is never queued for later replay by the receiver. The sender holds it as a quarantined write (section 9).
7. A Tombstone and a Recovery_Point manifest carry the epoch too, so that a later reader can tell which authority produced them.

The epoch check protects only receivers that run it. For a receiver that cannot run it, section 7 applies.

### 6.1 Split-brain detection

A Split_Brain exists when two nodes act as holder of one Authority_Domain at different epochs. The design prevents it (sections 5 to 8) and does not poll for it. It is **detected** from the following evidence, all of which the sections above already require:

| Evidence | Where it arises | What it shows |
|---|---|---|
| Stale-epoch rejection | A receiver rejects a write below its highest epoch (rule 3). The audit entry holds the sender, the domain and both epochs (rule 6). | A sender still acts as holder at an epoch the cluster has superseded. |
| Equal-epoch identity mismatch | A receiver gets a write at its current epoch from a node that is not the holder named by the epoch record (rule 5). | Two nodes claim one epoch. |
| Epoch comparison at rejoin | A returning node presents its last epoch and catalog revision and the Governance_Kernel compares them with the current epoch (section 9.1, step 1). | The node was a holder in a partition. Its post-baseline writes are the divergence. |
| Quorum and Witness records | The Witness and each voter store the highest epoch seen per domain (section 10.1, rule 1). A Witness that returns with a lower epoch is updated (rule 4). | A holder or voter that reports a lower epoch than the recorded one is stale. |
| Device report | A Device presents the epoch it last learned and receives the stale-epoch answer (section 12, rules 3 and 4). | Devices still reach a node that is no longer the holder. |

When any of these appears, the node at the lower epoch is treated as stale: it is read-only and its post-promotion writes are quarantined (section 9). The existing text defines no proactive probe that searches for a second active holder, no alert threshold for repeated stale-epoch rejections, and no rule for what the Governance_Kernel does when two nodes claim the same epoch beyond rejecting the writes. **Proposed, pending Reviewer decision:** whether to add a periodic holder-consistency check and an alert on repeated stale-epoch rejections. These would add rules and need an amendment if adopted.

## 7. Fenceable and non-fenceable Storage_Targets (Requirements 11.5 to 11.8)

### 7.1 Rules

1. Every passive cloud object-storage Storage_Target is **non-fenceable by default**. The same applies to a file share and an external disk, as in the Capability_Descriptor defaults of the [storage architecture, section 3.2](./storage-architecture.md#32-storage_target-types).
2. A non-fenceable Storage_Target is **never the sole authoritative write destination** for an Authority_Domain.
3. A Storage_Target may receive authoritative writes through a Storage_Node or trusted Gateway that enforces the Authority_Epoch before forwarding the write. The Gateway checks the epoch (section 6) and is the only writer credential holder for the target. No other node holds credentials that can write to the target.
4. A cloud Storage_Target proposed as a sole authoritative write destination must have its conditional-write and fencing capabilities **verified** against authoritative provider documentation and the intended write protocol. Verification is recorded in its Capability_Descriptor with the evidence reference. Identical conditional-write semantics are not assumed across S3-compatible providers. Each provider is verified separately.
5. A conditional write (create-if-absent, replace-if-unchanged) compares an object version or entity tag. It does not compare an Authority_Epoch. A provider's conditional write is therefore not enough by itself. The write protocol must also make the epoch part of the compared state, for example an epoch-named object or a compare-and-swap on a pointer object that carries the epoch, and a test must show that a stale writer fails.
6. Status today: Authority_Epoch enforcement is **Unverified** for S3, GCS, Azure Blob and every S3-compatible provider (unverified claim UC-006). It is treated as Not supported. No cloud target is a sole authoritative destination in this Blueprint.

### 7.2 Allowed configurations

| Configuration | Allowed as authoritative destination | Reason |
|---|---|---|
| Storage_Node with local disk | Yes | The node enforces the epoch itself. |
| Gateway (a Storage_Node) in front of a bucket, share or disk | Yes, for the domains the Policy assigns | The Gateway enforces the epoch ahead of the target. Writes that bypass the Gateway are a Policy violation. |
| Bucket, share or disk directly, with credentials held by more than one node | No | A stale node can write without an epoch check. |
| Bucket as sole authoritative destination with verified epoch-aware write protocol | Only after the verification of rule 4 | Provider-specific. Currently not met. |
| Bucket as a secondary Replica or an off-site Backup_Repository copy | Yes, as non-authoritative | The authoritative copy is elsewhere. A stale write to the secondary is repaired from the authoritative copy. |

### 7.3 Residual risk when the Gateway is the only fence

If the Gateway itself is stale or compromised, the target accepts a stale write. The risk is limited by: one Gateway per target at a time (the Gateway role is part of the domain's authority assignment), credentials revoked from the old Gateway at promotion as part of fencing, and bucket versioning where verified, so that an overwritten object has a prior version. Until versioning is Verified, this residual risk is accepted and recorded as an exception at the topology level (topology F).

## 8. Leases, clock skew and expiry (Requirement 11.12)

### 8.1 Lease purpose

A lease limits how long an authority holder may keep writing without proof that it is still the holder. It lets a partitioned holder stop on its own, which gives automatic and semi-automatic failover a bound on the old holder's last write.

Leases are held by Storage_Nodes only. **Devices hold no leases** (section 12).

### 8.2 Clock assumptions

| Item | Value | Assumption |
|---|---|---|
| Lease duration `L` | 60 seconds | A-F03 |
| Renewal interval | `L / 3` = 20 seconds | A-F03 |
| **Clock-skew bound `E`** (maximum disagreement between any two nodes' clocks when they compare wall-clock times, and maximum error in the rate of any node's monotonic clock over `L`) | 5 seconds | A-F04 |
| Time source | Each node measures durations with its own **monotonic clock**. Wall-clock time is used only to display and to order audit entries. No authority decision compares wall-clock timestamps across nodes. | A-F04 |

The bound `E` is a stated assumption. A node that detects it has drifted beyond `E` relative to its peers (through the lease exchange round trip, or an NTP status check) reports itself as unfit to hold a lease and stops writing.

### 8.3 Expiry rule

Both sides measure from the moment the holder **sent** a renewal request, using their own monotonic clock. The holder's measurement is a lower bound on the grantor's.

| Party | Rule |
|---|---|
| Holder | Treats the lease as valid until `L − E` after the time it sent the last acknowledged renewal request. After that it **stops writing**, finishes or abandons in-flight writes, and does not resume until it renews or learns a higher epoch. |
| Challenger (a node that wants to acquire) | May start acquisition only after `L + E` has passed on its own monotonic clock since it last saw a renewal acknowledgement for the current holder, or since its first failed contact with it. It then needs the quorum or manual confirmations of section 5. |

The gap between the holder's stop time and the challenger's earliest start is `2E` = 10 seconds. The holder stops writing before any other node can acquire the lease, provided the real clock error stays within `E`. A write already sent but not yet received is covered by the epoch check: the new holder's higher epoch makes receivers reject it.

### 8.4 Lease and epoch together

The lease bounds when the old holder stops by itself. The epoch bounds what receivers accept after it has not. Both are required for automatic promotion. For manual promotion, the attestation takes the place of the lease wait. A manual promotion with an attestation of power-off does not wait for lease expiry. A manual promotion after network isolation attestation waits `L + E` since last contact, to cover a holder that is isolated but running.

### 8.5 Clock failure

| Condition | Behavior |
|---|---|
| Node clock steps backwards or forwards over `E` | The node stops writing until it renews its lease successfully. |
| Skew above `E` is detected between holder and standby | Automatic promotion is suspended. Semi-automatic and manual promotion continue, with a warning that the skew bound is exceeded. |
| NTP source unreachable | Monotonic durations are unaffected. Wall-clock display may drift. Lease rules continue. A warning is raised if the drift is not known to be within `E` for longer than A-F05. |

## 9. Rejoin quarantine (Requirement 11.13)

A node rejoins when it returns after a partition, an outage or a power loss, and it may hold writes that the cluster never accepted.

### 9.1 Rejoin procedure

| Step | Behavior |
|---|---|
| 1. Detect | The node presents its last epoch and catalog revision. The Governance_Kernel compares it with the current epoch. |
| 2. Block | If the node's epoch is **lower** than the current epoch, it does not accept writes. It is set read-only. Its reads are labelled stale. |
| 3. Identify divergence | The Governance_Kernel finds the writes the node committed **after the promotion baseline** (the last revision the new authority held for that domain from this node). |
| 4. Quarantine | Those writes are copied to a quarantine area as data. They are not applied to the authoritative state. They are not deleted from the node. |
| 5. Present for review | The operator sees each quarantined write with its time, domain, asset and the conflict with the current state. Options per item: apply as a new write under the current epoch, discard, or keep for later. |
| 6. Reconcile | The node is brought to the current state: the Catalog from the current holder's revisions, media objects from verified Replicas. Content-addressed objects that exist only on the rejoining node are kept, verified and registered as new Replicas, or kept in quarantine as orphans (never auto-deleted, INV-014 and orphan handling in the Catalog design). |
| 7. Open | The node accepts writes only after reconciliation completes and the Governance_Kernel records the node's new baseline. It then follows the current epoch as a standby or Replica node. |

### 9.2 Rules

1. A rejoining node never overwrites the promoted node's state (INV-022).
2. Quarantine copies data. It does not delete the stale node's local data until the operator decides.
3. Quarantined writes made after promotion are the only items put in review. Writes before the baseline are already part of the authoritative history.
4. A rejoining node with the **same** epoch as the current epoch and a catalog revision no greater than the holder's needs no quarantine. It only catches up.
5. A wrong-node reconnection (a node that was removed from the Policy) is treated as a rejoin with an unknown epoch. It is quarantined entirely and is not trusted until it is re-enrolled.
6. A node offline longer than the Maximum_Offline_Period for Storage_Nodes goes through the reconciliation of the deletion lifecycle before it receives Tombstone-dependent state. Rejoin quarantine and that reconciliation both apply.

## 10. Quorum, witness, fencing, leases and epochs per topology (Requirement 11.3)

Topology IDs follow the [storage architecture, section 4](./storage-architecture.md#4-storage-topologies-a-to-f).

| Topology | Operating_Mode | Epoch | Fencing | Lease | Quorum and Witness | Failover modes allowed | Why |
|---|---|---|---|---|---|---|---|
| A Single Primary | A or B | Required, held by the one node. Matters at restore (section 11.4). | Not applicable. | Not required. | None. | None. Recovery is a restore, treated as a promotion. | One node cannot split. The epoch is still carried so that a restored system or a later added node can tell its history. |
| B Primary + One Secondary | C (two nodes) | Required. | Manual attestation, or Gateway isolation of the old holder. Required for every promotion. | Optional. Gives the old holder a self-stop in a partition. Required if semi-automatic is used. | No quorum is possible. No Witness by default. **Automatic promotion disabled.** | Manual. Semi-automatic only with leases and an operator confirmation. | A two-node partition cannot tell which side is alive. Only an outside decision (operator) breaks the tie. |
| B with a Witness | C | Required. | Fencing action by the quorum, or self-stop by lease. | Required for automatic. | Two nodes plus one Witness = 3 voters, majority 2. | Manual, semi-automatic, automatic (automatic is not enabled in the MVP, section 5.1). | The Witness gives the majority that the two nodes cannot form. |
| C Primary + Multiple Replicas | C | Required. | Required. Epoch check at every Replica node. Fencing of the old primary through the Gateway or isolation. | Required for automatic and semi-automatic. | Quorum of 3 or more voters. A Replica node may vote. A Witness is optional if three nodes can vote. | Manual, semi-automatic, automatic. | Three voters give a majority. Epoch and lease stop the minority holder. |
| D Primary + Replicas + Independent Backup | C or D | As C. Plus a writer-lineage epoch per Backup_Repository. | As C. The backup repository is fenced by its own credentials and not by the data cluster's promotion. | As C. | As C. The repository host does not vote on data authority. | As C | Backup is independent. A data-cluster failover must not give the new holder write rights to repositories it did not hold. Rights are re-granted by an explicit step (section 11). |
| E Multi-site | D | Required, per domain. | Required. Site isolation of the old holder is treated as a failure, not as proof of fencing. | Required. `E` may need to be larger across sites (section 8.2). | Quorum across sites. A Witness at a **third location** so that one site loss does not take the majority. | Manual, semi-automatic, automatic when the quorum spans three locations. | The WAN partition is the main split-brain risk. A third location is required for automatic promotion. |
| F Optional Cloud | As the base topology | As the base. | The Gateway is the fence for a cloud target (section 7). | As the base. | A cloud object store is not a voter and not a Witness. A cloud-hosted Witness is possible only as a Storage_Node role on a VM, never as a passive bucket. | As the base | The cloud target is non-fenceable and never a sole authoritative destination. |

Reading rules:

- "Required" means the Governance_Kernel refuses promotion without it. "Optional" means the feature may be configured and then becomes mandatory for the failover mode that relies on it.
- A topology may use a stronger rule than listed. It may not use a weaker one.

### 10.1 Witness rules

1. A Witness is a Storage_Node role with no media and no write authority. It stores the highest epoch seen per domain and a vote.
2. A Witness in the same Failure_Domain as one of the two nodes (same host, same power, same site) does not count as a tie-breaker for a site-level failure. The Policy records the Witness's Failure_Domain.
3. **Unreachable Witness:** the cluster continues with the current holder. The holder keeps writing while its lease is valid and a quorum is not needed for ordinary writes. Automatic promotion is suspended, because the majority cannot be formed. Semi-automatic and manual promotion remain available. An alert is raised at the Witness unreachable time (A-F06).
4. A Witness that comes back with a lower epoch is updated, not obeyed. It does not vote until it has received the current epoch.

## 11. Backup_Repository lineage and restore (Requirement 11.14)

### 11.1 One writer lineage per repository

A Backup_Repository has exactly one writer lineage. A lineage is the ordered, append-only history of Recovery_Points written by one writer identity.

1. The repository host or its Gateway admits one writer credential at a time. A second writer is rejected.
2. Each Recovery_Point manifest records the lineage identifier and the writer's epoch.
3. Two nodes backing up to one repository are not allowed. A second node either has its own repository, or the repository's writer role is moved to it by a promotion that follows the manual promotion rules (11.3 below).
4. A repository that is shared by two data clusters (for example two independent Ecosystems) is a separate configuration error and is rejected by the Policy check.

### 11.2 Why one lineage

Two writers can each prune or compact history the other still references, and they can produce two histories with no common order. A single lineage keeps retention, verification and the VALIDATED state of a Recovery_Point well defined.

### 11.3 Changing the writer of a repository

Moving the writer role follows the manual promotion rules: the lineage epoch increases, the old writer is fenced (credential revoked at the repository, or the writer confirms demotion), and the move is attested and audited. The old writer's unfinished Recovery_Point is marked INVALID and is not used.

### 11.4 Restore onto a node is an authority transition

A restore creates or replaces authoritative state on a node. It is therefore handled as a promotion of that node for the restored domains.

| Rule | Behavior |
|---|---|
| Epoch | The restore increments the Authority_Epoch of every domain it writes, above the highest epoch recorded in the Recovery_Point and above any epoch seen live. |
| Attestation | The operator attests that the previous authority is fenced or powered off, or the previous authority confirms demotion. If a live authority is reachable and has not confirmed demotion, the restore into that role is **refused** (11.10). |
| Restore onto a live system | A restore into a running cluster is not applied over the live authority. It targets an isolated location, or it replaces the live authority only after the live authority demotes. Without that, the restored copy is accepted only as a separate, non-authoritative recovery location. |
| Standby and Replica nodes | After restore, every other node is a rejoining node at a lower epoch. Section 9 applies. |
| Backup lineage | The restored node does not write to the old repository lineage until the lineage writer is moved to it by section 11.3. A new lineage may begin in a new repository. |
| Evidence | The restore records the Recovery_Point identifier, its validation state and the data loss window between the Recovery_Point and the last known live state. Only a VALIDATED Recovery_Point is reported as proven recoverable. |

## 12. Devices are clients (Requirement 11.15)

1. A Device is a client. It presents the **current authority address** and the **current Authority_Epoch** it last learned, with each sync or ingest request.
2. A Device holds **no lease**, holds no vote, and is never an authority for a shared domain. Its only authority is over its own not-yet-ingested assets (section 4).
3. When a Device's request reaches a node that has not got the highest epoch, or that is not the holder, the node answers with "stale epoch" or "not the authority" and returns the current epoch and holder address if it knows them. The Device updates its record and retries at the new address.
4. A Device that presents a **stale epoch** to the current authority is rejected for write and ingest operations. Reads may be served with a stale label. The Device's queued changes are not discarded. They are re-submitted under the current epoch after the Device refreshes, and they go through the sync conflict rules.
5. The authority address is delivered as a signed record from the Governance_Kernel, so that a Device cannot be redirected by an unauthenticated party.
6. A Device that keeps the old address after a promotion either cannot reach it (offline behavior: changes queued) or reaches a node that is now stale or fenced (the node rejects with the stale-epoch answer). No acknowledgement of an ingest is issued by a node that is not the holder.
7. A Device never deletes a local original on the strength of anything except a valid Protection_Receipt. A failover does not change this rule. A receipt issued under an old epoch stays valid if its receipt revision is still current in the Catalog.

## 13. Failover acceptance tests (Requirement 11.16)

### 13.1 Format

Each test has an identifier `FT-<topology>-<nn>`, with preconditions, an injected fault, an expected authority outcome and an expected data outcome. A test passes only if both outcomes hold.

The nine required scenarios are defined once below. Section 13.3 gives the topology-specific tests that instantiate them. Where a scenario cannot occur in a topology, the table says so and names the replacement test that checks the same property.

| # | Scenario | Property it checks |
|---|---|---|
| S1 | Partition with a reachable old primary | Only one side commits. The minority or stale side stops or is rejected. |
| S2 | Promotion while Devices keep the old address | Devices cannot get an acknowledgement from a non-holder. |
| S3 | Clock skew at the stated bound `E` | The lease rule keeps one holder at a time at the bound. |
| S4 | Rejoin with divergent writes | Post-promotion writes are quarantined and reviewed. Nothing is overwritten. |
| S5 | Two nodes backing up to one Backup_Repository | The second writer is rejected. One lineage remains. |
| S6 | Restore onto a live system | The restore needs an authority transition and does not overwrite a live holder. |
| S7 | A non-fenceable Storage_Target | The target is never the sole authoritative destination. Stale writes are stopped at the Gateway. |
| S8 | An unreachable Witness | No automatic promotion. The current holder continues. |
| S9 | A Device submitting a stale Authority_Epoch | The write is rejected, the Device is told the current epoch, and nothing is lost. |

### 13.2 Common expectations

These apply to every test below and are not repeated.

- After the test, exactly one holder exists per Authority_Domain, at the highest epoch.
- No acknowledged commit under the current epoch is lost.
- No verified Replica is deleted (INV-014).
- Every rejected write has an audit entry.
- No Original is deleted by the test's fault or recovery.

### 13.3 Tests per topology

Authority outcome is abbreviated **Auth**, data outcome **Data**. "Holder" means the current holder at the test start. "Standby" means the node set to take over.

#### Topology A: Single Primary

Failover does not exist. Tests check that authority is stable, and that a restore is a controlled transition.

| ID | Scenario | Preconditions | Injected fault | Auth | Data |
|---|---|---|---|---|---|
| FT-A-01 | S1 replaced: second node appears | One node holds all domains, epoch N. A second machine with a copy of the Policy starts. | The second machine tries to act as a Catalog authority. | The Policy check rejects a second writer. The first node stays holder at N. | No write from the second machine is accepted. |
| FT-A-02 | S2 | A Device knows the Hub address. The Hub is replaced by restore on new hardware at the same address (section 11.4). | Restore completes, epoch becomes N+1. | The restored node holds epoch N+1. | The Device refreshes its epoch and resubmits queued changes. |
| FT-A-03 | S3 | A single node with a lease to itself. | The node's clock is stepped by `E`. | Node stops writing until its lease check passes. It remains the only holder. | Writes during the pause are queued, not lost. |
| FT-A-04 | S4 replaced: restored node and the old disk | The node is restored from a Recovery_Point to a new disk at N+1. The old disk is attached later. | Old disk's data is presented as a node at epoch N. | The old disk is a rejoining node. It is read-only. | Its writes after the Recovery_Point are quarantined for review. |
| FT-A-05 | S5 | One node, one Backup_Repository. A second machine has the repository credentials. | Both run a backup at the same time. | One writer lineage. The second is rejected. | One valid history. The second run's partial Recovery_Point is not committed. |
| FT-A-06 | S6 | A running node with data. A restore from a Recovery_Point is started onto it. | Restore starts while the node is live. | The restore is refused as a live-authority overwrite unless the node demotes. Otherwise it targets an isolated location. | The live data is unchanged. |
| FT-A-07 | S7 | The Interim_Backup is on an external disk or share. | The disk is attached to a second machine that tries to write as authority. | The disk is not a sole authoritative destination. The write is not accepted as authoritative. | The primary's data is the authoritative copy. |
| FT-A-08 | S8 replaced: no Witness exists | Topology A has no Witness. | A Witness is configured and is unreachable. | The Policy is valid. The node stays holder. No promotion path exists. | No data effect. |
| FT-A-09 | S9 | A Device holds epoch N−1 after a restore to N. | The Device submits an ingest at N−1. | The write is rejected with the current epoch. | The Device's queue is intact. It resubmits under N. |

#### Topology B: Primary + One Secondary (no Witness)

| ID | Scenario | Preconditions | Injected fault | Auth | Data |
|---|---|---|---|---|---|
| FT-B-01 | S1 | PC A holds Catalog and media-objects at epoch N. PC B is the standby. Both reachable. | The link between A and B is cut. A keeps running. Devices reach A. An operator tries manual promotion of B. | If A is reachable by the Governance_Kernel and has not confirmed demotion, the promotion is **refused**. If A is unreachable, the operator attests that A is isolated and waits `L + E`, then B is promoted at N+1. Automatic promotion does not occur. | Commits on A after the cut but not on B are on A only. At rejoin, they are quarantined. No write to B is accepted before promotion. |
| FT-B-02 | S2 | B promoted at N+1. Devices still use A's address. | A returns and receives Device requests. | A has seen N+1 (or, if it has not, it is read-only after lease expiry). | A returns the stale-epoch answer. Devices refresh to B and resubmit. |
| FT-B-03 | S3 | Lease `L` = 60 s, `E` = 5 s. A's clock runs `E` ahead of B's. | A stops renewing (partition). B waits for `L + E` and an operator promotes it. | A stops at `L − E`. B starts promotion after `L + E`. No instant has two holders. | No write by A after `L − E` is committed. Writes by B start at N+1. |
| FT-B-04 | S4 | B promoted at N+1 after FT-B-01. A committed writes in the partition. | A rejoins with epoch N. | A is read-only. The Governance_Kernel quarantines A's post-promotion writes. | The operator sees them, applies or discards them. A's state is reconciled before it accepts writes. |
| FT-B-05 | S5 | A and B both have backup agent credentials for repository R. | Both start a backup. | One lineage. The second writer is rejected. | One Recovery_Point chain in R. |
| FT-B-06 | S6 | A is live. A Recovery_Point is restored to B while A runs. | Restore onto B is started as authority. | Refused while A is reachable and has not demoted. Allowed after A demotes or is attested as fenced. | A's live data is unchanged. B's restore, when allowed, runs at a higher epoch. |
| FT-B-07 | S7 | B or A has a share target T used as a secondary Replica. | A stale A writes to T directly after promotion, using old credentials. | T is not authoritative. A's credentials to T are revoked at promotion. | The write is rejected by credential or, if accepted, is not counted and is replaced from the authoritative copy. |
| FT-B-08 | S8 | Optional Witness W is configured. W becomes unreachable. | W is stopped, then A fails. | No automatic promotion. Semi-automatic or manual promotion is available. | No commit is lost that was replicated before A failed. |
| FT-B-09 | S9 | Epoch N+1 after promotion. A Device holds N. | Device sends a write to B. | Rejected with current epoch N+1. | Queue is retained. It resubmits under N+1. |

Topology B expectation for the two-node no-Witness case: **automatic promotion is disabled** (Requirement 11.11). Test FT-B-01 also checks that no automatic promotion happens when A is unreachable for longer than the detection time.

#### Topology C: Primary + Multiple Replicas

Three or more voters exist.

| ID | Scenario | Preconditions | Injected fault | Auth | Data |
|---|---|---|---|---|---|
| FT-C-01 | S1 | Holder P, Replicas R1 and R2, all voters, epoch N. | P is partitioned from R1 and R2, but still runs and is reachable by Devices. | R1 and R2 form the majority and promote one of them at N+1. P loses its lease at `L − E` and stops writing. | P's commits after the cut are on P only and are quarantined at rejoin. Writes accepted before P's lease expired are replicated or are in quarantine. |
| FT-C-02 | S2 | R1 promoted. Devices use P's address. | Devices contact P. | P rejects as stale or not holder. | Devices refresh to R1 and resubmit. |
| FT-C-03 | S3 | Leases with `E` = 5 s. R1's clock is `E` behind. | P is cut off. | P stops at `L − E`. R1 acquires after `L + E`. | No dual-write window. |
| FT-C-04 | S4 | R1 holds N+1. P wrote during the cut. | P rejoins. | P is read-only. | P's divergent writes are quarantined and reviewed. Objects only on P are verified and kept as Replicas or orphans. |
| FT-C-05 | S5 | P and R1 both configured to write to repository B1. | Concurrent backup runs. | One lineage. Second writer rejected. | One valid chain. |
| FT-C-06 | S6 | Cluster live at N. Restore is requested into P's role. | Operator runs restore without demoting P. | Refused. Allowed only after demotion and at epoch above N. | Live data intact. |
| FT-C-07 | S7 | A passive NAS share is a Replica location behind Gateway G. | A stale holder writes through a second path to the share. | G rejects stale epoch. Direct credentials are revoked. | Share holds only writes accepted by G at the current epoch. |
| FT-C-08 | S8 | Three voters: P, R1 and a Witness W. | W is unreachable, then P fails. | R1 plus W cannot form a majority. No automatic promotion. Manual or semi-automatic promotion available. If three data nodes vote, the majority still forms without W and automatic promotion is allowed. | Replicated data is intact. |
| FT-C-09 | S9 | Epoch N+1. Device at N. | Device submits a write. | Rejected with N+1. | Queue intact. |

#### Topology D: Primary + Replicas + Independent Backup

Tests of C apply. These are additional or modified.

| ID | Scenario | Preconditions | Injected fault | Auth | Data |
|---|---|---|---|---|---|
| FT-D-01 | S1 | As C. Backup_Repository R-B has an isolated writer credential held by the backup writer on node W. | Partition P from R1 and R2. | Data authority moves as in FT-C-01. The repository writer lineage does **not** move with it. | The backup history is unchanged. The new data holder is not given repository write rights automatically. |
| FT-D-02 | S2 | New holder at N+1. | Devices keep the old address. | As FT-C-02. | The Protection_Receipts issued before failover stay valid if their receipt revisions are current. |
| FT-D-03 | S3 | As FT-C-03. | Skew at `E`. | As FT-C-03. | As FT-C-03. |
| FT-D-04 | S4 | As FT-C-04. | Old holder rejoins. | As FT-C-04. | Quarantined writes are also not propagated into the Backup_Repository. Deletion does not propagate into the backup (INV-015). |
| FT-D-05 | S5 | Two nodes hold credentials for R-B. | Both start a backup. | One writer lineage. The second credential is rejected by the repository. | One chain. The second run leaves no committed Recovery_Point. |
| FT-D-06 | S6 | A validated Recovery_Point exists. The live cluster runs. | Restore requested onto the live Catalog authority. | Refused unless the live authority demotes. Restore increments the epoch. | Live data intact. After allowed restore, other nodes rejoin at lower epoch and are reconciled. |
| FT-D-07 | S7 | R-B is a bucket behind a Gateway. | An old Gateway instance writes after promotion. | The new Gateway holds the only write credential. The old one is revoked. | The bucket receives no stale write, or the write is detected and repaired. |
| FT-D-08 | S8 | As C. | Witness unreachable. | As FT-C-08. | The backup run continues. A Recovery_Point commit is not affected by data-cluster promotion state. |
| FT-D-09 | S9 | As C. | Stale Device. | As FT-C-09. | Queue intact. |

#### Topology E: Multi-site

| ID | Scenario | Preconditions | Injected fault | Auth | Data |
|---|---|---|---|---|---|
| FT-E-01 | S1 | Sites X, Y and a Witness at a third location Z. Holder at X. | The WAN link between X and Y and Z is cut. X still runs and has Devices. | Y plus Z form the majority and promote at N+1 after `L + E`. X stops at `L − E`. | X's local commits in the window are quarantined at rejoin. Y's side starts at the replicated baseline. |
| FT-E-02 | S2 | Y promoted. Devices at site X still use X's address. | Devices contact X. | X returns stale-epoch or not-holder. Devices that cannot reach Y queue changes. | Queued changes resubmit when the Device reaches Y. |
| FT-E-03 | S3 | Skew `E` between X and Y, larger `E` assumed for WAN (A-F04). | Cut X from Y and Z. | One holder at any instant. | No dual-write. |
| FT-E-04 | S4 | X rejoins after the partition heals. | X returns at epoch N. | X is read-only. | Quarantine and review as in FT-C-04. |
| FT-E-05 | S5 | Site X and site Y each run a backup writer to a shared offsite repository. | Concurrent runs from both sites. | One writer lineage. | One chain. The second writer's run is rejected. |
| FT-E-06 | S6 | Live cluster across sites. | Restore requested at site Y while X is live. | Refused until X demotes. | No overwrite. |
| FT-E-07 | S7 | A cloud bucket at site Z behind Gateway G. | Site X's old Gateway writes after promotion. | Credentials of the old Gateway are revoked as part of fencing. | Bucket only holds writes accepted at the current epoch, or the stale write is detected and repaired. |
| FT-E-08 | S8 | Witness at Z. | Z unreachable. Then the WAN partitions X from Y. | No automatic promotion. Each side without a majority does not promote. X's lease expires and X stops. Manual or semi-automatic promotion with attestation is possible. | The library is unavailable for writes until an operator promotes. No data loss. This is the accepted cost of not allowing automatic promotion without a majority. |
| FT-E-09 | S9 | Epoch N+1 after promotion. | A Device from site X submits N. | Rejected, told N+1 and Y's address. | Queue intact. |

#### Topology F: Optional Cloud

Topology F adds a cloud target to a base topology. These tests run in addition to the base topology's tests.

| ID | Scenario | Preconditions | Injected fault | Auth | Data |
|---|---|---|---|---|---|
| FT-F-01 | S1 | Base topology plus bucket K behind Gateway G on holder P. | P partitioned and replaced as in the base test. | The cloud bucket takes no part in the vote. The new holder takes over G's role at N+1. | K holds only writes accepted by G before the cut. Writes by the old G after the cut are rejected by credential revocation. |
| FT-F-02 | S2 | Devices use P's address. | As base. | As base. | K is not a Device endpoint. |
| FT-F-03 | S3 | As base. | Skew `E`. | As base. | Lease rules do not use cloud timestamps. |
| FT-F-04 | S4 | Old holder rejoins. | Old holder's Gateway queued writes to K. | The queue is held in quarantine, not replayed. | K is not changed by the stale queue. |
| FT-F-05 | S5 | Two nodes hold K's backup credentials. | Both write. | The bucket-side credential admits one writer. The second is rejected, or is prevented by the Gateway. | One lineage. If the provider cannot reject the second writer (unverified), the Gateway does so. |
| FT-F-06 | S6 | K holds a Recovery_Point. | Restore from K while the cluster is live. | As base. | Live data intact. K is read only for the restore. |
| FT-F-07 | S7 | K has epoch enforcement Unverified. | A Policy marks K as the sole authoritative destination for Catalog. | **Policy rejected before activation.** | No data change. Also tested the other way: K behind G as authoritative destination is accepted. |
| FT-F-08 | S8 | Witness is a node role, not K. | An attempt to configure K as the Witness. | Rejected. A passive bucket cannot vote. | No effect. |
| FT-F-09 | S9 | As base. | Stale Device. | As base. | As base. |

### 13.4 Coverage check

| Scenario | A | B | C | D | E | F |
|---|---|---|---|---|---|---|
| S1 Partition with a reachable old primary | FT-A-01 (substitute) | FT-B-01 | FT-C-01 | FT-D-01 | FT-E-01 | FT-F-01 |
| S2 Promotion while Devices keep the old address | FT-A-02 | FT-B-02 | FT-C-02 | FT-D-02 | FT-E-02 | FT-F-02 |
| S3 Clock skew at the stated bound | FT-A-03 | FT-B-03 | FT-C-03 | FT-D-03 | FT-E-03 | FT-F-03 |
| S4 Rejoin with divergent writes | FT-A-04 (substitute) | FT-B-04 | FT-C-04 | FT-D-04 | FT-E-04 | FT-F-04 |
| S5 Two nodes backing up to one Backup_Repository | FT-A-05 | FT-B-05 | FT-C-05 | FT-D-05 | FT-E-05 | FT-F-05 |
| S6 Restore onto a live system | FT-A-06 | FT-B-06 | FT-C-06 | FT-D-06 | FT-E-06 | FT-F-06 |
| S7 A non-fenceable Storage_Target | FT-A-07 | FT-B-07 | FT-C-07 | FT-D-07 | FT-E-07 | FT-F-07 |
| S8 An unreachable Witness | FT-A-08 (substitute) | FT-B-08 | FT-C-08 | FT-D-08 | FT-E-08 | FT-F-08 |
| S9 A Device submitting a stale Authority_Epoch | FT-A-09 | FT-B-09 | FT-C-09 | FT-D-09 | FT-E-09 | FT-F-09 |

### 13.5 Test execution rules

1. Each test runs in an isolated environment with test data, never against the user's library.
2. Fault injection is by network cut, process stop, clock step and credential revocation. Hardware power cuts are done in an environment that allows them.
3. The common expectations of section 13.2 are checked after each test.
4. A test that cannot run because a capability is Unverified (for example a provider's conditional write) is recorded as **not run, capability unverified**. It is not recorded as passed.
5. The results feed the recovery test plan and the Traceability_Matrix in `docs/10-validation`.

## 14. Assumptions

| ID | Assumption | Value | Confidence | Revisit when |
|---|---|---|---|---|
| A-F01 | Detection time before a holder is considered lost | 30 seconds of failed contact on all paths | Low | Network measurements in a home and a multi-site setup exist |
| A-F02 | Standby replication bound for automatic promotion (maximum catalog revision lag, or time) | 5 minutes of lag, or the Policy's stated loss window | Low | Catalog replication design and benchmark exist |
| A-F03 | Lease duration `L` 60 s, renewal every 20 s | 60 s | Medium | Lease traffic and failure-detection tests exist |
| A-F04 | Clock-skew bound `E` | 5 seconds on a local network. Larger values may be set for multi-site, and `L` must stay above `4E`. | Medium | Measured NTP offsets on target hardware exist |
| A-F05 | Time before an unverified clock drift raises a warning | 1 hour | Low | NTP monitoring is designed |
| A-F06 | Witness unreachable alert time | 5 minutes | Low | Health model thresholds are set |

None of these values is measured. They are starting values for the test plan.

## 15. Requirement coverage

| Requirement | Where |
|---|---|
| 11.1 Authority model | Section 3 |
| 11.2 Failover modes | Section 5 |
| 11.3 Mechanisms per topology | Sections 2 and 10 |
| 11.4 Epoch on writes, stale rejection | Section 6 |
| 11.5 Cloud targets non-fenceable by default | Section 7.1 rule 1 |
| 11.6 Non-fenceable not sole destination | Section 7.1 rule 2, section 7.2 |
| 11.7 Gateway enforcement | Section 7.1 rule 3 |
| 11.8 Verification of cloud conditional writes | Section 7.1 rules 4 to 6 |
| 11.9 Manual promotion, attestation | Section 5.3 |
| 11.10 Refuse if previous authority reachable | Section 5.3 step 3a |
| 11.11 Two nodes without Witness | Sections 5.2 and 10 |
| 11.12 Clock-skew bound and lease expiry | Section 8 |
| 11.13 Rejoin quarantine | Section 9 |
| 11.14 One writer lineage, restore as transition | Section 11 |
| 11.15 Devices are clients | Section 12 |
| 11.16 Failover acceptance tests | Section 13 |
| 11.17 Consistency per domain | Section 4 |
