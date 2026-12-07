# Flutter UI shell (Phase 02, increment 02.0, task 26.A)

| Field | Value |
|---|---|
| Title | Flutter UI shell (Phase 02, increment 02.0, task 26.A) |
| Status | Draft. Implemented; results in sections 5 and 6 |
| Version | 0.1.0 |
| Last updated | 2026-12-07 |
| Linked requirements | [R6](../../.kiro/specs/personal-media-ecosystem/requirements.md) (6.3, 6.5), [R19](../../.kiro/specs/personal-media-ecosystem/requirements.md) (19.1) |
| Basis | E2: Flutter with flutter_rust_bridge. ADR-001 stays `Proposed` until this shell runs on Windows and Linux. ADR-002 Accepted for the core; the binding is provisional |
| Scope | A desktop shell on Windows and Linux: open or create a library, choose a folder, import with progress, timeline, revisions of an asset, posture panel. Android is increment 02.4 |

## 1. Design decisions

| # | Decision | Reason |
|---|---|---|
| U1 | **App folder `app/`**, a Flutter project (`pme_app`) with one Rust crate `app/rust` that depends on the core crates. The Rust crate is the only binding surface; no core crate depends on Flutter or flutter_rust_bridge | ADR-002: the binding stays replaceable |
| U2 | **flutter_rust_bridge 2.13.0, pinned**, the version spiked in Phase 01 (sync call 1.4 µs, async 171 µs) | E2 |
| U3 | **Binding API, small and coarse**: `open_library(path)`, `import_folder(path)` as a stream of progress events (files seen, imported, skipped, failed, current count), `timeline(cursor, limit)`, `revisions(asset_id)`, `add_revision(asset_id, path)`, `posture()`. Plain data structs; no core types cross the boundary | Keeps the Dart side thin and the Rust API testable without Flutter |
| U4 | **Threads**: the importer owns the single Catalog writer and runs on one Rust worker thread; reads use a separate `pme_browse::Library`. The Dart side never blocks (all calls async except trivial ones) | Phase 01 single-writer rule; R1 of the binding spike (UI stays responsive) |
| U5 | **Progress needs one core change**: `Importer::import_files` and `import_folder` get an optional progress callback (called after each file with the counts so far). The rest of the core is unchanged | A stream needs a hook; no polling of the Catalog |
| U6 | **Screens**: Library (open or create a folder), Import (folder, progress, summary with reasons), Timeline (list with kind, name, capture time with its label "from container" or "from file time", size, metadata status, revision count; placeholders instead of thumbnails, T3), Asset (its revisions; "add revision" from a file), Posture (the four statements, counts, tier status "below minimum" with reasons, last reconcile, audit chain state) | Phase 01 read models and 26.B |
| U7 | **No state-management package.** `StatefulWidget` and `FutureBuilder`/`StreamBuilder` only | ER-03; small app |
| U8 | **Tests**: Rust unit tests for the binding crate (against a temporary library); Flutter widget tests with a fake API; one integration test per desktop platform that imports a small folder and shows the timeline | The binding crate carries the logic; the widgets only display |
| U9 | **CI**: a Windows job builds the app and runs the tests. A Linux job installs the Flutter SDK from the official repository at the pinned tag and the Linux desktop build packages with `apt`, then builds and runs the tests. No third-party CI action | Least privilege; pinned inputs |

## 2. Dependencies

| Dependency | Status |
|---|---|
| `flutter_rust_bridge` 2.13.0 (Rust crate and Dart package) | Covered by E2 |
| Flutter SDK 3.47.2 (installed on Windows) | Covered by E2 |
| `integration_test`, `flutter_test` (part of the Flutter SDK) | No new dependency |
| **`file_selector`** (flutter.dev, the Flutter team's package for native open and folder dialogs on Windows and Linux) | **Proposed, needs approval (E8).** Alternatives: (a) a text field where the user types or pastes a path (no dependency, poor usability); (b) `file_picker` (community package, wider platform list, larger) |

## 3. Questions for the Reviewer

1. **Folder and file dialogs**: approve `file_selector`, or use a typed path (alternative a), or `file_picker` (b)?
2. **Linux builds on this machine**: WSL lacks `clang`, `cmake`, `ninja` and the GTK 3 development files, and installing them needs `sudo`, which asks for a password. Options: (a) you run `sudo apt-get install -y clang cmake ninja-build libgtk-3-dev` in Ubuntu-24.04 once, and the agent installs the Flutter SDK in WSL without root; (b) the Linux build and tests run in CI only, and local work is Windows only.

## 4. Reviewer answers (2026-12-07)

1. **`file_selector` approved** (version 1.1.0 at the time of writing, pinned by `pubspec.lock`).
2. **Option (a)**: the Linux desktop build packages are installed in WSL Ubuntu-24.04; the agent installed Flutter 3.47.2 in WSL without root (`~/flutter`). `flutter doctor` reports the Linux toolchain complete (clang 18.1.3, cmake 3.28.3, ninja 1.11.1, GTK 3).

## 5. Implementation

| Part | Where |
|---|---|
| Core change (U5) | `Importer::set_progress` with `Progress { total, done, counts }`, called once before the first file and after each file (`core/pme_import`) |
| Binding crate | `app/rust`: `session.rs` holds the logic (writer thread with a command channel, read-only `pme_browse::Library`, plain data types); `api/library.rs` is the flutter_rust_bridge surface |
| Worker shipping | `app/cmake/pme_worker.cmake`, included by the Windows and Linux CMake files: builds `pme_worker` in release and installs it next to the app executable, where the binding looks for it. Without it the app runs and shows a banner that metadata cannot be read |
| UI | `app/lib/src/app.dart`: library chooser, timeline with paging, capture-time labels, placeholders per kind (T3), asset view with revisions and "Add revision", import with progress and failures, protection view; `library_api.dart` holds the two seams (library, dialogs) |
| Platforms | Windows and Linux. The iOS, macOS, web and Android folders of the template were removed; Android returns in 02.4 |
| CI | Jobs `app-windows` and `app-linux` (Flutter SDK cloned at tag 3.47.2; the Linux job installs the build packages and runs the integration test under `xvfb-run`) |

## 6. Tests and results

| Test | Windows 11 | WSL Ubuntu 24.04 |
|---|---|---|
| `progress_is_reported_after_each_file` (core) | pass | pass |
| `app/rust/tests/session.rs`: open, import with 7 progress events, paging, revision through the writer thread, posture, reopen, close, errors when nothing is open | pass | pass |
| `flutter analyze` | no issues | no issues |
| Widget tests (fake library and dialogs): timeline labels and paging; cancelled dialog and error; import progress, end and failures, timeline reload; revisions and "Add revision"; protection view never says protected; byte formatting | 6 of 6 | 6 of 6 |
| Integration test on the desktop, real core: open a new library, import 3 photos and a text file, 4 of 4 handled, 3 imported, timeline shows the three with "from file time", protection view shows 3 of 3 below the minimum and the audit log intact, no sandbox banner, sources unchanged | pass | pass (WSLg display) |
| Binding crate clippy `-D warnings` | clean | clean |

The first Windows build of the app took 400 s (mostly compiling the core in release twice: once by cargokit for the binding, once for the worker); later builds are incremental.

## 7. Limits

1. No thumbnails (T3) and no media playback or preview; the app lists files.
2. One library at a time; opening another closes the first.
3. An import cannot be cancelled once started.
4. Only folder import; no drag and drop, no selection of single files for import.
5. No accessibility or localisation work yet; English text only.
6. Android, iOS and macOS are not built (Android is increment 02.4).
7. ADR-001 stays `Proposed`. Its condition from the entry plan (the shell runs on Windows and Linux) is now met; accepting it is the Reviewer's decision.

## 8. Status

Implemented and tested on both desktop platforms. Waiting for CI and for the Reviewer on ADR-001.