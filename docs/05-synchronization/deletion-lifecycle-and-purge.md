# Deletion Lifecycle and Purge

| Field | Value |
|---|---|
| Title | Deletion Lifecycle and Purge |
| Status | Draft |
| Version | 0.1.1 |
| Last updated | 2026-11-30 |
| Linked requirements | [R27](../../.kiro/specs/personal-media-ecosystem/requirements.md) (27.1 to 27.10); related R10.9, R26 |

This document defines how a deletion moves through the Ecosystem, how a deleted asset is kept from coming back, and how a user permanently removes sensitive media. It is documentation only. It names no product, protocol or library. Terms are defined in the [glossary](../02-architecture/glossary.md). Invariant identifiers refer to [invariants.yaml](../03-governance/invariants.yaml). The Device side of reconciliation is described in [device synchronization and ingestion](./device-sync-and-ingestion.md) and [offline operation, versioning and migration](./offline-versioning-migration.md).

## 1. Deletion lifecycle (R27.1)

The lifecycle has six steps. Each step has one owning subsystem. A step is complete only when its owner records the result; no other subsystem may perform the step.

| # | Step | What happens | Owning subsystem | Commit_Gate |
|---|---|---|---|---|
| 1 | Request | A user, on a Device or a Hub client, asks to delete an asset. A Device queues the request as an identified operation (stable operation identifier). A Device never removes Hub-held data itself. | Synchronization (layer 7) carries it; the Governance_Kernel (layer 5) receives it as a `DeleteCommand` (contract X9) | none yet |
| 2 | Trash | The Media_Asset moves from `Active` to `Trashed`. It disappears from ordinary views. Bytes, Replicas and backups are untouched. The user can restore it from trash within the trash retention period. | Catalog (Domain_Core) records the state; Governance_Kernel authorizes it | deletion gate (accept) |
| 3 | Tombstone | When trash retention ends, or the user chooses to delete now, the Governance_Kernel commits a Tombstone (section 2) under the current Authority_Epoch. This is the point where the deletion becomes authoritative and propagates. | Governance_Kernel issues; Catalog stores; Synchronization distributes (X9) | deletion gate (commit) |
| 4 | Replica removal | Storage_Replication removes Replicas of the Stored_Objects of the asset, only after the Tombstone is committed, and never below the Protection_Tier minimum of verified Replicas except through a purge command (section 6). | Storage_Replication (layer 8) | none; checks the Tombstone and the Replica floor |
| 5 | Backup retention | Recovery_Points taken before the Tombstone still contain the asset. They keep it until their own retention ends. Replication of the deletion never reaches an independent backup repository (INV-015, INV-007, INV-020). | Backup subsystem | none; retention policy |
| 6 | Purge | The user asks for permanent removal ahead of ordinary retention. The purge command removes remaining Replicas and makes backup copies unrecoverable by crypto-erasure, or tells the user they remain until retention expiry (section 6). | Governance_Kernel gates; Storage_Replication, Backup and Key management execute their parts | purge gate |

State mapping to the Media_Asset state machine: steps 1 and 2 correspond to `Active -> Trashed`, and step 6 corresponds to `Trashed -> Purged`. Steps 3 to 5 happen while the asset is `Trashed`. A Tombstone does not by itself mean the bytes are gone; it means the deletion is authoritative.

### 1.1 Rules that hold at every step

1. Deletion is never inferred from a missing file. A missing file is a repair or orphan case, not a deletion (INV-014).
2. Deletion in sync never deletes from backup. Backup removal happens only through retention expiry or a purge (INV-015, INV-020, INV-027).
3. A failure of one Storage_Node never deletes verified Replicas on other nodes (INV-014).
4. Every step writes an audit entry. If the audit write fails, the step is not reported as successful.
5. Restoring from trash before step 3 creates no Tombstone and needs no reconciliation.

## 2. Tombstone (R27.2)

A Tombstone is the authoritative record that one revision of one asset was deleted.

### 2.1 Required fields

| Field | Meaning |
|---|---|
| asset_ref | Identity of the Media_Asset (Catalog asset_id) |
| revision_ref | Identity of the revision that was deleted |
| authority_epoch | Authority_Epoch of the Catalog Authority_Domain under which the deletion was committed |
| deletion_time | Time at which the Tombstone was committed |

These four fields are the minimum. Additional fields (deleting actor, command identifier, purge flag) may be added as optional fields under the MINOR change rule of the versioning document; the four above are never removed or retyped, because a change to Tombstone meaning is a MAJOR change.

### 2.2 Tombstone rules

- A Tombstone is append-only. It is not edited. A restore after a Tombstone is a new asset revision decision made by the user, not an edit of the Tombstone.
- A Node or Device that sees a Tombstone with a lower `authority_epoch` than the highest it has seen for the Catalog Authority_Domain treats it as stale and rejects it (INV-021).
- A Tombstone covers the named `revision_ref`. A later revision of the same asset that the user created after the deletion is not covered unless the user deletes it too.
- Tombstones contain identities and times only. They contain no media bytes and no Vault metadata beyond identifiers.

## 3. Maximum_Offline_Period (R27.3)

The Maximum_Offline_Period is the longest time a Device or a Storage_Node may be disconnected from the Hub and still resume normal sync without reconciling. The Blueprint does not hard-code one value.

### 3.1 Two separate configurable values

| Parameter | Applies to | Configured per | Meaning |
|---|---|---|---|
| `device_max_offline_period` | Devices | Device class (for example phone, laptop, tablet) | Time since the Device last completed a sync session |
| `node_max_offline_period` | Storage_Nodes | Storage_Node class (for example local disk, NAS, removable disk, cloud target) | Time since the node last confirmed Authority_Epoch and Tombstone state |

Rules:

1. Both parameters are configuration, stored by the Governance_Kernel, changed through a governed command, and recorded in the audit log. No code path contains a literal period.
2. A class with no configured value uses the most restrictive configured value, not an unlimited one.
3. The two parameters are independent. Lengthening one does not change the other.
4. Changing a value takes effect for the offline time already elapsed. Shortening it can therefore put a Device or node beyond the limit at once. Lengthening it is permitted only if the Tombstone retention rule (section 4) still holds with the new value, and the command is refused otherwise.

### 3.2 Starting values

Starting values are proposed Assumptions, not requirements. They are to be recorded in the [assumptions log](../10-validation/assumptions-log.md) with a confidence level of Low until real usage data exists.

| Class | Proposed starting value |
|---|---|
| Phone or tablet Device | 30 days |
| Laptop or desktop Device | 90 days |
| Always-attached Storage_Node | 7 days |
| Intermittently attached Storage_Node (removable disk, cloud target reached through a gateway) | 180 days |

### 3.3 How offline time is measured

The Hub measures offline time from its own record of the last completed session or confirmed state, not from a clock the Device reports. If the Hub has no such record, or its record is lost, the Device or node is treated as having exceeded its period.

## 4. Tombstone retention rule (R27.4)

> Tombstone retention must be greater than the largest supported Maximum_Offline_Period plus a documented safety margin.

Formally, for every Tombstone:

`tombstone_retention  >  max(device_max_offline_period over all device classes, node_max_offline_period over all node classes) + safety_margin`

Rules:

1. `safety_margin` is documented and configurable. The proposed starting value is 30 days, recorded as an Assumption. It covers clock error, delayed sync scheduling and a user who reconnects on the last permitted day.
2. The Governance_Kernel checks this inequality whenever a period or the retention is changed, and refuses a change that breaks it.
3. Retention counts from `deletion_time`.
4. A Tombstone is not dropped while any registered Device or Storage_Node that holds, or may hold, the asset has neither acknowledged it nor been revoked. Expiry by time alone is allowed only for nodes and Devices that have exceeded their period, because those must reconcile (section 5) and treat the missing Tombstone history as an authority-state mismatch.
5. When a Tombstone expires, the Hub keeps the fact that the asset identity was deleted in the audit log. The audit log does not enforce re-upload rejection; section 5 rule 4 covers a Device that returns after the Tombstone expired.
6. Backup retention (step 5) is separate. A Tombstone expiring does not shorten any backup retention (INV-020).

## 5. Reconciliation requirement (R27.5, INV-030)

A Device or Storage_Node that has exceeded its Maximum_Offline_Period must reconcile before it submits any change.

1. **Detection.** At session open, the Hub compares the Device's or node's offline time with the configured period. The Hub, not the Device, decides.
2. **Reconciliation mode.** The session opens in reconciliation mode. The Device or node receives the current Tombstones, the current Authority_Epoch and the Hub manifest. It submits nothing until it confirms it applied them.
3. **Gate on submission.** The Hub rejects any change, upload or Replica write from a Device or node that has exceeded its period and has not completed reconciliation. This includes an upload of an asset the Hub has tombstoned. The Ecosystem does not accept a re-upload of a deleted asset without reconciliation.
4. **After reconciliation.** An offered asset whose identity matches a Tombstone is not ingested silently. The user is shown the conflict and chooses to keep it as a new asset, restore it from backup, or discard the local copy. Local assets that were never ingested are offered normally.
5. **Storage_Node reconciliation.** A node that exceeded its period compares its Replicas with the current Tombstones and the highest Authority_Epoch. It removes nothing on its own. It reports Replicas of tombstoned assets to Storage_Replication, which removes them under the rules of section 1 step 4. It rejects writes with a lower Authority_Epoch (INV-021).
6. **Missing Tombstone history.** If the Tombstone for an asset has expired (section 4 rule 5), a returning Device or node is still within the reconciliation gate because it exceeded its period. Hub state is the reference: an asset the Hub catalog does not know and whose identity appears in the audit deletion record is shown to the user as in rule 4.
7. **Failure.** If reconciliation fails or is interrupted, the Device or node stays in reconciliation mode. Nothing is accepted from it, and nothing is deleted from it.

The Scenario_Catalog (planned at `docs/10-validation/scenario-catalog.md`) contains the scenario in which an offline Device re-uploads a deleted asset (R27.10). Its steps follow rules 1 to 4 of this section: the asset is deleted and tombstoned while the Device is offline past its period; the Device reconnects and offers the asset; the Hub rejects the upload until reconciliation; the user is shown the conflict. Expected outcome: no re-ingest without reconciliation. Linked requirements: R27.5, R27.10. Linked Invariant: INV-030.

## 6. Replica removal and its limits (R27.6)

Storage_Replication removes a Replica only when both conditions hold:

1. The Tombstone for the asset revision is committed.
2. The removal leaves at least the Protection_Tier minimum of verified Replicas for every Stored_Object that remains referenced by another asset or revision.

A Stored_Object that no live asset references is not subject to the floor after its Tombstone, because there is nothing left to protect. A Stored_Object shared with a live asset is not removed (section 7.2).

The only exception to the Replica floor is an explicit user purge command. Repair, tier change and node removal are never exceptions. Backup copies are not Replicas and are not touched by Replica removal.

## 7. Governed purge command (R27.7 to R27.9)

A purge makes a deleted asset unrecoverable ahead of ordinary retention. It is a Commit_Gate (purge gate) action owned by the Governance_Kernel.

### 7.1 Command flow

1. **Request.** The user selects an asset in `Trashed` state, or an asset with a Tombstone, and requests a purge. The user must confirm with strong authentication.
2. **Method determination.** The Governance_Kernel asks Key management and Storage_Replication whether safe selective crypto-erasure is possible for every Stored_Object and key of the asset (section 7.2).
3. **Disclosure before confirmation.** The command tells the user, before it acts:
   - the method that will be used: crypto-erasure or retention expiry;
   - which Replicas are removed now;
   - what remains in backups, in which Recovery_Points, and until what date each copy remains recoverable;
   - any Stored_Object or key that is shared and therefore kept.
4. **Confirmation.** The user confirms. A purge is irreversible once keys are destroyed.
5. **Execution.** Replica removal runs under the explicit purge exception to the Replica floor. For crypto-erasure, the key is destroyed by Key management and the destruction is verified. Backup copies stay in place unless the method makes them unrecoverable.
6. **Result.** The asset enters `Purged`. The audit log records the command, the method, the objects and keys affected and the verification result. The user is shown what remains until retention expiry, if anything.

### 7.2 Crypto-erasure validity (R27.8)

Crypto-erasure destroys the key that protects the content, so the stored ciphertext is no longer readable. It is valid for a purge only if all three conditions hold:

1. **Targeted content becomes unrecoverable.** After key destruction, no retained key, key backup, wrapped key copy or Recovery_Point key escrow can decrypt the targeted content.
2. **No other asset is damaged.** The key, and every Stored_Object encrypted by it, is referenced only by the asset being purged and by its own revisions. If any other asset references the same Stored_Object or key, destroying the key would make that asset unreadable, so crypto-erasure is not valid for that object.
3. **Demonstrated.** The system can show both conditions from recorded references (the object-to-key map and the asset-to-object map), not assume them.

Cases:

| Situation | Crypto-erasure | Result |
|---|---|---|
| Key and objects used only by the purged asset | Valid | Destroy key; verify; erase ciphertext as well |
| Stored_Object shared by deduplication or by another asset's derived data | Not valid for that object | Fall back (section 7.3) for the object; other objects of the asset may still use crypto-erasure |
| Key shared by several assets (for example one key per album) | Valid only if the assets can be re-wrapped under a new key first and the old key destroyed, with the re-wrap verified | If re-wrap cannot be demonstrated, fall back |
| Key material also held in an unencrypted or unverifiable backup | Not valid | Fall back |
| Key management cannot verify destruction | Not valid | Fall back |

Re-wrapping other assets under a new key is a change to live data. It uses its own governed command and is not performed silently inside a purge.

### 7.3 Retention-based fallback (R27.9)

If safe selective crypto-erasure cannot be demonstrated for an object, the purge uses retention-based behavior for that object:

1. The Tombstone is committed and live Replicas are removed (when no other asset references the object).
2. The object remains in backups until each containing Recovery_Point expires under its retention policy.
3. The user is told in plain language that the content stays recoverable from backup until the stated date, and why selective erasure was not possible (for example "this file shares storage with another photo").
4. The command offers options without performing them silently: wait for retention expiry, or ask for a broader action such as expiring a Recovery_Point early, which is a separate governed Recovery_Point state change and is subject to the minimum-retention rules of the backup document.
5. When retention expires and the Recovery_Point is removed, the audit log records the final removal.

A single purge can use both methods: crypto-erasure for objects that qualify and the fallback for the rest. The disclosure in section 7.1 step 3 lists both.

### 7.4 What a purge never does

- It never touches an asset that was not named in the command.
- It never deletes other assets that share an object or key.
- It never reports an asset as purged while a Replica or a recoverable backup copy remains without telling the user.
- It never runs from an ordinary synchronization permission (INV-027).
- It never removes the last verified Replica of an asset that is not being purged.

## 8. Requirement coverage

| Requirement | Section |
|---|---|
| 27.1 Lifecycle and owners | 1 |
| 27.2 Tombstone fields | 2 |
| 27.3 Configurable Maximum_Offline_Period | 3 |
| 27.4 Tombstone retention | 4 |
| 27.5 Reconciliation | 5 |
| 27.6 Replica removal | 1 (step 4), 6 |
| 27.7 Purge command and disclosure | 7.1 |
| 27.8 Crypto-erasure validity | 7.2 |
| 27.9 Retention-based fallback | 7.3 |
| 27.10 Scenario | 5 (scenario summary); full entry in the Scenario_Catalog |

## 9. Open points

- Starting values for both Maximum_Offline_Period parameters, the safety margin and the trash retention period are Assumptions to record in the [assumptions log](../10-validation/assumptions-log.md).
- The key hierarchy that decides whether a key is per asset or shared is defined in the key management document under `docs/08-security`. Section 7.2 depends on it.
- Recovery_Point retention and early expiry rules are defined in the backup documents under `docs/07-backup-recovery`.
