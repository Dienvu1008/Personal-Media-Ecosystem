# Research: digiKam

| Field | Value |
|---|---|
| Title | Research: digiKam |
| Status | Draft |
| Version | 0.1.0 |
| Last updated | 2026-11-30 |
| Linked requirements | [R4](../../.kiro/specs/personal-media-ecosystem/requirements.md) (4.1, 4.2, 4.7, 4.9) |

Labels and source format follow [research-conventions.md](./research-conventions.md). Header and link rules follow [CONVENTIONS.md](../CONVENTIONS.md). This entry was written from the digiKam Manual 9.3.0. No digiKam code was run or read, so no claim here is Observed.

## 1. Scope

digiKam is a desktop photo management application. It works on photo folders ("collections") and keeps its catalog in databases. The manual read is version 9.3.0. [Documented: RS-114, RS-115, RS-116]

## 2. Architecture

- digiKam is an application that runs on the user's computer, not a server with clients. [Documented: RS-114]
- It supports three database back ends: SQLite (default), MariaDB (internal or remote server) and, since 9.3.0, PostgreSQL 13 or newer as an external server only. MySQL is not supported from 9.2.0. [Documented: RS-114]
- The catalog is split into four logical databases: Core (`digikam4.db`), Thumbs, Similarity and Faces. [Documented: RS-114]
- Several digiKam installations can share one MariaDB or PostgreSQL server. [Documented: RS-114]

## 3. Data model

- The Core database holds the main metadata. Thumbnails, similarity fingerprints and face data are stored in the three other databases. [Documented: RS-114]
- Tags, captions, ratings, pick and color labels, timestamps, templates, face tags with face areas and GPS position can be written to the media file as Exif, IPTC or XMP. [Documented: RS-115]
- Sidecar files are a configurable option for metadata. [Documented: RS-115]
- A collection is a root album folder with a UUID. Collections can be local, on removable media or on network shares. [Documented: RS-116]
- On network shares each client can register its own mount path for the same collection, so every host's database refers to the same shared collection. [Documented: RS-116]

## 4. Storage

- digiKam works on files in the collection folders. File write access is needed to change item contents and metadata. [Documented: RS-116]
- With SQLite the database files are placed in the collection folder by default. [Documented: RS-114]
- SQLite must not be on a network file system or on USB or FAT32 media. [Documented: RS-114]
- Cloud virtual placeholder folders (OneDrive, Google Drive, iCloud) are not supported inside a collection. [Documented: RS-116]
- Writing metadata into RAW and DNG files is disabled by default and needs ExifTool. [Documented: RS-115]

## 5. Replication

- digiKam has no feature that replicates media or the catalog between nodes. [Inferred: RS-114 and RS-116 describe sharing one database and one collection, and backup by external tools, and describe no copy-between-nodes feature]
- Computers running digiKam cannot access a common database and collection at the same time. [Documented: RS-114, RS-116]

## 6. Backup

- The manual recommends scheduled database backups, for example with crontab to a NAS or external drive. [Documented: RS-114]
- The Core database is the most important one. Thumbs, Similarity and Faces can be regenerated from scratch. [Documented: RS-114]
- After a database migration only the Core database is migrated. The Thumbs and Similarity databases are rebuilt, and the Faces database offers a rebuild of training data. [Documented: RS-114]
- Backing up the media files in the collections is not described as a digiKam function. [Inferred: RS-114 describes backup of databases only, and RS-116 describes collections as folders managed by the user]

## 7. Integrity

- digiKam offers database cleaning and a rescan of files modified outside the application. A rescan runs at start-up when a file's size or modification time changed. [Documented: RS-114, RS-115]
- Monitoring the album folders for external changes can be slow on macOS and on network file systems. [Documented: RS-116]
- Verification of file content with a checksum is not described in the pages read. [Unverified: UC-112]

## 8. Security

- Application-level user accounts and access control are not part of digiKam. [Inferred: RS-114 describes a single application on one machine with access governed by file and database server permissions, and names no user model]
- A remote MariaDB connection uses a database user and password. The connector tries a TLS connection by default, and the manual describes how to disable it. [Documented: RS-114]
- Encryption of stored media is not described. [Inferred: RS-114, RS-115 and RS-116 name no encryption feature]

## 9. Limitations

- Collections above 500,000 items on a hard disk with SQLite can slow the application. WAL mode on SSD or NVMe is reported to handle more than that. [Documented: RS-114; the figures are statements of the digiKam authors]
- All installations sharing a database must use the same digiKam version, to avoid schema conflicts. [Documented: RS-114]
- With a slow network the application can hang on albums above about 1,000 items when using a remote database. [Documented: RS-114]
- A changed MariaDB locale between machines can corrupt common values in tables. [Documented: RS-114]
- Writing metadata through ExifTool is slower than through the default Exiv2 library. [Documented: RS-115]

## 10. Lessons

### 10.1 Adopted

| ID | Lesson | Reason |
|---|---|---|
| DK-A1 | Separate the authoritative catalog from regenerable derived stores (thumbnails, similarity, faces) and rank backup priority by that split (RS-114). | Limits what must be backed up and verified, and makes derived stores rebuildable. |
| DK-A2 | Use standard metadata containers (XMP, Exif, IPTC) so metadata survives loss of the catalog (RS-115). | Keeps user metadata portable. The Ecosystem restricts this to sidecars. |
| DK-A3 | Detect external modification by size and modification time and rescan (RS-115). | Gives a cheap first check for drift between files and catalog. |
| DK-A4 | Register more than one mount path per shared collection (RS-116). | Shows that identity must not equal a path, which supports stable asset identifiers. |
| DK-A5 | State database placement limits plainly (no network file system for SQLite) (RS-114). | The Ecosystem's deployment documents must state storage placement limits for each local store. |

### 10.2 Rejected

| ID | Lesson | Reason for rejecting |
|---|---|---|
| DK-R1 | Write user metadata into the media file itself by default (RS-115). | Changes the Original, which the Ecosystem keeps unmodified. Metadata goes to sidecars and the catalog. |
| DK-R2 | One shared database and collection over a network share with a single active client (RS-114, RS-116). | A single-writer lock on a shared share is a weak concurrency model. The Ecosystem uses a Hub as sole writer with Devices syncing through it. |
| DK-R3 | Back up media files outside the product, with only the databases covered by guidance (RS-114). | The Ecosystem must track protection per Original. |
| DK-R4 | Schema version must match on every client (RS-114). | Clients and Hub need versioned protocols so older Devices keep working during upgrades. |
