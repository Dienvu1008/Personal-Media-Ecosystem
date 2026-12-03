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

## 2. Status

Decisions I1 to I12 are written. Implementation, tests and results follow once complete.

## 3. Phase 01 decisions recorded here

- **Photo EXIF: P3, none in Phase 01** (Reviewer, 2026-12-02). Photos keep the file modified time, labelled "from file time".
- **Before Phase 01 closes:** remove the AppContainer profile on uninstall, and collect every remaining limitation in one place (EXIF, sidecars, non-MP4 containers and others). Both are added to task 25.K.

## 4. Open decisions for the Reviewer

1. **Thumbnail decoder.** T1 an image decoding crate inside the sandbox worker (a dependency to review); T2 Windows Imaging Component inside the sandbox worker (no new crate if the raw COM calls are written by hand, which adds `unsafe` code; or the `windows` crate, a new dependency); T3 no generated thumbnails in Phase 01 (placeholders only). Not implemented until chosen.
2. **User interface.** U1 a minimal Flutter Windows app (choose folder, import with progress, timeline grid, posture panel) in a separate task before 25.J; U2 no UI in Phase 01, with 01-A4 browse measured at the read-model API. Not started until chosen.
3. **01-A4 names "revision creation".** No task from 25.F to 25.I creates a non-Original revision, and the Catalog has no API for it yet. Either add a minimal one (for example recording an edited copy as revision 2 of an asset) before 25.J, or rule it out of Phase 01.
