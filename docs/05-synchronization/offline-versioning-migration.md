# Offline Operation, Versioning and Migration

| Field | Value |
|---|---|
| Title | Offline Operation, Versioning and Migration |
| Status | Draft |
| Version | 0.1.0 |
| Last updated | 2025-01-01 |
| Linked requirements | [R30](../../.kiro/specs/personal-media-ecosystem/requirements.md) (30.1, 30.2, 30.3, 30.4, 30.5) |

Terms are defined in the [glossary](../02-architecture/glossary.md). Modes are defined in [operating modes](../02-architecture/operating-modes.md). Invariant identifiers refer to [invariants.yaml](../03-governance/invariants.yaml).

## 1. Purpose

This document states what works when the network or the Hub is missing, how the Catalog schema, the synchronization protocol and the backup format are versioned, how a migration starts only from a protected state, and how exported data stays readable without Ecosystem software. It owns the offline and versioning rules of Device_Synchronization. The Backup_Subsystem owns Recovery_Point states. This document only consumes them.

## 2. Offline operating assumptions (Requirement 30.2)

- A Device is assumed to be offline for hours to weeks. No capability may require a permanent connection unless section 3 lists it as unavailable offline.
- Media may live on local disk, on removable media, on a NAS share, in an object store or in the Device's cloud-only placeholders. A capability that needs the bytes of an asset states what it does when those bytes are not local (section 3.3).
- Every change made offline is recorded as a queued, identified operation. Replaying a queued operation after a retry creates no duplicate Media_Asset or Replica.
- An offline Device never deletes or overwrites an Original. Local deletion of a copy after upload still needs a valid Protection_Receipt (INV-029), which can only be obtained online.

## 3. Capability classification (Requirement 30.1)

Classes: **Available** (works as online), **Reduced** (works with named limits), **Unavailable** (cannot work, with the reason).

### 3.1 Mode A without a network

Mode A has no Hub and no Storage_Node, so the Device is the authority. Loss of the network affects only optional cloud Storage_Targets.

| Capability | Class | Behaviour and limit |
|---|---|---|
| Capture and import from local sources | Available | Written to local storage and the local Catalog. |
| Browse, local search, metadata edit | Available | Reads and writes the local Catalog. |
| Local integrity verification (checksum scrub) | Available | Verifies local Originals against recorded checksums. |
| Export to external media | Available | Follows section 7. |
| Backup to an attached external disk | Available | Creates a Recovery_Point on the disk. It is VALIDATED only after a restore validation succeeds. |
| Backup to a cloud Storage_Target | Unavailable | Needs the network. Runs are queued and resume. Time since the last Recovery_Point is shown. |
| Restore from a cloud Recovery_Point | Unavailable | Needs the network. Restore from an attached disk stays available. |
| Viewing cloud-only (not local) assets | Unavailable | Bytes are remote. The Catalog entry and any local thumbnail stay visible. |
| On-device AI proposals | Reduced | Run only if the model is local. Cloud AI is unavailable. Proposals stay proposals. |
| Update of the Ecosystem software | Unavailable | Needs a download source. A staged update applies under section 6. |

### 3.2 Mode B Device with no reachable Hub

The Hub remains the Catalog authority. The Device holds a local copy of the Catalog and queues changes.

| Capability | Class | Behaviour and limit |
|---|---|---|
| Capture | Available | Written locally and queued for ingest. The asset exists only once until ingest and protection finish. The Device shows this state. |
| Browse of locally held assets and the cached Catalog | Available | The cache is a Read_Model with a staleness limit. Its age is shown. |
| Search | Reduced | Covers only the cached Catalog. Results do not include changes made on other Devices since the last sync. |
| Metadata edit, rating, album change | Reduced | Recorded as queued operations. They commit only when the Hub accepts them. Conflicts resolve at sync, never by silent overwrite. |
| View of assets held on the Hub only | Unavailable | Bytes are remote. Thumbnails already cached stay visible. |
| Upload to the Hub (ingest) | Unavailable | Needs the Hub. No Ingest_Receipt can be issued. Capture continues. |
| Free-up of local space after upload | Unavailable | Needs a valid Protection_Receipt from the Hub (INV-029). Without one, no local copy is removed. |
| Deletion of an asset | Reduced | A local request is queued. The Tombstone is created and propagated only by the Hub after reconciliation. The local copy is not purged. |
| Local integrity verification | Available | Verifies the Device's own copies. |
| Sharing and Vault access of Hub-held content | Unavailable | Needs Hub authorization and keys. Vault content cached locally follows its own key rules. |
| Device pairing or revocation of other Devices | Unavailable | Needs the Hub. A revoked Device stays excluded once it reconnects. |
| Backup | Unavailable on the Device | The Backup_Subsystem runs at the Hub or its Backup_Repository. A Hub outage does not alter existing Recovery_Points. |

### 3.3 Handling of non-local bytes

When an operation needs bytes that are not local, the Device returns an explicit "content not available offline" result. It does not return a placeholder as if it were the content, and it does not report an empty Catalog.

### 3.4 Return from offline

1. The Device compares its offline duration with its Maximum_Offline_Period (separate values for Devices and Storage_Nodes, defined in the deletion lifecycle document).
2. Within the limit, the Device starts a normal sync session and replays its queue.
3. Beyond the limit, the Device first reconciles against current Tombstones and authority state. It submits no change and no re-upload of a deleted asset before that step finishes (INV-030).
4. Queued operations that conflict with Hub state are held for resolution. Nothing is dropped.

## 4. Versioning scheme (Requirement 30.3)

Three independent version numbers exist. Each uses `MAJOR.MINOR` and is stored inside the artifact it describes. A software release declares the range it reads and the version it writes.

| Artifact | Identifier | Where stored |
|---|---|---|
| Catalog schema | `catalog_schema_version` | In the Catalog database metadata and in every Catalog export. |
| Synchronization protocol | `sync_protocol_version` | In the session handshake, sent by both sides. |
| Backup format | `backup_format_version` | In each Recovery_Point manifest. |

### 4.1 Rules for MAJOR and MINOR

- **MINOR change** is additive and backward compatible: new optional fields, new optional message types, new manifest entries that old readers can ignore. Unknown fields are preserved on read and rewrite, never dropped.
- **MAJOR change** is breaking: removed or retyped fields, changed meaning, changed checksum or chunking rules. A MAJOR change always has a migration or a documented read-only fallback.
- A change that alters the meaning of an Invariant-relevant field (checksum, Authority_Epoch, Tombstone, Provenance_Status) is MAJOR.

### 4.2 Compatibility rules

| Artifact | Newer reader, older data | Older reader, newer data |
|---|---|---|
| Catalog schema | Reads any version from the previous MAJOR and later. Migrates on upgrade (section 6). | Same MAJOR, higher MINOR: opens, preserves unknown fields. Higher MAJOR: refuses to open and writes nothing. |
| Sync protocol | Supports the current MAJOR and the previous MAJOR for a stated window. | Handshake picks the highest shared version. With no shared MAJOR, the session ends with "upgrade required". The Device keeps working offline (section 3). |
| Backup format | Reads every format version ever written. Restore never requires the version that wrote it to be installed. | Higher MAJOR: refuses to restore and reports the required version. It never partially restores. |

Additional rules:

- A sync session never mixes protocol MAJOR versions. A failed negotiation commits nothing (INV-008).
- A Device on an unsupported protocol version is not treated as revoked. It is told to upgrade and keeps its local data.
- Backup format reading is kept for all past versions. Dropping a version needs an ADR and a prior export or re-write of every Recovery_Point in that version.
- A Recovery_Point is never rewritten in place to a new format. A new Recovery_Point is created, and the old one is kept until the new one is VALIDATED.
- The window of previous protocol MAJOR support is an Assumption in the assumptions log until a benchmark and release plan fix it.

## 5. Version records

Each version change adds an entry to a change log kept with the schema: version, date, change type (MINOR or MAJOR), fields affected, migration reference and the oldest reader version that still works. A MAJOR entry without a migration reference or a read-only fallback is incomplete.

## 6. Upgrade and data migration procedures (Requirement 30.4)

A migration is any upgrade that rewrites the Catalog, changes a stored format or moves objects to a new layout. A migration never deletes an Original.

### 6.1 Preconditions (all required)

| # | Precondition | Evidence |
|---|---|---|
| 1 | A Recovery_Point in state VALIDATED exists for the data to be migrated, taken after the last Catalog change. | Recovery_Point identifier, state VALIDATED, Catalog revision equal to the live revision. |
| 2 | If no VALIDATED Recovery_Point exists, an equivalent verified copy exists: a full copy of the Catalog and the media manifest on a separate Failure_Domain, with every object checksum verified and a test open of the Catalog copy that succeeded. | Verification report with checksum counts and the test-open result. |
| 3 | Writers are stopped or paused. No sync session and no ingest commit runs during the cut-over. | Session list empty, write lease held by the migrating node. |
| 4 | Free space for a complete second Catalog copy exists. | Measured free space against Catalog size. |
| 5 | The target software version lists the source versions it can migrate from. | Compatibility table lookup. |

A Recovery_Point in any state other than VALIDATED does not satisfy precondition 1 (INV-034, INV-024). It can be used only as the basis of a precondition 2 copy after its objects are verified as described there. If neither precondition 1 nor 2 can be met, the migration does not start.

### 6.2 Procedure

1. Check the preconditions. Record the evidence in the migration record.
2. Pause sync and ingest. Devices queue their changes (section 3).
3. Create the new Catalog as a copy. Migrate the copy only. The original Catalog stays unchanged and is the rollback target.
4. Run migration steps in version order. Each step is idempotent and records its completion, so an interrupted run resumes or restarts from the copy.
5. Verify the migrated copy: row and asset counts equal the source, every Stored_Object reference resolves, checksums of a sample and of all Originals' manifest entries match, and all Invariant Fitness_Functions that apply to the Catalog pass.
6. Switch to the migrated Catalog. Keep the old Catalog read-only for the retention period set in the migration record.
7. Resume sync. Take a new Recovery_Point from the migrated Catalog and run restore validation on it. Only when it is VALIDATED is the migration closed. Until then, the pre-migration VALIDATED Recovery_Point or verified copy stays in place.
8. Release the old Catalog only after step 7 and only by an explicit action.

### 6.3 Failure and rollback

| Failure | Action |
|---|---|
| A step fails or step 5 finds a mismatch | Discard the migrated copy, resume on the original Catalog, report the failure. No data was changed. |
| Failure after the switch and before step 7 | Switch back to the retained old Catalog. Queued changes made since the switch are exported from the migrated Catalog and replayed as operations. |
| The post-migration Recovery_Point is INVALID | Treat the migration as not closed. Keep the old Catalog and the pre-migration copy. Investigate before another attempt. |

### 6.4 Migrations by artifact

| Artifact | Migration approach |
|---|---|
| Catalog schema | Copy-and-migrate as in section 6.2. |
| Sync protocol | No data migration. Devices upgrade, then the Hub retires the old MAJOR after all Devices have moved or been told to upgrade. Queued operations are re-encoded by the new Device software. |
| Backup format | New Recovery_Points use the new format. Old Recovery_Points stay readable. Re-writing history is optional and follows the "new Recovery_Point, keep old until VALIDATED" rule of section 4.2. |

### 6.5 Software upgrade without schema change

An upgrade that changes no stored format still requires a Recovery_Point that is VALIDATED, or a recorded decision that the last VALIDATED Recovery_Point is recent enough. The age limit is an Assumption owned by the backup documents.

## 7. Export layout readable without the Ecosystem (Requirement 30.5)

Export writes a self-describing directory tree on any filesystem. It uses only open formats, so a user can read it with a file browser, a text editor and standard tools.

### 7.1 Layout

```text
export-<YYYYMMDD>T<HHMMSS>Z/
  README.txt                  how to read this export, in plain text
  export-manifest.json        export_format_version, source versions, counts, creation time
  checksums.sha256            one line per file: <hex digest>  <relative path>
  media/
    <YYYY>/<MM>/<original filename>      Originals, byte-for-byte
  sidecars/
    <YYYY>/<MM>/<original filename>.json   per-asset metadata
    <YYYY>/<MM>/<original filename>.xmp    standard XMP where the format supports it
  catalog/
    assets.csv                one row per Media_Asset
    revisions.csv             one row per Media_Revision (Original and edits)
    albums.csv                albums and membership
    tags.csv                  tags and keywords
    tombstones.csv            deletion records
    schema.json               column names, types and meaning of every CSV
  derived/                    optional thumbnails and previews, rebuildable
```

### 7.2 Rules

- Originals are copied byte-for-byte and keep their original filename. A name collision adds a stable suffix recorded in the sidecar and in `revisions.csv`. The export never renames a file silently.
- Folder names use the capture date. Assets without a capture date go to `media/undated/`.
- Metadata formats: UTF-8 text, JSON, CSV with a header row, XMP for embedded-style metadata, SHA-256 digests in plain text. Dates use ISO 8601 with a time zone offset.
- Each sidecar carries the asset identifier, capture time, Provenance_Status, relationship to other files (RAW plus JPEG pairs, Live Photo and Motion Photo parts, edited variants), album and tag membership, and the SHA-256 of the Original.
- Edits are stored as separate files that reference the Original by identifier. No export file replaces or modifies an Original.
- Vault content exports only in encrypted form, with a README section that names the cipher and the steps to decrypt with a standard tool. A plaintext Vault export needs an explicit user action and is never the default (INV-033 applies to backups, and exports follow the same default).
- `export-manifest.json` records `catalog_schema_version`, `backup_format_version` of the source and `export_format_version`. The export format follows section 4.1.
- `README.txt` states how to verify with `sha256sum -c checksums.sha256` and how to read the CSV and JSON files. It does not depend on any Ecosystem program.

### 7.3 Verification of an export

An export is complete when every file in `checksums.sha256` exists and matches, the counts in `export-manifest.json` equal the file counts, and every `revisions.csv` row points to an existing file. An export that fails any check is reported as incomplete and is not offered as a safe copy. An export is not a Recovery_Point and is not reported as validated recovery evidence (INV-034).

## 8. Checks for this document

| Check | Pass criterion |
|---|---|
| Capability coverage | Every listed capability in sections 3.1 and 3.2 has exactly one class and a stated limit or reason. |
| Version coverage | The Catalog schema, sync protocol and backup format each have an identifier, storage location and compatibility row. |
| Migration gate | Every migration procedure names precondition 1 or 2 of section 6.1 before its first step. |
| Export readability | An export opens with only a file browser and a text editor, and `checksums.sha256` verifies with a standard tool. |

## 9. Open points

- The supported window of previous sync protocol MAJOR versions and the maximum age of the Recovery_Point for a schema-free upgrade are Assumptions to record in the [assumptions log](../10-validation/assumptions-log.md).
- Maximum_Offline_Period values and the Tombstone retention rule are defined in the deletion lifecycle document.
