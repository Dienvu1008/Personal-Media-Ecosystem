# Flutter UI shell (Phase 02, increment 02.0, task 26.A)

| Field | Value |
|---|---|
| Title | Flutter UI shell (Phase 02, increment 02.0, task 26.A) |
| Status | Draft. Design decisions written; two Reviewer questions open (section 3) before any code |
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

## 4. Status

Waiting for the two answers. No UI code exists yet.
