# Research: PhotoPrism

| Field | Value |
|---|---|
| Title | Research: PhotoPrism |
| Status | Draft |
| Version | 0.1.0 |
| Last updated | 2026-11-30 |
| Linked requirements | [R4](../../.kiro/specs/personal-media-ecosystem/requirements.md) (4.1, 4.2, 4.7, 4.9) |

Labels and source format follow [research-conventions.md](./research-conventions.md). Header and link rules follow [CONVENTIONS.md](../CONVENTIONS.md). This entry was written from the published user documentation. No PhotoPrism code was run or read, so no claim here is Observed.

## 1. Scope

PhotoPrism is a self-hosted photo management server that indexes an existing folder of media files. The documentation read does not state one release; it names version 240523-923ee0cf7 for scheduled rescans. [Documented: RS-107, RS-108, RS-109]

## 2. Architecture

- The server uses an index database, an originals folder and a storage folder. The index database is SQLite or MariaDB. [Documented: RS-107]
- Media are added by indexing the originals folder. Files can be added through WebDAV from a remote computer or phone. [Documented: RS-108]
- Metadata extraction uses ExifTool. Video thumbnails and transcoding to MPEG-4 AVC use FFmpeg. RAW conversion uses Darktable or RawTherapee. [Documented: RS-109]
- A rescan can be scheduled in the configuration. A rescan also starts after a 5-minute safety delay when files are added or changed through WebDAV, unless disabled. [Documented: RS-108]

## 3. Data model

- The index database holds the searchable catalog. Manually entered labels, people, titles and captions are not changed by indexing, even a complete rescan. [Documented: RS-108]
- For each non-JPEG image or video, a JPEG or PNG sidecar is created for thumbnails, classification and face detection. [Documented: RS-109]
- Sidecars come in three types: JSON written by ExifTool, YAML written by PhotoPrism for edited fields, and XMP. [Documented: RS-109]
- YAML sidecars serve as a backup if the database is lost. Edits made in a YAML file are not synchronized back to the index. [Documented: RS-109]
- Files with the same base name and different extensions (for example RAW and JPEG) are shown as one stack. [Documented: RS-108]

## 4. Storage

- Originals stay in the originals folder. New sidecar files are written to the storage folder by default, so the originals folder can be mounted read-only. [Documented: RS-109]
- The storage folder holds SQLite, configuration, cache, backups, thumbnails and sidecars. [Documented: RS-107]
- Files and folders whose names contain any of the characters `|"?*%<>{}:~$` are not indexed, imported or synced. Names starting with `.`, `@`, `_.` or `__` are ignored. [Documented: RS-108]
- A configurable free-space check can pause indexing, importing and uploads. It is off by default because free space cannot be read reliably on some file systems. [Documented: RS-108]

## 5. Replication

- PhotoPrism has no built-in replication of originals or the database between servers. [Inferred: RS-107 tells the operator to copy the originals and storage folders with "any standard file backup utility", and no source read describes replica management]
- The YAML sidecar text mentions folders "synchronized with a remote instance". It describes what the sidecars support, not a PhotoPrism sync feature. [Documented: RS-109]

## 6. Backup

- A minimum backup is the originals folder plus a copy of the index database. Backing up the storage folder avoids recreating thumbnails and keeps the configuration. [Documented: RS-107]
- The default configuration writes a daily database dump and keeps up to 3. Older dumps are removed only when a new one is created. [Documented: RS-107]
- Data deleted by the user stays in older dumps until they are removed. [Documented: RS-107]
- Originals and storage are backed up with standard file tools. PhotoPrism provides the database dump command only. [Documented: RS-107]

## 7. Integrity

- A cleanup option removes unused thumbnails and orphaned index entries. It runs only when started, not on a schedule. [Documented: RS-108]
- Automatic indexing can leave large video or RAW files incompletely indexed on slow or unreliable connections. [Documented: RS-108]
- Checksum-based verification of stored originals against the index is not described in the sources read. [Unverified: UC-108]

## 8. Security

- Admins manage user accounts. Super admins can reset another user's password. Regular admins can change another user's password only if they know the current one. [Documented: RS-110]
- Deleting a user signs the account out on all devices, including app passwords, and disables it. The account record and the uploaded pictures are kept. [Documented: RS-110]
- Active sessions can be listed and deleted. A password or privilege change invalidates the user's other sessions. [Documented: RS-110]
- Per-account switches control WebDAV and MCP access. [Documented: RS-110]
- Transport encryption, encryption at rest and the permission model per library item were not read. [Unverified: UC-110]

## 9. Limitations

- Backup of files is the operator's job and the database dump is the only backup feature. [Documented: RS-107]
- Names with unsupported characters are skipped until renamed. [Documented: RS-108]
- Adding a `.ppignore` rule does not remove already indexed files, and already indexed files can stay in a stack. [Documented: RS-108]
- Running several index processes at once causes high load and can give unexpected results. [Documented: RS-108]

## 10. Lessons

### 10.1 Adopted

| ID | Lesson | Reason |
|---|---|---|
| PP-A1 | Support a read-only Originals location with all derived files written elsewhere (RS-109). | Makes the Original-unmodified rule enforceable by mount permissions, not only by code discipline. |
| PP-A2 | Write a human-readable per-item metadata export that can rebuild the catalog (RS-109). | A catalog loss then costs a rebuild, not user edits. |
| PP-A3 | Pause ingestion when free space falls below a threshold (RS-108). | A full volume interrupts operation and risks data loss. The Ecosystem enables the check by default. |
| PP-A4 | Manual user edits survive a full rescan (RS-108). | User intent must outrank machine-derived metadata. |
| PP-A5 | State that deleted data remains in older dumps until they expire (RS-107). | The Ecosystem must define how deletion reaches backups and document the window. |

### 10.2 Rejected

| ID | Lesson | Reason for rejecting |
|---|---|---|
| PP-R1 | Start indexing a fixed delay after a file changes (RS-108). | A timer can index a partly transferred file. Ingestion must start from a completed, checksum-verified transfer. |
| PP-R2 | Skip files whose names contain certain characters (RS-108). | Dropping a file because of its name risks an unprotected Original. Identity must come from content and an asset identifier, not the path. |
| PP-R3 | Free-space check off by default (RS-108). | The reason (unreliable probes on some file systems) is real, but a default that allows a full disk is unsafe. The Ecosystem needs a safe default with a documented override. |
| PP-R4 | Folder tree as the only organization of originals with the database as a derived index (RS-107, RS-108). | Path-based identity breaks on renames and name rules. The Ecosystem keeps stable asset identifiers. |
| PP-R5 | Retention by dump count only, with removal only at the next dump (RS-107). | Retention must be time-based and verified, and must not depend on a new dump succeeding. |
