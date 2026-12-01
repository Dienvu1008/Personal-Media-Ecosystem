# Research: LibrePhotos

| Field | Value |
|---|---|
| Title | Research: LibrePhotos |
| Status | Draft |
| Version | 0.1.0 |
| Last updated | 2026-11-30 |
| Linked requirements | [R4](../../.kiro/specs/personal-media-ecosystem/requirements.md) (4.1, 4.2, 4.7, 4.9, 4.10) |

Labels and source format follow [research-conventions.md](./research-conventions.md). Header and link rules follow [CONVENTIONS.md](../CONVENTIONS.md). This entry was written from the repository README and the documentation home page. The backup documentation page was unavailable (RS-113), so backup, storage layout and integrity claims are Unverified. No code was run or read, so no claim here is Observed.

## 1. Scope

LibrePhotos is a self-hosted, open-source photo manager with face recognition, object detection and semantic search. The documentation read describes release 1.7.0. [Documented: RS-111, RS-112]

## 2. Architecture

- The repository is a monorepo with a Django backend, a React web client, an Expo mobile app for Android and iOS, a documentation site and deployment files. [Documented: RS-111]
- Deployment options are a single container, Docker Compose, Kubernetes, Unraid and a Windows standalone build. [Documented: RS-111]
- The backend uses PostgreSQL. The task queue is LibrePhotos' own and lives in the database. [Documented: RS-111]
- Image and video handling uses LibRaw, FFmpeg, libvips and ExifTool. [Documented: RS-111, RS-112]
- Machine learning runs through ONNX Runtime, with InsightFace for faces and OpenCLIP for tags and semantic search. [Documented: RS-111]
- Minimum requirements are 4 GB RAM, 2 CPU cores and 10 GB storage plus the library. The README recommends 8 GB or more because the machine learning features are memory-intensive. [Documented: RS-111]
- Release 1.7.0 states a backend memory reduction of a quarter to more than half compared with 1.6.0. [Documented: RS-112; a provider claim of the maintainers, not a measured value]

## 3. Data model

- The catalog supports RAW+JPEG pairs kept as one photo, burst and bracket stacks, duplicate detection, face clusters, places, tags, generated captions and memories. [Documented: RS-111]
- Table-level schema, identifiers and the relation between files and rows were not read. [Unverified: UC-106]

## 4. Storage

- LibrePhotos scans existing folders and accepts uploads from the web and mobile apps. [Documented: RS-111]
- The built-in photo editor never changes the original file, and an edit can be reverted. [Documented: RS-112]
- The folder layout for originals, thumbnails and caches was not read. [Unverified: UC-106]

## 5. Replication

- LibrePhotos has no documented replication between servers. [Inferred: RS-111 lists scan, upload and sharing features and no replica or sync-between-servers feature]
- A Windows desktop viewer can back up to the server, which is a device-to-server copy. [Documented: RS-112]

## 6. Backup

- The backup and restore guidance was not available at access time. [Unverified: UC-105]

## 7. Integrity

- Checksum verification, scrubbing or consistency checks of stored files were not found in the pages read. [Unverified: UC-107]

## 8. Security

- The product supports multiple users, shared albums, public links and single sign-on through OpenID Connect. [Documented: RS-111]
- A photo's share link can expire, and every public link shows a QR code. [Documented: RS-112]
- Encryption at rest, transport security and the permission model were not read. [Unverified: UC-115]

## 9. Limitations

- Machine learning features need a lot of memory, and 8 GB or more is recommended. [Documented: RS-111]
- Scan Faces uses several workers, and the number of parallel workers is a site setting. [Documented: RS-112]
- Documented limits for very large libraries were not found. [Unverified: UC-106]

## 10. Lessons

### 10.1 Adopted

| ID | Lesson | Reason |
|---|---|---|
| LP-A1 | Keep the job queue in the primary database instead of a separate broker (RS-111). | Fewer moving parts for a single-owner Hub, and job state is covered by the same backup. |
| LP-A2 | Edits are non-destructive and revertible, and the original file is never changed (RS-112). | Matches the Original-unmodified rule and keeps user edits reversible. |
| LP-A3 | Public share links can expire (RS-112). | Limits exposure from forgotten links. |
| LP-A4 | Use ONNX Runtime as the one runtime for every model (RS-111). | Keeps one runtime to support across platforms. This stays tied to unverified claim UC-004 until measured. |
| LP-A5 | Keep RAW+JPEG pairs and bursts as one logical item (RS-111). | Users see one photo while both files stay protected. |

### 10.2 Rejected

| ID | Lesson | Reason for rejecting |
|---|---|---|
| LP-R1 | Core browsing and sharing sit in the same deployment as memory-heavy machine learning (RS-111). | AI must be optional so a small Hub can protect and browse media without it. |
| LP-R2 | Relying on a product whose backup and restore path is not confirmed (RS-113). | The Ecosystem will not adopt design elements whose recovery behavior is unverified. Backup and recovery are specified by the Ecosystem itself. |
