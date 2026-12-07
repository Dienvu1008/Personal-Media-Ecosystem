# Revision creation (Phase 02, increment 02.0, task 26.B)

| Field | Value |
|---|---|
| Title | Revision creation (Phase 02, increment 02.0, task 26.B) |
| Status | Draft |
| Version | 0.1.0 |
| Last updated | 2026-12-07 |
| Linked requirements | [R9](../../.kiro/specs/personal-media-ecosystem/requirements.md) (9.3, 9.4), [R19](../../.kiro/specs/personal-media-ecosystem/requirements.md) (19.1, 19.11) |
| Basis | Reviewer decision at the Phase 01 exit: revision creation is a Phase 02 prerequisite (it left 01-A4). [ADR-008](../11-decisions/ADR-008.md) item 3: an edit creates a new Media_Revision and never changes the Original. Domain model: Media_Revision is immutable once committed |
| Scope | Catalog, import pipeline and read models on Windows and Linux. No editor: a revision is a file the user edited elsewhere (an export or a saved copy) and adds to an existing asset |

## 1. Design decisions (written before the implementation was finished)

| # | Decision | Reason |
|---|---|---|
| V1 | **A revision is a new file added to an existing asset.** `CatalogWriter::commit_revision` writes revision N+1 of the asset with one component, in one transaction with its Stored_Object, source record, metadata, Replica and audit event (`revision.committed`), exactly as `commit_import` does for an Original | Same commit gate as ingest (H6); nothing partial |
| V2 | **The Original and every earlier revision are never touched.** Revisions are only added. There is no update, delete or "revert"; going back to an earlier version means adding it again as a new revision | ADR-008, INV-001; the schema triggers already refuse changes |
| V3 | **Provenance** of every non-Original revision is `edited-or-exported-source`. **Capture time** of the asset stays the Original's; a revision records its own capture time only if the caller supplies one | An edit does not change when the photo was taken |
| V4 | **Refused**: an asset that does not exist (`NotFound`); an asset that is not `Active`; a file whose bytes equal the **current** revision (it would add nothing). Bytes equal to an older revision are accepted (that is how a revert is recorded) | Clear rules, no silent no-ops |
| V5 | **Numbering**: revision numbers are consecutive per asset, assigned inside the write transaction (single writer), checked by the existing `UNIQUE (asset_id, revision_number)` | No gaps, no races |
| V6 | **Importer**: `Importer::add_revision(asset_id, path)` reads the file read-only, Puts it into the write-once store, verifies it, extracts metadata in the sandbox, and commits. The source file is never changed. A later folder import of that file finds it by (path, hash) and does not create a new asset | H4, INV-012 |
| V7 | **Read models**: the timeline still lists each asset once, ordered by the Original's capture time. Each item shows the **current** revision (the highest number): its file name, size, content hash and metadata, plus the revision count. The Original stays reachable: `Library::revisions(asset_id)` lists every revision | The user sees the edited version; nothing is hidden |
| V8 | **No schema change.** Schema 1.2 already allows revisions (`revision_number`, `is_original`, one Original per asset), and source, metadata and Replica records are per revision. The current-revision lookup uses the existing unique index | No migration needed |
| V9 | **Out of scope**: editing inside the application, sidecar or pairing changes, deleting revisions, AI results (INV-009 staleness checks arrive with AI) | Phase scope |

## 2. Status

Decisions written. Implementation follows.
