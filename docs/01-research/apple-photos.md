# Research: Apple Photos

| Field | Value |
|---|---|
| Title | Research: Apple Photos |
| Status | Draft |
| Version | 0.1.0 |
| Last updated | 2026-11-30 |
| Linked requirements | [R4](../../.kiro/specs/personal-media-ecosystem/requirements.md) (4.1, 4.2, 4.7, 4.8, 4.9) |

Labels and source format follow [research-conventions.md](./research-conventions.md). Header and link rules follow [CONVENTIONS.md](../CONVENTIONS.md).

## 1. Scope and closed-source rule

Apple Photos is the Photos app on Apple devices. Its cloud sync is the service iCloud Photos. Both are closed source. Under research rule 4.8 this entry describes only behavior that Apple documents. It states no internal architecture, data model, storage layout or algorithm as fact. No behavior was Observed, because the product was not run. The Apple pages read carry publication dates in 2026 and name iOS 26 and iOS 27 where behavior depends on the version. [Documented: RS-123, RS-124]

## 2. Architecture

- External model: iCloud Photos keeps the library in iCloud and makes it available on iPhone, iPad, Mac and other devices signed in with the same Apple Account. Changes made on one device change on the others. [Documented: RS-123]
- Internal architecture (services, database, regions) is not described in the sources read. [Unverified: UC-116]

## 3. Data model

- Photos and videos are stored in original formats at full resolution: HEIF, JPEG, RAW, PNG, GIF, TIFF, HEVC and MP4, plus slo-mo, time-lapse, 4K video and Live Photos. [Documented: RS-123]
- Edits are non-destructive from the user's view: iCloud stores the original, so any change can be reverted. [Documented: RS-123]
- Deleting an item on one device deletes it on all devices that use iCloud Photos. [Documented: RS-123]
- Internal record structure, identifiers and metadata schema are not described in the sources read. [Unverified: UC-116]

## 4. Storage

- Photos use the iCloud storage quota and the device storage. A new iCloud account gets 5 GB free, and larger plans are iCloud+. [Documented: RS-123, RS-124]
- With Optimize Storage, the device keeps space-saving versions, and iCloud keeps the full-resolution originals. The device optimizes the items accessed least first and downloads originals on demand. [Documented: RS-123, RS-124]
- On a Mac, "Download Originals to this Mac" keeps the full-size files locally. [Documented: RS-123]
- Optimize Storage is on by default when iCloud Photos is used. [Documented: RS-124]
- Physical storage layout is not described in the sources read. [Unverified: UC-116]

## 5. Replication

- Synchronization across the user's devices is documented, but it propagates deletes and edits. It is not a second copy. [Documented: RS-123]
- Replication inside Apple's data centers and any durability figure are not described in the sources read. No durability figure is recorded. [Unverified: UC-117]

## 6. Backup

- Apple states that iCloud Photos items are not duplicated in the iCloud backup, and advises keeping backup copies of the library. [Documented: RS-123]
- Deleted items stay in the Recently Deleted album for 30 days, then are deleted permanently. [Documented: RS-123]
- Upload to iCloud can be paused for one day. [Documented: RS-123]
- Users can transfer photos to a computer to free device storage. [Documented: RS-124]

## 7. Integrity

- Integrity checking and repair of the stored library are not described in the sources read. [Unverified: UC-118]

## 8. Security

- iCloud has two protection modes. In Standard data protection, data is encrypted in transit and at rest, and the keys are held in Apple data centers so Apple can decrypt data for recovery. [Documented: RS-125]
- Advanced Data Protection is optional. Trusted devices then hold the keys, and the end-to-end encrypted categories include Photos. [Documented: RS-125]
- With Advanced Data Protection, only the user can recover the data, using a device passcode or password, a recovery contact or a recovery key. [Documented: RS-125]
- Photos are not end-to-end encrypted under Standard data protection. [Inferred: from RS-125, which lists Photos among categories added only when Advanced Data Protection is enabled and says that under Standard protection "only certain data" is end-to-end encrypted]
- Two-factor authentication is required for new Apple Accounts. [Documented: RS-125]

## 9. Limitations

- Sync is not backup: a delete or an unwanted edit propagates to every device. [Inferred: from RS-123, which states that deletion and edits reflect on all devices and that items are not duplicated in the iCloud backup]
- Recovery of a deleted item is possible for 30 days only. [Documented: RS-123]
- Photos are tied to one Apple Account and its storage plan. [Documented: RS-123, RS-124]
- Under Advanced Data Protection, loss of access to the account and recovery methods means Apple cannot help. [Documented: RS-125]

## 10. Lessons

### 10.1 Adopted

| ID | Lesson | Reason |
|---|---|---|
| AP-A1 | State plainly that sync is not backup (RS-123). | The Ecosystem separates synchronization from protection, and only a Protection_Receipt counts as protected. |
| AP-A2 | A device may keep space-saving copies while a full original exists elsewhere (RS-123). | Saves device space. The Ecosystem allows it only after a verified remote copy exists. |
| AP-A3 | Offer a user-held-key mode with explicit recovery options (recovery key, recovery contact) (RS-125). | Makes the secrecy against recoverability trade-off a user choice with named recovery paths. |
| AP-A4 | Keep a Recently Deleted state with a stated retention before purge (RS-123). | Gives a recovery window for mistakes. |
| AP-A5 | List which data categories are end-to-end encrypted in each mode (RS-125). | The Ecosystem's security documents must state coverage per mode. |

### 10.2 Rejected

| ID | Lesson | Reason for rejecting |
|---|---|---|
| AP-R1 | A delete on any device removes the item everywhere without an independent copy (RS-123). | One mistaken delete must not destroy the library. Deletion in the Ecosystem is a recorded, reversible state before purge. |
| AP-R2 | Provider-held keys as the default for photos (RS-125). | The provider can read the data. The Ecosystem keeps keys under the owner's control by default. |
| AP-R3 | Single-provider, single-account custody of the only full-resolution copy (RS-123). | An account lock-out becomes data loss. Protection Tiers require copies in separate Failure_Domains. |
| AP-R4 | Fixed 30-day purge of deleted items (RS-123). | Retention should follow the Protection_Tier and be configurable. |
