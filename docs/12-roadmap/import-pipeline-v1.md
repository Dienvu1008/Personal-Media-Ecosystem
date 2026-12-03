# Import pipeline (Phase 01, task 25.H)

| Field | Value |
|---|---|
| Title | Import pipeline (Phase 01, task 25.H) |
| Status | Draft |
| Version | 0.1.0 |
| Last updated | 2026-12-02 |
| Linked requirements | [R19](../../.kiro/specs/personal-media-ecosystem/requirements.md) (19.1, 19.2, 19.11), [R13](../../.kiro/specs/personal-media-ecosystem/requirements.md) (13.7), [R9](../../.kiro/specs/personal-media-ecosystem/requirements.md) (9.3, 9.4), [R25](../../.kiro/specs/personal-media-ecosystem/requirements.md) (25.2, 25.4) |
| ADR status | ADR-001, ADR-002, ADR-006, ADR-007 and ADR-008 remain Proposed; working-model constraints only. ADR-024 Accepted |
| Scope | Windows desktop, one Device, one NTFS volume, Mode A. Code in `core/pme_import`, `core/pme_sandbox`, `core/pme_mp4` |
| Related | [phase-01-design.md](./phase-01-design.md) sections 3 to 6, 14 to 21, [catalog-schema-v1.md](./catalog-schema-v1.md), [storage-driver-v1.md](./storage-driver-v1.md) |

## 1. Design decisions (written before the implementation was finished)

| # | Decision | Reason | Alternative not taken |
|---|---|---|---|
| H1 | **Per-file flow:** discover, classify, skip-check, Put into the Original store, extract metadata in the sandbox worker, then one Catalog transaction (commit gate), then the next file. Sequential in Phase 01 | Simple to reason about and to crash-test. 01-A4 will show whether parallelism is needed | A parallel pipeline now (premature) |
| H2 | **Classification** by extension into photo, video, sidecar (`xmp`, `aae`) or not media, plus a magic-byte check that only decides whether metadata extraction is attempted. A media file whose bytes do not match its extension is **still preserved** and flagged `unsupported`. Files that are not media (documents, code, archives) are **skipped and reported**, never copied | INV-001 and R13.7: an unsupported media file still keeps its Original. A folder import should not swallow a source tree | Reject mismatching files (data left behind); import every file (library fills with junk) |
| H3 | **Roles:** `jpg/jpeg` give `jpeg`; raw camera extensions give `raw`; other photos give `still`; videos give `video`; sidecars give `sidecar`. Sidecars become their own unattached assets (T-ID3). **Tier:** every new asset gets `Standard` in Phase 01 | Sidecar attachment and pairing rules do not exist yet (no merge, INV-012). A single unreplicated copy meets no tier minimum, so the tier is a label and the posture display says "below minimum" | Guessing pairings; inventing a tier policy |
| H4 | **Identity and re-import.** Each file creates a new asset. Re-running: a file whose (source key, size, modified time) is already recorded is skipped without reading; otherwise it is hashed, and skipped if (source key, hash) is already recorded. Equal bytes at a **different** path create a **new** asset (INV-012). Changed bytes at the **same** path create a new asset under the new hash; the old one stays | Idempotent re-import without merging by hash. The size and time shortcut can miss a file changed without altering both, so `deep_check` hashes everything | Merge by hash (forbidden); overwrite on change (forbidden) |
| H5 | **Catalog schema 1.1** (additive MINOR, real migration runner): `media_source` (append-only), `audit_event` (append-only, hash chain), `revision_metadata`. A catalog at 1.0 is upgraded by the writer in one transaction; a reader refuses an older minor with `NeedsMigration` | Needed by 25.H and named in 25.F's open items. Exercises the version rule of offline-versioning-migration.md section 4 | Rewriting 1.0 in place (it may now hold data) |
| H6 | **One commit gate.** Stored objects, asset (with tier), Original revision, component, source, metadata, the Replica `local-primary` (MISSING then PENDING, TRANSFERRING, VERIFYING, HEALTHY with the Put verification time) and the audit event are written in **one** transaction | INV-016 and no orphan rows. The audit event cannot be missing after a commit (T-CR3 holds by construction) | Separate transactions per table |
| H7 | **Parsing only in the sandbox worker** (AppContainer with no capabilities, Job Object limits, wall timeout, capped and schema-checked output). The worker receives **one inherited read-only handle to the stored Original** as its standard input. It is never given a path, and **never the source file**, so no ACL on the user's source is changed | Phase 01 gate item 3. Handle passing avoids granting file access and avoids copying 10 GB videos | Granting ACLs on source files (modifies sources); copying input (slow) |
| H8 | **Metadata scope.** Always: file modified time as capture time, source `file-time`. MP4, MOV, M4V and 3GP: duration, display size and container creation time through B1 (approved), source `container`. **Photo EXIF is not implemented** and no photo parser dependency is added | The Reviewer approved B1 and the no-new-dependency rule. A photo reader needs its own decision (section 5) | Adding an EXIF crate or a hand-written reader without approval |
| H9 | **Failure semantics.** An unreadable source, a Put failure, a worker failure or a bad worker output affects only that file: it is recorded as `failed` or `unparseable` with a reason in the report and the audit log, and the run continues. The importer opens sources read-only, deletes nothing, and never changes a source | T-OR2, T-CR1..4, IS-7 | Aborting the run (partial state, user confusion) |
| H10 | **Crash and orphans.** A crash between Put and the commit leaves an object with no Catalog row. `reconcile` compares the store with the Catalog and reports orphan objects and missing objects, and records an `orphan-detected` audit event. "Quarantine" means recorded and excluded from browse; the file is **never deleted or moved** | T-CR1..4 and "never deleted" | Automatic cleanup |
| H11 | **Sandbox crate.** `pme_sandbox` holds all `unsafe` code of the product, ported from the isolation spike. The workspace lint changes from `forbid` to `deny` for unsafe, with an explicit allowance only in `pme_sandbox`. The worker executable is copied to a tool directory under the library and given read and execute rights for the container with `icacls`. The container profile is created once and reused | Keeps unsafe code in one reviewed place. `icacls` is a Phase 01 shortcut; a security API call is better later | `unsafe` spread over crates |
| H12 | **Worker and parser layout.** `pme_mp4` is a pure parser crate with no dependencies. The worker is a binary in the `pme_import` package (`pme_worker`) and is the only caller of `pme_mp4`. The importer talks to it only through the sandbox | A worker binary built in the same package is findable by the package's tests | A separate worker package that tests cannot locate |
| H13 | **Audit log.** Append-only through triggers; each event carries the hash of the previous event and its own hash over its fields. `verify_audit_chain` recomputes all of it. This detects edits, deletions and reordering that do not recompute the chain | T-AU1. Not tamper-proof: someone with file access can rewrite the chain | A plain log table |
| H14 | **Out of scope:** user interface, thumbnails and browse (25.I), benchmarks (25.J), pairing, sidecar attachment, photo EXIF, non-MP4 video containers, mobile, background execution | Phase 01 scope and Reviewer decisions | |

## 2. Implementation

| Crate | Role | Unsafe code |
|---|---|---|
| `core/pme_catalog` (schema 1.1) | `media_source`, `audit_event` (hash chain), `revision_metadata`; migration runner; `commit_import` commit gate; re-import lookups | No |
| `core/pme_mp4` | B1 reader moved from the spike; adds `read_from` for any readable, seekable source (the inherited handle). No dependencies | No |
| `core/pme_sandbox` | AppContainer (no capabilities) plus Job Object launcher; inherits exactly the stdout pipe and an optional read-only input handle; wall timeout; output cap | **Yes, the only crate** (workspace lint is `deny`, this crate allows it) |
| `core/pme_import` | Discovery, classification, re-import checks, Put, sandboxed extraction, commit, reconcile. Binary `pme_worker` is the only caller of `pme_mp4` | No |

Per file: classify; skip non-media; skip when (path, size, modified time) is recorded; Put the bytes read-only from the source; re-stat the source and fail the file if it changed during the read; verify an object that already existed; skip when (path, hash) is recorded; check the leading bytes of the **stored copy**; for MP4-family files run the worker with a read-only handle to the stored copy; commit everything in one transaction.

Two defects were found and fixed while testing:
1. **Concurrent creation of the AppContainer profile** with one name failed intermittently with unrelated error codes (for example `0x8007007A`). Profile creation is now serialised inside the process and retried up to five times. Across processes the single-writer lock already prevents two importers on one library. After the fix the import suite passed 8 of 8 consecutive runs.
2. **Fragment-only MP4 segments** (starting with `moof`) were labelled "content does not match the extension". `moof`, `styp` and `sidx` are now accepted as MP4 signatures, so such a file goes to the reader and is recorded as `unparseable` with "the MP4 reader rejected the file".

## 3. Tests and results

All run with rustc 1.98.0 on Windows 11 (NTFS), one machine. `cargo clippy --workspace -D warnings` and `cargo fmt --check` are clean. CI result: section 6.

| Crate | Tests | Passed |
|---|---|---|
| `pme_catalog` | 15 schema 1.0 tests (unchanged) and 11 new schema 1.1 tests | 26 |
| `pme_storage` | unchanged | 18 |
| `pme_mp4` | 6 from the spike and 1 for `read_from` | 7 |
| `pme_sandbox` | 9, each hostile case with an unsandboxed or unlimited control | 9 |
| `pme_import` | 5 unit tests and 14 integration tests | 19 |

Selected properties (integration tests in `core/pme_import/tests/import.rs` unless noted):

| Property | Evidence | Design ID |
|---|---|---|
| Sources never change | Size, modified time and SHA-256 of every source file, including a read-only one, are equal before and after two runs | T-OR1, INV-001 |
| Equal bytes never merge | 4 copies of one file and 1 other file give 5 assets and 2 objects | T-ID1, INV-012 |
| Re-import is idempotent | Second run, run after restart, deep check and a touched modified time all import 0. Changed bytes at the same path add 1 asset and keep the old Original | T-RR1, T-ID2 |
| Path case | The same folder spelled in upper case imports nothing new | NTFS finding |
| Sidecars | `.xmp` and `.aae` files, with and without a matching image, are separate unattached assets with role `sidecar` | T-ID3 |
| File type validation | Text named `.jpg`, an empty `.jpg` and an executable named `.mp4` are kept with status `unsupported`. A hostile MP4 whose `moov` claims 4 GB and an MP4 without `moov` are kept with status `unparseable`. A good MP4 in the same run is still extracted | R13.7, IS-7 |
| Sandbox unavailable | With a missing worker, or with parsing switched off, every file is kept and nothing is parsed | gate item 3 |
| Broken worker | A program that ignores the protocol gives `unparseable` and the file is kept | IS-6, IS-7 |
| One bad file | A file locked by another process fails alone with a reason and an audit event; four others import; the next run imports it | T-OR2, H9 |
| Links | A junction pointing outside the folder is reported and not followed | discovery |
| Crash | The importer process is killed without warning after at least 25 commits of 1,200 files. The library reopens, integrity and audit chain are clean, no object is missing, at most one orphan exists, and a second run converges to exactly 1,200 assets | T-CR1..T-CR4 |
| Orphans and loss | An object with no Catalog row is reported as an orphan; a deleted object file is reported as missing; both are recorded in the audit log; reconcile changes nothing in the store | H10 |
| Commit gate | A fault injected at the audit insert (the last step) leaves zero rows in all eight tables (`pme_catalog/tests/import_commit.rs`) | T-TX1, T-CR3 |
| Audit log | Update and delete are refused; with the triggers dropped, an edited event gives `BadHash`, a deleted event gives `SequenceGap` and `BrokenLink` (`import_commit.rs`) | T-AU1 |
| Migration | A catalog created as 1.0 with data is upgraded to 1.1 by the writer, keeps its asset, and a reader then opens it. A reader refuses 1.0 with `NeedsMigration`. A failed upgrade leaves the file at 1.0 with no partial table | offline-versioning-migration section 4 |
| Sandbox | Input arrives through a handle the worker cannot write to; the same file is unreachable by path; no file or network access; memory and CPU limits kill; timeout; no child process; output capped (`pme_sandbox/tests/sandbox.rs`) | IS-1..IS-9, H7 |

**Test quality check.** Three deliberate weakenings were applied and each made a test fail: the audit hash ignoring the event detail, the importer ignoring the (path, hash) lookup, and the importer skipping the signature check. During this check a stale build was observed: restoring a file with its old modified time made Cargo reuse the mutated binary and fail later unmutated runs. The restored files were touched and all suites re-run clean; CI builds from scratch and is not affected.

### Real files (read-only)

Five folders from the Reviewer's media folder, chosen from the earlier B1 scan for a mix of types: 168 files, 2.38 GB (`jpg` 57, `mp4` 36, `3gp` 36, `mpg` 16, `mov` 10, `avi` 6, `png` 5, `heic` 2). Release build, library on the system drive, sources on drive D. Tool: `core/pme_import/examples/smoke.rs`. Only aggregates are recorded; no path is.

| Measure | Result |
|---|---|
| Files imported | 168 of 168; 0 failed |
| Metadata through the sandboxed B1 worker | `mp4` 35, `mov` 10, `3gp` 36 extracted; 1 `mp4` (fragment-only) `unparseable` |
| File time only | `jpg`, `png`, `heic`, `mpg`, `avi` (no reader in Phase 01) |
| Assets and objects | 168 assets, 166 objects (2 files have equal bytes to others; not merged) |
| Store verification | 0 of 166 objects fail `verify`; 0 integrity violations; 0 audit chain problems |
| Reconcile | 0 orphans, 0 missing, 0 foreign entries, 0 staging leftovers |
| Second run | 0 imported, 168 already imported, 0.01 s |
| Sources changed (size or modified time) | 0 of 168 |
| Elapsed time, first run | 119 s and 95 s in two runs (about 20 to 25 MB/s overall) |

The elapsed time is an observation on one machine across two drives, not an 01-A4 result. Put reads each file once, writes it once and reads the staged copy back once, and each MP4-family file starts one sandboxed process. 01-A4 measures this on RD-S at 25.J.

This also closes part of RR-2: the real B1 reader ran inside the real sandbox on 82 real MP4-family files.

## 4. Limits and open points

1. **Photo EXIF is not read** (decision H8). Photos get the file modified time, labelled `file-time`. See section 5.
2. **Non-MP4 video containers** (`mkv`, `avi`, `mpg`, `webm` and others) are preserved with file time only.
3. **Sequential pipeline** and one worker process per MP4-family file. Not optimised; 01-A4 decides.
4. **Sidecars are not attached** to their images; each is its own asset (T-ID3). A later pairing rule may relate them without merging.
5. **The tier is always Standard** and is a label in Phase 01. A single unreplicated copy meets no tier minimum.
6. **The size and modified-time shortcut** skips a file whose bytes changed without changing size or time. `deep_check` covers it.
7. **A source that changes during its read** fails that file. A source that changes and changes back within one read is not detected.
8. **The AppContainer profile `pme.phase01.parser` stays on the machine** after use, and the library's `sandbox/tool` folder carries an access entry for it, added with `icacls`. Uninstall must remove both. Not yet written.
9. **Worker crash classification** (RR-5) is not separately tested in the product path; a crash appears as a non-zero exit code or, if Windows crash handling delays the exit, as a timeout. Both give `unparseable`.
10. **Audit log integrity is detection only.** Someone with write access to the database can recompute the chain.
11. **No user interface.** 25.H is the core pipeline; browse and the posture display are 25.I.
12. **Windows only.** `pme_import` and `pme_sandbox` compile to nothing on other platforms.

## 5. Decision on photo capture time

**Decided 2026-12-02: P3, no EXIF reader in Phase 01.** The options as they were put to the Reviewer follow.

### Options considered

**Photo capture time (EXIF).** Without a reader, photos get the file modified time labelled "from file time". Options: P1 a hand-written bounded JPEG and TIFF reader for `DateTimeOriginal`, run in the same worker (no dependency, same risk class as B1, needs real-file checks); P2 a published crate (a dependency to review); P3 none in Phase 01. Not implemented until chosen.

## 6. Status

Milestone 25.H is implemented and tested locally. 25.I onward has not been started. Waiting for Reviewer review.