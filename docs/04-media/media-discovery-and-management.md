# Media Discovery and Management

| Field | Value |
|---|---|
| Title | Media Discovery and Management |
| Status | Draft |
| Version | 0.1.1 |
| Last updated | 2026-11-30 |
| Linked requirements | [R13](../../.kiro/specs/personal-media-ecosystem/requirements.md) (13.1, 13.2, 13.3, 13.4, 13.5, 13.6, 13.7), [R9](../../.kiro/specs/personal-media-ecosystem/requirements.md) (9.3, 9.5, 9.6, 9.7, 9.8) |

This document defines how the Ecosystem finds media on each platform, how it manages media once found, how it handles each format family, how it deduplicates, how Hidden and Archive behave, and what it does with formats it cannot process. It uses the platform facts in [platform-capability-matrix.md](../01-research/platform-capability-matrix.md) and the pairing and provenance rules in [domain-lifecycle.md](../02-architecture/domain-lifecycle.md). Entities and contexts are defined in [domain-model.md](../02-architecture/domain-model.md) and are not repeated here. Invariants are defined in [invariant-catalog.md](../03-governance/invariant-catalog.md).

Evidence conventions:

- Platform claims cite the matrix section, for example "matrix 3.1". Research_Source identifiers (`RS-NNN`) are the ones used there.
- Statements about file-format internals (for example how a vendor marks a Live Photo pair) are not backed by a Research_Source in this phase. They are recorded as Assumptions with the local identifiers `MA-01` to `MA-08` (section 11). Task 13.8 moves them to the [assumptions log](../10-validation/assumptions-log.md).
- Where a platform behavior is unverified, this document names the matrix `UC-NNN` entry and states a conservative fallback.

## 1. Principles for this document

| # | Rule | Source |
|---|---|---|
| P1 | Discovery, indexing, thumbnail generation, metadata extraction and playback read Originals. They never write to them. | R13.4, INV-001 |
| P2 | Discovery only proposes candidates. A file becomes a Media_Asset only through ingest (the ingest Commit_Gate). | domain-lifecycle 5.1 |
| P3 | A discovery scan never deletes or moves anything on the source. | INV-029 (a Device keeps its copy until it holds a Protection_Receipt) |
| P4 | Anything not provable is recorded as `unknown`, `uncertain` or `unsupported`. It is never guessed. | R9.4, R9.6, R13.7 |
| P5 | Derived content (thumbnails, previews, transcodes, extracted metadata) is a Read_Model or a derived Stored_Object. It never replaces an Original and can be rebuilt. | R9.14 |

## 2. Per-platform discovery (R13.1)

### 2.1 Discovery model common to all platforms

Every platform adapter implements the same four behaviors. The adapters differ in how they implement them.

| Behavior | Definition |
|---|---|
| Initial scan | Enumerate every file or asset in the configured sources and produce candidate records (source path or asset identifier, size, modification time, platform change token if any). Hashing happens at ingest, not at scan. The scan is resumable and records a checkpoint. |
| Incremental change detection | Find candidates that are new, changed or removed since the last checkpoint. A platform change feed is used where one exists. Otherwise the adapter compares a stored listing (path, size, modification time) with the current one. |
| Removable media | A volume that appears or disappears is a Media_Source event. It is not a deletion of its contents (section 2.4). |
| Watch folders | A configured folder is observed for new files. Change notifications are hints. A periodic incremental scan is the authority (section 2.5). |

Shared rules:

1. **Stability check.** A candidate is offered for ingest only after its size and modification time stay unchanged for a configurable settle interval (default: 10 seconds, Assumption MA-01, confidence medium), so a file that is still being written is not ingested as complete (INV-008).
2. **Idempotence.** A rescan of unchanged sources produces no new candidates. Each candidate has a stable identifier derived from source identity plus path or asset identifier, so a retry never creates a duplicate (INV-006).
3. **Removal is a source fact, not a command.** A file missing from a source is recorded on the Media_Source. It never creates a Tombstone. Deletion follows the deletion lifecycle (INV-015).
4. **Unreadable items are recorded.** An item the adapter cannot read (permission, offline cloud placeholder, locked file) is recorded as a skipped candidate with a reason, and is retried at the next scan. The Device reports a partial Library state and never claims completeness (matrix 3.5, iOS and Windows rows).
5. **Source classes.** A source is one of: platform photo library, user-granted folder, watch folder, removable volume, import event (manual import from a camera or card) or Hub-local folder.

### 2.2 Android

| Aspect | Design | Evidence |
|---|---|---|
| Sources | MediaStore (indexed view of media on external volumes), a folder tree granted through SAF, and the photo picker. | Matrix 3.1, 3.3 |
| Initial scan | Query MediaStore for images and videos when the app holds the read-media permissions. Otherwise scan the SAF-granted trees. With only the photo picker, the scan is limited to the user's selection and the Device reports a partial Library. | RS-600, RS-601, RS-603 |
| Incremental detection | Compare the MediaStore version and the last checkpoint to detect changes to the cached index, then query for rows newer than the checkpoint. For SAF trees, compare a stored listing, because large-tree iteration is slow and the tree has no change feed. | RS-600, RS-603 |
| Constraint | Reading media other apps created needs permissions that are restricted under Google Play policy. Whether Play approves full-library backup is unconfirmed (UC-610). The photo picker and SAF are the fallbacks. | Matrix 3.1 |
| Constraint | A SAF tree cannot be the root of internal storage, the root of a reliable SD card or the `Download` directory on Android 11 or later. A persisted grant is lost when the document moves or is deleted. The adapter takes persistable permissions, detects a lost grant and asks the user again. | RS-603 |
| Location metadata | Unredacted EXIF location needs `ACCESS_MEDIA_LOCATION`, and access is not guaranteed. If it is missing, location is recorded as "not readable", not as "absent". | RS-600 |
| Background | Scans run as WorkManager work with a checkpoint, and every run is interruptible. Periodic work cannot repeat more often than every 15 minutes. | RS-604, RS-605 |
| Removable media | An SD card or USB volume is reached through SAF or as an additional MediaStore volume. A volume is identified by its volume identifier, not by its path. | Matrix 3.3 |
| Watch folders | No change feed for SAF trees. The folder is rescanned on app open, on a periodic work run and after a push hint. | RS-605, RS-606 |

### 2.3 iOS

| Aspect | Design | Evidence |
|---|---|---|
| Sources | The Photos library through PhotoKit. Other files are out of scope until UC-609 is resolved. | Matrix 3.1, 3.3 |
| Initial scan | Fetch all assets from `PHPhotoLibrary`. For each asset, list its resources (original, edited version, paired video, adjustment data) through `PHAssetResourceManager`. | RS-613, RS-626 |
| Incremental detection | Use `fetchPersistentChanges(since:)` with the stored token (iOS 16 or later). If the token is rejected or the OS is older, fall back to a full asset listing compared with the stored one. | RS-615 |
| Constraint | With limited library access, only the selected assets are visible. The Device records `limited access` as a state and does not claim a complete Library. | RS-614 |
| Constraint | An original stored only in iCloud is not downloaded unless network access is enabled for the request. The adapter enables network access for ingest requests and records an asset that it could not download as skipped. | RS-616 |
| Background | The system schedules background work. A processing task runs when the device is idle and may be terminated. Bulk ingest needs a user-opened session. Resumable uploads use background `URLSession`. | RS-608, RS-610, RS-617 |
| Removable media | Not applicable to the Photos library. Camera-card import through the system is treated as an import event of the Photos library. Direct access to external storage was not researched (UC-609). | Matrix 3.3 |
| Watch folders | Not available. Change tokens replace them. | RS-615 |

### 2.4 Windows, macOS and Linux

| Aspect | Windows | macOS | Linux |
|---|---|---|---|
| Sources | Known folders (Pictures, Videos), user-picked folders, UNC folders and removable drives. A packaged app uses the library capabilities or `broadFileSystemAccess`. (RS-627) | Photos library through PhotoKit (macOS 10.13 or later, persistent changes from macOS 13), plus user-selected folders. (RS-613, RS-615, RS-621) | Directories granted by the user. A Flatpak install sees only the permissions or portals it was given. (RS-633) |
| Initial scan | Recursive directory walk with a checkpoint. | Same as iOS for the Photos library. Directory walk for folders. | Recursive directory walk with a checkpoint. |
| Incremental detection | Change notification as a hint, plus a periodic listing comparison. Behavior of change notifications for unpackaged apps and network shares is not covered by the pages read (UC-601). The listing comparison is the baseline. | Persistent-change token for Photos. Listing comparison for folders. | inotify as a hint, plus a periodic scan. inotify drops events beyond its queue limit and coalesces identical events. An `IN_Q_OVERFLOW` event triggers a full rescan of the affected watch. (RS-632) |
| Removable media | Drive arrival and removal are Media_Source events. Access needs the `removableStorage` capability for packaged apps. (RS-627) | Volume mount and unmount are Media_Source events. A sandboxed app needs a user-selected location and stored bookmark. (RS-621) | Mount and unmount are Media_Source events, identified by filesystem UUID. Watch limits apply per watch. |
| Permission loss | A user can revoke broad file-system access, which suspends and then terminates the app. The adapter treats revocation as a normal state and does not loop. (RS-627) | An unauthorized path fails with "Operation not permitted". The adapter records the path as unreadable. (RS-621) | Not applicable outside a sandbox. |

### 2.5 NAS and Hub-local folders

| Aspect | Design |
|---|---|
| Sources | Folders on the NAS file system that the Hub service reads directly, for example a shared folder that other tools write into. A NAS holds media as files and has no media-library API (matrix 3.1). |
| Initial scan and incremental detection | Same as Linux: directory walk, change notification as a hint, periodic listing comparison. |
| Watch-folder behavior | See section 2.6. |
| Authority | A NAS discovering files has no authority of its own. Candidates go through the same ingest Commit_Gate as any other source, under Policy. |

### 2.6 Watch-folder behavior (all platforms)

| Rule | Definition |
|---|---|
| Hint, not authority | A notification marks a folder dirty. The scan of the dirty folder decides what is new. A periodic incremental scan (default: every 15 minutes while the host runs, Assumption MA-02, confidence medium) catches missed events. |
| Settle interval | Rule 1 of section 2.1. Temporary and partial files (names ending in `.tmp`, `.part`, `.crdownload`, or files held open for writing) are skipped until they settle. The suffix list is configurable. |
| Moves and renames | A moved or renamed file is detected by matching a missing source path with a new path of the same size and modification time. The match is only a hint. Identity is established by content hash at ingest. A rename never creates a second Media_Asset (NM-4 of domain-lifecycle). |
| Ignore rules | Configured exclude patterns (cache folders, the Ecosystem's own derived-content folder, hidden system files). The derived-content folder is always excluded, so the Ecosystem never re-ingests its own thumbnails. |
| Source loss | A watch folder that becomes unreachable is marked `unavailable`. Its contents are not treated as deleted (section 2.1, rule 3). |
| Delete after import | Off by default. If a user enables "remove from source after import", the removal happens only after the Device holds a valid Protection_Receipt for the revision (INV-029). |

### 2.7 Removable media

| Rule | Definition |
|---|---|
| Identity | A volume has a Media_Source identity based on its volume identifier (volume UUID or serial), never its drive letter or mount path. |
| Arrival | The adapter runs an incremental scan against the volume's last checkpoint. A first-seen volume is offered as an import event. The user chooses whether to import. |
| Removal | Removal marks the Media_Source `offline`. Assets whose only Replica is on that volume are reported as having fewer verified Replicas than their tier requires (R10.10). Nothing is deleted. |
| Read-only handling | A volume that is mounted read-only is read normally. Ingest never writes to the volume. |
| Import from cameras and cards | A card is an import event. The Original and its Provenance_Status evidence are recorded at ingest (section 3.2). A card read directly from a capture device is a positive signal for camera-original, but it is not sufficient on its own (section 3.2). |

## 3. Media management model (R13.2)

### 3.1 Scope and owner

Each management function has one owning context. The Media context (module `catalog-core`) owns the Catalog and the user-visible state. Other contexts take part only through the X1 to X14 contracts and the Governance_Kernel.

| Function | Owner | What the function is |
|---|---|---|
| Import | Sync (transfer), Media (ingest Commit_Gate) | Candidate to Media_Asset. See 3.2. |
| Deduplication | Media | Exact and near-duplicate handling. See section 8. |
| Metadata extraction | Media | Reads embedded metadata from Originals into Catalog records. See 3.3. |
| Albums | Media | Named user collections of Media_Assets. See 3.4. |
| Tags | Media | User or accepted-AI labels on Media_Assets. See 3.4. |
| Favorites | Media | A per-user flag on a Media_Asset. See 3.4. |
| Timeline | Media (Read_Model) | Assets ordered by capture time. See 3.5. |
| Search | Media (Read_Model) | Query over metadata, tags and accepted AI annotations. See 3.5. |
| Playback and preview | Media (derived content) | Display of Originals and derived renditions. See 3.6. |
| Map view | Media (Read_Model) | Assets with location shown on a map. See 3.5. |
| Archive | Media | A visibility state. See section 9. |
| Deletion | Media with Backup and Storage | Trash, Tombstone and purge. See 3.7. |

### 3.2 Import

Import has five steps. A failure at any step leaves the source untouched and the Catalog unchanged.

1. **Discover.** The adapter (section 2) produces candidates.
2. **Offer.** Sync submits an ingest offer (X1) for a candidate that passed the stability check. The offer carries a stable operation identifier and the content hash.
3. **Transfer and verify.** Sync moves the bytes to the Hub. The transfer is complete and its checksum matches before anything is offered for commit (INV-008).
4. **Ingest command.** The ingest Commit_Gate (X2) passes only if a Protection_Tier is assigned (INV-016), the Original is recorded byte for byte as received, a Media_Source is recorded and a Provenance_Status is recorded.
5. **Pair.** The pairing rules of domain-lifecycle section 3 run on the verified files of the import. Their outcome is one of the four pairing outcomes. The default is "uncertain pairing awaiting review".

**Provenance_Status assignment at ingest.** The status follows domain-lifecycle section 1.2. For media, the signals considered are:

| Status | Signals that can support it |
|---|---|
| `camera-original` | The file was read from a capture-device source without an intermediate app, and the container and metadata have the structure the capture format uses, with no editing-software tag. At least one positive signal is recorded. Per-format signal lists are Assumption MA-03 (confidence low). |
| `edited-or-exported-source` | An editing or export software tag, a re-encoded container, a recorded export or share path, or a file that the platform reports as an edited rendition. |
| `unknown` | Anything else, and any case where signals conflict. |

A file received through a messaging app, a download folder or a share sheet is never `camera-original` without positive evidence. Pairing outcomes and provenance are independent of each other.

### 3.3 Metadata extraction

| Rule | Definition |
|---|---|
| Source | Embedded metadata (EXIF, XMP, IPTC, container tags) and sidecar metadata, read from the Original or a copy of it. |
| Read-only | Extraction opens the file for reading. The tool never writes back (R13.4, INV-001). |
| Storage | Extracted values are Catalog records linked to the Media_Revision with the extractor name and version. A newer extractor can re-run and replace extracted values. It never changes the Original. |
| User edits | A user edit of a field (date, location, caption) is a Catalog record on the revision or asset with the user as author. It is not written into the file. User-confirmed values are never overwritten by extraction or AI (INV-003). |
| Capture time | Priority order: embedded capture timestamp, then container creation time, then file modification time. The chosen source is recorded with the value. A value from file modification time is marked `low confidence`. |
| Time zone | Stored as an offset when the file gives one. If the file gives none, the time is stored as local without offset and is marked `zone unknown`. |
| Malformed metadata | A parse error records the error and leaves the asset usable. The asset has no extracted value for that field. |
| Privacy | Location and device-identity fields are Catalog data under the asset's Privacy_Class (section 9.3). |

### 3.4 Albums, tags and favorites

| Item | Rule |
|---|---|
| Album | A named set of Media_Asset references. An album holds references and no media bytes. Removing an asset from an album does not delete the asset. Deleting an album does not delete its assets. |
| Smart album | A saved query, evaluated over the Read_Model. It has no membership of its own. |
| Tag | A label with a source: `user` or `ai-accepted`. A tag from an AI proposal is created only through the Governance_Kernel (R14.4). A user-confirmed tag is never removed by AI (INV-003). |
| Favorite | A per-user boolean on the asset. Favorite and tag changes are Catalog writes and replicate by Device_Synchronization as metadata. |
| Hidden and Vault assets in albums | An album that contains a Hidden asset shows it only where Hidden is visible (section 9.3). A Vault asset in an album is governed by the Vault rules of Requirement 15. |
| Conflicts | Concurrent changes to album membership by two Devices merge as the union of additions. A removal that races with an addition keeps the addition. Assumption MA-04, confidence medium, to be confirmed by the synchronization document. |

### 3.5 Timeline, search and map view

These are Read_Models (R9.14). They are rebuilt from the Catalog and are never authoritative.

| Read_Model | Source of truth | Rebuild | Staleness limit | Visibility rule |
|---|---|---|---|---|
| Timeline | Catalog capture times and visibility states | Re-run the ordering query over the Catalog. | Configurable. Default 1 minute after a Catalog commit, Assumption MA-05 (confidence medium). | Excludes Archive, Hidden and Vault by default (section 9). |
| Search index | Catalog metadata, tags, accepted AI annotations | Re-index from the Catalog. | Same as the timeline (MA-05). | Hidden and Vault stay out of ordinary indexes (INV-005). |
| Map view | Catalog location fields | Re-run the location query. | Same as the timeline (MA-05). | Same exclusions as the timeline. Assets without location are absent from the map and are not shown at a guessed place. |

The authoritative Read_Model register is in [domain-model.md](../02-architecture/domain-model.md#5-read_model-register-requirement-914-287). This table adds media-specific visibility rules and does not replace that register. The register also lists the Device-side projection and search-index slice. The timeline limit in both documents is the one minute of MA-05. A Read_Model cannot enforce an Invariant alone. Visibility filters are applied again at the Catalog query layer.

### 3.6 Playback and preview

| Rule | Definition |
|---|---|
| Source | Playback and preview use the Original, or a derived rendition generated from it (thumbnail, preview image, proxy video). |
| Preference | Use the derived rendition for lists and grids. Use the Original (or a verified Replica of it) for full view and export. |
| Derived content | Generated by reading the Original. It is stored as a derived Stored_Object or a cache. It is labeled as derived, and it is not an Original and not a Media_Revision unless the user saves an edit. |
| Rebuildability | A lost or stale derived rendition is regenerated from the Original. Its loss costs time and loses no data. |
| Remote playback | If the Original is not on the Device, the Device streams from a Hub Replica that is verified. Without any reachable verified Replica, the Device shows the thumbnail and reports the asset as unavailable. |
| Playback of unsupported formats | See section 10. |
| No write on view | Viewing never changes the Original, its metadata or its modification time. |

### 3.7 Deletion (media view)

The full lifecycle is specified in the deletion document of `docs/05-synchronization` (task 7.4, Requirement 27). This document states the media-facing rules only.

| Rule | Definition |
|---|---|
| Delete request | A user delete moves the asset from Active to Trashed through a Tombstone. It is not a purge. See domain-lifecycle 5.1. |
| Pair or component deletion | Deleting an asset deletes its Media_Components with it. Deleting one asset of a "two assets, recorded relationship" pair does not delete the related asset. |
| Trash | Trashed assets are hidden from the timeline and search and appear in the Trash view until the retention period ends or the user purges. |
| Independent backup | Deletion never reaches an independent Backup_Repository (INV-015, INV-007). |
| Shared bytes | A Stored_Object referenced by several Media_Components or assets is removed only when its last reference is purged. |

## 4. Format handling: HEIC and other image formats (R13.3)

| Topic | Rule |
|---|---|
| Storage | A HEIC (or HEIF, AVIF) file is stored unchanged as one Stored_Object. It is never converted in place. |
| Metadata | Embedded metadata is read as in 3.3. A HEIC file's capture metadata can support the pairing rules and Provenance_Status. |
| Derived content | Thumbnails and previews are generated into a widely viewable format (JPEG or WebP). The conversion is a derived rendition. |
| Decode support | Decoding HEIC depends on the platform codec and on licensing. The set of platforms where the Ecosystem's chosen decoder can read HEIC is not verified in this phase. See Assumption MA-06 and section 10. |
| Auxiliary images | A HEIC file can contain more than one image (for example a depth map, a thumbnail or a gain map). They stay inside the one Stored_Object. They are not separate assets. |
| Export | A request to export for sharing can produce a converted copy. The converted copy is an export, with the Original untouched. |
| Failure | If decode fails, section 10 applies. |

Other still formats (JPEG, PNG, WebP, GIF, TIFF) follow the same rules. A format not in the supported list is handled by section 10.

## 5. Format handling: RAW (R13.3)

| Topic | Rule |
|---|---|
| Storage | A RAW file is stored unchanged as one Stored_Object. |
| Formats | RAW formats are vendor specific and numerous. The supported list is a configuration, with the decoder library as the owner of the list. A RAW file whose format is not in the list is handled by section 10. Its Original is preserved. |
| Metadata | Embedded metadata is read when the container can be parsed, even if the pixel data cannot be decoded. A file with readable metadata and undecodable pixels is `partially supported`: it is searchable and sortable and has no thumbnail from pixels. |
| Embedded preview | Many RAW files hold an embedded JPEG preview. If present, it can serve as a thumbnail source. It is a derived view read from the Original. It does not change the Original. Presence is format dependent (Assumption MA-07, confidence medium). |
| Rendering | Previews rendered from RAW pixels are derived content and are marked with the decoder name and version. A change of decoder version marks renditions stale and regenerates them. |
| RAW plus JPEG | The pairing rule of domain-lifecycle 3.1 applies. A reliable relationship gives two Media_Assets with a recorded relationship of type `same-capture-event`. An unreliable relationship gives an uncertain pairing awaiting review. A shared filename stem is not evidence. |
| Edits | An edit made in the Ecosystem to a RAW asset is a new Media_Revision of that asset. The RAW Original is unchanged. A JPEG exported from the edit is written elsewhere and is not a Media_Revision. If such a file is ingested later, or a camera JPEG arrives, it is a new ingest and a separate asset, related only by a pairing outcome ([domain-lifecycle.md](../02-architecture/domain-lifecycle.md) sections 1.3 and 3.1). |
| Sidecars | RAW sidecar files follow section 7. |

## 6. Format handling: Live Photos, Motion Photos and video containers (R13.3)

### 6.1 Live Photos

| Topic | Rule |
|---|---|
| Source | On iOS and macOS, a Live Photo is exposed by PhotoKit as one asset with a still resource and a paired video resource (RS-626). Outside PhotoKit (files copied to a folder), the still and the video appear as two files. |
| Pairing evidence | The platform pairing identifier written in both files, with equal values (domain-lifecycle 3.2). The exact tag names are not recorded here (Assumption MA-08, confidence low). |
| Outcome | Reliable identifier: one Media_Asset, one revision, Media_Components `still` and `motion` (pairing outcome 1). Identifier missing or unequal: uncertain pairing awaiting review (outcome 4). |
| Via PhotoKit | The Device reads the two resources of the asset through `PHAssetResourceManager`. The pairing is the platform's own link, so the identifier check still runs on the exported files to confirm it. |
| Storage | Each component is stored unchanged as a Stored_Object. |
| Edited Live Photo | An edit that keeps the motion part creates a new revision. An edit that drops it creates a still-only revision. The Original keeps both components. |
| Playback | The motion component plays from the Original's video resource. Without the motion component, the still is shown. |

### 6.2 Motion Photos

| Topic | Rule |
|---|---|
| Forms | Embedded form (one container with a still and an embedded motion segment) or separate-file form. Which form a capture device writes depends on the platform. |
| Embedded form | The container is stored unchanged as one Stored_Object. The motion component is a logical view. The offsets or lengths declared by the container must be consistent with the file size, otherwise the outcome is an uncertain pairing awaiting review and the file is treated as an ordinary still. |
| Extraction | Reading the embedded motion segment for playback is a read of the Original. A copy of the segment is a derived rendition. The container is never split or rewritten in place. |
| Separate-file form | Paired by the platform's own link, as in 6.1. |
| Edited or re-exported file | Many tools drop the motion segment while keeping the metadata that declares it. The consistency check above catches a declared segment that does not exist. The result is a still-only asset. |
| Cross-platform | A Live Photo and a Motion Photo are different platform formats. The Ecosystem does not convert one to the other. |

### 6.3 Video containers

| Topic | Rule |
|---|---|
| Storage | A video file is stored unchanged as one Stored_Object, whatever its container (MP4, MOV, MKV, AVI, WebM and others). |
| Probing | The container and codec are read with a probe that opens the file read-only. The container, codec, duration, frame size and creation time are recorded as extracted metadata. |
| Playability | A video is playable on a platform only if that platform has a decoder for its codec. Container support and codec support are separate: a container may open while its codec fails. Per-platform codec support is unverified in this phase (Assumption MA-06). |
| Derived content | A poster frame and a proxy rendition (a lower-resolution, widely playable encode) may be generated. They are derived content. The proxy never replaces the Original. |
| Large files | Hashing, probing and proxy generation process the file as a stream and have resource limits that Policy sets (power, thermal and network state apply, matrix 3.2, 3.7). |
| Variable metadata | Rotation, time scale and creation time can be missing or wrong. A missing value is recorded as absent. It is not guessed from the file name. |
| Video pairing | A video can be a Live Photo or Motion Photo component (6.1, 6.2). Outside that, a video is a stand-alone Media_Asset. |

## 7. Format handling: sidecar files (R13.3)

| Topic | Rule |
|---|---|
| Definition | A sidecar is a separate file that carries metadata or edit instructions for a media file, for example an XMP file, an edit-instruction file or a vendor metadata file. |
| Pairing | The rule of domain-lifecycle 3.4. The sidecar format must define its target by name or reference, and the target must exist in the same import. A shared stem links the files only if the sidecar format specifies the stem as the link and exactly one candidate has that stem. |
| Outcome | Reliable: the sidecar is a Media_Component (`sidecar`) of the media file's revision. Missing or ambiguous target: the sidecar is stored as an unattached file and is not deleted. |
| Storage | Sidecar bytes are stored unchanged. The Ecosystem does not write into a sidecar that it ingested. |
| Use | Sidecar metadata is read as input to extraction (3.3). User edits in the Ecosystem go to the Catalog, not into the sidecar. A later sidecar change on the source is a new revision of the sidecar component. |
| Conflicts | If sidecar metadata and embedded metadata disagree, both values are recorded with their sources. The Catalog shows the user-confirmed value if one exists, otherwise the embedded value, and flags the conflict. Assumption MA-09, confidence medium. |
| Export | An export can write a sidecar to a destination on request. It is an export, outside the library. |

## 8. Deduplication (R13.5)

### 8.1 Exact-match duplicates

| Topic | Rule |
|---|---|
| Definition | Two files have the same content hash. |
| Storage effect | Equal bytes are stored once as one Stored_Object. Each additional occurrence adds a Media_Source to it. |
| Asset effect | Equal hashes alone never merge two Media_Assets (INV-012, NM-3). Several Media_Components and assets may reference one Stored_Object. |
| Duplicate ingest | The same bytes from the same Device again (a retry) are discarded by operation identifier (INV-006). The same bytes from two Devices add a Media_Source to the existing Stored_Object (NM-4). Whether the two ingests are one asset follows the rule below. |
| Same-asset decision | Same bytes and the same capture metadata from different Media_Sources are reported as `exact duplicate candidate`. The Catalog keeps the two assets, and the user may confirm "treat as one asset". There is no deterministic rule that merges assets from equal bytes alone. |
| Exact duplicate in storage | Two Media_Assets that reference one Stored_Object are legitimate, and neither asset is removed because of it. |

### 8.2 Near-duplicates

| Topic | Rule |
|---|---|
| Definition | Files that look alike but have different bytes: re-encodes, resizes, edits, burst shots, screenshots of photos. |
| Signals | Perceptual hash, embedding distance, capture time and dimensions. These are signals with a confidence value. AI-derived signals carry AI_Provenance. |
| Result | A near-duplicate group is a proposal. It is never a merge (NM-1, NM-2). It is shown to the user as a "similar items" suggestion. |
| Thresholds | Thresholds are configurable and recorded with each proposal. Default values are decided in the AI and validation documents, not here. |
| Burst and sequence | Items in a burst are related by capture metadata. They stay separate assets. A burst grouping is a display grouping and records no merge. |
| Re-run | A model or threshold change creates new proposals. A rejected proposal is not raised again without new evidence (domain-lifecycle 2.1). |

### 8.3 Operations and confirmation

| Operation | Needs user confirmation | Reason |
|---|---|---|
| Store equal bytes once (one Stored_Object, extra Media_Source) | No | Storage optimization that loses no asset, source or revision (NM-6). |
| Discard a retried ingest with the same operation identifier | No | Idempotence (INV-006). |
| Merge two Media_Assets into one by a deterministic pairing rule of domain-lifecycle section 3 | No. The rule and its evidence are recorded. | R9.7 rule. The result is outcome 1. |
| Merge two Media_Assets after an exact duplicate candidate (equal bytes) | Yes | Equal bytes are not a merge rule (INV-012). |
| Merge, link or group near-duplicates | Yes for any merge. A display grouping needs no confirmation. | Similarity is not identity (NM-1, NM-2). |
| Delete any duplicate (an asset, a file or a Replica) | Yes, through the normal delete request | No duplicate is deleted by the system. A delete follows the deletion lifecycle and the Tombstone rules. |
| Remove a Stored_Object because no asset references it any more | No for the reference count step. The actual removal follows the purge rules, which need the explicit user purge for a last verified Replica. | R10.9, R27.6. |
| Keep "best" and discard others (bulk resolve) | Yes, per group, with a preview of what is kept | Irreversibility and user intent. |
| Undo of a confirmed merge | The user may split. A split is a governed command (domain-lifecycle 2) | Reversibility. |

A merge preserves every revision, Media_Source and Replica of both assets (NM-6).

## 9. Hidden and Archive visibility (R13.6)

### 9.1 Definitions

| Area | What it is | What it is not |
|---|---|---|
| Archive | A visibility state of the Media context. An archived asset is kept in the library, removed from the default timeline and still reachable by search of the Archive and by albums. | Not a Privacy_Class. Not a Protection_Tier. Not a backup. Not a deletion. |
| Hidden | A Privacy_Class value. A Hidden asset is kept out of ordinary views and ordinary indexes, and is shown only in a Hidden area that the user opens deliberately. | Not Vault. It has no separate encryption by this definition. It is not a deletion. |
| Vault | A Privacy_Class value with its own encryption and access rules. | Not Hidden and not Archive. Specified by Requirement 15. |
| Trash | The Trashed lifecycle state. | Not Archive. |

Archive, Hidden and Vault are independent. An asset can be archived and Hidden at the same time. The Privacy_Class is independent of the Protection_Tier (R10.4).

### 9.2 Visibility matrix

"Shown" means shown to an authorized user of the Device that holds the Catalog access. Defaults can be changed by user preference where the last column says so.

| Surface | Normal | Archive | Hidden | Vault | Trash |
|---|---|---|---|---|---|
| Default timeline | Shown | Not shown | Not shown | Not shown | Not shown |
| Albums (membership list) | Shown | Shown | Shown only in the Hidden area | Per Requirement 15 | Not shown |
| Search (ordinary index) | Shown | Not shown by default. Shown when the user searches the Archive. | Not in the ordinary index (INV-005) | Not in the ordinary index (INV-005) | Not shown |
| Map view | Shown | Not shown by default | Not shown | Not shown | Not shown |
| Memories, suggestions and "similar items" | Eligible | Not eligible | Not eligible | Not eligible | Not eligible |
| Favorites view | Shown | Shown (with an Archive mark) | Shown only in the Hidden area | Per Requirement 15 | Not shown |
| Direct link or share | Allowed under Policy | Allowed | Allowed only after the user opens the Hidden area | Per Requirement 15 | Not allowed |
| Thumbnails and notifications | Normal | Normal | Not shown in notifications, previews or "recent items" lists outside the Hidden area | Per Requirement 15 | Not shown |

### 9.3 Rules

1. **Hidden is out of ordinary indexes.** Hidden assets are excluded from the ordinary search index and the other ordinary Read_Models (INV-005). Where a Read_Model must hold them, it holds them in a separate area that has the Hidden access check.
2. **Filters are applied at the source of truth.** A Read_Model filter is not the only control. The Catalog query layer applies the same visibility filter, so a stale or rebuilt Read_Model cannot expose a Hidden asset.
3. **Hidden does not change protection.** A Hidden asset has the Protection_Tier it was assigned. It is replicated and backed up under that tier. A Hidden asset is not excluded from protection.
4. **Archive does not change protection.** An archived asset keeps its Protection_Tier. Archiving never reduces replica count, never starts a deletion and never changes the Original.
5. **Archive and Hidden never delete.** Changing visibility is a Catalog metadata change on the asset. It does not touch Stored_Objects, Replicas or revisions.
6. **Visibility changes are governed.** A change of Privacy_Class is a Governance_Kernel command (boundary contract "Privacy_Class change", R3.7). An Archive change is a Media context command by the user. Both are recorded in the audit log.
7. **AI and suggestions.** AI features and suggestions do not read Hidden or Archive assets unless Policy and the user allow it. Vault assets never enter an unprotected AI pipeline (INV-011).
8. **Derived content of Hidden assets** (thumbnails, previews) follows the asset's class. It is stored in the Hidden area and is not placed in shared caches that ordinary views read.
9. **Moves between areas.** A move from Hidden to Normal, or from Archive to the timeline, requires only the user's request. A move into Vault follows Requirement 15, including key availability.
10. **Security behavior.** Authentication, encryption, key handling and access control for Hidden and Vault are defined by Requirement 15 and the security documents in `docs/08-security`. This document defines visibility only.

## 10. Unsupported formats and unmodified Originals (R13.4, R13.7)

### 10.1 Original preservation

| Operation | Rule |
|---|---|
| Indexing | Reads the file. Writes only to the Catalog and Read_Models. |
| Thumbnail and preview generation | Reads the Original. Writes a derived Stored_Object or a cache entry. |
| Metadata extraction | Reads the file. Writes Catalog records. |
| Playback and export | Read the Original. An export writes a new file elsewhere. |
| Edit (made in the Ecosystem) | Creates a new Media_Revision of the same asset. The Original stays. |
| Repair or restore | Replaces a corrupted Replica from a verified source (R10.8). The restored bytes equal the Original's content hash. |

Controls (these tie to INV-001 and its Fitness_Function in the governance documents):

1. Extraction and generation tools open files in read-only mode. The module that runs them has no write path to Original storage.
2. Derived output goes to a different location and a different Stored_Object kind than Originals.
3. The ingest Commit_Gate records the Original's content hash. Every later verification compares against it. A mismatch makes the Replica SUSPECT and then CORRUPTED (domain-lifecycle 5.2). A tool that changed an Original would therefore be detected.
4. The file modification time and the embedded metadata of an Original are not changed by any Ecosystem operation, including viewing.
5. A user-confirmed metadata change is a Catalog record. The Ecosystem does not write metadata into the Original.

### 10.2 Unsupported-format handling

A format is unsupported when no configured decoder or parser can produce a derived rendition (thumbnail, preview or metadata) for it. The cause may be an unknown format, a known format with an unavailable codec on this platform, or a corrupt file.

| Step | Rule |
|---|---|
| 1. Ingest | The file is ingested as any other. The Original is preserved byte for byte. The Provenance_Status, Media_Source, Protection_Tier and checksums are recorded as usual. The file is protected and replicated under its tier. |
| 2. Derived-content generation | If every decoder fails, the Media_Asset is marked `unsupported for derived-content generation`. The mark records the format identifier (or `unrecognized`), the failing stage (container, codec or pixels), the decoder name and version, and the time. |
| 3. Presentation | The asset appears with a generic placeholder and its file name, size and any metadata that could be read. It is searchable by those fields. It can be exported, downloaded and verified. |
| 4. Reprocessing | When a decoder is added or updated, the asset is queued for derived-content generation again. A success removes the mark. The Original is unchanged by this. |
| 5. Corrupt versus unsupported | A file that fails to decode but whose Replicas verify against the ingest hash is stored intact and marked unsupported, because the stored bytes equal what was received. A mismatch between a Replica and the recorded hash is corruption and follows the repair rules. |
| 6. Partial support | A file with readable metadata but no decodable pixels (section 5) is marked `partially supported`: metadata features work and thumbnail generation is marked unsupported. |
| 7. Per-platform support | Support is per platform and per decoder. The mark is per derived rendition and decoder, so an asset may be unsupported on one Device and viewable on another that has a suitable decoder. The Catalog stores one authoritative mark per decoder name. |
| 8. Never dropped | An unsupported file is never rejected at ingest, never deleted, never converted in place and never excluded from backup. |
| 9. Unknown file types in a folder | Files with no media extension or media signature are not offered for ingest as media. They are recorded as skipped candidates (section 2.1, rule 4), and the user can include them as generic files if Policy allows. They are not deleted. |

### 10.3 Format support register

| Format family | Original preserved | Metadata read | Thumbnail | Pairing rule | Support is verified |
|---|---|---|---|---|---|
| JPEG, PNG, GIF, WebP, TIFF | Yes | Yes | Yes | Sidecar, RAW plus JPEG | Not verified per platform (MA-06) |
| HEIC, HEIF, AVIF | Yes | Yes | Platform codec dependent | Live Photo (HEIC still) | Not verified per platform (MA-06) |
| RAW (vendor formats) | Yes | If the container parses | From embedded preview or decoder | RAW plus JPEG, sidecar | Not verified (MA-07) |
| Video containers | Yes | Yes | Poster frame if the codec decodes | Live Photo, Motion Photo | Not verified per platform (MA-06) |
| Unknown or corrupt | Yes | Possibly not | No, marked unsupported | None | Not applicable |

The register is a design statement. The set of formats actually supported is a configuration that the implementation phase fills and tests against a corpus.

## 11. Assumptions

| ID | Assumption | Confidence | Resolves with |
|---|---|---|---|
| MA-01 | A candidate file is stable after 10 seconds of unchanged size and modification time. | medium | Benchmark plan |
| MA-02 | A periodic incremental scan every 15 minutes bounds the delay of missed change notifications. | medium | Capacity_Model and benchmark plan |
| MA-03 | Per-format signals that establish camera-original exist and can be recorded at ingest. The lists are not defined in this phase. | low | Research on capture formats |
| MA-04 | Album membership merges as a union of additions across Devices. | medium | Synchronization document (task 7.2) |
| MA-05 | A one-minute staleness limit for the timeline, search and map Read_Models is acceptable. | medium | Performance targets |
| MA-06 | A decoder for common image and video formats is available on every platform that needs to render them. Per-platform and per-codec support is not verified. | low | Technology evaluation and implementation corpus test |
| MA-07 | Many RAW files carry an embedded JPEG preview. | medium | Research on RAW formats |
| MA-08 | Live Photo and Motion Photo pairs carry an identifier in both files that the Ecosystem can read. The tag names are not recorded here. | low | Research on platform formats |
| MA-09 | When sidecar and embedded metadata disagree, showing the user-confirmed value, then the embedded value, with a conflict flag, is acceptable. | medium | Reviewer decision |

Each identifier is to be copied into the [assumptions log](../10-validation/assumptions-log.md) by the final assumptions task (13.8). Dependent unverified platform items already indexed: UC-601, UC-609, UC-610.

## 12. Requirement coverage

| Criterion | Where covered |
|---|---|
| 13.1 Discovery per platform, initial scan, incremental detection, removable media, watch folders | Sections 2.1 to 2.7 |
| 13.2 Management model: import, deduplication, metadata extraction, albums, tags, favorites, timeline, search, playback, preview, map view, archive, deletion | Section 3, section 8 (deduplication), section 9 (archive) |
| 13.3 HEIC, RAW, Live Photos, Motion Photos, video containers, sidecars, pairing outcomes | Sections 4 to 7 and domain-lifecycle sections 2 and 3 |
| 13.4 Originals unmodified during indexing, thumbnails and extraction | Principle P1, 3.3, 3.6 and 10.1 |
| 13.5 Deduplication, exact and near-duplicate, confirmation | Section 8 |
| 13.6 Hidden and Archive visibility, reference to Requirement 15 | Section 9 |
| 13.7 Unsupported format preserves the Original and marks the asset | Section 10.2 |

## 13. Open points

- The deletion document (task 7.4) owns the full trash, Tombstone and purge procedure. Section 3.7 states only the media-facing rules.
- The per-format signal lists for camera-original (MA-03) and the vendor pairing tags (MA-08) need research before the pairing scenarios can be turned into tests.
- The Scenario_Catalog (task 13.7) defines the scenario for each pairing rule of domain-lifecycle section 3. This document names no scenario identifiers.
