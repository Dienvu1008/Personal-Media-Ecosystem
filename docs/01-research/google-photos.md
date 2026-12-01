# Research: Google Photos

| Field | Value |
|---|---|
| Title | Research: Google Photos |
| Status | Draft |
| Version | 0.1.0 |
| Last updated | 2026-11-30 |
| Linked requirements | [R4](../../.kiro/specs/personal-media-ecosystem/requirements.md) (4.1, 4.2, 4.7, 4.8, 4.9) |

Labels and source format follow [research-conventions.md](./research-conventions.md). Header and link rules follow [CONVENTIONS.md](../CONVENTIONS.md).

## 1. Scope and closed-source rule

Google Photos is a closed-source cloud service. Under research rule 4.8 this entry describes only external behavior that Google documents. It states no internal architecture, data model, storage layout or algorithm as fact. Where internals matter, the claim is Unverified. No product behavior was Observed, because the product was not run. Google documentation pages carry no product version, so statements are valid as of the access date 2026-11-30. [Documented: RS-120, RS-121]

## 2. Architecture

- The service is used from Android, iPhone and iPad, and a web browser. [Documented: RS-121]
- Internal architecture (services, regions, processing pipeline) is not described in the sources read. [Unverified: UC-100]

## 3. Data model

- External model: each backed-up item has a backup quality of Original, Storage saver (formerly High quality) or Express. [Documented: RS-120]
- A photo's location comes from the camera, from the user or from an estimate by Google Photos. Only estimated and user-added locations can be edited or removed in Google Photos. Camera-added locations cannot. [Documented: RS-122]
- Face Groups and partner sharing are account-level settings that are reset after inactivity deletion. [Documented: RS-121]
- Photo and video details show the backup quality and, for an item that cannot be compressed, "Not eligible for Storage saver". [Documented: RS-120]
- Internal record structure and identifiers are not described in the sources read. [Unverified: UC-100]

## 4. Storage

- Original quality keeps the file at the resolution captured. [Documented: RS-120]
- Storage saver compresses photos and resizes any photo larger than 16 MP to 16 MP, may convert to another format such as JPEG, and resizes videos above 1080p to 1080p. [Documented: RS-120]
- Express resizes photos above 3 MP to 3 MP and videos above 480p to 480p. It is not available in every country. [Documented: RS-120]
- Some items, such as Multi-Picture Format JPEGs from Android portrait mode, are stored at original size under Storage saver. [Documented: RS-120]
- Items in all three qualities count toward the Google Account storage, except items backed up in High or Express quality before 1 June 2021. [Documented: RS-120, RS-121]
- Account storage is shared by Gmail, Drive and Photos. An account has up to 15 GB. New accounts created from 9 March 2026 get 5 GB, with 10 GB more after verifying a phone number. [Documented: RS-121]
- Converting existing items to Storage saver changes the stored items and can be done once a day. [Documented: RS-120]
- Physical storage layout and media are not described in the sources read. [Unverified: UC-100]

## 5. Replication

- The sources read describe no replication, durability figure or region placement for Google Photos. No durability figure is recorded here, and any figure for this product must be recorded as a provider claim when a source is read. [Unverified: UC-101]

## 6. Backup

- Google Photos backs up the photos and videos on a device into the account. Whether the cloud copy is itself backed up is not documented. [Unverified: UC-101]
- A deleted item stays in the trash for 30 days before permanent deletion. [Documented: RS-121]
- The user can download their photos and videos to a computer. The inactivity email links to this. [Documented: RS-121]
- Local copies on a device whose items were removed by inactivity deletion are not backed up again until backup is re-enabled. [Documented: RS-121]
- If the user stays inactive for 2 years or more, or runs out of storage, items might be deleted. Google states it emails at least 3 months before. The policy does not apply to accounts with a Google One membership in good standing. [Documented: RS-121]

## 7. Integrity

- Integrity checking, corruption detection and repair are not described in the sources read. [Unverified: UC-102]

## 8. Security

- A user can choose, per shared album, whether photo locations are shared. Location sharing is off by default for new conversations. Partner sharing shares location details. [Documented: RS-122]
- Encryption at rest, key custody and Google staff access for Google Photos are not described in the sources read. [Unverified: UC-103]

## 9. Limitations

- Storage saver and Express lose quality, and a photo above 16 MP or 3 MP respectively is resized. [Documented: RS-120]
- Camera-added locations cannot be edited or removed in Google Photos. [Documented: RS-122]
- Shared account storage means a full mailbox or Drive affects Photos. [Documented: RS-121]
- Content can be deleted after 2 years of inactivity or when storage is exceeded. [Documented: RS-121]
- Backup of the cloud library is the user's job: the documented route is download. [Inferred: from RS-121, which offers download and trash only, and names no export schedule or second copy]

## 10. Lessons

### 10.1 Adopted

| ID | Lesson | Reason |
|---|---|---|
| GP-A1 | Show the stored quality of each item in its details (RS-120). | The Ecosystem must show whether an item is an Original or a derivative. |
| GP-A2 | Warn well before a destructive lifecycle action, and give the user a way to stop it (RS-121). | Any deferred purge in the Ecosystem needs a notice period. |
| GP-A3 | Keep deleted items in a trash with a stated retention before purge (RS-121). | Gives a recovery window for mistakes. |
| GP-A4 | Offer per-share control of location sharing, off by default for private channels (RS-122). | Privacy defaults should withhold location. |
| GP-A5 | Provide user-initiated export of the whole library (RS-121). | Supports the exit and recovery paths. |

### 10.2 Rejected

| ID | Lesson | Reason for rejecting |
|---|---|---|
| GP-R1 | Lossy re-encoding or resizing as the stored copy (RS-120). | The Ecosystem keeps Originals unmodified. Derivatives are separate objects. |
| GP-R2 | Deletion of content after inactivity or exceeded quota (RS-121). | Automatic deletion conflicts with long-term preservation. The Ecosystem never purges without an explicit user decision. |
| GP-R3 | Location data from the camera cannot be changed (RS-122). | Users need to remove location before sharing. The Ecosystem allows edits as metadata overlays while the Original stays unmodified. |
| GP-R4 | One shared quota across mail, files and photos (RS-121). | Photo protection must not fail because an unrelated service is full. |
| GP-R5 | Copying in only one direction to one provider as the sole protection (RS-121). | A single provider is a single Failure_Domain and a single account is a single point of loss. |
