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

## 2. Implementation

| Part | Where |
|---|---|
| Commit gate for revisions | `CatalogWriter::commit_revision` and `list_revisions` (`core/pme_catalog/src/import.rs`); the shared steps of `commit_import` (Stored_Object, source, metadata, Replica) moved into helpers used by both |
| Importer | `Importer::add_revision` (`core/pme_import/src/importer.rs`), sharing `store_verified` with folder import |
| Read models | Timeline rows carry the current revision and `revisions`; `Library::revisions` (`core/pme_browse`) |
| Schema | unchanged (1.2), as decided in V8 |

## 3. Tests and results

Windows 11 and WSL Ubuntu 24.04. Windows: 101 tests pass; Linux: 98 tests pass; clippy `-D warnings` and `fmt --check` clean.

| Test | Property | Decision |
|---|---|---|
| `revisions_are_added_in_order_and_the_original_is_untouched` | Revisions 2 and 3 numbered in order; the Original's record unchanged; provenance `edited-or-exported-source`; capture time stays on the Original; object, source, metadata and HEALTHY Replica per revision; one audit event each; still one asset | V1, V2, V3, V5 |
| `invalid_revisions_are_refused_and_change_nothing` | Unknown asset, same bytes as the current revision, empty Replica location, inactive asset: refused, and no row is added in any table | V4 |
| `going_back_to_an_older_version_is_a_new_revision` | The Original's bytes again become revision 3 sharing one Stored_Object; a size that contradicts the stored object is refused | V2, V4 |
| `a_fault_at_the_last_step_rolls_back_the_revision` | A fault at the audit insert leaves all seven tables unchanged; the next attempt succeeds as revision 2 | V1 |
| `revisions_cannot_be_changed_or_removed_through_sql` | Deleting or renumbering a revision, changing its component, a duplicate number or a second Original: refused by the schema | V2 |
| `an_edited_file_becomes_the_next_revision` (import, both platforms) | An edited MP4 becomes revision 2 with metadata **extracted in the sandbox**; sources and the edited file unchanged; both objects verify; the same file again, a copy with the current bytes, a non-media file and an unknown asset are refused; importing the folder of edits creates no asset | V3, V4, V6 |
| `the_timeline_shows_the_current_revision` (browse) | Order by the Original's capture time; the current revision's name, size, hash and metadata; revision count 3; all revisions listed; a Hidden asset's revisions are not reachable | V7, INV-005 |

**Weakening checks.** Skipping the "same bytes as the current revision" check, showing the Original's file instead of the current revision's, and weakening the Normal-and-Active check of `Library::revisions` each made a test fail.

## 4. Limits

1. A revision is always one file (one component). Multi-file revisions (RAW plus JPEG) wait for pairing.
2. There is no way to choose which revision the timeline shows; it is always the highest number.
3. The Original's capture time is used even when an edited file carries a different one in its container; the edited file's time is recorded on its own revision.
4. Not used by any user interface yet (26.A).

## 5. Status

Implemented and tested. Task 26.B is done; next is 26.A, the Flutter UI shell.