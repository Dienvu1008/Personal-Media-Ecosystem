# Research: Immich

| Field | Value |
|---|---|
| Title | Research: Immich |
| Status | Draft |
| Version | 0.1.0 |
| Last updated | 2026-11-30 |
| Linked requirements | [R4](../../.kiro/specs/personal-media-ecosystem/requirements.md) (4.1, 4.2, 4.7, 4.9) |

Labels and source format follow [research-conventions.md](./research-conventions.md). Header and link rules follow [CONVENTIONS.md](../CONVENTIONS.md). Immich is open source, but this entry was written from its published documentation only. No Immich code was run or read, so no claim here is Observed.

## 1. Scope

Immich is a self-hosted photo and video backup and management server with mobile, web and CLI clients. The documentation read describes the current release line; the pages do not state one version except where noted. [Documented: RS-100, RS-105]

## 2. Architecture

- The design is client-server. Clients talk to the server over REST with OpenAPI-generated clients. [Documented: RS-100]
- Clients are a Flutter mobile app for Android and iOS, a SvelteKit web app and an npm CLI for bulk upload. [Documented: RS-100]
- The server side runs as separate containers: `immich-server` (API and background jobs), `immich-machine-learning`, `postgres` and `redis`. [Documented: RS-100]
- Background jobs include thumbnail generation, metadata extraction, video transcoding, smart search, facial recognition, storage template migration and sidecar writes. Jobs are queued in Redis through BullMQ. [Documented: RS-100]
- Machine learning runs in its own service and uses ONNX models. It can run on another machine or be disabled. [Documented: RS-100]
- The mobile app keeps an on-device SQLite database (Drift). [Documented: RS-100]
- Minimum requirements for the quick start are 6 GB RAM and 2 CPU cores. [Documented: RS-105]

## 3. Data model

- PostgreSQL holds users, access and authorization, albums, assets and sharing settings. [Documented: RS-100]
- The database stores file paths and user metadata. Immich does not scan the library folder, so the database is the index of the files. [Documented: RS-101]
- Each asset has a checksum stored in the database. The mobile app computes a content checksum per file to recognize assets already on the server. [Documented: RS-104, RS-106]
- Metadata can come from `.xmp` sidecar files. Only description, rating, date and time, location and tags are read or written. Other XMP fields stay in the sidecar and are not searchable. [Documented: RS-102]
- Sidecar writes are merged with existing fields and do not replace the file. [Documented: RS-102]

## 4. Storage

- Original uploads go to `UPLOAD_LOCATION/upload/<userID>` by default. The `library` folder is used only if the admin enables the storage template. [Documented: RS-101]
- Generated content has separate folders: `thumbs`, `encoded-video`, `profile` and `backups`. Re-encoded videos do not replace the original. [Documented: RS-101]
- The storage template sets the directory and file name pattern. Name collisions get a sequence number instead of overwriting. A migration job moves existing files when the template changes. [Documented: RS-103]
- The database location must not be a network share. [Documented: RS-105]
- Immich can also read an external library from a mounted folder and attach sidecars found next to the files. [Documented: RS-102]
- Immich does not support changing or deleting files in its folders outside the application. [Documented: RS-101, RS-104]

## 5. Replication

- Immich has no built-in replication of the database or of files between nodes. [Inferred: RS-100 lists one `postgres` service and one file system as persistence; RS-101 states that Immich does not handle file system backups and that the operator must arrange them; no source read mentions replica management]
- The mobile app uploads from the device to one server. This is a device-to-server copy, not replication between servers. [Documented: RS-106]

## 6. Backup

- The documentation recommends a 3-2-1 strategy and states that the operator must run a real backup tool for the files. [Documented: RS-101]
- Immich creates database dumps automatically. The defaults are daily at 02:00 with the last 14 kept. [Documented: RS-101]
- Dumps are stored in `UPLOAD_LOCATION/backups`, the same location as the uploaded files. [Documented: RS-101]
- A dump contains metadata only and must be used with a copy of the files. [Documented: RS-101]
- Only the original-content folders (`library`, `upload`, `profile`) are critical. If only those are backed up, thumbnail and transcoding jobs must be rerun after restore. [Documented: RS-101]
- The recommended order is database first, files second, so the worst case is files the database does not know about. Stopping the server during backup keeps both in sync. [Documented: RS-101]
- A restore creates a restore point first, runs migrations if needed, performs a health check and rolls back on failure. [Documented: RS-101]
- A dump placed on the same volume as the files is lost together with that volume. [Inferred: from the dump location and from "dumps are stored in `UPLOAD_LOCATION/backups`" in RS-101; a failure that destroys `UPLOAD_LOCATION` also destroys the dumps in it unless the operator copies them]

## 7. Integrity

- A nightly job (03:00 by default) reports three classes: untracked files, missing files and checksum mismatches. [Documented: RS-104]
- The checksum check has time and progress limits and can take a couple of days to cover a library. [Documented: RS-104]
- The documentation attributes checksum mismatches often to file system corruption or to unsupported edits. The supported fix for an edited file is to delete the asset and upload it again. [Documented: RS-104]
- At start-up Immich writes, reads and overwrites a `.immich` marker file in each storage folder. It refuses to start if this fails. This detects a missing volume mount or wrong permissions. [Documented: RS-104]
- The check detects mismatches but the sources read describe no automatic repair from a second copy. [Inferred: RS-104 lists manual actions only (investigate, delete and reupload) and RS-100 shows no second copy store]

## 8. Security

- The first registered user becomes the admin and adds other users. [Documented: RS-105]
- PostgreSQL is not publicly exposed, and its password is used for local authentication only. [Documented: RS-105]
- Mobile uploads default to Wi-Fi only. [Documented: RS-106]
- Authentication methods, token handling, encryption at rest and transport encryption were not read. [Unverified: UC-109]

## 9. Limitations

- Backups are the operator's job. Database and files can fall out of sync during a backup. [Documented: RS-101]
- Metadata edits on a read-only external library mount fail silently. [Documented: RS-102]
- iOS decides when background upload runs, and the app cannot control it. Some Android models stop the background worker through battery optimization. [Documented: RS-106]
- Assets from iCloud are pulled to a temporary cache on the phone before hashing and upload. [Documented: RS-106]
- Restoring a dump made by a different Immich version can require migrations. [Documented: RS-101]

## 10. Lessons

### 10.1 Adopted

| ID | Lesson | Reason |
|---|---|---|
| IMM-A1 | Device computes a content checksum before upload and the server skips known content (RS-106). | Saves bandwidth, makes retried uploads safe and gives a stable content identity across upload paths. |
| IMM-A2 | Scrub reports untracked, missing and mismatched objects as three classes, with time and progress limits on the checksum pass (RS-104). | Separates causes, and bounded passes keep a scrub from starving normal work on small Hubs. |
| IMM-A3 | Back up the catalog before the blobs and create a restore point before any restore, with automatic rollback (RS-101). | Makes the worst case "unknown extra files" instead of "catalog entries without data". |
| IMM-A4 | Check storage mount markers at start-up (RS-104). | Detects a missing volume before the system writes into the wrong place. |
| IMM-A5 | Keep Originals apart from regenerable derivatives and mark only Originals as critical (RS-101). | Cuts the data that must be protected to the data that cannot be regenerated. |

### 10.2 Rejected

| ID | Lesson | Reason for rejecting |
|---|---|---|
| IMM-R1 | Store database dumps on the same volume as the data without requiring an off-volume copy (RS-101). | A single failure domain loses both. The Ecosystem requires a backup in a separate Failure_Domain. |
| IMM-R2 | Leave file backup entirely to the operator (RS-101). | The Ecosystem must report verified protection per Original (Protection_Receipt), which needs the system to know where copies are. |
| IMM-R3 | A catalog that is the only index of the files and is not rebuildable from the stored objects (RS-101). | Loss of the catalog must not orphan Originals. Stored objects must be self-describing. |
| IMM-R4 | Silent failure of metadata edits on read-only mounts (RS-102). | Silent failure hides divergence. Every failed write must surface to the user and the log. |
| IMM-R5 | Treat background upload on iOS and Android as sufficient for protection (RS-106). | The OS controls scheduling, so protection state must come from a confirmed receipt, not from "backup is enabled". |
