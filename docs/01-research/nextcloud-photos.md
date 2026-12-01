# Research: Nextcloud Photos

| Field | Value |
|---|---|
| Title | Research: Nextcloud Photos |
| Status | Draft |
| Version | 0.1.0 |
| Last updated | 2026-11-30 |
| Linked requirements | [R4](../../.kiro/specs/personal-media-ecosystem/requirements.md) (4.1, 4.2, 4.7, 4.9) |

Labels and source format follow [research-conventions.md](./research-conventions.md). Header and link rules follow [CONVENTIONS.md](../CONVENTIONS.md). This entry was written from the Photos app README and the Nextcloud administration manual. No Nextcloud code was run or read, so no claim here is Observed. Photos is an app inside the Nextcloud server, so server-level facts (backup, encryption) apply to it.

## 1. Scope

Nextcloud Photos is the photo timeline, album and sharing app of Nextcloud. It is included from Nextcloud 18. The administration manual read is the "latest" edition, which the page header labels as Nextcloud 36. [Documented: RS-117, RS-119]

## 2. Architecture

- Photos is an app that runs inside a Nextcloud server and needs the Viewer app. [Documented: RS-117]
- Optional add-ons provide AI face and object recognition (Recognize), pre-generated thumbnails (preview generator) and faster previews (Imaginary). [Documented: RS-117]
- Android and iOS apps view photos and can upload them automatically. [Documented: RS-117]
- The installation consists of a config folder, an optional custom apps folder, a data folder, a theme folder and a database. [Documented: RS-119]

## 3. Data model

- The app offers a photo and video timeline, favorites, tags, albums and sharing. [Documented: RS-117]
- How Photos records albums, tags and file references in the Nextcloud database was not read. [Unverified: UC-111]

## 4. Storage

- Nextcloud keeps user files in its data folder, and the database holds the rest of the state. [Documented: RS-119]
- Where Photos stores Originals and generated previews inside that layout was not read. [Unverified: UC-111]
- External storage mounts can be encrypted with server-side encryption. With the "Check for changes: Never" option, Nextcloud ignores files not added through Nextcloud. [Documented: RS-118]

## 5. Replication

- Photos has no replication of its own. [Inferred: RS-117 lists no replication feature, and RS-119 describes protection of the installation only as copying folders and dumping the database]

## 6. Backup

- Five things must be kept: the config folder, custom apps folder (if any), data folder, theme folder and database. [Documented: RS-119]
- The documented procedure turns on maintenance mode, which locks sessions of logged-in users and blocks new logins. It then copies the folders and dumps the database. [Documented: RS-119]
- The manual gives dump commands for MariaDB, MySQL, SQLite and PostgreSQL, and names MariaDB as the recommended engine. [Documented: RS-119]
- Encryption keys are stored under `data/<user>/files_encryption` and `data/files_encryption`, and must be backed up before enabling encryption. [Documented: RS-118]

## 7. Integrity

- A scrub or checksum verification of stored media is not described in the pages read. [Unverified: UC-113]

## 8. Security

- Server-side encryption (SSE) is performed by the server and protects files on local and external storage. Keys are stored on the server. [Documented: RS-118]
- SSE has three key modes: master key (default), user keys, and user keys with a recovery key. [Documented: RS-118]
- Under SSE with a master key, admins can decrypt all files. Under user keys, a user who forgets the password and has no recovery key loses the files. [Documented: RS-118]
- SSE encrypts file contents only. File names and folder structure stay in plain text. [Documented: RS-118]
- SSE does not protect against a compromised server or a malicious administrator. End-to-end encryption (E2EE) is for that threat. [Documented: RS-118]
- Losing encryption keys or the instance secret results in permanent data loss. [Documented: RS-118]
- SSE cannot be reversed through the web interface, and troubleshooting needs the `occ` command line. [Documented: RS-118]
- User key mode does not work with all authentication methods, such as app passwords and single sign-on. [Documented: RS-118]
- E2EE is done by the desktop or mobile client before upload. [Documented: RS-118]

## 9. Limitations

- A backup needs maintenance mode, so users cannot log in while it runs. [Documented: RS-119]
- A file shared to a group is encrypted for each group member, which can slow sharing. Users added later may be unable to open existing group shares. [Documented: RS-118]
- Previews depend on optional add-ons for pre-generation and speed. [Documented: RS-117]
- The Photos README describes no limit on library size. [Unverified: UC-111]

## 10. Lessons

### 10.1 Adopted

| ID | Lesson | Reason |
|---|---|---|
| NC-A1 | Publish a comparison of encryption methods by who can decrypt and which threat each covers (RS-118). | The Ecosystem key-management documents need the same plain statement of trust per mode. |
| NC-A2 | Back up encryption keys separately from data and warn that key loss is permanent (RS-118). | Key loss makes data unreadable, so keys need their own backup and an explicit warning. |
| NC-A3 | Offer a recovery key as an explicit, opt-in choice (RS-118). | Makes the trade between recoverability and secrecy a user decision. |
| NC-A4 | Name exactly what must be backed up (config, data, themes, database) (RS-119). | The Ecosystem backup scope document must list the same categories for the Hub. |

### 10.2 Rejected

| ID | Lesson | Reason for rejecting |
|---|---|---|
| NC-R1 | Backup procedure that locks out every user through maintenance mode (RS-119). | The Ecosystem needs consistent backups without service downtime for a family library, using snapshots or a catalog-first ordering. |
| NC-R2 | Server-held master key as the default encryption model (RS-118). | The server operator can read everything, so it protects only against theft of storage. The Ecosystem defines its own key custody. |
| NC-R3 | Leave file names and folder structure unencrypted (RS-118). | Names and dates leak information about the library. |
| NC-R4 | Encryption that cannot be reversed from the user interface (RS-118). | Users must be able to leave an encryption mode with a documented, tested path. |
| NC-R5 | Key mode that fails with some authentication methods (RS-118). | Key custody must not depend on which sign-in method is used. |
