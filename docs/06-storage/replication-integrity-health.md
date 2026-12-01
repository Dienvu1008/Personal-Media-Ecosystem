# Replication, Integrity and Storage Health

| Field | Value |
|---|---|
| Title | Replication, Integrity and Storage Health |
| Status | Draft |
| Version | 0.1.2 |
| Last updated | 2026-11-30 |
| Linked requirements | [R10](../../.kiro/specs/personal-media-ecosystem/requirements.md) (10.5, 10.6, 10.7, 10.8, 10.9, 10.10, 10.11, 10.13) |

## 1. Scope and reading rules

This document defines how verified Replicas are created, kept correct and reported. It covers replication modes (section 2), the Replica state machine in its storage view (section 3), checksum choice (section 4), scrubbing (section 5), corruption quarantine and repair (section 6), the last-verified-Replica rule (section 7), under-replication alerting with Time_At_Risk (section 8), failure scenarios (section 9) and the storage health model (section 10).

It builds on two documents and does not repeat them:

- [storage-architecture.md](./storage-architecture.md) defines Storage_Node roles, Capability_Descriptors, topologies, the storage port, the Protection_Tier table (section 6) and failure-domain claims (section 7). Tier values such as Replica counts, scrub cadence, RPO and RTO are read from its section 6.2 by row number and are not copied here.
- [domain-lifecycle.md](../02-architecture/domain-lifecycle.md#52-replica) holds the guarded Replica transition table. That table is normative for guards. Section 3 adds the meaning of each state for storage decisions.

Authority, failover, fencing and rejoin procedures are Requirement 11 and are written in `docs/06-storage/failover.md`, which is planned and not yet linked. Catalog replication and orphan handling are Requirement 28 and are written in a later document. This document states only the facts of those documents that the storage behavior depends on.

Conventions:

- Numeric values introduced here are **Assumptions** with an identifier (`A-13n`) and a confidence level. Section 11.1 lists them. None is derived from a measurement. Each is revised when the Capacity_Model and the benchmark plan supply data.
- Provider or platform behavior that is not confirmed by a Research_Source is **Unverified**. Provisional identifiers `UC-S2n` are listed in section 11.2 for registration in the [unverified-claims index](../10-validation/unverified-claims-index.md).
- A **verified Replica** is a Replica in state HEALTHY, holding the current revision of its Stored_Object, on a node that is currently counted as reachable (section 8.1). Backup copies (Recovery_Points, Interim_Backup) are never Replicas and are never counted as one.
- Replication is not backup. Nothing in this document makes a Replica an independent, non-deletion-propagating copy.

### 1.1 Ownership by step (Requirements 10.5 to 10.11)

Each step has one owning subsystem under the single-owner rule ([subsystem-separation.md section 4](../02-architecture/subsystem-separation.md#4-single-owner-rule-requirements-35-36)). Ownership passes only through a contract of [section 5](../02-architecture/subsystem-separation.md#5-boundary-contract-table-requirement-37) of that document. Modules follow the module catalog: `replication-engine` (placement, Replica state machine, scrub scheduler) and `integrity-repair` (corruption detection, quarantine, verified-source repair) both carry Storage_Replication. `governance-kernel`, `security-kernel` and `health-observability` are not among the five subsystems.

| Step | Section | Owner | Module | Contract at the boundary |
|---|---|---|---|---|
| Tier assignment that starts replication | 2.2 rule 1 | Governance_Kernel (CG-02) | `governance-kernel` | X3 `ProtectionAssigned` hands over to Storage_Replication |
| Placement decision and target choice | 2.2 rule 1 | Storage_Replication | `replication-engine` | None inside the subsystem |
| Replication modes M1, M2, M3, transfer, chunk checks | 2 | Storage_Replication | `replication-engine` | X8 epoch on every write (Governance issues, Storage_Replication enforces) |
| Epoch check and rejection of a stale writer | 2.1, 2.2 rule 5 | Governance_Kernel issues, Storage_Replication enforces | `governance-kernel`, `replication-engine` | X8 |
| Verification before HEALTHY, Replica state changes | 2.2 rule 3, 3 | Storage_Replication | `replication-engine` | X4 `ReplicaVerified`, `ReplicaDegraded` to Governance and Backup |
| Checksum algorithm and stored form | 4 | Storage_Replication uses it. The algorithm is fixed by ADR-019. | `replication-engine` | None |
| Scrub scheduling and limits | 5 | Storage_Replication | `replication-engine` | None |
| Scrub reads, anomaly detection (SUSPECT, CORRUPTED) | 5, 6.1 | Storage_Replication | `integrity-repair` | X4 `ReplicaDegraded` |
| Quarantine of corrupt bytes | 6.1 | Storage_Replication | `integrity-repair` | None. Governance audits the event. |
| Repair from a verified Replica | 6.2, 6.3 | Storage_Replication | `integrity-repair` | Command passes the Governance_Kernel gate (INV-023). No gate id for repair is named in the gate catalog (finding F-E03-2). |
| Repair from a backup source | 6.4 | Backup_Subsystem serves the object. Storage_Replication commits the Replica. | `backup-engine`, `integrity-repair` | X10 `RepairFromBackupRequest` |
| Last-verified-Replica rule | 7 | Governance_Kernel decides at the gate. Storage_Replication enforces again at Remove. | `governance-kernel`, `replication-engine` | CG-03 condition 4, CG-08 drain and decommission |
| Under-replication detection, priority repair queue | 8.1, 8.2, 8.4 | Storage_Replication | `replication-engine`, `integrity-repair` | X4 |
| Time_At_Risk and alert delivery | 8.3, 10.7 | Health reporting (Read_Model, not a writer) | `health-observability` | Reads Replica records (X4) |
| Failure scenarios 1 to 8: Replica effects | 9 | Storage_Replication | `replication-engine`, `integrity-repair` | X4 |
| Failure scenarios 2, 3, 6, 8: authority, fencing, rejoin | 9 | Governance_Kernel | `governance-kernel` (CG-04), see `failover.md` | X8 |
| Failure scenario 7: deletion and Tombstone | 9 | Governance_Kernel issues | `governance-kernel` (CG-03) | X9 |
| Failure scenario 1: array health inside a node | 9, 10.4 | Disk_Redundancy reports only | `storage-abstraction` driver | Capability report |
| Revoked node access | 9 | Security issues, Storage_Replication enforces | `security-kernel` | X12 |
| Storage health model (four dimensions) and alerts | 10 | Health reporting (Read_Model) | `health-observability` | Reads Replica records, scrub records, node reports. Governance reads the node report directly for INV-026. |

## 2. Replication modes (Requirement 10.5)

### 2.1 The three modes

| Mode | Applies to | Ordering guarantee | Conflict handling | Failure behavior |
|---|---|---|---|---|
| **M1 Synchronous commit** | The Catalog Authority_Domain only (small metadata writes). | Total order per Authority_Domain, assigned by the current authority holder under the current Authority_Epoch. A write is acknowledged only after it is durable on the authority and on the acknowledgment set that the topology requires. | None can arise. There is one writer per domain. A write from any other node is rejected at the Governance_Kernel (INV-021). | A write that cannot reach its acknowledgment set blocks until durable or until its timeout, then fails as a whole. No partial commit is visible. The Operating_Mode that applies during the block is defined in `failover.md`. |
| **M2 Asynchronous, content-addressed** | Media objects (Stored_Objects) across Storage_Nodes. | No order across objects. Per Replica, state transitions are serial and follow section 3. Per object, the Replica set converges when every Replica is HEALTHY at the current revision. | Objects are immutable and addressed by content identity, so two writes of the same identifier carry the same bytes and cannot conflict. A new revision is a new Stored_Object, never an overwrite (INV-001). Older Replicas become STALE. There is no merge. | A lagging or unreachable Replica node leaves its Replica in its current state. The lag is visible as Replica state and Time_At_Risk (section 8). Replication retries are idempotent because Replica identity is (object, node) (INV-006). |
| **M3 Gateway-fenced to a passive target** | Storage_Targets that cannot enforce an Authority_Epoch (default for cloud buckets, shares and removable disks). | Eventual. The Gateway or Storage_Node in front applies the epoch check before each write. | The Gateway rejects a write with a stale Authority_Epoch (INV-021). Otherwise as M2. | If the Gateway is down, writes to that target stop and other targets are unaffected. The target's Replicas are not counted while the Gateway is unreachable. |

Recommendation (Confidence: Medium, pending benchmark evidence, Requirement 17.3 and 17.4): M1 for the Catalog domain only, M2 for media objects. At photo and video scale, verify-then-converge costs less than synchronous replication. M3 is used only where a passive target is part of the topology (topology F, share-based secondaries).

### 2.2 Rules common to M2 and M3

1. **Placement is decided, then executed.** Storage_Replication (module `replication-engine`) decides the target node for each Stored_Object from the tier's placement rules ([storage-architecture.md section 6.2](./storage-architecture.md#62-the-tier-table), rows 1 and 2), after the Governance_Kernel has assigned the tier (X3, CG-02). The decision is a precondition of MISSING to PENDING. Section 1.1 gives the owner of each step.
2. **The receiver pulls.** The receiving node (or Gateway) fetches the object from a verified source in chunks. Each chunk is checked against its per-chunk checksum. A failed chunk is retried and never advances the transfer position. The transfer is resumable from the last verified chunk.
3. **Verify before healthy.** After the last chunk, the receiver reads back the stored bytes and compares the whole-object checksum with the Stored_Object's content hash. Only a match moves the Replica to HEALTHY (Requirement 10.6, INV-013). A transfer that is merely complete is not healthy (INV-008).
4. **One Replica per (object, node).** A retried placement finds the existing Replica record and continues it. It never creates a second one.
5. **Epoch on every write.** Every Put carries the Authority_Epoch ([storage-architecture.md section 5.1](./storage-architecture.md#51-boundary-rules), rule 3). A Replica node rejects a lower epoch than the highest it has seen for the domain.
6. **Source rule.** A source is a Replica in HEALTHY state whose bytes are read and checksummed while being sent, or a verified backup object (section 6.4). A STALE, SUSPECT, CORRUPTED, REPAIRING, PENDING, TRANSFERRING or VERIFYING Replica is never a source (INV-018, INV-023).
7. **Node failure does not delete.** Loss or failure of one node never causes removal of verified Replicas on other nodes (INV-014).

### 2.3 Ordering guarantees in summary

| Question | Answer |
|---|---|
| Are two objects replicated in the order they were ingested? | Not guaranteed. The repair and placement queue orders by risk (section 8.4), not by ingest time. |
| Can a Catalog entry reference a revision that has no verified Replica? | No. The ingest Commit_Gate requires a verified staged object. Replica count beyond one is then raised by M2 and reported as Time_At_Risk until the tier minimum is met. |
| Can a Replica of an old revision be mistaken for the current one? | No. Section 3 treats a Replica of a superseded revision as STALE, and a STALE Replica is not counted or used as a source. |
| Can an older Replica overwrite a newer one? | No. Revisions are separate Stored_Objects. A resync of a STALE Replica fetches the current revision as a new object. |

### 2.4 Replication lag objective

The time from ingest commit until the verified Replica count reaches the tier minimum is the initial Time_At_Risk of a new asset. The objective for its upper bound is the RPO of the tier ([storage-architecture.md section 6.2](./storage-architecture.md#62-the-tier-table), row 15). Section 8 reports it. The actual figure per Library_Scenario comes from the Capacity_Model (Requirement 14.4). This is an Assumption (A-131).

## 3. Replica state machine, storage view (Requirement 10.6)

The nine states, their transitions and their guards are in [domain-lifecycle.md section 5.2](../02-architecture/domain-lifecycle.md#52-replica). This section does not redefine them. It states what each state means for counting, serving reads and use as a repair source.

```mermaid
stateDiagram-v2
    [*] --> MISSING
    MISSING --> PENDING
    PENDING --> TRANSFERRING
    TRANSFERRING --> VERIFYING
    VERIFYING --> HEALTHY
    VERIFYING --> MISSING
    HEALTHY --> STALE
    HEALTHY --> SUSPECT
    SUSPECT --> CORRUPTED
    SUSPECT --> HEALTHY
    CORRUPTED --> REPAIRING
    REPAIRING --> HEALTHY
    STALE --> TRANSFERRING
```

| State | Counts as verified Replica | Served to reads | May be a repair source | Meaning |
|---|---|---|---|---|
| MISSING | No | No | No | Placement is wanted and no bytes are accepted yet, or verification failed. |
| PENDING | No | No | No | Placement decided, transfer not started. |
| TRANSFERRING | No | No | No | Bytes are arriving. Partial bytes are never visible as an object (INV-008). |
| VERIFYING | No | No | No | All bytes received, checksum comparison running. |
| HEALTHY | Yes, if the node is counted reachable | Yes | Yes, after the source read check (section 2.2, rule 6) | Verified against the content hash at the current revision. |
| STALE | No | Only as an older revision, labeled so | No | Holds a superseded revision. |
| SUSPECT | No | No, reads fall back to another HEALTHY Replica | No | A scrub or read found an anomaly. Not yet confirmed. |
| CORRUPTED | No | No | No (INV-018) | A second verification read confirmed the mismatch. Bytes are quarantined (section 6). |
| REPAIRING | No | No | No | A verified source is being copied to replace the corrupt bytes. |

Storage-specific rules:

1. **A SUSPECT Replica is not counted.** Counting stops at the first anomaly, not at confirmation. This favors honest reporting over a quiet count. A false positive returns to HEALTHY and the count recovers (Assumption A-132, confidence Medium).
2. **The second verification read bypasses caches.** It reads from the medium, not from an operating-system or application cache, so that a transient read error is separated from stored damage. Where the platform cannot guarantee an uncached read, the read is repeated after the cache is dropped, and the result is recorded as lower-confidence evidence (Unverified, UC-S21).
3. **Node reachability is an attribute, not a state.** A Replica on an unreachable node keeps its state, and its count status follows section 8.1. This keeps the nine states of Requirement 10.6 unchanged.
4. **Retirement is not a state.** A Replica record is removed only when its node, volume or target is decommissioned or lost (section 9) or by an explicit purge command. The removal passes the last-verified-Replica rule (section 7).
5. **Repair attempts that fail.** The guard table has no transition from REPAIRING back to CORRUPTED. Until it has one, a repair whose verification fails discards the new bytes, leaves the Replica in REPAIRING, keeps the corrupt copy and retries with a different verified source, up to a bounded number of attempts (A-133). After that it raises an alert (section 10.7). This is recorded as an open item (section 11.3).
6. **Objects with no content on a lost medium.** If a disk is lost and the bytes are gone, the Replica record is retired and a new Replica starts at MISSING on a node chosen by the placement decision. No transition from HEALTHY to MISSING is needed.

## 4. Checksum choice (Requirement 10.7)

| Topic | Decision |
|---|---|
| Algorithm for Stored_Object identity and Replica verification | A cryptographic hash from the SHA-2 family, with SHA-256 as the baseline. Content addressing depends on collision resistance, so a non-cryptographic checksum is never used for identity or for Replica verification. Final choice and revisit condition are fixed in ADR-019 (decision deferred by the design). |
| Stored form | The hash is stored with an algorithm identifier and a length, so a record states which algorithm produced it. Verification always uses the recorded algorithm. |
| Per-chunk checksums | Used during transfer and resumption to find a bad chunk early. They may use a fast checksum. They never replace the whole-object hash. A transfer is complete only after the whole-object hash matches (INV-008). |
| Where the reference hash lives | In the Stored_Object record, in the Catalog, and in each backup manifest. A Replica is compared against the Catalog value. If the Catalog value and a manifest value disagree for one object, that is a reconciliation case (Requirement 28), not a repair case. No Replica is changed until it is resolved. |
| Algorithm change | A change is a governed migration. The new hash is added next to the old one and both are verified for each object. An object's record switches to the new algorithm only after every Replica has been verified with it. A migration never makes a Replica HEALTHY without a verification. |
| Candidate faster algorithm | A faster, equally collision-resistant hash is a candidate if it becomes a standard. Revisit when the benchmark plan shows that hashing, not disk read, bounds scrub time on supported hardware (Assumption A-134, Low). |
| Hardware or file-system checksums | Checksums done by a file system, RAID layer or provider are an extra layer. They never substitute for the content-hash verification, because they do not prove that the bytes equal the Stored_Object. |

## 5. Scrubbing (Requirement 10.7)

### 5.1 Scrub levels

| Level | Operation | What it finds | Port operation |
|---|---|---|---|
| S0 Existence and size | Check that each Replica's bytes exist and have the recorded size. | Missing or truncated objects, objects removed outside the system. | Stat, Enumerate |
| S1 Full verification | Read every byte of the Replica and compare the content hash. | Bit rot, bad sectors, silent corruption. | Verify |

Cadence per tier is the tier-table row 12. S1 is the "full checksum read". S0 is the "existence and size check" at the cadence in the same row. This document adds no second value.

For a Storage_Target whose server-side verification is not Verified, S1 means reading the bytes back to the verifying node. That costs request and egress charges. The cloud storage research lists them in its [capability summary](../01-research/cloud-storage.md#6-capability-summary-for-capability_descriptors-101).

### 5.2 What scrub does and does not change

- Scrub is read-only. It never repairs, moves or deletes on its own. A finding moves the Replica to SUSPECT and queues the confirmation read (section 3).
- A passing S1 records the verification time of the Replica. That time feeds the scrub status (section 10.3).
- A scrub pass that is interrupted resumes from its checkpoint. It does not count as a full pass until every Replica in its scope has a verification time inside the cadence window.

### 5.3 Event-triggered scrub

An S1 for the affected scope runs ahead of its schedule after:

| Trigger | Scope |
|---|---|
| A node returns after being unreachable beyond the offline grace (section 8.1) | Every Replica on that node. The Replicas are not counted until the pass completes or until reconciliation says otherwise (section 9, scenarios 2 and 3). |
| An unclean shutdown, power loss or crash of a node | Replicas written in the last scrub cadence window. |
| A reported disk or file-system error | The affected volume. |
| A completed repair | The repaired Replica (the repair's own verification already counts, section 6.3). |
| A volume rebuild after Disk_Redundancy recovery | The rebuilt volume. |

### 5.4 Scheduling order

Within the available budget, the scheduler takes work in this order:

1. Replicas of objects with the fewest verified Replicas.
2. Replicas with the oldest verification time.
3. Replicas of the highest tier among equals.

### 5.5 Resource limits

All values are Assumptions (A-135, Low). They are configurable and are replaced by Capacity_Model and benchmark results.

| Limit | Default | Reason |
|---|---|---|
| Read rate per volume | At most 25% of the volume's measured sequential read rate, and at most 5% while foreground reads or ingest to that volume are active | Scrub must not make the library unusable. |
| Concurrent S1 streams per physical volume | 1 | Parallel streams on one disk cause seeks and slow both. |
| Run only when | Mains power, not thermally throttled, and node not in a user-set quiet-hours block | Avoids battery drain and heat on small hardware. |
| Free-space interaction | Scrub reads only, so it continues when a node is full | Detection matters most when repair is not possible. |
| Cloud and other metered targets | A monthly egress and request budget set by Policy. If the budget cannot cover a full S1 inside the cadence, scrub verifies a random sample sized from the budget and the target reports **sampled coverage** | The cost is part of the cadence decision, not a hidden side effect. |
| Feasibility check | required_rate = replica_bytes_on_volume / (cadence x usable_fraction), where usable_fraction is the share of the day scrub may run at its rate cap. If required_rate exceeds the rate cap, the scrub status is Degraded from the start and the health model says why. | A cadence that the hardware cannot meet must show as a gap, not as silent lateness. |

Sampled coverage on a metered target never makes the scrub status Healthy. The coverage criteria of section 10.3 apply.

## 6. Corruption quarantine and verified-source repair (Requirement 10.8)

### 6.1 Detection to quarantine

1. A scrub, a read or a verification step reports an anomaly. The Replica moves HEALTHY to SUSPECT. Reads switch to another HEALTHY Replica.
2. The confirmation read (section 3, rule 2) runs. If it matches the content hash, the Replica returns to HEALTHY and the cause is recorded as transient. If it does not match, the Replica moves to CORRUPTED.
3. **Quarantine.** The corrupt bytes are marked quarantined on their node. A quarantined object is not served, not used as a source for any Replica, not included in a backup run as a source object and not listed as a copy in any protection report (INV-018). The bytes are not deleted.
4. Storage_Replication (`integrity-repair`) records the event, the node, the volume, the detection method and the time, and emits `ReplicaDegraded` (X4). It queues the object in the priority repair queue (section 8.4) if the verified count is now below the tier minimum, and queues it as normal repair otherwise. The Governance_Kernel audits the resulting commands and does not own the queue.
5. Repeated corruption on one node or volume raises a node-level alert (section 10.7). It indicates failing hardware and does not change the per-object rule.

### 6.2 Verified-source rule

A repair source must satisfy all of these:

| # | Condition | Reason |
|---|---|---|
| 1 | The source Replica is HEALTHY. | INV-023 and INV-018. |
| 2 | The source holds the same Stored_Object identifier (same content hash) as the Replica being repaired, and that identifier belongs to the current revision. | The revision matches (Requirement 10.8). Content addressing makes "same bytes" equal "same identifier". |
| 3 | The source bytes are checksummed during the read. A mismatch aborts the transfer and moves the source to SUSPECT. | A source verified last month is not trusted blindly. The read is the verification. |
| 4 | The repair command passes the Commit_Gate and records the source. | INV-023. |

A STALE Replica is not a source for the current revision, even though its bytes may be intact. It is a source only for the revision it holds, and only if that revision is the one being repaired.

### 6.3 Repair procedure

1. Choose the target location. Prefer a new location on the same node (the replacement is written beside the corrupt copy). If the node lacks space, repair onto another node instead. The corrupt copy is never deleted to make room (section 9, scenario 5).
2. Move the Replica CORRUPTED to REPAIRING. Copy from the verified source in chunks.
3. Verify the new bytes against the content hash. Only a match moves the Replica to HEALTHY (INV-013). A mismatch discards the new bytes and retries with another source (section 3, rule 5).
4. **Retention of the corrupt copy.** The corrupt bytes stay in quarantine until a verified replacement exists. After that, their removal is a governed command that is allowed no sooner than a retention window (A-136, 7 days, Low), so that a later finding can still compare them. They are removed only if the removal does not reduce the verified count below the tier minimum, which it cannot, because quarantined bytes are not counted.
5. The repair never removes the last verified Replica (section 7).

### 6.4 Repair from backup

When no HEALTHY Replica exists, the verified source may be an object from a Recovery_Point.

- The Recovery_Point must be in a state that allows restore. A VALIDATED point is preferred. A COMMITTED point that is not VALIDATED may be used only as a labeled, audited, best-effort source ([domain-lifecycle.md section 5.5](../02-architecture/domain-lifecycle.md#55-recovery_point)).
- The object is checksummed on read and must match the content hash. A backup object that fails the check is not a source.
- The restore of a Replica from backup is a repair command, not a restore of a library. Restore procedures are in the backup and recovery documents.
- Repair from a backup creates a Replica. It does not change the backup.

### 6.5 When no verified source exists

If every copy of an object is CORRUPTED or absent and no verified backup object exists:

1. All corrupt copies are kept in quarantine. Nothing is deleted.
2. The asset is reported as having no verified copy, at the highest alert severity (section 10.7).
3. The user is told which Devices or other locations may still hold a local copy. The Device rule of INV-029 means a Device that has no Protection_Receipt for this revision still has its file.
4. Quarantined bytes remain available for manual inspection, because partially damaged media may still be readable by other tools. They are never presented as a valid Original.

## 7. The last-verified-Replica rule (Requirement 10.9)

> **No repair, tier change, node removal or other Replica removal may remove the last verified Replica of a Stored_Object.**

"Last verified Replica" means the only Replica of the object that counts as verified at the moment of evaluation (section 1). Backup copies are not counted, so the rule holds even when a backup exists.

### 7.1 Operations that the rule covers

| Operation | How the rule applies |
|---|---|
| Repair | The corrupt copy is retained until a verified replacement exists. Repair writes the replacement first and never replaces in place without a verified copy elsewhere. |
| Tier change to a lower tier | Replicas above the new minimum may be removed. A Replica that the new tier still counts is never removed. At least one verified Replica remains in every case ([storage-architecture.md section 6.3](./storage-architecture.md#63-tier-changes-and-privacy_class)). |
| Node removal, drain or decommission | The node's Replicas are removed only after the object has at least the tier minimum on other nodes, and at least one in every case. If placement elsewhere is impossible, the drain stops and lists the blocked objects. |
| Rebalancing or capacity reclaim | A move creates the new Replica, verifies it, then removes the old one. |
| Removal after a committed Tombstone | Allowed only if the removal leaves the count at or above the tier minimum, except through an explicit user purge command (Requirement 27.6). |
| Garbage collection of STALE or quarantined bytes | Neither counts as verified. Their removal cannot lower the verified count. A quarantined copy is still kept until a verified replacement exists (section 6.3). |

### 7.2 How it is enforced

1. The Remove operation of the storage port ([storage-architecture.md section 5.2](./storage-architecture.md#52-port-operations-conceptual)) is refused if it would remove the last verified Replica.
2. The check runs twice: when the command passes the Commit_Gate and again at execution, against the Replica set as it is at that moment. A Replica set that changed in between (for example another removal that already ran) fails the second check.
3. Removals of Replicas of one Stored_Object are serialized. Two removals cannot both pass on the same snapshot of the count.
4. The explicit user purge is the only exception. It is a governed command that tells the user whether crypto-erasure or retention expiry applies and what remains in backups (Requirement 27.7).
5. A refusal is reported with the object, the operation and the count at the time. A refusal is not an error that is retried silently.

## 8. Under-replication, alerting and Time_At_Risk (Requirement 10.10)

### 8.1 What counts

For each asset, the **verified count** is the number of its verified Replicas (section 1) for the current revision of every Stored_Object of the asset. The asset is **under-replicated** when the verified count of any of its Stored_Objects is below the Replica minimum of its Protection_Tier (tier-table row 1, the minimum value). Being below the target and at or above the minimum is below target, not under-replication. It is reported as compliance state "meets minimum" (Requirement 12.23) and does not raise this alert.

Node reachability and the count:

| Node status | Counted | Re-placement actions |
|---|---|---|
| Reachable | Yes | As normal |
| Unreachable for less than the **offline grace** | No. The count is lowered at once so that reports are not overstated. | Held, so that a short outage does not start mass copying |
| Unreachable beyond the offline grace | No | Start. New Replicas are placed on other nodes from verified sources |
| Returned after the offline grace, not yet re-verified | No | Replicas count again only after the event-triggered scrub (section 5.3) verifies them |

The offline grace is a Policy value. Default 4 hours (A-137, Low). It is separate from the Maximum_Offline_Period of Requirement 27.3. The Maximum_Offline_Period is configurable per Storage_Node and per Device, is not hard-coded here, and decides when a node must reconcile before submitting changes.

### 8.2 Alert

When the verified count of an asset falls below the tier minimum, the Storage_Replication design does all three of these (Requirement 10.10):

1. **Raise an alert** for the asset or, when many assets are affected by one cause, one grouped alert that names the cause (for example the node) and the number of assets.
2. **Move the asset to the priority repair queue** (section 8.4).
3. **Report the Time_At_Risk** (section 8.3).

The alert is raised at the moment the count falls below the minimum. While a node is inside its offline grace, the alert severity is Warning. It escalates as section 10.7 states.

### 8.3 Time_At_Risk

Time_At_Risk is the period in which an asset has fewer verified Replicas than its tier minimum (Glossary).

| Item | Definition |
|---|---|
| Start | The instant the verified count drops below the minimum, including a new asset whose count has not yet reached its minimum after the ingest Commit_Gate. |
| End | The instant the verified count is at or above the minimum again, as recorded by the Replica reaching HEALTHY and the node counted as reachable. |
| Current episode | Now minus start, while the asset is under-replicated. |
| Cumulative | The sum of all episodes in a reporting window. Windows reported: 30 days and 365 days. |
| Aggregates reported | The longest current episode in the library, the number of assets currently at risk, by tier, and the cause grouping. |
| Zero-copy case | An asset with no verified Replica is flagged separately as "no verified copy". Its Time_At_Risk is reported like any other and is escalated first. |
| Not included | Time during which the asset is below target but at or above minimum. |

Time_At_Risk is measured from recorded Replica state changes. It is a Read_Model of the Replica records and is not an authoritative writer (Requirement 9.14). The expected Time_At_Risk after a node failure for each Library_Scenario is a Capacity_Model output (Requirement 14.4). Measured values are compared with it in the benchmark plan.

An asset under-replicated for longer than the RPO of its tier (tier-table row 15) triggers the escalation of section 10.7 (A-138, Low).

### 8.4 Priority repair queue

Assets that are under-replicated, and new assets whose count has not reached the minimum, share one queue. Order:

1. Assets with no verified Replica (restore from backup, section 6.4).
2. Larger deficit first (minimum minus verified count).
3. Higher tier first (Critical, Important, Standard).
4. Longer current Time_At_Risk first.

Rules:

- Repair and priority placement take bandwidth and I/O before scrub, rebalancing and drain (section 5.5). A repair never starts if the source cannot be verified (section 6.2).
- Where the cause is one node (for example a lost node), the queue is built once for the whole node and re-ordered as Replicas complete.
- Re-placement needs capacity on the target. A target without capacity or without an unknown or critical storage health is not chosen (INV-026).

## 9. Failure scenarios (Requirement 10.11)

Each scenario states detection, behavior, effect on Replicas, recovery and what is guaranteed. "Verified count" and "Time_At_Risk" are as defined in section 8. Authority and rejoin steps are Requirement 11 and are not repeated.

| # | Scenario | Detection | Behavior and Replica effect | Recovery | Guarantee |
|---|---|---|---|---|---|
| 1 | **Disk failure** | Volume or device error from the node, a failed S0 or S1, a Disk_Redundancy degrade report. | A single failing disk in a redundant volume (Disk_Redundancy) lowers node health to Degraded and starts no re-placement, because the Replicas are still readable. Disk_Redundancy is not a backup, and a redundant volume does not count as a second Replica. Without redundancy, or after redundancy is lost, the node's Replicas on the volume are unreadable: they are retired from the node and the objects are re-placed from verified sources. | Replace the disk. Rebuild the volume. Run the rebuild-triggered S1 (section 5.3). Re-placement from verified sources continues in the priority queue. | The last verified Replica is never removed by software. Objects whose only verified Replica was on the failed disk fall to "no verified copy" and are restored from backup if one exists (section 6.4). |
| 2 | **Node loss** (the node is gone or declared lost) | Unreachable beyond the offline grace, or the user declares the node lost. | Replicas on the node are not counted. When the node is declared lost, its Replica records are retired and re-placement starts at once, without waiting for the grace. If the node held the authority, authority transfer follows Requirement 11. | Re-place from verified Replicas. Add a new node and rebalance. | Failure of one node never deletes verified Replicas elsewhere (INV-014). Time_At_Risk is reported for every asset that fell below its minimum. |
| 3 | **Node offline beyond its Maximum_Offline_Period** | Unreachable for longer than the configured period for that node. | The node's Replicas stay uncounted. Before the node submits any change, it reconciles against current Tombstones and the authority state (Requirement 27.5, INV-030). It deletes no Replica on its own for a Tombstone it learns about until reconciliation completes. It never re-adds an object that a Tombstone deleted without the review path of Requirement 27. | On return, the node reconciles, then the S1 of section 5.3 runs. Replicas that pass count again. Replicas of newer revisions become STALE and resync. A rejoin with a lower epoch follows `failover.md`. | No silent merge. No deleted asset reappears without review. |
| 4 | **Silent corruption** | S1, a read checksum failure or a repair source check (section 6). | SUSPECT, confirmation, CORRUPTED, quarantine. The count drops by one. | Repair from a verified source (section 6.3). | The corrupt copy is retained until a verified replacement exists. A corrupt copy is never a source. |
| 5 | **Full disk** | Capacity status Degraded or Critical (section 10.4), a failed Put with no-space result. | The node stops advertising capacity and stops accepting new Replicas (INV-026). A failed write leaves no HEALTHY Replica. Partial transfer files are discarded or kept only for resume. Hub ingest staging that cannot be written produces no Ingest_Receipt, so the Device keeps its copy and the asset is not reported protected (Requirement 26.13). Scrub continues, because it only reads. Repair uses the repair reserve (section 10.4). | Free space by an explicit, governed action (add storage, move Replicas to another node, lower the tier through a command that follows section 7). Re-place elsewhere meanwhile. | Software never deletes media, quarantined bytes or Replicas on its own to free space. |
| 6 | **Network partition** | Heartbeat loss between nodes while each side is up. | Replicas on the far side are not counted by the near side. M2 needs no coordination, so content-addressed Replicas cannot diverge. M1 writes (Catalog) are accepted only on the side that holds authority under the current epoch. A two-node topology has no quorum, so promotion is manual (Requirement 11.11). Replicas of a revision created during the partition appear as STALE or MISSING on the other side. | After the partition heals, nodes compare object lists (Enumerate), resync STALE Replicas and re-verify only what is missing or changed. Authority questions follow `failover.md`. | No two nodes accept conflicting authoritative writes (INV-021). A partition does not delete Replicas. |
| 7 | **Accidental deletion** | Two cases. (a) A user or rule deletes through the system. (b) Bytes disappear outside the system. | (a) The deletion goes through trash and a Tombstone, passes its Commit_Gate, and Replicas are removed only after the Tombstone is committed and only above the tier minimum (Requirement 27.6, section 7). Deletion never reaches an independent Backup_Repository (INV-015). (b) A Replica whose bytes are missing without a committed Tombstone is a loss, not a deletion. The S0 check moves it to SUSPECT, then CORRUPTED, and repair from a verified source starts. | (a) Restore from trash within retention, or from a Recovery_Point. (b) Repair as in scenario 4. | Replication propagates deletion by design. Only the independent backup protects against it, which is why Replicas alone do not meet any tier's backup requirement. |
| 8 | **Wrong-node reconnection** | A node connects that is not the node the records expect. | Three cases. (a) A node with an unknown identity key is not trusted and cannot join without pairing. (b) A known node restored from an old snapshot or clone has a lower epoch or a Replica inventory that differs from the Catalog. Its writes after the most recent promotion are quarantined for review (Requirement 11.13). Its Replicas are not counted until reconciled and re-verified. (c) A disk or volume moved to another node is detected by the volume identity in the failure-domain declaration. It is not accepted as that node's Replica store until a user decision and a re-verification. | Follow the rejoin procedure in Requirement 11 (`failover.md`). Then run S0 and S1 on the node. | A node does not gain write authority by reconnecting (INV-019, INV-022). Media on it without a Catalog entry is quarantined, not deleted (INV-014, Requirement 28.4). |

## 10. Storage health model (Requirement 10.13)

### 10.1 Principles

1. **No status without criteria.** Every status value below is defined by criteria on named metrics. A status the criteria cannot support is **Unknown**. It is never reported as Healthy.
2. **Four statuses per dimension:** Healthy, Degraded, Critical, Unknown.
3. **Four dimensions:** Replica health, scrub status, capacity, node availability.
4. **Overall status** is Critical if any dimension is Critical, else Unknown if any is Unknown, else Degraded if any is Degraded, else Healthy. Unknown never hides a Critical, and never reads as Healthy.
5. **Reporting is scoped.** Status is reported per node and per Storage_Target for capacity, node availability and scrub status, and per asset group (tier, album, library) for Replica health.
6. **Health is not protection.** A Healthy storage status does not mean any asset is protected. Protection is derived from the compliance state of the tier (meets target, meets minimum, below minimum) and the receipts of Requirement 26.
7. **Freshness.** A metric older than the freshness window (default three reporting intervals, A-139) is treated as unknown.
8. **Source of truth.** The health model is a Read_Model. It reads Replica records, scrub records and node reports. It is not an authoritative writer and enforces no Invariant independently (Requirement 9.14). Where the Governance_Kernel needs a fact (INV-026), it reads the node report directly.

All thresholds are Assumptions (A-140, Low) until the Capacity_Model and benchmark plan supply data.

### 10.2 Replica health

| Metric | Source |
|---|---|
| Assets by compliance state (meets target, meets minimum, below minimum) | Replica records and tier table |
| Replicas by state (count of each of the nine states) | Replica records |
| Count of assets with no verified copy | Replica records |
| Largest current Time_At_Risk | Section 8.3 |
| Repair queue length and age of oldest item | Section 8.4 |
| STALE Replicas older than the staleness limit (default 24 hours, A-141) | Replica records |
| Failed repair attempts outstanding | Section 3, rule 5 |

| Status | Criteria (all must hold) |
|---|---|
| Healthy | Every asset in scope meets its target. No Replica in SUSPECT, CORRUPTED or REPAIRING. No STALE Replica older than the staleness limit. |
| Degraded | No asset below minimum, and at least one of: an asset meets minimum but not target; a Replica in SUSPECT, CORRUPTED or REPAIRING with repair progressing; a STALE Replica older than the staleness limit. |
| Critical | At least one of: any asset below its minimum (under-replicated); any asset with no verified copy; a repair that failed its bounded attempts; the oldest repair queue item older than the RPO of its tier. |
| Unknown | The Replica records for the scope are older than the freshness window, or the nodes holding the scope's Replicas have not reported. |

### 10.3 Scrub status

Definitions: **cadence** is tier-table row 12. **Coverage** is the share of Replicas in scope (by count, and also by bytes) whose last full verification is inside the cadence. **Age** is time since a Replica's last full verification, where the verification at ingest or repair counts.

| Metric | Source |
|---|---|
| Coverage by count and by bytes | Scrub records |
| Oldest verification age, as a multiple of the cadence | Scrub records |
| Last pass: started, finished, aborted | Scrub records |
| Projected completion time at the current rate | Scrub scheduler |
| Feasibility result (section 5.5) | Scrub scheduler |
| Sampled coverage flag on metered targets | Scrub records |

| Status | Criteria (all must hold) |
|---|---|
| Healthy | Coverage is 100% by count and by bytes. Not sampled-only. The feasibility check passes. No pass aborted without a resume. |
| Degraded | Coverage is at least 90%, and the oldest age is at most 2 x cadence. Or: the feasibility check fails, or coverage is from sampling only, or a pass aborted and has not resumed. |
| Critical | Coverage is below 90%, or any Replica has an age above 2 x cadence. |
| Unknown | The node or target has not reported scrub records within the freshness window, or has never reported and has Replicas older than one cadence. |

A Replica younger than one cadence is covered by its verification at placement.

### 10.4 Capacity

Definitions: **free fraction** = free bytes / total bytes of the volume. **Repair reserve** = capacity kept free for repair. Default 5% of the volume (A-142, Low). The Capacity_Model supplies the sized figure (Requirement 14.2). **Underlying storage health** is a report from the node that comes from device, RAID or file-system signals (read and write errors, degraded array, volume offline).

| Metric | Source |
|---|---|
| Free fraction and free bytes after reserve | Node report |
| Underlying storage health (OK, degraded, failed, no signal) | Node report |
| Projected days to full at the 30-day average growth | Capacity trend |
| Free space on quarantine and staging areas | Node report |

| Status | Criteria (all must hold) |
|---|---|
| Healthy | Free fraction is at least 20% and free bytes exceed the repair reserve. Projected days to full is at least 60. Underlying storage health is OK. |
| Degraded | Free fraction is at least 10% and below 20%, or free bytes are at or below the repair reserve, or projected days to full is between 14 and 60, or underlying storage health is degraded. |
| Critical | Free fraction is below 10%, or projected days to full is below 14, or underlying storage health is failed, or a Put failed with no-space in the last reporting interval. |
| Unknown | The node reports no underlying storage health signal (for example a share with no signal), or the capacity report is older than the freshness window. |

INV-026: a node whose underlying storage health is Unknown or Critical must not advertise healthy storage capacity. The placement decision does not choose a node whose capacity status is Critical or Unknown (section 8.4). Existing Replicas on such a node stay readable and continue to be scrubbed.

### 10.5 Node availability

Definitions: **heartbeat interval** is 60 seconds (A-143, Low). **Missed** means no accepted heartbeat for two intervals. **Offline grace** is section 8.1. **Maximum_Offline_Period** is the configured value for that node (Requirement 27.3).

| Metric | Source |
|---|---|
| Time since last heartbeat | Hub or health monitor |
| Offline duration compared with the offline grace and the Maximum_Offline_Period | Health monitor |
| Authority holder reachable (for authority holders) | Authority state |
| Reconciliation pending after return | Node lifecycle |

| Status | Criteria (all must hold) |
|---|---|
| Healthy | Heartbeat received within two intervals. No reconciliation pending. |
| Degraded | Heartbeat missed, and the node has been unreachable for less than the offline grace. Or the node returned and its reconciliation or re-verification is pending. |
| Critical | Unreachable for longer than the offline grace, or longer than its Maximum_Offline_Period, or an authority holder that no other node can replace is unreachable. |
| Unknown | The monitor has no heartbeat history for the node (new or never seen), or the monitor itself has not run within the freshness window. A missing heartbeat from a known node is not Unknown. It is Degraded or Critical by the rows above. |

### 10.6 Per-node and per-target summary

A node reports one row per dimension. A passive Storage_Target reports capacity and scrub status, and reports node availability for its Gateway or probing node. Where the target cannot supply a signal (for example a share with no storage health signal), that dimension is Unknown, and the Capability_Descriptor of [storage-architecture.md section 3](./storage-architecture.md#3-storage_target-types-and-capability_descriptors) states why.

### 10.7 Alert conditions

Each alert has a trigger, a severity, a first action and a clear condition. A clear needs the criteria that raised it to be false for one full evaluation interval, so that an alert does not flap.

| ID | Trigger | Severity | First action | Clears when |
|---|---|---|---|---|
| AL-01 | An asset is under-replicated (verified count below tier minimum). | Warning while the cause is inside the offline grace. Error otherwise. Critical after Time_At_Risk exceeds the tier RPO. | Queue the asset (section 8.4), report Time_At_Risk, group by cause. | Count is at or above the minimum. |
| AL-02 | An asset has no verified copy. | Critical | Attempt repair from backup (section 6.4). Notify the user with the Device hint (section 6.5). | A verified Replica exists. |
| AL-03 | A Replica is CORRUPTED. | Error | Quarantine and queue repair. | Replacement HEALTHY. |
| AL-04 | Repeated corruption on one volume or node (default three in 30 days, A-144). | Error | Run the volume S1 and report hardware suspicion. | No new corruption for 30 days, and S1 passes. |
| AL-05 | A repair failed its bounded attempts. | Error | Try another source. Ask the user if none remains. | Repair succeeds. |
| AL-06 | Scrub status is Degraded or Critical. | Warning for Degraded, Error for Critical. | Report which Replicas are late and why (feasibility, pause, abort). | Status is Healthy. |
| AL-07 | Capacity status is Degraded or Critical. | Warning for Degraded, Error for Critical. | Stop placement on the node when Critical. Report the projected days to full. | Status is Healthy. |
| AL-08 | Underlying storage health is failed. | Critical | Mark the node Critical for capacity, stop advertising capacity (INV-026), start the disk failure path (section 9, scenario 1). | Volume replaced and rebuilt. |
| AL-09 | A node is unreachable beyond its offline grace. | Error | Start re-placement. | Node returned and re-verified. |
| AL-10 | A node is unreachable beyond its Maximum_Offline_Period. | Error | Require reconciliation before any change from the node (Requirement 27.5). | Reconciliation done. |
| AL-11 | A removal was refused by the last-verified-Replica rule. | Warning | Report the object, operation and count (section 7.2). | The command is withdrawn or the count changes. |
| AL-12 | Any dimension is Unknown for longer than one freshness window. | Warning | Report what is missing and which signal is absent. | The signal returns. |
| AL-13 | A Replica or object has a hash mismatch between the Catalog and a manifest. | Error | Open a reconciliation case. Change no Replica (section 4). | Reconciled. |

Alerts reach the user through the notification design. Delivery channels are outside this document.

## 11. Assumptions, unverified claims and open items

### 11.1 Assumption register

Provisional identifiers, to be registered in identifier order in the [assumptions log](../10-validation/assumptions-log.md) by the task that owns the log.

| ID | Statement | Confidence | Basis and revisit condition |
|---|---|---|---|
| A-131 | The replication lag upper bound for a new asset is the RPO of its tier. | Low | RPO values are themselves Assumptions (A-115). Revisit with Capacity_Model replication times. |
| A-132 | A SUSPECT Replica is not counted until confirmed healthy. | Medium | Conservative reporting. Revisit if false positives are frequent in benchmarks. |
| A-133 | A failing repair retries with other sources up to three attempts before alerting. | Low | A guess to avoid endless loops. |
| A-134 | Hashing speed does not bound scrub time on supported hardware, so SHA-256 stays the baseline. | Low | Revisit with the benchmark plan. |
| A-135 | Scrub limits: 25% of sequential read rate, 5% under foreground load, one stream per volume. | Low | Revisit with benchmark results. |
| A-136 | Quarantined corrupt bytes are kept 7 days after a verified replacement exists. | Low | Revisit with disk cost and forensic need. |
| A-137 | The default offline grace is 4 hours. | Low | Depends on how often home nodes sleep. Revisit after first user topologies. |
| A-138 | Escalation to Critical when Time_At_Risk exceeds the tier RPO. | Low | Reuses the RPO as the risk-time limit. |
| A-139 | The freshness window is three reporting intervals. | Low | Revisit with node report cost. |
| A-140 | Health thresholds in sections 10.2 to 10.5 (10%, 20%, 90%, 2 x cadence, 14 and 60 days). | Low | Chosen as round, conservative values. Revisit with Capacity_Model. |
| A-141 | The staleness limit for a STALE Replica is 24 hours. | Low | Depends on replication lag. |
| A-142 | The repair reserve is 5% of the volume. | Low | The Capacity_Model computes the sized value. |
| A-143 | The heartbeat interval is 60 seconds. | Low | Revisit with battery and network cost. |
| A-144 | Three corruptions on one volume in 30 days indicates a hardware problem. | Low | Revisit with field data. |

### 11.2 Unverified claims to register

| Provisional ID | Statement | Confidence | Where used |
|---|---|---|---|
| UC-S21 | An uncached read of stored bytes can be forced on every supported platform and file system, or its absence detected. | Low | Section 3, rule 2 |
| UC-S22 | Underlying storage health signals (device, RAID, file system) are available from the supported node platforms, and shares provide none. | Low | Section 10.4 |
| UC-S23 | A removable disk or a share provides enough information to detect that a volume was moved to another node. | Low | Section 9, scenario 8 |
| UC-S24 | Server-side verification, when offered by an object store, can replace a full read for S1. | Low | Section 5.1. Related to UC-S02. |

### 11.3 Open items

| Item | Owner | Reason |
|---|---|---|
| Add a REPAIRING to CORRUPTED transition for a failed repair, or confirm that REPAIRING retries. | Task 17.5 or a later revision of [domain-lifecycle.md](../02-architecture/domain-lifecycle.md) | Section 3, rule 5. This document does not edit that file. |
| Add an explicit guard for HEALTHY to SUSPECT after a node returns from an offline period (re-verification required), or confirm that the attribute in section 8.1 is enough. | Same | Section 8.1. |
| Final checksum algorithm and revisit condition. | ADR-019 | Section 4. |
| Rejoin, quarantine of divergent writes, authority transfer. | `docs/06-storage/failover.md` | Section 9, scenarios 2, 3, 6, 8. |
| Orphan media and missing-entry repair. | Catalog replication document (Requirement 28) | Section 9, scenario 8. |
| Values for scrub throughput, repair time and Time_At_Risk per Library_Scenario. | Capacity_Model | Sections 5.5, 8.3. |
| Maximum_Offline_Period defaults. | Node and Device lifecycle document | Section 8.1. |
| F-E03-1 (fixed here): placement decision and the repair queue were assigned to the Governance_Kernel in sections 2.2 and 6.1. Subsystem-separation section 4.1 gives both to Storage_Replication. Sections 2.2 and 6.1 now say so. | None | Section 1.1. |
| F-E03-2: the repair command "passes the Commit_Gate" (section 6.2, row 4), but the gate catalog has no repair gate. The invariant catalog cites CG-05 condition 2 for INV-023, and CG-05 is Restore. Name the gate that checks a Replica repair, or state that repair is a Storage_Replication action audited by the kernel. | Reviewer, with [governance-kernel.md](../03-governance/governance-kernel.md) section 3 | Section 6.2. Not changed here, because no gate id may be added by this task. |
| F-E03-3: scrub scheduling is in `replication-engine` and detection is in `integrity-repair`, while subsystem-separation section 4.1 lists scrub scheduling and detection as one Storage_Replication feature. No contradiction in ownership, but the split between two modules has no contract row because it is inside one subsystem. | None | Section 1.1. |
| F-E03-4: health reporting and Time_At_Risk belong to `health-observability`, which is not one of the five subsystems. The single-owner rule does not name an owner for them. They are treated as Read_Models (Requirement 9.14). | Reviewer | Section 1.1. |

### 11.4 Requirement coverage

| Requirement | Section |
|---|---|
| 10.5 Replication modes, ordering, conflict and failure behavior | 2 |
| 10.6 Replica state machine, HEALTHY only after verification | 2.2, 3 |
| 10.7 Integrity, checksum, scrub schedule, limits and corruption handling | 4, 5, 6 |
| 10.8 Quarantine, verified-source repair, retention of corrupt copy | 6 |
| 10.9 Last verified Replica never removed | 7 |
| 10.10 Under-replication alert, priority queue, Time_At_Risk | 8 |
| 10.11 Failure scenarios, rejoin reference to Requirement 11 | 9 |
| 10.13 Storage health model with criteria per status | 10 |
