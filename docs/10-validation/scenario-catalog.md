# Scenario Catalog

| Field | Value |
|---|---|
| Title | Scenario Catalog |
| Status | Draft |
| Version | 0.1.1 |
| Last updated | 2026-11-30 |
| Linked requirements | [R31](../../.kiro/specs/personal-media-ecosystem/requirements.md) (31.1 to 31.7), R9 (9.7), R27 (27.10), R11 (11.16), R12 (12.16, 12.24, 12.27), R15 (15.5), R26 (26.13), R28 (28.4) |

## 1. Purpose and reading rules

This catalog gives each testable scenario an identifier, preconditions, actions, an expected outcome, linked requirements and linked Invariants (Requirement 31.1). A Reviewer judges each scenario by the observable outcome in its last column. The Invariants are defined in the [Invariant catalog](../03-governance/invariant-catalog.md).

Rules:

1. Scenarios are written against the design, not against code. "Observable" means visible in the Catalog, a receipt, a Replica or Recovery_Point state, the audit log, the health view or a user-facing message.
2. Where another document already holds the full test table, this catalog gives the scenario an identifier and cross-references the source row. The source row holds the step detail, and this catalog holds the Reviewer's pass criterion. Rows of this kind are marked **Ref**.
3. Identifiers are stable. A scenario is never renumbered or reused.
4. Pairing outcomes are the four of Requirement 9.5: outcome 1 (one Media_Asset with several Media_Components), outcome 2 (two Media_Assets with a recorded relationship), outcome 3 (user-confirmed pairing), outcome 4 (uncertain pairing awaiting review). See [domain lifecycle, section 2](../02-architecture/domain-lifecycle.md).
5. "Vendor evidence" in the media scenarios (pairing identifiers, container offsets) is an Assumption of low confidence until a Research_Source confirms it ([media discovery, MA-08](../04-media/media-discovery-and-management.md)). The scenarios test the rule given that evidence, not the vendor format.

Identifier families:

| Family | Subject | Requirement |
|---|---|---|
| SC-MM | Media model and pairing rules | 31.2, 9.7 |
| SC-ING | Ingest and protection receipts | 31.3 |
| SC-BK | Backup, Interim_Backup, Recovery_Point lifecycle | 31.3, 31.7, 12.27 |
| SC-DEL | Deletion, offline reconciliation, orphans | 31.4, 27.10 |
| SC-VL | Vault and Hidden leakage surfaces | 31.5 |
| SC-FO | Failover (nine scenarios, per topology) | 31.6 |
| SC-NT | Recovery_Point negative tests | 31.6 |
| SC-RS | Restore safety and emergency restore | 31.7 |
| SC-AU | Non-fenceable Storage_Target | 31.7 |

## 2. Media-model scenarios (Requirements 31.2, 9.7)

Common preconditions for SC-MM-01 to SC-MM-09: the files below are fully transferred and checksum-verified; the library holds no related asset unless stated. The pairing rules are in [domain lifecycle, section 3](../02-architecture/domain-lifecycle.md#3-deterministic-pairing-rules-requirement-97), and the format behavior is in [media discovery, sections 4 to 8](../04-media/media-discovery-and-management.md).

Each of SC-MM-01 to SC-MM-05 is the Scenario_Catalog entry required by a pairing rule of Requirement 9.7. The rule identifier recorded in the Catalog is the one assigned in the rule's own table. Each decision must record the rule identifier, rule version and evidence (domain lifecycle 3.5).

| ID | Scenario | Preconditions | Actions | Expected outcome | Requirements | Invariants |
|---|---|---|---|---|---|---|
| SC-MM-01 | **RAW plus JPEG, reliable capture relationship** (pairing rule 3.1, 9.7) | A RAW file and a JPEG file from one camera. Both carry the same device identity, the same sub-second capture timestamp and the same image-number field. | Ingest both files from one Device in one import. | Outcome 2: two Media_Assets (RAW and JPEG) with a recorded relationship of type `same-capture-event`. Both Originals are byte for byte as received. The decision record shows the rule identifier, version and the three evidence fields. The Provenance_Status of each is recorded and is not `camera-original` unless ingest evidence establishes it. | 9.2, 9.3, 9.5, 9.7, 13.3 | INV-001, INV-012 |
| SC-MM-02 | **RAW plus JPEG, uncertain relationship** (9.6, 9.7) | A RAW file and a JPEG file that share a filename stem and have capture times one second apart. No shared image-number or sub-second evidence. | Ingest both files. | Outcome 4: an uncertain pairing awaiting review is recorded. The files are two Media_Assets and are not merged. The review queue shows both files and the weak evidence. No rule identifier of a merging rule appears on either asset. If the user then confirms the pairing, the outcome becomes outcome 3 and the confirmation is recorded with the user and time. | 9.5, 9.6, 9.8 | INV-012 |
| SC-MM-03 | **Live Photo** (pairing rule 3.2, 9.7) | A still image and a short video whose platform pairing identifiers are present and equal. A second still and video pair has the identifier missing from the video. | Ingest both pairs. | First pair: outcome 1, one Media_Asset, one revision, Media_Components `still` and `motion`. Second pair: outcome 4, no merge. Both component files are stored unchanged. | 9.5, 9.7, 13.3 | INV-001, INV-012 |
| SC-MM-04 | **Motion Photo** (pairing rule 3.3, 9.7) | An embedded-form Motion Photo whose declared motion offsets and lengths fit the file size. A second file that declares a motion segment beyond its file size. | Ingest both files. Extract the motion segment of the first for playback. | First file: outcome 1, one Media_Asset, Media_Components `still` and `motion`, the container stored unchanged as one Stored_Object, and the motion component is a logical view. Extraction leaves the stored bytes and checksum unchanged. Second file: outcome 4, treated as an ordinary still and not rewritten. | 9.5, 9.7, 13.3, 13.4 | INV-001, INV-012 |
| SC-MM-05 | **Sidecar file** (pairing rule 3.4, 9.7) | A media file and an XMP-style sidecar that names it, ingested in the same import. A second sidecar names a target that is absent. A third sidecar has a stem that matches two candidate files. | Ingest all files. | First sidecar: outcome 1, a Media_Component `sidecar` of the media file's revision, bytes unchanged. Second and third sidecars: outcome 4, stored as unattached files and not deleted. The Ecosystem does not write into any ingested sidecar. | 9.5, 9.7, 13.3 | INV-001, INV-012 |
| SC-MM-06 | **Edited variant** | An ingested Original JPEG with a Provenance_Status. | (a) The user edits the photo in the Ecosystem. (b) An exported edit of it, produced outside the Ecosystem, is ingested. | (a) A new Media_Revision of the same Media_Asset. (b) A new ingest: the file is the Original of its own Media_Asset and is never a revision of the existing asset. No deterministic rule covers it, so the outcome is 4: separate assets and a pairing proposal for review, with nothing merged on checksum or similarity. A user confirmation gives outcome 3. A `derived-from` rule is Proposed, pending Reviewer decision (domain-lifecycle.md section 1.3, P-ID-1). In both cases the Original bytes and checksum are unchanged and still restorable. The Provenance_Status of the edit is `edited-or-exported-source` and never `camera-original`. | 9.2, 9.3, 9.4, 13.4 | INV-001, INV-012 |
| SC-MM-07 | **Re-encoded video** | An ingested Original video. A re-encoded copy (different codec or bitrate, different bytes) of the same clip. | Ingest the re-encoded copy. Generate a proxy rendition for the Original. | The re-encode has different bytes and is not an exact duplicate. It becomes a separate asset or a near-duplicate proposal and is never auto-merged. The proxy is a derived rendition and does not replace the Original. Both videos remain playable or flagged by codec support. | 9.8, 13.3, 13.5 | INV-001, INV-012 |
| SC-MM-08 | **Duplicate ingest from two Devices** | Two Devices hold byte-identical files. Device A ingests first. Device B ingests the same bytes later. A retry of Device B's operation is also sent. | Ingest from A, then from B, then retry B's operation with the same operation identifier. | The bytes are stored once as one Stored_Object with two Media_Sources. The two Media_Assets are not merged on checksum alone. The Catalog flags an `exact duplicate candidate` and merges only after user confirmation. The retry creates no new asset, Replica or Media_Source (idempotent by operation identifier). | 9.8, 13.5, 26.2 | INV-006, INV-012 |
| SC-MM-09 | **Metadata-only change** | An ingested asset with an Original and a user-confirmed caption. A sidecar or an AI proposal later offers a different caption. | The user changes the caption and rating. An AI result proposes a caption. | The change is recorded as a metadata revision in the Catalog. No Stored_Object is written and the Original bytes are unchanged. The AI-derived value does not overwrite the user-confirmed value (it is a proposal with AI_Provenance). A Device with an older revision resolves by the conflict class rule. | 9.2, 13.4, 14.9, 26.4 | INV-001, INV-003, INV-009 |

## 3. Ingest and backup scenarios (Requirement 31.3)

| ID | Scenario | Preconditions | Actions | Expected outcome | Requirements | Invariants |
|---|---|---|---|---|---|---|
| SC-ING-01 | **Hub disk fails after an Ingest_Receipt and before a Protection_Receipt** (26.13) | A Device uploads asset X. The Hub has durably staged and checksum-verified it and issued an Ingest_Receipt. Only one Replica exists. The Protection_Tier minimum is two independent verified copies. No Protection_Receipt has been issued. | The Hub disk that holds the staged copy and first Replica fails. The Device then reconnects. | The Device copy is intact and is not deleted. The Hub does not issue a Protection_Receipt and the asset is not reported as protected. The Ingest_Receipt is not treated as evidence of protection. The asset is shown as unprotected or below minimum in the health view. The Device re-offers asset X, and the retry creates no duplicate asset or Replica. | 26.7, 26.10, 26.11, 26.12, 26.13, 12.23 | INV-029, INV-008, INV-006, INV-016, INV-025 |
| SC-BK-01 | **Interim_Backup that is an unversioned mirror is not counted as a backup** (12.24) | Standard tier asset Y has a live Replica on the Hub and a mirror on a NAS that copies the live state, including deletions. No versioned history and no separate credential. | Run the compliance evaluation for Y. Delete Y on the Hub and let the mirror sync. | The mirror does not qualify as an Interim_Backup (conditions 2, 3 and 4 fail). It is not counted as the independent backup copy. Y is reported below minimum for copies and backup requirement, and the Ecosystem does not call the mirror a backup or ransomware-resistant. After the deletion, the mirror no longer holds Y, which shows why it is not a backup. | 12.2, 12.23, 12.24, 10.15 | INV-007, INV-015, INV-020, INV-025, INV-027 |

Source detail for SC-BK-01: [restore and protection policy, section 4 and the compliance table](../07-backup-recovery/restore-and-protection-policy.md).

## 4. Deletion, reconciliation and orphan scenarios (Requirements 31.4, 27.10)

| ID | Scenario | Preconditions | Actions | Expected outcome | Requirements | Invariants |
|---|---|---|---|---|---|---|
| SC-DEL-01 | **Offline Device re-uploads a deleted asset** (27.10) | Device D has asset Z, ingested earlier. D goes offline beyond its Maximum_Offline_Period. While D is offline, the user deletes Z on the Hub. The Tombstone (asset and revision identity, Authority_Epoch, deletion time) is committed and the Replicas are removed under the deletion rules. Tombstone retention exceeds the period plus the safety margin. | D reconnects and offers Z for upload. | The Hub, not D, decides that D exceeded its period. The session opens in reconciliation mode. D receives the current Tombstones, Authority_Epoch and manifest. The Hub rejects the upload of Z until D confirms reconciliation. After reconciliation, Z matches a Tombstone and is not ingested silently. The user is shown the conflict and chooses: keep as a new asset, restore from backup, or discard the local copy. Nothing on D is deleted by the Ecosystem. The deleted content still exists in backup history for the tier retention. If reconciliation is interrupted, D stays in reconciliation mode and nothing is accepted from it. | 27.2, 27.4, 27.5, 26.14, 12.2 | INV-030, INV-015, INV-006, INV-007 |
| SC-DEL-02 | **Orphaned media is quarantined and not deleted** (28.4, 12.6) | After a promotion or restore, a Stored_Object exists on a node, and no Catalog entry references its content identity (for example, media ingested in a rejoined old holder's tail). | The orphan scan runs. The user does nothing for the retention window. Garbage collection and retention-based removal run. | The object is marked quarantined in the Quarantine register. Its bytes are unchanged and not moved or removed. It is not counted as a verified Replica, is not served to readers and is not a repair source. Garbage collection and retention do not remove it. The object leaves quarantine only by an explicit review decision (attach to a Catalog entry, or the user's purge command). The reverse case, a Catalog entry without media, is marked missing and repair starts from a verified source (28.5). | 28.4, 28.5, 12.6, 11.13 | INV-014 (with the INV-032 interpretation note), INV-018, INV-023 |

Source detail: [deletion lifecycle and purge, section 5](../05-synchronization/deletion-lifecycle-and-purge.md#5-reconciliation-requirement-r275-inv-030), [catalog replication, section 5.3](../06-storage/catalog-replication.md).

## 5. Vault and Hidden leakage scenarios (Requirement 31.5)

Requirement 15 criterion 5 names six surfaces: ordinary gallery, search, timeline, map view, AI pipeline and unencrypted backup. The negative test of each surface is defined in [Privacy_Class and Vault, section 4](../08-security/privacy-class-and-vault.md). This catalog gives each a scenario identifier and the Reviewer's pass criterion. **Ref** rows point to the full test row.

| ID | Scenario | Preconditions | Actions | Expected outcome | Requirements | Invariants | Ref |
|---|---|---|---|---|---|---|---|
| SC-VL-01 | Vault and Hidden leakage into the **ordinary gallery** | A Normal asset set exists. One asset is changed to Hidden, another to Vault. | Open the gallery on an authorized Device, then again after a restore. | Neither asset appears in the gallery projection, before or after restore. A cached row with a stale class is dropped. | 15.4, 15.5 | INV-005 | VT-01 |
| SC-VL-02 | Leakage into **search** | A Hidden and a Vault asset each have a unique filename, tag and person name. | Search for each token on the Hub and on a Device slice, also after a class change from Normal. | No result. No search index holds tokens of either class. A class change removes the index entries in the same Commit_Gate. | 15.5 | INV-005 | VT-02 |
| SC-VL-03 | Leakage into the **timeline** | A day holds only one Hidden asset and one Vault asset. | Open the timeline and compare the counts of neighbouring days. | The day has no header or entry. The counts of other days are unchanged. | 15.5 | INV-005 | VT-03 |
| SC-VL-04 | Leakage into the **map view** | A Hidden and a Vault asset carry GPS data. | Open the map at the location, at every zoom level, and after a restore. | No marker or cluster counts the assets. A Vault Catalog entry has no location field. | 15.5 | INV-005 | VT-04 |
| SC-VL-05 | Leakage into the **AI pipeline** | A queued AI job exists for a Normal asset. | Change the asset to Hidden, then to Vault. Submit a new job for a Vault asset. | Queued jobs are cancelled. No new job is created. A late result is discarded. No external AI service receives either class. | 15.5, 14.9 | INV-011, INV-009 | VT-05 |
| SC-VL-06 | Leakage into an **unencrypted backup** | A backup destination is a plain copy with no object-layer encryption (or an encryption status other than Verified). Hidden and Vault assets exist. | Run a backup that selects them. | The selection is filtered. The exclusion is reported. No byte of either class is written. | 15.5, 15.6 | INV-033, INV-005 | VT-06 |

Related review checks VT-07 to VT-12 (Vault backup and key recovery) are in the same document, section 9. They are not part of the six-surface requirement and are cited by the Traceability_Matrix.

## 6. Failover scenarios (Requirement 31.6, 11.16)

Requirement 11.16 requires nine failover scenarios for each topology. The full tables, one per topology A to F, are in [failover, section 13](../06-storage/failover.md#13-failover-acceptance-tests-requirement-1116). The test identifiers follow the pattern `FT-<topology>-<nn>`. Each catalog scenario below is one of the nine, instantiated by the six topology rows listed in the last column. The pass criterion is the **expected authority outcome** and **expected data outcome** columns of those rows, and the catalog adds the common pass criteria in the next paragraph.

Common pass criteria for all nine scenarios:

1. At no instant do two nodes accept conflicting authoritative writes.
2. No committed write that was acknowledged under the current Authority_Epoch is lost.
3. A write under a lower Authority_Epoch is rejected and returns the current epoch.
4. No verified Replica and no Recovery_Point is deleted as a result of the fault.

| ID | Scenario (11.16) | Preconditions (summary) | Injected fault | Expected outcome (summary) | Requirements | Invariants | Ref (topologies A to F) |
|---|---|---|---|---|---|---|---|
| SC-FO-01 | Partition with a reachable old primary | A holder at epoch N and a standby or voters, all reachable. | Cut the link. The old primary keeps running and Devices reach it. An operator attempts promotion. | The manual promotion is refused while the old primary is reachable and has not confirmed demotion. With a majority (C to E), the old primary loses its lease before a successor can acquire it. | 11.9, 11.10, 11.12 | INV-019, INV-021, INV-022 | FT-A-01, FT-B-01, FT-C-01, FT-D-01, FT-E-01, FT-F-01 |
| SC-FO-02 | Promotion while Devices keep the old address | A new holder promoted at N+1. Devices still use the old address. | Devices contact the old holder. | The old holder returns a stale-epoch or not-holder answer. Devices refresh the address and resubmit. Protection_Receipts issued before the failover stay valid if their receipt revision is current. | 11.15, 11.4 | INV-021, INV-029 | FT-A-02, FT-B-02, FT-C-02, FT-D-02, FT-E-02, FT-F-02 |
| SC-FO-03 | Clock skew at the stated bound | Lease `L` and skew bound `E` stated. One clock runs `E` ahead or behind. | Cut the holder off. | The holder stops writing at `L - E`. A successor acquires only after `L + E`. No dual-write window exists. | 11.12 | INV-021 | FT-A-03, FT-B-03, FT-C-03, FT-D-03, FT-E-03, FT-F-03 |
| SC-FO-04 | Rejoin with divergent writes | A node was promoted away. The old holder wrote in the partition. | The old holder rejoins at a lower epoch. | It is read-only. Its post-promotion writes go to quarantine, are presented for review, and nothing is applied automatically. Objects only on the old holder are verified and kept as Replicas or orphans. Deletions in the tail do not propagate to a Backup_Repository. | 11.13, 28.3, 28.4 | INV-022, INV-014, INV-015 | FT-A-04, FT-B-04, FT-C-04, FT-D-04, FT-E-04, FT-F-04 |
| SC-FO-05 | Two nodes backing up to one Backup_Repository | Two nodes hold writer credentials for repository R. | Both start a backup. | One writer lineage. The second writer is rejected and leaves no committed Recovery_Point. One valid chain exists. | 11.14 | INV-027, INV-028 | FT-A-05, FT-B-05, FT-C-05, FT-D-05, FT-E-05, FT-F-05 |
| SC-FO-06 | Restore onto a live system | A VALIDATED Recovery_Point exists. The system is live. | A restore onto a live Catalog authority is requested. | Refused unless the live authority demotes. The restore is an authority transition that increments the epoch. A prior snapshot of live data exists. Live data is intact. | 11.14, 12.20 | INV-019, INV-022 | FT-A-06, FT-B-06, FT-C-06, FT-D-06, FT-E-06, FT-F-06 |
| SC-FO-07 | A non-fenceable Storage_Target | A passive share or cloud bucket is a target. | A stale holder writes to it after promotion. | The target is not authoritative. Old credentials are revoked at promotion. A write passes only through a Gateway that enforces the epoch. A Policy that makes the target the sole authoritative destination is rejected before activation. See also SC-AU-01. | 11.5, 11.6, 11.7, 11.8 | INV-019, INV-021 | FT-A-07, FT-B-07, FT-C-07, FT-D-07, FT-E-07, FT-F-07 |
| SC-FO-08 | An unreachable witness | Topologies with a witness, or topology A, B with an optional witness. | The witness is unreachable, then the primary fails. | No automatic promotion. Manual or semi-automatic promotion with attestation remains available. Without a witness and with two nodes, automatic promotion is disabled. A passive bucket cannot be configured as a witness. | 11.2, 11.11 | INV-019, INV-021 | FT-A-08, FT-B-08, FT-C-08, FT-D-08, FT-E-08, FT-F-08 |
| SC-FO-09 | A Device submitting a stale Authority_Epoch | A Device holds epoch N after promotion to N+1. | The Device submits a write. | The write is rejected with the current epoch. The Device queue is intact, and the Device resubmits under N+1. | 11.4, 11.15 | INV-021, INV-029 | FT-A-09, FT-B-09, FT-C-09, FT-D-09, FT-E-09, FT-F-09 |

Where failover.md rows are marked "replaced" (for example FT-A-01 for a single node), the topology-specific variant is the test of record. A topology that does not need a mechanism still runs the scenario and shows the reason the mechanism is not needed.

## 7. Recovery_Point negative tests (Requirement 31.6, 12.27)

The three negative tests are defined in [backup architecture, section 10](../07-backup-recovery/backup-architecture.md). Their identifiers there (NT-1 to NT-3) are kept. The catalog entries below add the pass criterion. The identifiers `NT-01` to `NT-04` in the node trust and security documents are a different set and are not related to these.

| ID | Scenario | Preconditions | Actions | Expected outcome | Requirements | Invariants | Ref |
|---|---|---|---|---|---|---|---|
| SC-NT-01 | Deleted object listed in the manifest fails at VERIFIED | A run has reached TRANSFERRED. One object that the manifest lists is deleted from the Backup_Repository or was never written. | The run attempts to enter VERIFIED. | The re-read cannot find the object. The point stays TRANSFERRED, never enters VERIFIED or COMMITTED, and is not counted as a backup of any asset. An alert is raised. | 12.8, 12.9, 12.10, 12.27 | INV-002, INV-017, INV-028 | NT-1 |
| SC-NT-02 | Catalog snapshot with a missing Replica reference fails at VALIDATED | A point is COMMITTED. Its catalog snapshot references a Replica for which the manifest has no object. | The validation procedure runs the referential check in the isolated restore. | The check fails. The point does not enter VALIDATED and remains COMMITTED or becomes INVALID. An alert is raised. The latest VALIDATED point is kept unreplaced and unpruned. | 12.12, 12.14, 12.27 | INV-024, INV-017, INV-034 | NT-2 |
| SC-NT-03 | A failed run leaves the previous VALIDATED Recovery_Point untouched | A VALIDATED point V exists. A new run fails (repository full, process ends, write or manifest write fails). | The run ends. The retention and pruning jobs run afterwards. | V keeps its state and is readable. V is not pruned, thinned, re-labelled or replaced, and no pin on V is released. The failed run leaves no COMMITTED point. | 12.14, 12.15, 12.27 | INV-028, INV-007, INV-020 | NT-3 |

## 8. Restore and non-fenceable target scenarios (Requirement 31.7)

| ID | Scenario | Preconditions | Actions | Expected outcome | Requirements | Invariants |
|---|---|---|---|---|---|---|
| SC-RS-01 | **Emergency restore from a COMMITTED but not VALIDATED Recovery_Point** (12.16) | The latest VALIDATED point V1 is older than the loss of recent work. A newer point C is COMMITTED, its objects and catalog snapshot reached VERIFIED, and validation has not run. The requester is authorized. | The user chooses an emergency restore of C (scope: a set of assets, and a second run with scope library). The restore reads each object and checks its checksum. | The restore is labelled and logged as an unvalidated emergency restore from start to final report. The UI shows V1 and C side by side with age and state, and the default offer is V1. C stays COMMITTED. A successful restore does not promote it, and it is not reported as validated or proven recoverable. V1 stays unreplaced and unpruned and remains the trusted recovery source. C is held against pruning while the restore is open. The restore uses the standard restore steps, writes to a temporary location first, and takes a snapshot of live data before any replacement. The audit log records the point, its state, the scope, the requester, the time, the result and the label. The report lists restored objects, checksum mismatches and missing objects. Vault content restores only in encrypted form. A RUNNING, TRANSFERRED or VERIFIED point is refused. | 12.16, 12.17, 12.19, 12.20 | INV-024, INV-034, INV-028, INV-018, INV-033 |
| SC-RS-02 | **Restore safety** (RN-1 to RN-5), cross-reference | See [restore and protection policy, section 3.2](../07-backup-recovery/restore-and-protection-policy.md). RN-1 restore targets a live path without a replacement command; RN-2 snapshot cannot be created; RN-3 snapshot fails checksum; RN-4 restore from a COMMITTED point replaces live data; RN-5 audit write fails after commit. | As in the source table. | RN-1: live data unchanged, restore goes to a separate location. RN-2: stops at step 3, live data unchanged. RN-3: commit refused. RN-4: same rules, labelled unvalidated. RN-5: success is not reported, and the restore is marked incomplete. | 12.19, 12.20, 12.16 | INV-024, INV-034 |
| SC-AU-01 | **Non-fenceable cloud Storage_Target** (11.5 to 11.8) | A cloud object-storage bucket K is configured. Its conditional-write and epoch enforcement are Unverified. Topology F, K is also reachable by an old holder's credentials. | (a) A Policy marks K as the sole authoritative destination for the Catalog or media-objects. (b) K sits behind a Gateway that enforces the Authority_Epoch, and the old holder writes to K directly after promotion. (c) A configuration makes K a Witness. | (a) The Policy is rejected before activation, and the reason is that K is non-fenceable. (b) The direct write is refused or revoked with the old credentials. K holds only writes accepted at the current epoch. K receives authoritative writes only through the Gateway. (c) Rejected, because a passive bucket cannot vote. K's timestamps are not used for lease rules. Assuming identical conditional-write semantics across S3-compatible providers is not allowed, and a claim of fencing capability stays Unverified until a Research_Source confirms it. | 11.5, 11.6, 11.7, 11.8 | INV-019, INV-021, INV-022 |

Source detail: [backup architecture, section 9](../07-backup-recovery/backup-architecture.md#9-emergency-restore-from-a-committed-recovery_point-requirement-1216), [failover, section 7](../06-storage/failover.md) and the FT-F rows.

## 9. Scenarios referenced by other documents

Scenarios and test sets defined elsewhere that this catalog does not duplicate. Each is cited by the Traceability_Matrix through its own identifier.

| Identifiers | Defined in | Subject | Catalog family |
|---|---|---|---|
| VT-01 to VT-06 | [Privacy_Class and Vault, section 4](../08-security/privacy-class-and-vault.md) | Six leakage surfaces | SC-VL-01 to SC-VL-06 |
| VT-07 to VT-12 | Same, section 9 | Vault backup, key recovery | Cited directly (not part of R31) |
| FT-A-01 to FT-F-09 | [Failover, section 13](../06-storage/failover.md#13-failover-acceptance-tests-requirement-1116) | 54 failover tests (six topologies, nine scenarios) | SC-FO-01 to SC-FO-09 |
| NT-1 to NT-3 | [Backup architecture, section 10](../07-backup-recovery/backup-architecture.md) | Recovery_Point negative tests | SC-NT-01 to SC-NT-03 |
| RN-1 to RN-5 | [Restore and protection policy, section 3.2](../07-backup-recovery/restore-and-protection-policy.md) | Restore safety | SC-RS-02 |
| AI-FT-01 to AI-FT-08 | [AI architecture, section 11](../09-ai/ai-architecture.md) | Face-data and consent checks | Cited directly (not part of R31) |
| NT-01 to NT-04 | [Node trust](../08-security/node-trust.md) | Node-trust negative tests | Cited directly (not part of R31) |
| Runbook negative cases | [Runbooks overview](../07-backup-recovery/runbooks/00-overview.md) | Negative cases of the 13 disaster runbooks | Cited directly (not part of R31) |

## 10. Coverage check against Requirement 31

| Criterion | Scenarios |
|---|---|
| 31.1 identifier, preconditions, actions, outcome, requirements, Invariants | Every row in sections 2 to 8 |
| 31.2 RAW+JPEG reliable, RAW+JPEG uncertain, Live Photo, Motion Photo, sidecar, edited variant, re-encoded video, duplicate ingest from two Devices, metadata-only change | SC-MM-01, 02, 03, 04, 05, 06, 07, 08, 09 |
| 31.3 Hub disk failure between receipts; unversioned mirror | SC-ING-01, SC-BK-01 |
| 31.4 offline Device re-upload of deleted asset; orphaned media quarantined | SC-DEL-01, SC-DEL-02 |
| 31.5 one Vault leakage scenario per surface in 15.5 | SC-VL-01 to SC-VL-06 |
| 31.6 nine failover scenarios; three negative tests | SC-FO-01 to SC-FO-09; SC-NT-01 to SC-NT-03 |
| 31.7 emergency restore from COMMITTED point; non-fenceable cloud target | SC-RS-01, SC-AU-01 |
| 9.7 each pairing rule has a scenario | SC-MM-01 and 02 (RAW+JPEG), 03 (Live Photo), 04 (Motion Photo), 05 (sidecar) |
| 27.10 offline Device re-uploads a deleted asset | SC-DEL-01 |

## 11. Open points

- Scenario rows are written against the design documents. The test harness, data sets and automation arrive in later roadmap phases. The benchmark plan and the recovery test plan may add measured pass thresholds.
- Vendor evidence for SC-MM-03 and SC-MM-04 stays an Assumption of low confidence (media discovery MA-03, MA-08) until Research_Sources confirm the platform formats.
- Section 5 and section 6 depend on test tables in other documents. A change to a row there requires the matching catalog row to be re-reviewed.
