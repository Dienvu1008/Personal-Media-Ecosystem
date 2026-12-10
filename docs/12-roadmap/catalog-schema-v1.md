# Catalog schema 1.0 (Phase 01, task 25.F)

| Field | Value |
|---|---|
| Title | Catalog schema 1.0 (Phase 01, task 25.F) |
| Status | Draft |
| Version | 0.1.3 |
| Last updated | 2026-12-10 |
| Linked requirements | [R19](../../.kiro/specs/personal-media-ecosystem/requirements.md) (19.1, 19.2), [R25](../../.kiro/specs/personal-media-ecosystem/requirements.md) (25.2, 25.4) |
| ADR status | ADR-001, ADR-002, ADR-006, ADR-007 and ADR-008 remain Proposed; this document uses their working-model constraints only |
| Schema version | `1.5` (`MAJOR.MINOR`), constant `SCHEMA_VERSION` in `core/pme_catalog/src/lib.rs`, stored in `meta.schema_version` |
| Scope | Windows desktop, single Device, Mode A. No Hub, no sync, no encryption, no AI, no pairing, no purge |
| Source of truth | [`core/pme_catalog/migrations/0001_schema_1_0.sql`](../../core/pme_catalog/migrations/0001_schema_1_0.sql). The SQL is the contract. The Rust crate is one implementation of it (ADR-002 Policy B keeps domain contracts independent of Rust) |
| Related | [phase-01-design.md](./phase-01-design.md) sections 3 and 4, [domain-model.md](../02-architecture/domain-model.md), [replication-integrity-health.md](../06-storage/replication-integrity-health.md) section 3 |

## 1. Tables

| Table | Meaning | Key | Rules enforced by the database |
|---|---|---|---|
| `meta` | Key and value. Holds `schema_version` | `k` | none |
| `stored_object` | Immutable bytes identified by SHA-256 | `content_hash` (64 lowercase hex) | Hash format; `size >= 0`; no update; no delete |
| `media_asset` | Logical identity of one captured item | `asset_id` (32 hex characters from `randomblob`) | `protection_tier` NOT NULL and one of Standard, Important, Critical (INV-016); lifecycle, privacy and tier vocabularies; `asset_id` immutable; no delete |
| `media_revision` | One content version. Revision 1 is the Original | `revision_id`; unique (`asset_id`, `revision_number`) | Original only as revision 1, so at most one Original per asset; capture time and its source set together; no update; no delete |
| `media_component` | A member file of a revision | (`revision_id`, `component_id`) | Role vocabulary; references one `stored_object`; no update; no delete |
| `replica` | One copy of a Stored_Object at one location | (`content_hash`, `location_ref`) | Starts MISSING; identity immutable; state changes only along `replica_transition`; HEALTHY needs a new verification time (INV-013) |
| `replica_transition` | The allowed Replica transitions, twelve rows | (`from_state`, `to_state`) | Fixed: insert, update and delete are refused |

Vocabularies: Protection_Tier `Standard | Important | Critical`; Privacy_Class `Normal | Hidden | Vault`; lifecycle `Ingesting | Active | Trashed | Quarantined | Purged`; Provenance_Status `camera-original | edited-or-exported-source | unknown`; component role `still | motion | sidecar | raw | jpeg | video`; capture time source `container | exif | file-time`; Replica state: the nine states of the replication document.

## 2. Rules

1. **Single writer.** `CatalogWriter::open` takes an exclusive operating-system lock on `<catalog file>.lock` and keeps it until the value is dropped. Any other writer, in the same process or another, receives `AlreadyOpen`. Read models use `CatalogReader`, which opens the file read-only, sets `query_only` and has no write method. On Linux the lock is an `flock`; a fork by another thread can hold a copy of a just-closed writer's descriptor until that child execs, so `open` retries for up to 1 s before it reports `AlreadyOpen` (found by CI on 2026-12-07).
2. **One transaction per asset.** `commit_original` writes the Stored_Objects, the asset (with its tier), the Original revision and all components in one `IMMEDIATE` transaction. Any failure leaves no rows (INV-016).
3. **Equal hashes never merge assets (INV-012).** Every `commit_original` creates a new asset. Equal bytes share one `stored_object` row only.
4. **Originals are not changed through SQL (INV-001, ADR-008).** Triggers refuse update and delete on `stored_object`, `media_revision` and `media_component`, and delete on `media_asset`. Phase 01 has no purge path. The mutable asset fields are lifecycle, privacy and tier. This is defence in depth. A person with file access to the database can drop a trigger, so it is **not** tamper-proof (see phase-01-design.md section 11).
5. **File names are not identity.** `original_name` is display data. No key or unique index uses it.
6. **Version check on open.** Same MAJOR and a stored MINOR not newer than the software's are accepted. Anything else returns `UnsupportedSchema`. A file that is not a Catalog returns `NotACatalog`. In both cases the file is left unmodified (tested by comparing bytes). Rule source: [offline-versioning-migration.md](../05-synchronization/offline-versioning-migration.md) section 4.
7. **Durability settings.** WAL journal and `synchronous=FULL`, with foreign keys enabled on every connection the crate opens.

## 3. Schema change log

| Version | Date | Change |
|---|---|---|
| 1.0 | 2026-12-02 | First schema. Tables and rules above. No migration from an earlier version exists |
| 1.0 (amended) | 2026-12-02 | Component role ideo added by Reviewer decision (standalone video files). Applied **in place** to 1.0 and not as 1.1, because no catalog with real data had been created: 1.0 existed only in test scratch databases, and changing a CHECK list in SQLite needs a table rebuild that a MINOR migration would have to carry for no benefit. If any 1.0 catalog without ideo exists on someone's machine, it is still opened as 1.0 but its media_component CHECK refuses the ideo role. The writer would then fail an insert, and no data would be lost. Recreate such a catalog; there is none in the Reviewer's environment to the best of this record |
| 1.1 | 2026-12-02 | Additive MINOR change for task 25.H, in [`0002_schema_1_1.sql`](../../core/pme_catalog/migrations/0002_schema_1_1.sql): `media_source` (append-only; unique source key and hash), `audit_event` (append-only; hash chain), `revision_metadata` (status `extracted`, `file-time-only`, `unparseable` or `unsupported`; may be refreshed, never deleted). The writer upgrades a 1.0 catalog in one transaction; a reader refuses an older MINOR with `NeedsMigration`. Details: [import-pipeline-v1.md](./import-pipeline-v1.md) |
| 1.2 | 2026-12-02 | Additive MINOR change for task 25.I, in [`0003_schema_1_2.sql`](../../core/pme_catalog/migrations/0003_schema_1_2.sql): partial index `timeline_order` for the timeline order. No table changes. Details: [browse-read-models-v1.md](./browse-read-models-v1.md) |
| 1.3 | 2026-12-08 | Additive MINOR change for increment 02.1, in [`0004_schema_1_3.sql`](../../core/pme_catalog/migrations/0004_schema_1_3.sql): the Hub's Device registry, tables `pairing_token`, `device` and `revocation_list_version`, with triggers that refuse deletion, edits of identity fields, transitions out of Revoked or Rejected and a shrinking list version. Details: [hub-pairing-v1.md](./hub-pairing-v1.md) |
| 1.4 | 2026-12-08 | Additive MINOR change for increment 02.2, in [`0005_schema_1_4.sql`](../../core/pme_catalog/migrations/0005_schema_1_4.sql): Hub tables `ingest_operation`, `tombstone`, `sync_change`, `offline_period` and new `device` columns; Device tables `sync_offer` and `hub_asset`. Triggers keep operations forward-only, receipts and Tombstones unchanged, change log append-only and checkpoints from moving backward. Details: [sync-v1.md](./sync-v1.md) |
| 1.5 | 2026-12-10 | Additive MINOR change for increment 02.3, in [`0006_schema_1_5.sql`](../../core/pme_catalog/migrations/0006_schema_1_5.sql): Hub tables `backup_target`, `backup_key` (set once; only wrapped forms of KB and the verifier), `backup_object` (one encrypted copy per Stored_Object; never deleted, identity fields fixed), `backup_run` and `protection_receipt` (signed, append-only); Device table `held_receipt` (never changed). No key in plaintext is stored. Details: [k1-backup-v1.md](./k1-backup-v1.md) |

A change to a table or rule adds a row here and a new numbered file in `migrations/`. A MINOR change must be readable by software that knows the MAJOR. A change that older software could misread is a MAJOR change.

## 4. Tests (`core/pme_catalog/tests/catalog.rs`)

| Test | Property | Design ID |
|---|---|---|
| `schema_version_is_defined_once_and_stored` | Constant equals stored value; reopen keeps it | gate item 5 |
| `foreign_and_newer_files_are_refused_and_left_untouched` | Foreign database, non-database file, schema 2.0, 1.1 and unparseable versions are refused; bytes unchanged | gate item 5 |
| `equal_hashes_give_one_object_and_separate_assets` | 40 rounds of random N-tuples of equal bytes with random names: assets equal files, objects equal distinct hashes | T-ID1 |
| `identity_survives_restart` | 20 assets read back equal after the writer is dropped | T-ID2 |
| `failed_commit_leaves_nothing_behind` | A fault injected inside the transaction (after object, asset and revision rows exist) leaves zero rows in all four tables; writer stays usable | T-TX1 |
| `every_vocabulary_value_round_trips_and_unknown_values_are_rejected` | All tier, privacy, lifecycle and provenance combinations; every enum string is in the schema; invalid rows are rejected | contract |
| `originals_cannot_be_changed_or_removed` | 13 SQL statements that would change or remove an Original or add a second one are refused; record unchanged | T-OR3 (catalog part), INV-001 |
| `replica_state_machine_is_exhaustive_and_enforced_by_the_database` | All 72 ordered pairs of distinct states, each reached by a real path, tried through raw SQL: exactly the 12 listed transitions succeed; the Rust table equals the database table | Replica machine |
| `healthy_requires_a_fresh_verification_time` | No HEALTHY without a new verification time, including SUSPECT to HEALTHY; no insert as HEALTHY; identity fixed; unknown object refused | INV-013 |
| `second_writer_in_the_same_process_is_refused` | Second open fails; succeeds after the first is dropped | T-SW |
| `second_writer_in_another_process_is_refused` | A separate process is refused; with the lock released the same child succeeds (control) | T-SW |
| `readers_coexist_with_the_writer_and_never_create_a_catalog` | Reader sees commits while the writer is open; a missing path is an error and creates nothing | single-writer model |
| `integrity_check_reports_damage_and_nothing_on_a_healthy_catalog` | Asset without Original and revision without component are reported | crash recovery basis |
| `content_hash_validation` | Rejects short, long, upper-case, non-hex and path-like input | trust boundary |

**Test quality check.** Five deliberate weakenings of the schema were applied one at a time; each made at least one test fail: state machine trigger disabled, `stored_object` update trigger disabled, nullable tier, HEALTHY without a fresh time, Replica allowed to start HEALTHY. A sixth weakening (removing a unique index for one Original per asset) failed no test because the index was redundant with the CHECK and UNIQUE constraint; it was removed from the schema.

## 5. Assumptions and limits

1. **Standalone video role.** Decided by the Reviewer on 2026-12-02: role `video`. `motion` remains for the video part of a still-and-motion pair, which Phase 01 does not pair.
2. **Media_Source is not in 25.F.** The domain model records a Media_Source for every Original. Task 25.F names four entities and does not name it, so it is left to 25.H, where discovery happens. Adding it is a MINOR change.
3. **Audit log is not in 25.F.** The audit event belongs to the import pipeline (25.H). T-AU1 is not covered here.
4. **Pairing outcome is not stored.** Phase 01 has no pairing rule (Live Photo, RAW and JPEG pairing). Equal hashes never merge, and sidecars stay unattached. Adding the field later is a MINOR change.
5. **Timestamps** are UTC text from SQLite (`%Y-%m-%dT%H:%M:%fZ`). `captured_at` is caller-supplied RFC 3339 text and is not validated here.
6. **Crash behaviour** relies on SQLite WAL with `synchronous=FULL`. The kill-at-each-step tests (T-CR1..4) need the storage driver and importer and belong to 25.G, 25.H and 25.J.
7. **Locking** uses `File::try_lock` (advisory on some platforms, mandatory on Windows). Only Windows was tested. A process that bypasses the crate can still open the database directly; the lock coordinates cooperating writers and does not stop a hostile one.
8. **Not measured.** No performance figure exists for the Catalog. 01-A4 is measured at the vertical slice.
9. **Rust version.** `rust-version = 1.90` declared; built and tested with rustc 1.98.0 only.
