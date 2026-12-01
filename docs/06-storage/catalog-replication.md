# Catalog Replication and Orphan Handling

| Field | Value |
|---|---|
| Title | Catalog Replication and Orphan Handling |
| Status | Draft |
| Version | 0.1.0 |
| Last updated | 2026-11-30 |
| Linked requirements | [R28](../../.kiro/specs/personal-media-ecosystem/requirements.md) (28.1, 28.2, 28.3, 28.4, 28.5, 28.6, 28.7) |

## 1. Scope and reading rules

This document defines how the Catalog is kept current on a standby node, what happens to Catalog entries committed after the last transfer when the standby is promoted, how media without a Catalog entry and Catalog entries without media are handled, and how a Device-local entry becomes a Hub Catalog entry. It builds on the [authority and failover document](./failover.md), the [storage architecture](./storage-architecture.md), the [replication, integrity and health document](./replication-integrity-health.md), the [domain model](../02-architecture/domain-model.md) and the [Device synchronization and ingestion document](../05-synchronization/device-sync-and-ingestion.md).

Terms (Authority_Domain, Authority_Epoch, Consistent_Cut, Tombstone, Read_Model) are defined in the [glossary](../02-architecture/glossary.md).

Conventions:

- Numeric values are Assumptions with identifiers `A-C01` and following. Section 10 lists them. None is measured.
- This document is design only. It specifies behavior, not code or a database product.
- The choice between the two retained replication mechanisms is deferred to ADR-023, which the benchmark plan informs (Requirement 17.3). Everything in sections 3 to 5 holds for either choice.
- Invariants relied on: INV-014 (node failure and orphan handling never delete verified data), INV-019, INV-021, INV-022 (authority and epoch), INV-029 (Device deletes only on a valid Protection_Receipt). They are defined in `docs/03-governance/invariants.yaml`.

## 2. The Catalog as an Authority_Domain (Requirement 28.1)

The Catalog is an Authority_Domain with its own Authority_Epoch. Its holder, standby and epoch scope are those of the Catalog row in [failover.md section 3.1](./failover.md#31-authoritative-node-per-authority_domain). Its consistency model is strongly consistent ([failover.md section 4](./failover.md#4-consistency-model-per-authority_domain-requirement-1117)).

| Item | Rule |
|---|---|
| Content | Assets, revisions, components, relationships, Privacy_Class, Protection_Tier, Tombstones, the Replica references, and the audit log ([domain model section 4.1](../02-architecture/domain-model.md#41-authoritative-data-assignment)). |
| Holder | One Catalog authority node at a time. It commits every Catalog write in one revision order. |
| Epoch | One Catalog Authority_Epoch. It only increases, and only a promotion or restore command increments it ([failover.md sections 5 and 11.4](./failover.md#5-failover-modes-requirement-112)). Every Catalog write, Tombstone and Catalog revision carries it. |
| Standby | Receives Catalog revisions (section 3). It cannot commit a write until promoted. A standby is a replication target of this domain. It is not a Read_Model, because promotion makes it the writer. |
| Replica state | Replica records in the Catalog are references. Replica state is owned by Storage and written by the node that holds the Replica ([domain model section 4.2](../02-architecture/domain-model.md#42-reading-the-table)). |
| Not in the domain | Media object bytes (media-objects domain), Sync_Session state, and Read_Models. |

The Catalog epoch and the media-objects epoch are separate. A Catalog promotion does not change the media-objects holder unless the promotion command names it.

## 3. Consistent-revision replication (Requirement 28.2)

### 3.1 What is transferred

The unit of transfer is a **catalog revision**: the result of one committed Catalog transaction (or one atomic group of them), identified by:

| Field | Meaning |
|---|---|
| Revision number | A gap-free sequence number assigned by the holder at commit. |
| Epoch | The Catalog Authority_Epoch under which it was committed. |
| Parent digest | The digest of the previous revision. Together with the revision number it makes the order verifiable. |
| Content | The changes of the transaction, or, for a snapshot, the full Catalog state at that revision number. |
| Digest | A digest of the content, checked by the receiver. |

A catalog revision is applied entirely or not at all. The standby never exposes a state that lies between two revisions. A Recovery_Point's catalog snapshot is a catalog revision of the snapshot kind and uses the same identifiers, which is how a Consistent_Cut ties to the Catalog (the backup architecture document defines the Recovery_Point).

### 3.2 Mechanisms

| Option | How it works | Strength | Cost |
|---|---|---|---|
| (a) Ordered change stream | The holder ships each committed transaction, in revision order, to the standby, which applies them in order. A change stream has to come from the database's own commit log or from the Catalog's own change records, not from watching files. | Small lag, small transfer. | The standby must run a compatible database version. A broken stream needs a resync from a snapshot. |
| (b) Periodic consistent snapshot | The holder takes a snapshot at a single revision number using the database's own backup or snapshot facility and transfers it. | Simple. Version-tolerant. The same artifact feeds Recovery_Points. | Lag equals the snapshot interval. Transfer volume grows with Catalog size. |
| (c) Copy a live database file | Copy the files of a running database with a file copy, file sync tool or share. | None that the Blueprint can rely on. | **Excluded** (below). |

A deployment may combine (a) with a periodic (b) as the resync base. The Blueprint does not choose here. ADR-023 records the choice with benchmark evidence.

### 3.3 Why copying a live database file is excluded

A copy of the files of a running database is not a catalog revision. A copy can mix pages from before and after a commit, miss the log that holds committed changes, or copy a main file and its log at different moments. The result may open without error and still lack committed data or contain a half-applied transaction. Nothing in a file copy names the revision number or the epoch it reflects, so lag cannot be measured and the standby cannot tell what it holds. The same applies to file-sync tools, cloud-drive clients and share mirroring pointed at the database directory. A file-level copy of the database is acceptable only when the database is stopped and closed, or when it was made by the database's own backup facility. In both cases it is a snapshot (option b), is labelled with its revision number and epoch, and is verified before use.

### 3.4 Standby rules

1. **Verify before apply.** The standby checks the epoch (it rejects a revision from an epoch below the highest it has seen), the revision number (no gap, no repeat), the parent digest and the content digest. A failed check rejects the revision and starts a resync from a snapshot. Nothing is applied partly.
2. **Report position.** The standby reports its applied revision number and epoch to the holder and to the Governance_Kernel after every apply.
3. **Integrity check.** The standby runs the Catalog integrity and referential check on every snapshot it installs and on a schedule (A-C03).
4. **Read use.** Reads from a standby carry the revision number they reflect. A write path never reads from a standby.
5. **Encrypted transfer.** Transfer uses the mutually authenticated, encrypted channel between nodes (tier table row 14 of the [storage architecture](./storage-architecture.md#62-the-tier-table)). Catalog content that the Privacy_Class marks as Vault metadata stays under the same access rules at the standby.
6. **Multiple standbys.** Each standby tracks its own position. Promotion takes the standby with the highest applied revision unless the operator names another.
7. **Two nodes, one transfer path.** A standby that is the only other node gets no stronger guarantee than the stated lag bound. The [two-node rule](./failover.md#52-rules-that-apply-to-all-modes) for automatic promotion still applies.

### 3.5 Maximum lag

**Lag** is the time from the commit of revision `R` at the holder to its applied-and-verified state at the standby. **Revision lag** is the holder's last committed revision number minus the standby's applied revision number.

| Item | Value | Assumption |
|---|---|---|
| Maximum lag (time) | 5 minutes. The same bound as the standby replication bound for automatic promotion in [failover.md section 5.1](./failover.md#51-definitions) (A-F02). | A-C01 |
| Maximum revision lag | A count set in the Policy. Default: the number of revisions committed in the maximum time at the measured commit rate, shown with the time lag. | A-C01 |
| Warning | Lag above the maximum raises a Warning. | A-C02 |
| Escalation | Lag above the maximum for longer than 1 hour raises an Alert, and automatic promotion for this standby is disabled while it lasts. | A-C02 |
| Reporting | Current lag, revision lag and the time of the last verified apply are shown in the health view. A standby that has reported nothing for longer than the maximum lag is shown as unknown, not as current. | |

The maximum lag is the **data loss window** of a Catalog promotion in the worst healthy case. A Policy may set a smaller value. It may not set a larger one without recording the larger loss window as an accepted exception.

Catalog lag is not a protection claim. An asset's protection depends on its media Replicas and Recovery_Points, not on a standby holding its Catalog entry.

## 4. Reconciliation after promotion (Requirement 28.3)

### 4.1 The commit tail

When a standby is promoted at epoch N+1, its applied revision `B` is the **promotion baseline** ([failover.md section 5.2](./failover.md#52-rules-that-apply-to-all-modes)). The **commit tail** is every revision the old holder committed above `B` under epoch N. These revisions were acknowledged to callers but never reached the new holder. Their number is not known to the new holder until the old holder returns, or its Catalog is read from its disk.

### 4.2 Policy

| # | Rule |
|---|---|
| 1 | The new holder starts from `B`. It does not guess or reconstruct the tail. |
| 2 | The loss window is stated at promotion: the standby's revision lag and time lag at the last report. The promotion record shows them ([failover.md section 5.1](./failover.md#51-definitions)). |
| 3 | When the old holder is reachable again, it is a rejoining node at a lower epoch. It is read-only and its tail is copied to quarantine as data, not applied ([failover.md section 9](./failover.md#9-rejoin-quarantine-requirement-1113)). Nothing in the tail is applied automatically. |
| 4 | The operator reviews the tail item by item, with the item's time, asset and the conflict with the current Catalog. Options: apply as a new write under epoch N+1, discard, or keep for later. Applying creates a new revision under the new epoch. The old revision number is not reused. |
| 5 | A tail item that deletes (Tombstone, purge, trash) is proposed, never applied without the operator's explicit choice. Its default is "keep for later". An asset deleted only in the lost tail therefore remains present, which is the safe error (INV-014, deletion lifecycle document). |
| 6 | If the old holder never returns (disk lost), the tail is lost. The loss window of rule 2 is the bound, and the items it may have contained are recovered through rules 7 to 9. |
| 7 | **Media committed in the tail.** Objects ingested in the tail exist as Replicas but have no Catalog entry at the new holder. The orphan scan of section 5.2 finds them and quarantines them. The operator or the Device resubmission recovers them (rules 8 and 9). |
| 8 | **Device resubmission.** A Device whose ingest was committed only in the tail has no valid Protection_Receipt from the new Catalog. It keeps its local copy (INV-029). It refreshes its epoch and resubmits the stored operation under the same operation identifier ([sync document, section 2](../05-synchronization/device-sync-and-ingestion.md)). Content already stored is recognised by its content identity and is not stored twice. The new Catalog entry is created by the normal ingest commit. |
| 9 | **Receipts from the old epoch.** A Protection_Receipt issued in the tail names a receipt revision the new Catalog does not hold. It is not valid at the new holder, so the Device does not rely on it for cleanup ([failover.md section 12](./failover.md#12-devices-are-clients-requirement-1115)). A Device that already deleted its local copy on the strength of such a receipt is recovered through the verified Replicas of rule 7. The loss window is therefore also the window in which this case can occur, and the minimum tier Replica count at the time of receipt is what protects the bytes. |
| 10 | Metadata edits in the tail follow the sync conflict classes. An edit the operator applies is compared by revision identifier with the current entry. A conflict is resolved by the sync conflict rules and is never silently merged. |

### 4.3 Reconciliation steps after a promotion

| Step | Behavior |
|---|---|
| 1. Baseline | Record `B`, the old epoch, the new epoch and the lag at promotion in the audit log. |
| 2. Scan | Run the orphan scan (section 5.2) over every node reachable. Run it again when each unreachable node rejoins. |
| 3. Device refresh | Devices learn the new epoch and resubmit queued operations. |
| 4. Tail review | Starts when the old holder rejoins. Items stay in quarantine until decided. |
| 5. Close | The reconciliation closes when the scan reports no unreviewed orphans from this promotion and the quarantined tail has no undecided item. An open reconciliation is shown in the health view. |

## 5. Orphan handling (Requirements 28.4 and 28.5)

An **orphan** is a mismatch between the Catalog and the bytes. Two directions exist.

| Direction | Condition | Outcome |
|---|---|---|
| Media without a Catalog entry | A Stored_Object exists on a node or target and no Catalog entry references its content identity. | Quarantine the media. Never delete it automatically (section 5.3). |
| Catalog entry without media | A Catalog entry references a Stored_Object for which no Replica exists that can be found or verified. | Mark the entry missing and start repair from a verified source (section 5.4). |

Neither outcome deletes anything. No step in this section removes media or a Catalog entry. Removal is only the user's purge command or a retention rule through the normal Governance_Kernel gates (deletion lifecycle document).

### 5.1 Triggers

| Trigger | Scope |
|---|---|
| Rejoin of a node (failover.md section 9, step 6) | The rejoining node. |
| Restore onto a node ([failover.md section 11.4](./failover.md#114-restore-onto-a-node-is-an-authority-transition)) | The restored Catalog and every node's Replicas. |
| Promotion of a standby (section 4.3) | Every reachable node. |
| Scheduled reconciliation | All nodes, at the cadence of A-C04. |
| Scrub finding | The affected objects, as part of event-triggered scrub ([replication document, section 5.3](./replication-integrity-health.md#53-event-triggered-scrub)). |

### 5.2 Detection

1. Each node enumerates the content identities it holds through the storage port's Enumerate operation ([storage architecture, section 5.2](./storage-architecture.md#52-port-operations-conceptual)). Adapters report identities only, never paths.
2. The Catalog authority compares the enumerations with the set of Stored_Object identities the Catalog references at one catalog revision number, recorded in the scan result. Objects committed after that revision are not orphans. They are re-checked at the next scan.
3. Media found in both lists is matched. Media only in an enumeration is an orphan of the first direction. A Catalog reference with no Replica in any enumeration is an orphan of the second direction.
4. A scan that cannot reach a node does not report that node's media as missing. It reports the node as not scanned, and the Replica state follows the offline rules of the replication document.
5. A scan is read-only. It records findings. It does not move, rewrite or remove anything.

### 5.3 Media without a Catalog entry: quarantine (Requirement 28.4)

| # | Rule |
|---|---|
| 1 | The object is marked **quarantined** in the Quarantine register of the Storage context. The bytes stay where they are, unchanged. They are not moved, rewritten, re-encoded or removed. |
| 2 | A quarantined object is not counted as a verified Replica, is not served to any reader, and is not a repair source. It is excluded from garbage collection and from retention-based removal. |
| 3 | Its checksum is verified. A mismatch changes nothing about quarantine. The object stays, marked corrupted, for manual inspection ([replication document, section 6.5](./replication-integrity-health.md#65-when-no-verified-source-exists)). |
| 4 | The register entry records the content identity, node, size, the time and trigger of detection, the scan's catalog revision number, the Authority_Epoch, and the probable cause when known (tail of a promotion, rejoining node, restore). |
| 5 | Encrypted content, including Vault content, stays encrypted. Quarantine never decrypts. |
| 6 | **Tombstone check.** If the content identity matches a Tombstone or a purge record, the register marks it "belongs to a deleted asset". It stays quarantined. Its release or removal is decided by the user through the normal purge path. It is not re-registered as an asset, so deleted content does not return by accident (Requirement 27). |
| 7 | **Resolution** is by the operator through a Governance_Kernel command that passes its gates. Options: **adopt**, which creates a Catalog entry (a new asset or a new revision of an existing one) after the bytes are verified, with provenance recording that it was recovered, and which then makes the object a Replica to be brought to the tier minimum; **link**, which attaches it to an existing entry that lost its reference; or **keep**, which leaves it quarantined. A removal needs an explicit purge command and passes the last-verified-Replica rule. |
| 8 | A quarantined object older than the review reminder time (A-C05) raises a reminder. Reminders do not change the object. Quarantine has no expiry. |
| 9 | Quarantined bytes count toward node capacity use. The capacity view shows them as a separate line. |

### 5.4 Catalog entry without media: mark missing and repair (Requirement 28.5)

| # | Rule |
|---|---|
| 1 | The Replica record moves to MISSING ([domain lifecycle, section 5.2](../02-architecture/domain-lifecycle.md#52-replica)). The entry is marked **missing**, with the detection time and the scan's catalog revision number. |
| 2 | If no verified Replica remains for any Stored_Object of the asset, the asset moves Active to Quarantined ([domain lifecycle, section 5.1](../02-architecture/domain-lifecycle.md#51-media_asset)). It is excluded from protection claims until it returns to Active. The entry is not removed and is not hidden from the user. |
| 3 | Repair starts at once, from a verified source as defined in the [replication document, section 6.2](./replication-integrity-health.md#62-verified-source-rule): a HEALTHY Replica on another node, or, if there is none, an object from a Recovery_Point ([section 6.4](./replication-integrity-health.md#64-repair-from-backup)). The repair path is the one for any missing Replica. |
| 4 | A quarantined object (section 5.3) whose content identity matches the missing entry is a candidate source only after its checksum is verified. Re-linking it is the "link" resolution of section 5.3, and it then serves as a verified source. |
| 5 | If no verified source exists, the case is handled by [replication document section 6.5](./replication-integrity-health.md#65-when-no-verified-source-exists): the entry stays, marked missing, the user is told which asset is affected and what was tried, and the Device is asked to resubmit if it still holds the Original. |
| 6 | The asset returns to Active when a verified Replica exists and the reconciliation command passes its Commit_Gate. |
| 7 | A missing entry is never deleted because its media is absent. |

### 5.5 Which direction after which event

| Event | Typical first direction | Why |
|---|---|---|
| Promotion with a lagging standby | Media without an entry. | Ingests in the tail left objects the new Catalog does not reference. |
| Restore of an older Catalog onto a node | Media without an entry, and entries without media if the restore target holds fewer objects. | The Catalog is older than the objects, or the objects are older than the Catalog. |
| Rejoin of a node that lost its disk | Entries without media. | The Replica references remain and the bytes are gone. |
| Rejoin of a node with extra objects | Media without an entry. | Objects were written during the partition. |

### 5.6 Interaction with failover rules

Orphan handling does not change authority. A scan or a resolution command is a Catalog or media-objects write, so it carries the current epoch and is committed by the current holder. A stale node cannot adopt, link or quarantine through its own old epoch.

## 6. Device-local entries move at ingest commit (Requirement 28.6)

### 6.1 Before the commit

A not-yet-ingested asset has a Device-local entry. The Device is authoritative for it ([failover.md section 4](./failover.md#4-consistency-model-per-authority_domain-requirement-1117), [sync document section 4](../05-synchronization/device-sync-and-ingestion.md)). The Device-local entry has a Device-local identifier, the local metadata, the pending-edit buffer and the stable operation identifier of its offer. It has no entry in the Hub Catalog, and the Hub Catalog does not hold a placeholder for it.

### 6.2 The move

| Step | Actor | Behavior |
|---|---|---|
| 1 | Device | Offers the asset with the operation identifier, content checksum and metadata, tagged with the metadata classes of the sync document. |
| 2 | Hub (Sync) | Stages the content and verifies its checksum. Issues an Ingest_Receipt. The Ingest_Receipt moves no authority and creates no Catalog entry. |
| 3 | Hub (Sync) to Governance_Kernel | Sends the ingest command (contract X2). The ingest Commit_Gate runs. |
| 4 | Catalog authority | If the gate passes, one catalog revision under the current epoch creates the Media_Asset, the Media_Revision, the components, the Protection_Tier and the first Replica reference. The Hub Catalog entry now exists, and the Hub owns it. The result is returned with the Hub identifier. |
| 5 | Device | Records the mapping from its local identifier to the Hub identifier. The Device-local entry ceases to be authoritative. It is now a cache of the Hub entry with the Hub revision identifier and a staleness limit. |
| 6 | Storage_Replication | Owns every Replica from this point and replicates to the tier minimum. |
| 7 | Hub to Device | The Protection_Receipt follows when the tier minimum is verified. The Device may delete its local copy only after it holds it (INV-029). |

### 6.3 Rules

1. **One owner at each moment.** Authority passes at step 4 and only there. Before it, the Device-local entry is the only one. After it, the Hub entry is the only authoritative one. No time exists at which both are authoritative.
2. **Atomic.** The commit creates the whole Hub entry in one catalog revision or none of it. A failed gate creates no Hub entry. The Device-local entry stays authoritative and unchanged, the staged bytes follow the sync session rules, and the Device copy is untouched.
3. **Idempotent.** The operation identifier maps a retry to the same result. A repeated offer after a commit returns the existing Hub identifier and creates no second entry. Equal checksums never merge two distinct assets (INV-012).
4. **Edits during the move.** An edit the user made on the Device after the offer sits in the pending-edit buffer. After the commit it is compared against the Hub entry's revision identifier. It is applied or held for conflict resolution under the sync metadata conflict classes. It is not lost and not applied silently over a newer value.
5. **Content already in the Catalog.** If the content identity already exists, the commit adds the Device as a source of the existing asset where the pairing and dedup rules say so. It does not create a duplicate Original.
6. **A commit lost to failover.** If a promotion happens before the commit reaches the standby, the Hub entry is part of the commit tail (section 4.2, rules 7 to 9). The Device-local entry never stopped being recoverable: the Device still has its copy and its operation record, and it resubmits.
7. **A Device never writes to the Hub Catalog directly.** It sends offers and requests. Only the Catalog authority commits.

## 7. Read_Models and the Catalog (Requirement 28.7)

Every projection, cache, index, snapshot and dashboard that depends on the Catalog is a Read_Model. The register of Read_Models, with source of truth, rebuild procedure and staleness limit for each, is in the [domain model, section 5](../02-architecture/domain-model.md#5-read_model-register-requirement-914-287). This document adds three rules for the Catalog.

1. A Read_Model rebuild reads the Catalog at one catalog revision number, so the rebuilt view is internally consistent and states the revision it reflects.
2. A Read_Model is never a source for promotion, orphan decisions or protection claims. The orphan scan compares enumerations with the Catalog, not with an index or cache.
3. A Catalog standby and a Recovery_Point's catalog snapshot are not Read_Models. They are authoritative data in other Authority_Domains and follow sections 3 and 4.

## 8. Failure cases

| Case | Behavior |
|---|---|
| Stream or snapshot transfer breaks midway | The standby keeps its last fully applied revision. It reports its position and resyncs from a snapshot. It never exposes a partial revision. |
| Revision gap or digest mismatch at the standby | The revision is rejected, an alert is raised, a resync from a snapshot follows. |
| Standby lag over the maximum | Warning, then Alert. Automatic promotion for this standby is disabled while the Alert lasts. Manual promotion shows the larger loss window. |
| Holder and standby both lose their Catalog | Restore from the latest VALIDATED Recovery_Point under [failover.md section 11.4](./failover.md#114-restore-onto-a-node-is-an-authority-transition), then the scan of section 5.2. Media committed after that Recovery_Point is found as orphans and quarantined. |
| Scan runs while a node is unreachable | The node is reported as not scanned. Its media is not reported missing. |
| Same object reported orphan twice | The register keeps one entry per content identity and node. Resolution applies to the identity. |
| Operator wants to delete an orphan | Not part of this process. A purge command passes the normal gates and the last-verified-Replica rule. |

## 9. Requirement coverage

| Requirement | Covered in |
|---|---|
| 28.1 Catalog as an Authority_Domain with its own epoch | Section 2 |
| 28.2 Consistent catalog revision, maximum lag, no live-file copy | Sections 3.1 to 3.5 |
| 28.3 Reconciliation of entries after the last transfer at promotion | Section 4 |
| 28.4 Media without an entry is quarantined, never deleted automatically | Sections 5.1 to 5.3 |
| 28.5 Entry without media is marked missing, repair starts from a verified source | Section 5.4 |
| 28.6 Device-local entries move at ingest commit | Section 6 |
| 28.7 Read_Model constraints | Section 7 and the domain model register |

## 10. Assumptions

| ID | Assumption | Value | Confidence | Revisit when |
|---|---|---|---|---|
| A-C01 | Maximum Catalog standby lag | 5 minutes, same as A-F02. Revision lag derived from the measured commit rate. | Low | Catalog replication benchmark exists (ADR-023) |
| A-C02 | Lag warning at the maximum, alert after it persists | 1 hour | Low | Health model thresholds are set |
| A-C03 | Standby integrity and referential check interval | Daily, and on every snapshot installed | Low | Catalog size and check cost are measured |
| A-C04 | Scheduled orphan reconciliation cadence | Weekly | Low | Enumeration cost per Library_Scenario is known |
| A-C05 | Quarantined object review reminder | 14 days after detection, then every 30 days | Low | User review behavior is observed |

None of these values is measured. They are starting values for the benchmark plan and the test plan.
