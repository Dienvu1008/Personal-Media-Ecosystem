# Browse read models and posture display (Phase 01, task 25.I)

| Field | Value |
|---|---|
| Title | Browse read models and posture display (Phase 01, task 25.I) |
| Status | Draft |
| Version | 0.1.0 |
| Last updated | 2026-12-02 |
| Linked requirements | [R19](../../.kiro/specs/personal-media-ecosystem/requirements.md) (19.1, 19.2), [R9](../../.kiro/specs/personal-media-ecosystem/requirements.md) (9.14), [R25](../../.kiro/specs/personal-media-ecosystem/requirements.md) (25.2, 25.4) |
| ADR status | ADR-001, ADR-002, ADR-006, ADR-007 and ADR-008 remain Proposed; working-model constraints only |
| Scope | Windows desktop, one Device, Mode A. Code in `core/pme_browse`; schema 1.2 in `core/pme_catalog` |
| Related | [domain-model.md](../02-architecture/domain-model.md) section 6 (Read_Models), [storage-architecture.md](../06-storage/storage-architecture.md) section 6.2 (tier table), [import-pipeline-v1.md](./import-pipeline-v1.md), [phase-01-design.md](./phase-01-design.md) section 2 |

## 1. Design decisions (written before the implementation was finished)

| # | Decision | Reason | Alternative not taken |
|---|---|---|---|
| I1 | **The timeline is a query, not a stored projection.** It reads the Catalog through `CatalogReader` at request time, so its staleness is zero (the domain model allows 60 s, MA-05) and there is nothing to rebuild or to drift | For 10,500 assets an indexed query is enough. A projection table would be a second copy that can disagree with the Catalog | A materialised timeline table refreshed after commits |
| I2 | **Order and paging.** Newest first by (capture time, asset id). Assets without a capture time come last. Keyset paging with an opaque cursor (no offsets), page size 1 to 500. Schema **1.2** adds one index for exactly this order | Keyset paging gives stable pages while an import adds rows and keeps each page an index range scan | Offset paging (slow and shifting while importing) |
| I3 | **Eligibility (INV-005).** Only assets with Privacy_Class `Normal` and lifecycle `Active` are in the timeline. The filter is in the query itself, so no caller can forget it. Phase 01 has no way to set Hidden or Vault, but the rule is enforced and tested now | INV-005 and the domain model: Privacy_Class is checked against the Catalog at query time | Filtering in the caller |
| I4 | **Sidecars are not timeline items.** `.xmp` and `.aae` assets are listed by a separate "other files" query and counted in the posture. They are not hidden: they are reachable and counted | A gallery of XML files is noise. Sidecars stay unattached in Phase 01 (P3, T-ID3) | Showing them in the timeline; dropping them from browse |
| I5 | **Item content.** Asset id, kind (photo, raw photo, video), file name, size, capture time **with its source label** (`from container`, `from file time`), duration and display size when known, metadata status (`extracted`, `file-time-only`, `unparseable`, `unsupported`), and thumbnail state | The UI must never show a file time as a capture time without saying so (phase-01-design.md section 9, RR-9) | Bare dates |
| I6 | **Read models never write.** `pme_browse` opens only `CatalogReader` (read-only, `query_only`) and a read-only view of the derived cache that creates no directory and no file. A test compares the Catalog files before and after browsing | Single-writer rule (phase-01-design.md section 3) | Opening `OriginalStore` or `DerivedStore`, which create directories and probe files |
| I7 | **Thumbnails: cache lookup only, no generation in 25.I.** Each item reports `Ready` when the derived cache holds a thumbnail for its content hash, otherwise `Placeholder`. Videos are always `Placeholder` (B1 reads no frames). **Generating** photo thumbnails needs an image decoder, which is untrusted-media parsing and must run in the sandbox worker. No decoder is approved, so none is added (section 4) | Same rule as B1: no parser dependency before approval; no decoding outside the sandbox | Decoding in the UI process; adding an image crate without approval |
| I8 | **Posture is derived, never stored.** Counts and statements are computed from the Catalog and the store's fixed capabilities at request time. Fixed statements in Phase 01: one copy on this Device, not replicated, no backup, not encrypted by the application, metadata parsing isolated | Domain model: a protection claim is re-derived from its sources before it is shown | A cached "protected" flag |
| I9 | **Tier compliance is honest.** Standard needs at least one verified Replica **and** one independent backup copy (tier table rows 1 and 3). Phase 01 has no backup, so every asset is reported **below the Standard minimum**, with the reason. The posture never says "protected" | INV-002, INV-034 and the tier table | Counting one HEALTHY Replica as "protected" |
| I10 | **Integrity facts come from recorded events.** The posture reports the time and result of the latest `reconcile.report` audit event, the oldest and newest Replica verification time, and whether the audit chain verifies. It does not run a scrub itself | Read models do not act. A scrub is a writer action | Running `verify` on every posture request |
| I11 | **Crate and dependencies.** New crate `pme_browse`, depending only on `pme_catalog` and `pme_storage`. No new third-party dependency. It has no Windows-specific code | Keeps the read side small and portable | |
| I12 | **No user interface in 25.I.** 25.I delivers the read-model API that a UI binds to. The Flutter shell is a separate decision (section 4) | The task names read models and the posture display; the UI is larger and was not scoped | Building the Flutter app now |

## 2. Implementation

| Part | Where | Notes |
|---|---|---|
| Browse queries and posture facts | `core/pme_catalog/src/browse.rs` | Read-only SQL. The INV-005 filter (`Normal` and `Active`) is inside the query. Keyset cursor `c1.<hex key>.<asset id>`, validated on decode |
| Schema 1.2 | [`0003_schema_1_2.sql`](../../core/pme_catalog/migrations/0003_schema_1_2.sql) | One partial index `timeline_order` on `(ifnull(captured_at, '') DESC, asset_id DESC) WHERE is_original = 1` |
| Read-only derived view | `pme_storage::DerivedView` | Creates nothing; a missing cache is empty. Same key validation as `DerivedStore` |
| Store capabilities constant | `OriginalStore::CAPABILITIES` | Lets the posture read the fixed adapter facts without opening (and so writing to) the store |
| Read models | `core/pme_browse` | `Library::open`, `timeline`, `other_files`, `thumbnail`, `posture`. No write operation. No third-party dependency |

**Deviation from I8.** The planned statement "metadata parsing isolated" was **not** added to the posture: the read side cannot verify the sandbox state, and the posture shows verified facts only. The four statements are: each Original stored once on this Device; no copy on another Device or disk; no backup; not encrypted by this application.

## 3. Tests and results

`core/pme_browse/tests/browse.rs`, 11 tests plus one ignored benchmark. Windows 11, rustc 1.98.0, one machine. Workspace totals: 90 tests pass (catalog 26, storage 18, mp4 7, sandbox 9, import 19, browse 11). `clippy --workspace -D warnings` and `fmt --check` clean.

| Test | Property | Design ID |
|---|---|---|
| `paging_returns_every_item_once_in_order` | 600 assets with many equal times, about 10% undated and four roles: for page sizes 1, 2, 7, 50, 99 and 500 the pages together equal the expected order exactly, undated last | I2 |
| `pages_stay_consistent_while_an_import_adds_assets` | While paging, the open writer adds 20 newer and 20 older assets: no item is returned twice, the older ones appear, the newer ones belong before page 1 | I2, single writer |
| `hidden_vault_and_inactive_assets_are_never_listed` | Assets set to Hidden, Vault, Trashed, Quarantined or Ingesting appear in no page of either listing; the posture counts them as not shown | I3, INV-005 |
| `sidecars_are_listed_separately_and_counted` | Sidecars are only in "other files" | I4 |
| `items_carry_labels_metadata_and_thumbnail_state` | Kind, file name, size, capture time with "from container" or "from file time", duration and size of a video, metadata status; thumbnail `Ready` only where the cache holds one; a path-like hash is refused | I5, I7 |
| `browsing_writes_nothing` | After listing, posture and thumbnail lookups: every library file has identical bytes, no file is created or removed (SQLite's `-wal` and `-shm` excepted), `PRAGMA data_version` seen by another connection is unchanged, and no derived folder is created | I6 |
| `posture_is_honest_about_protection` | Four fixed statements, none says "protected" or "safe"; counts; 11 Standard assets, 0 meeting the minimum, 11 below, reasons "no independent backup copy" and "fewer verified copies than the tier minimum" (one Replica set to SUSPECT); latest reconcile event shown | I8, I9, I10 |
| `posture_reports_a_broken_audit_chain` | An out-of-band edit of an audit event makes the posture report the chain as not intact | I10 |
| `bad_cursors_and_page_sizes_are_errors` | Malformed cursors (including injection-like text) and page sizes 0 and 501 are errors; an empty library gives an empty page and no tiers | trust boundary |
| `a_catalog_that_needs_upgrading_is_refused_and_a_missing_one_is_not_created` | A missing catalog is not created; a 1.1 catalog is refused with `NeedsMigration` until the writer upgrades it | I6, versioning |
| `the_timeline_query_uses_the_timeline_index` | The query plan uses `timeline_order` and needs no temporary sort | I2 |

**Test quality check.** Four weakenings were applied one at a time with a helper that restores the file and reports build failures separately. Each made at least one test fail: removing the Privacy_Class filter; `<=` instead of `<` in the cursor comparison (two paging tests fail); indexing the wrong column (index test fails); the posture counting assets as meeting the minimum without a backup. During this check the `<=` mutation made the paging helper loop forever and left a test process running. That process was stopped, and both paging loops now fail with "paging does not end" instead of hanging.

**Performance signal (not the 01-A4 result).** Release build, 10,500 synthetic assets (RD-S size), warm cache, one machine: a timeline page of 100 items took p50 2.1 ms, p95 2.7 ms, max 4.2 ms over 1,000 requests across all 105 pages. The posture took about 90 ms, most of it recomputing the audit hash chain of 10,500 events. The 01-A4 browse target is p95 at most 300 ms; the real measurement on RD-S with real files is task 25.J.

## 4. Limits

1. **No thumbnails are generated** (open decision T1 to T3). Every item shows a placeholder unless something else has filled the cache, which nothing does in Phase 01.
2. **No user interface** (open decision U1 or U2).
3. **Capture time sorting is text order.** It is correct because the importer writes one UTC format. Times written in another format by other code would sort wrongly.
4. **Posture cost grows with the audit log**, because the chain is recomputed on every call (about 90 ms at 10,500 events). A later version may verify incrementally.
5. **Sidecars are not linked to their images**; they are listed separately.
6. **Staleness is zero but there is no change notification.** A UI must re-query after an import.
## 5. Phase 01 decisions recorded here

- **Photo EXIF: P3, none in Phase 01** (Reviewer, 2026-12-02). Photos keep the file modified time, labelled "from file time".
- **Before Phase 01 closes:** remove the AppContainer profile on uninstall, and collect every remaining limitation in one place (EXIF, sidecars, non-MP4 containers and others). Both are added to task 25.K.

## 6. Decisions on the open points

**Decided by the Reviewer on 2026-12-02:** (1) thumbnails **T3**, no generated thumbnails in Phase 01, placeholders only; (2) user interface **U2**, no UI in Phase 01, and 01-A4 browse is measured at the read-model API; (3) **revision creation is out of Phase 01**, so the 01-A4 check covers import and browse only. The options as they were put to the Reviewer follow.

### Options considered

1. **Thumbnail decoder.** T1 an image decoding crate inside the sandbox worker (a dependency to review); T2 Windows Imaging Component inside the sandbox worker (no new crate if the raw COM calls are written by hand, which adds `unsafe` code; or the `windows` crate, a new dependency); T3 no generated thumbnails in Phase 01 (placeholders only). Not implemented until chosen.
2. **User interface.** U1 a minimal Flutter Windows app (choose folder, import with progress, timeline grid, posture panel) in a separate task before 25.J; U2 no UI in Phase 01, with 01-A4 browse measured at the read-model API. Not started until chosen.
3. **01-A4 names "revision creation".** No task from 25.F to 25.I creates a non-Original revision, and the Catalog has no API for it yet. Either add a minimal one (for example recording an edited copy as revision 2 of an asset) before 25.J, or rule it out of Phase 01.

## 7. Status

Milestone 25.I is implemented and tested locally. 25.J onward has not been started. Waiting for Reviewer review.
