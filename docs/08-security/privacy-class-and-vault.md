# Privacy_Class and Vault

| Field | Value |
|---|---|
| Title | Privacy_Class and Vault |
| Status | Draft |
| Version | 0.1.0 |
| Last updated | 2026-11-30 |
| Linked requirements | [R15](../../.kiro/specs/personal-media-ecosystem/requirements.md) (15.4, 15.5, 15.6, 15.7, 15.8) |

## 1. Scope and reading rules

This document defines the Privacy_Classes Normal, Hidden and Vault: visibility, encryption scope, unlock policy and replication (Requirement 15.4). It lists the surfaces from which Hidden and Vault are excluded and gives one negative test per surface (15.5). It defines the encrypted-only Vault backup rule (15.6), the key-recovery validation procedure (15.7) and the reporting of a disabled or incomplete Vault backup (15.8).

It builds on:

- [Node trust and data protection](./node-trust.md): key classes KI, KS, KV, KB, KT, KX, KR and CR (section 4.2), the read, write and decrypt matrix (section 4.3), the Device and Vault rules (section 4.5) and the assumptions A-N04 and A-N05 (section 12.1). Those names are used here without redefinition.
- [Threat model](../03-governance/threat-model.md): TH-09, TH-20, TH-24, TH-25, TH-26, boundary B8 and mitigations M05, M15, M27, M31, M32, M33, M34.
- [Invariant catalog](../03-governance/invariant-catalog.md): INV-005, INV-011, INV-025, INV-033, INV-034, and [Governance kernel](../03-governance/governance-kernel.md) gate CG-07 (Privacy_Class change).
- [Storage architecture, section 6.3](../06-storage/storage-architecture.md#63-tier-changes-and-privacy_class): Privacy_Class is independent of Protection_Tier.
- [Backup architecture](../07-backup-recovery/backup-architecture.md) and [device synchronization](../05-synchronization/device-sync-and-ingestion.md).

Out of scope and owned by planned documents in `docs/08-security`, named without links until their paths are final: key generation, storage, rotation, backup and loss handling (Requirement 15.9), algorithm and parameter choices (15.10), and Device identity and revocation (15.2, 15.11). This document states what the Vault needs from key management and does not define it.

Design choices without a Research_Source are **Assumptions** `A-Vnn` (section 11). Third-party behavior that no Research_Source confirms is **Unverified** `UC-Vnn`. Only vetted, standard cryptographic protocols and libraries are used. No custom algorithm is defined. This document is design only.

## 2. Principles

1. **Privacy_Class and Protection_Tier are independent.** Every combination is valid. A Vault asset satisfies both rule sets, the stricter encryption rule applies where they meet, and key custody follows the Vault rules (storage architecture section 6.3).
2. **Exclusion is enforced at the source of truth.** A surface does not trust a cached class. It filters by the Privacy_Class recorded in the Catalog and treats a missing or unknown class as the strictest class for that surface (CG-07 failure behavior).
3. **Vault is protected by a key no node holds.** Hub, Replica node and Backup node handle Vault as ciphertext only (A-N04).
4. **Fail closed.** If a rule cannot be applied, the asset stays out of the surface or the backup, and the state is reported. It is never included silently.
5. **Do not claim what is not proven.** Recoverability of Vault is stated only after validation (section 8, INV-034).

## 3. The three Privacy_Classes (Requirement 15.4)

| Property | Normal | Hidden | Vault |
|---|---|---|---|
| Purpose | Ordinary library content. | Content the user does not want on casual or shared surfaces. A visibility control, not a confidentiality control. | Content that needs confidentiality even from the nodes that store it. |
| Visibility | All ordinary surfaces for an authorized Device. | Excluded from gallery, search, timeline, map view, AI pipeline and unencrypted backup. Shown only in the Hidden view after an explicit reveal (section 3.2). | Same exclusions as Hidden. Shown only in the Vault view of an unlocked Device (section 3.2). Server-side components see no content. |
| Encryption scope | Per node-trust section 6 (volume layer, object layer where required). | Same as Normal at the node level (node-trust section 4.3, data class N). Added rule: every copy outside the live host's control, including a backup copy and a passive Storage_Target copy, is object-layer encrypted at every tier, with no recorded exception (A-V04). | Content, thumbnails, previews, EXIF and other metadata, and Vault-derived data are encrypted on the Device with KX before upload. KX is never held by a node. A derived copy of V is V. |
| Catalog entry | Full metadata. | Full metadata, held at the Hidden class (A9). Present only in the Hidden view projection. | Minimum plaintext fields only: identifier, ciphertext checksum, size, Protection_Tier, class marker, KX key version and Vault record revision (A-V02, which confirms and extends A-N05). Everything else is in the encrypted Vault record. |
| Unlock policy | None. Device authorization only. | Explicit reveal on a Device that the Hub authorized for Hidden. Uses the Device's platform authentication. The reveal ends on inactivity, app background or Device lock (A-V05). | Separate unlock with a Vault credential, distinct from the Device session (M05, boundary B8). The unlock ends on inactivity and on Device lock (M32, A-V05). Changing a class to or from Vault needs step-up authentication (CG-07). |
| Replication | Per Protection_Tier. | Per Protection_Tier, same nodes as Normal. Passive Storage_Target and cloud copies are object-layer encrypted (A-V04). | Per Protection_Tier. Ciphertext only on every node, Storage_Target and cloud. Replica count, spread and verification follow the tier. No node receives KX. |
| Backup | Ordinary encrypted backup (KB). | Ordinary encrypted backup. Excluded from any destination that is not encrypted (section 5). | Only through an explicitly configured Vault backup policy to an encrypted destination (section 6). Never through an ordinary pipeline. |
| AI | Per the AI document. | Never enters the AI pipeline. No embeddings, faces or labels are computed. | Never. No server-side derived data exists (INV-011). |
| Key | KV, KT, KB as the place requires. | Same as Normal. | KX, recoverable through KR (section 7). |

### 3.1 Node scopes

The node scopes for classes N and V in [node-trust section 4.3](./node-trust.md#43-matrix-of-read-write-and-decrypt-scopes) apply. Hidden is data class N for node scopes. Vault is data class V: a Hub, Replica node and Backup node may store, move, checksum and serve it as ciphertext, and may not decrypt it.

### 3.2 Views and unlock

- **Hidden view.** A separate view on an authorized Device. It lists only Hidden assets. Any filter inside it runs on the Device or on the Hub against the Hidden class only. It is not part of ordinary search, and no ordinary index contains a Hidden entry. The Hub grants Hidden scope per Device in the same way as other Privacy_Class scopes (device sync section 7).
- **Vault view.** Available only after unlock. KX is unwrapped into memory (or into a cache encrypted under a key dropped on lock), Vault records are decrypted on the Device and browsed there. Search inside the Vault runs on the Device over decrypted Vault metadata. There is no server-side Vault index (A-V03).
- **Unlock secret.** The Vault credential unwraps a stored copy of KX using a standard password-based key derivation function and a standard authenticated-encryption wrap, chosen by key management. The wrapped KX is ciphertext and can be stored on the Hub and in backups. A Hub compromise exposes it to offline guessing of the Vault credential, so the credential policy requires a strength that key management sets (accepted residual risk, section 12).
- **Unlock is per Device and per session.** The Hub never learns that a Vault is unlocked on a Device and never receives KX.
- **Mode A.** One Device holds the library. Vault data is KX ciphertext on the Device and unlock works as above. Hidden and Vault exclusions apply to the local views.

### 3.3 Changing the class (CG-07)

Gate CG-07 applies every change. This document adds the following data rules.

| Change | Data rule |
|---|---|
| Normal to Hidden | Exclusion applies at once on all surfaces. Queued AI jobs are cancelled and late results are discarded. Existing AI-derived data stays unseen until the user confirms a later change away from Hidden (CG-07 conditions 3, 4, 6). Backups made earlier stay valid and are restored as Hidden. |
| Normal to Vault | A Device that is authorized for the asset encrypts it with KX and uploads a Vault Media_Revision. The plaintext Original and all plaintext derived data (thumbnails, embeddings, index entries, Read_Model rows) on every node are removed through the [purge process](../05-synchronization/deletion-lifecycle-and-purge.md). Earlier Recovery_Points still hold plaintext until their retention ends or the user purges them. Until every plaintext copy is gone, the asset is reported **Vault conversion incomplete** with the locations that remain (section 9). It is not reported as protected as Vault. |
| Hidden or Vault to Normal | Requires unlock for Vault. The Device decrypts, uploads the plaintext as a new Media_Revision, and the Vault ciphertext is removed through the purge process. Earlier AI-derived data stays hidden until the user confirms (CG-07 condition 6). |
| Hidden to Vault, Vault to Hidden | Follow the rows above for the Vault side. |

CG-07 condition 5 rejects a change to Vault when no encrypted path exists for replication or backup. This document reads it as follows: if the asset's policy includes Vault backup and no encrypted destination is available, the change is rejected. If the user has explicitly left Vault backup disabled, the change is allowed, the asset is never written to any plaintext backup, and the state is reported as Disabled (section 9). This reading is an interpretation of the gate and is recorded as A-V10.

## 4. Surface exclusions (Requirement 15.5)

Hidden and Vault are excluded from six surfaces. Each exclusion has a rule and one negative test. Each test runs for a Hidden asset and for a Vault asset, before and after a restore (INV-005, restore gate CG-05 condition 7). The invariant tests of INV-005, INV-011 and INV-033 and fitness functions FF-005, FF-011 and FF-033 in [Fitness_Functions](../03-governance/fitness-functions.md) cover the same ground. These tests are the review form.

| ID | Surface | Rule | Source-of-truth check | Negative test | Expected result | Links |
|---|---|---|---|---|---|---|
| VT-01 | Ordinary gallery | The gallery Read_Model lists only Normal assets. A Hidden or Vault entry is never in the projection sent to a Device for the gallery. | The query joins the Catalog Privacy_Class at read time. A cached row with a stale class is dropped. | Set an asset to Hidden, then to Vault. Open the gallery on an authorized Device, and again after a restore. | The asset is absent from the gallery in both cases. It appears only in the Hidden view (Hidden) or in the unlocked Vault view (Vault). | INV-005, FF-005, M27 |
| VT-02 | Ordinary search | No search index holds text, name, tag, person or place tokens of a Hidden or Vault asset. The Device search slice excludes them. | The index build filters on class. A class change removes the entries in the same Commit_Gate. | Search by a unique filename, tag and person name of a Hidden asset and of a Vault asset. Search again after a class change from Normal and after a restore. | Zero results for both. Inspecting the index shows no token of either asset. | INV-005, FF-005, TH-24 |
| VT-03 | Timeline | Timeline groups, counts and date headers are built from Normal assets only. Counts do not include Hidden or Vault. | Timeline Read_Model filters on class. Group counts are computed after the filter. | Create a day that holds only one Hidden asset and one Vault asset. Open the timeline and compare group counts. | The day has no entry and no header. The counts of other days are unchanged. | INV-005, FF-005 |
| VT-04 | Map view | Location data of Hidden and Vault assets is not in the map Read_Model. Vault location is inside the encrypted Vault record and not in the Catalog (A-V02). | Map index filters on class. A Vault Catalog entry has no location field. | Give a Hidden asset and a Vault asset GPS coordinates. Open the map at that location and at every zoom level, then after a restore. | No marker, no cluster count and no place suggestion for either asset. | INV-005, FF-005, A9 |
| VT-05 | AI pipeline | The `ai-scheduler` receives no job for a Hidden or Vault asset. A class change cancels queued jobs. A late result for a changed asset is discarded. No external AI service receives either class. | Job assignment filters on class at assignment and result commit. Vault cannot be read by the AI runtime because it holds no KX. | Queue an AI job for a Normal asset, then set the asset to Hidden, and in a second run to Vault, before the job completes. Let the result arrive. | The job is cancelled. A late result is discarded and not stored. No embedding, face or label exists for the asset afterwards. | INV-011, FF-011, M28 |
| VT-06 | Unencrypted backup | A backup destination that is not encrypted at the object layer receives neither Hidden nor Vault assets. A selection that includes them is filtered and the exclusion is reported. | The backup selection filter and the encryption gate check destination encryption before each object is written. | Configure a plain-copy or unencrypted destination (for example an unencrypted export or an external disk without KB) and select the whole library. Run it. | Hidden and Vault objects are not written. The run reports the exclusion by count and reason. A scan of the destination finds none of their bytes. | INV-005, INV-033, FF-033, M31 |

Rules for all surfaces:

1. A surface that cannot read the class of an asset treats it as Hidden for exclusion.
2. A new surface or Read_Model added later is covered by the same rule. Adding one requires a negative test of the same form.
3. Notifications, share suggestions, "memories", widgets, recently-deleted lists and diagnostic output follow the same exclusion. They count as ordinary surfaces.
4. Logs, crash reports and the audit log carry identifiers only for Hidden and Vault assets, never a name, path or content (governance kernel section on audit entries, node-trust 6.3 rule 1).

## 5. Hidden and backup

Every Backup_Repository is encrypted at the object layer under KB at every tier (node-trust section 6.2). Hidden assets are therefore included in the ordinary backup, inside that encryption, and are restored with their class. The exclusion of VT-06 applies when a destination cannot show that it is encrypted: a destination whose encryption status is not Verified is treated as unencrypted for Hidden and Vault. A manifest entry for a Hidden asset holds identifiers and checksums and no filename or location (A-V06).

## 6. Vault backup (Requirement 15.6)

### 6.1 Rules

1. **Explicit policy only.** Vault backup happens only under a Vault backup policy that the user configured and that names an encrypted destination. Vault backup is **off by default** (A-V07). An asset set to Vault is not backed up until the policy exists.
2. **Separate selection.** A Vault job selects only class Vault. An ordinary job selects no Vault asset. The ordinary job fails closed: an object whose class is not Normal or Hidden is skipped and reported. A Vault object is never written by a job that is not a Vault job. This prevents leakage into ordinary pipelines.
3. **Ciphertext inside encryption.** A Vault object is KX ciphertext when it leaves the Device. The repository wraps it in KB again. A Vault object that cannot be included in encrypted form stops the Vault job for that scope and is reported ([backup architecture, section 5.1](../07-backup-recovery/backup-architecture.md#51-construction), step 6 "Protect"; INV-033). There is no plaintext Vault backup, including an Interim_Backup on an external disk and an export.
4. **No Vault plaintext on the backup node.** The Backup node holds KB and no KX (node-trust 4.3). A repository scan finds only ciphertext.
5. **Catalog snapshots.** A Recovery_Point's Catalog snapshot contains Vault entries with the minimum fields only (A-V02). This keeps the cut consistent (INV-017) without exposing Vault metadata.
6. **Independent recovery keys.** KR is held independently of every node, repository and credential of the live and backup domains:
   - KR is not stored in the Catalog, on the Hub, in any Backup_Repository, in a log, or under KB or CR.
   - KR is not derived from, or recoverable with, KB. Recovering KB does not recover KR, and the reverse also holds.
   - KR is kept by the user off the system: printed, on separate offline media, or in a store the user controls. The Ecosystem cannot check where it is kept. It records the user's declaration as Declared and validates the content of KR by the test in section 7, which makes the result Verified.
   - The envelope holding KX wrapped under KR is ciphertext and may be stored with Vault data and backups. The envelope alone cannot open KX.
7. **Enable gate.** Before the first Vault asset is committed, the user is told the outcome of total key loss (Vault and encrypted backups unrecoverable, no escrow, R11), receives KR, and passes a test unwrap with it. Without that, Vault cannot be enabled (M33).

### 6.2 Decryption material needed for a Vault restore

| Material | Needed to | Recoverable from |
|---|---|---|
| KB, or the means to rebuild it | Read the Backup_Repository and its manifests | Backup key recovery in key management, independent of the repository |
| KX, key version recorded for each object | Decrypt the Vault object | The envelope under KR, or the Vault credential on a Device that still has the wrapped KX |
| KR, or the Vault credential | Open the KX envelope | The user only |

A Vault restore needs the first and second rows to be recoverable. The third row is how the second is reached.

## 7. Key-recovery validation (Requirement 15.7)

The procedure shows that the Vault backup can be decrypted with material that was recovered, not with material that happens to be on a live node. It adds a cut to the Recovery_Point validation of backup architecture and is named **Vault key-recovery validation (VKV)**.

### 7.1 Procedure

| Step | Action | Pass condition |
|---|---|---|
| VKV-1 | **Select scope.** Take the newest VERIFIED Recovery_Point with a Vault job and list its Vault objects with each KX key version. | The list matches the Vault entries of the point's Catalog snapshot. A count mismatch fails the run. |
| VKV-2 | **Isolate.** Start a restore workspace with no live-domain keys. KB comes only from its recovery path. KX comes only from KR. | The workspace holds none of the live KX, KV or session keys. |
| VKV-3 | **Obtain the recovery material.** The user supplies KR (or recovers KB through key management). The Ecosystem does not fetch it from a node. | KR is accepted. If the user cannot supply it, the run ends as **Not recoverable** and the Ecosystem does not report the backup as recoverable. |
| VKV-4 | **Open the repository.** Read manifests and verify the repository checksums with KB. | Checksums match. |
| VKV-5 | **Unwrap KX.** Open the envelope for each key version of VKV-1 with KR. | Every version in VKV-1 unwraps. A version that does not unwrap is a failure and is named. |
| VKV-6 | **Decrypt a sample.** Decrypt at least one object per key version, and a random sample of the rest (A-V08). Verify each plaintext checksum from the Vault record. | Every sampled object decrypts and matches. |
| VKV-7 | **Discard.** Delete decrypted bytes and keys from the workspace. | Nothing remains. The workspace is removed. |
| VKV-8 | **Record.** Store the result with date, Recovery_Point, key versions covered, sample size, objects failed and method. | Result is one of Validated, Failed, Not recoverable. |

VKV never writes to the repository and does not move Vault plaintext to a live component. It may be run by the user on a clean machine.

### 7.2 Claim rules

1. The Ecosystem says a Vault backup is **recoverable** only when the latest VKV is Validated, covers every KX key version in the newest Recovery_Point, and is not stale (INV-034).
2. A Vault backup that has been written and verified but not validated is reported as **backed up, not validated** (INV-034 wording).
3. A VKV result becomes stale on KX rotation, on a change of KR or the Vault credential, on KB rotation, after a repository change that adds Vault objects of a new key version, and after 90 days (A-V09). A stale result is shown as stale and does not support the recoverable claim.
4. If KR or the means to rebuild KB cannot be recovered, the Vault backup is reported **Not recoverable**. The Ecosystem does not claim otherwise, whatever the repository state is. Not recoverable is not repaired by a new backup. The user is told that the data in that backup cannot be read and that no escrow exists.
5. A Validated result describes the sample and the key versions covered. It does not claim that every object decrypts.

## 8. Reporting a disabled or incomplete Vault backup (Requirement 15.8)

### 8.1 States

The Vault backup state is computed for the library and for each Vault asset. It is shown in the protection view and in every report that states protection. It is not hidden behind a setting and is not shown as a green status when it is not.

| State | Condition | Message to the user |
|---|---|---|
| Disabled | No Vault backup policy exists, or it was turned off. | "Vault backup is disabled. N Vault assets have no backup." |
| Incomplete, scope | A Vault asset is not yet in a VERIFIED Recovery_Point, or its last Vault job failed or was stopped by the encryption gate. | "N Vault assets are not backed up. Reason: ..." |
| Incomplete, destination | The policy names a destination that is unreachable, not Verified as encrypted, or lacks the copies the Protection_Tier needs (for example no off-site copy for Critical). | "Vault backup does not meet the tier target: ..." |
| Incomplete, keys | KR is not confirmed by a passed test unwrap, or KB recovery material is not confirmed. | "Recovery keys for the Vault are not confirmed." |
| Incomplete, conversion | Plaintext copies of a converted asset remain (section 3.3). | "N converted assets still have plaintext copies in: ..." |
| Backed up, not validated | Vault objects are in a VERIFIED point, VKV has not run or is stale. | "Vault is backed up but its recovery is not validated." |
| Validated | VKV Validated, current and covering all key versions (section 7.2). | "Vault recovery was validated on DATE for N key versions." |
| Not recoverable | VKV found KR or KB material unrecoverable. | "Vault backup cannot be decrypted. Details: ..." |

### 8.2 Rules

1. An asset in Disabled or Incomplete is not reported as fully protected (INV-025), whatever its tier replica count is. The compliance output shows it as below target and names the state.
2. The state is raised as an alert when the policy is Disabled while Vault assets exist, when the last Vault job fails, and when validation becomes stale. The alert repeats at the cadence of other backup alerts. It is not cleared by the user without a change in state, but the user may acknowledge it and record an exception under the rules of storage architecture section 7.4. An exception does not remove the state from the protection view.
3. The state is reported even when no Vault asset exists but Vault is enabled without a confirmed KR (Incomplete, keys).
4. A restore that cannot decrypt Vault objects reports each asset as unrecoverable. It does not skip them silently.
5. Reports about Vault state contain counts and identifiers, never names or content.

## 9. Review checks for Vault backup and recovery

Each check is a negative test that a reviewer can apply now and a later phase can automate. They extend VT-01 to VT-06.

| ID | Check | Expected result | Links |
|---|---|---|---|
| VT-07 | Back up a Vault asset with a destination that has no object-layer encryption. | Refused. The state shows Incomplete, destination. No Vault byte is written. | INV-033, FF-033 |
| VT-08 | Run an ordinary backup job with Vault assets present and no Vault policy. | No Vault object appears in the repository. The report shows Vault backup Disabled. | R15.6, R15.8 |
| VT-09 | Scan a repository, an Interim_Backup disk and an export for Vault plaintext, using a known test asset. | No plaintext found. Only KX ciphertext inside KB. | INV-033, Property 13 |
| VT-10 | Search every repository, the Catalog, the Hub and the Backup node for KR or for KX in unwrapped form. | None found. | M34, NT-01, NT-04 |
| VT-11 | Run VKV with KR withheld. | Result Not recoverable. The Ecosystem does not claim recoverability. | R15.7, INV-034 |
| VT-12 | Rotate KX after a Validated VKV. | The Validated claim becomes stale and the state shows Backed up, not validated. | INV-034 |
| VT-13 | Disable Vault backup while Vault assets exist. | State Disabled and an alert. The assets are not reported fully protected. | R15.8, INV-025 |
| VT-14 | Convert a Normal asset to Vault while older Recovery_Points hold its plaintext. | State Incomplete, conversion, listing the points. | CG-07, INV-033 |
| VT-15 | Lock the Device or let the unlock expire with a Vault asset open. | KX and decrypted bytes are dropped. No plaintext in a Device cache. | M32, NT-08 |

## 10. Confirmation of assumptions in node trust

This section confirms or revises assumptions of [node-trust section 12.1](./node-trust.md#121-assumptions) by noting here only. That file is not changed.

| Assumption | Outcome | Note |
|---|---|---|
| A-N04. Vault data is encrypted on the Device with KX before upload. No node holds KX. | **Confirmed.** | Sections 3 and 6.1. KX is unwrapped on an unlocked Device only. Wrapped KX is ciphertext and may be stored on nodes (section 3.2). A-N04 confidence rises to Medium-High once key management fixes the wrap. |
| A-N05. A Vault Catalog entry holds only the minimum plaintext fields: identifier, ciphertext checksum, size, Protection_Tier and class marker. | **Confirmed with additions.** Recorded as A-V02. | Two fields are added: the KX key version, needed to choose the key at restore (VKV-1, VKV-5), and the Vault record revision, needed for sync. Size and the class marker remain visible to nodes, which accept that a node can see that a Vault asset exists and its approximate size. Confidence stays Low until the sync design is reviewed. |
| A-N06 (used here). Object names on passive Targets and cloud are keyed. | Unchanged. | Applies to Vault ciphertext objects too. |
| Node trust 6.2, Hidden at Standard tier on a passive Target. | **Tightened for Hidden by A-V04.** | Node trust lets a Standard Normal copy on a local passive Target be plaintext by exception. Hidden does not get that exception. Normal is unchanged. |

## 11. Assumptions and unverified claims

### 11.1 Assumptions

| ID | Assumption | Confidence | Used in |
|---|---|---|---|
| A-V01 | Hidden is a visibility control and not a confidentiality control. Nodes and the Hub can read Hidden content, as for Normal. | Medium | Section 3 |
| A-V02 | A Vault Catalog entry holds the fields identifier, ciphertext checksum, size, Protection_Tier, class marker, KX key version and Vault record revision. Everything else, including name, time, location and thumbnails, is in the encrypted Vault record. Confirms and extends A-N05. | Low | Sections 3, 4, 6.1, 10 |
| A-V03 | There is no server-side search or thumbnail service for Vault. All Vault browsing, search and preview run on an unlocked Device. | Medium | Sections 3.2, 4 |
| A-V04 | Hidden copies on any passive Storage_Target or cloud are object-layer encrypted at every tier, with no recorded exception. | Medium | Sections 3, 10 |
| A-V05 | A Hidden reveal ends after 15 minutes of inactivity, on app background and on Device lock. A Vault unlock ends after 5 minutes of inactivity and on Device lock. Both values are starting points. | Low | Section 3 |
| A-V06 | Backup manifests list Hidden and Vault assets by identifier and checksum only. | Low | Section 5 |
| A-V07 | Vault backup is off by default, and the user turns it on with an explicit policy. | Medium | Section 6.1 |
| A-V08 | VKV decrypts at least one object per KX key version and a random sample of the rest. The sample rule is 1 percent of Vault objects, with a minimum of 20 and no more than all. This is a starting point. | Low | Section 7.1 |
| A-V09 | A VKV result goes stale after 90 days. | Low | Section 7.2 |
| A-V10 | CG-07 condition 5 applies when Vault backup is part of the asset's policy. Explicitly disabled Vault backup does not block a change to Vault. | Medium | Section 3.3 |

### 11.2 Unverified claims, provisional identifiers for registration

| ID | Claim | Dependent section |
|---|---|---|
| UC-V01 | Each Device platform lets the Ecosystem keep decrypted Vault bytes in memory or in a cache encrypted under a droppable key, without writing plaintext to a platform backup, an operating-system thumbnail cache or a share sheet. | Sections 3.2, 9 (VT-15) |
| UC-V02 | The platform's own cloud backup of a Device (for example its operating-system backup) does not copy decrypted Vault data. | Sections 6.1, 9 |

Register A-Vnn in the [assumptions log](../10-validation/assumptions-log.md) and UC-Vnn in the [unverified-claims index](../10-validation/unverified-claims-index.md) when those files are next consolidated (task 13.8). This task does not edit them.

## 12. Residual risks specific to this document

- A Device compromised while Vault is unlocked exposes the Vault data that it can decrypt (threat model R1).
- A Hub holds the wrapped KX. A Hub compromise allows offline guessing of the Vault credential, so a weak credential defeats Vault. KR-based unlock has no such weakness but depends on the user keeping KR safe.
- Total loss of KR and the Vault credential makes Vault data unrecoverable, by design (R11). No escrow exists.
- Nodes see that a Vault asset exists and its approximate size, and observe its access timing.
- Hidden is readable by every node that can read Normal. A Hub compromise exposes Hidden content.
- Plaintext copies made before a conversion to Vault remain in earlier Recovery_Points until retention ends or the user purges them. This is reported and not hidden (section 3.3).

## 13. Traceability

| Requirement | Where addressed |
|---|---|
| 15.4 Privacy_Classes with visibility, encryption scope, unlock policy, replication; Vault layered on a tier | Sections 2, 3 |
| 15.5 exclusion from six surfaces, one negative test each | Section 4 (VT-01 to VT-06) |
| 15.6 encrypted-only Vault backup, no leakage, independent recovery keys | Sections 5, 6, 9 (VT-07 to VT-10) |
| 15.7 key-recovery validation and no unproven recoverability claim | Section 7, section 9 (VT-11, VT-12) |
| 15.8 explicit report when Vault backup is disabled or incomplete | Section 8, section 9 (VT-13, VT-14) |
| Threat model M05, M15, M27, M31, M32, M33, M34 | Sections 3, 4, 6, 7, 9 |
