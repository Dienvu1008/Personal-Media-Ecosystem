# Phase 01 limitations (task 25.K.2)

| Field | Value |
|---|---|
| Title | Phase 01 limitations (task 25.K.2) |
| Status | Draft |
| Version | 0.1.0 |
| Last updated | 2026-12-04 |
| Linked requirements | [R19](../../.kiro/specs/personal-media-ecosystem/requirements.md) (19.1, 19.2, 19.11), [R24](../../.kiro/specs/personal-media-ecosystem/requirements.md) (24.6) |
| Purpose | One list of everything Phase 01 does not do or does only in part, with its source. Each entry is either a Reviewer scope decision (D), a known limitation accepted by the Reviewer (A), or a limit found and recorded by the work but not yet decided (O) |

## 1. Scope

| # | Limitation | Kind | Source |
|---|---|---|---|
| L-01 | Windows desktop only. No Android, iOS, Linux or macOS build; `pme_sandbox` and `pme_import` compile to nothing elsewhere | D | [phase-01-design.md](./phase-01-design.md) section 19 |
| L-02 | No background execution while the application is minimised or suspended | D | section 19 |
| L-03 | No user interface. The read models are an API; browse was measured at the API (U2) | D | [browse-read-models-v1.md](./browse-read-models-v1.md) section 6 |
| L-04 | No revision creation. Only Originals (revision 1) exist; 01-A4 was checked for import and browse only | D | phase-01-design.md section 23 |
| L-05 | No Hub, sync, pairing, backup, replication, encryption, search, AI, albums or map | D | phase-01-design.md section 2 |
| L-06 | No installer. Uninstall of the sandbox is a separate tool, `pme_remove_sandbox` | O | [acceptance-phase-01.md](./acceptance-phase-01.md); this document section 5 |

## 2. Media handling

| # | Limitation | Kind | Source |
|---|---|---|---|
| L-10 | No photo EXIF: photos carry the file modified time, labelled "from file time" (P3) | D | [import-pipeline-v1.md](./import-pipeline-v1.md) section 5 |
| L-11 | No generated thumbnails or previews; every item shows a placeholder (T3) | D | browse-read-models-v1.md section 6 |
| L-12 | Video metadata only for the MP4 family (`mp4`, `mov`, `m4v`, `3gp`). `mkv`, `avi`, `mpg`, `webm`, `flv`, `wmv`, `vob` keep the file time only | A | import-pipeline-v1.md section 4 |
| L-13 | Fragment-only MP4 segments have no `moov` and are recorded as `unparseable` (E1) | A | phase-01-design.md section 21 |
| L-14 | Fragmented MP4 duration is reported as unknown (E3, fixed to `None`) | A | section 21 |
| L-15 | About one MP4-family file in ten has no container creation time; the file time is used and labelled (E5) | A | section 21 |
| L-16 | Width and height are the display size from `tkhd`, not the coded size (E7) | A | section 21 |
| L-17 | The rotation matrix is not read; portrait video may show unrotated dimensions (E8) | A | section 21 |
| L-18 | Sidecars (`xmp`, `aae`) are separate unattached assets, listed under "other files", never paired with their image | A | import-pipeline-v1.md H3, browse I4 |
| L-19 | No pairing of RAW and JPEG, Live Photo or Motion Photo. Equal bytes are never merged (INV-012) | D | H3 |
| L-20 | Every new asset gets tier Standard; the tier is a label while only one copy exists | A | H3 |
| L-21 | A file whose bytes do not match its extension is kept as `unsupported`; non-media files in a folder are skipped and reported | A | H2 |
| L-22 | The re-import shortcut (same path, size and modified time) misses a file changed without changing either; `deep_check` covers it | A | import-pipeline-v1.md section 4 |
| L-23 | Links and junctions inside an imported folder are not followed | A | `discover.rs` |

## 3. Storage and integrity

| # | Limitation | Kind | Source |
|---|---|---|---|
| L-30 | The Original store requires NTFS (hard links). FAT32 and exFAT are refused; the refusal path was not tested on such a volume | A | [storage-driver-v1.md](./storage-driver-v1.md) S4 |
| L-31 | Not tamper-proof. The owner can clear the read-only attribute or delete files; `verify` and `reconcile` detect changes and loss but do not prevent them | A | phase-01-design.md section 11 |
| L-32 | One copy only, no backup. The posture display says so; every asset is below the Standard minimum | A | browse I8, I9 |
| L-33 | The read-back after a write may come from the operating-system cache, so it proves the write path, not the disk surface | A | storage-driver-v1.md section 4 |
| L-34 | No power-loss test; directory durability rests on NTFS behaviour | O | storage-driver-v1.md section 4 |
| L-35 | The audit log detects edits by its hash chain but anyone with file access can rebuild the chain | A | import-pipeline-v1.md H13 |
| L-36 | The single-writer lock coordinates cooperating writers; it does not stop a process that opens the database file directly, and triggers can be dropped by anyone with file access | A | catalog-schema-v1.md section 5 |

## 4. Parser isolation

| # | Limitation | Kind | Source |
|---|---|---|---|
| L-40 | Isolation (AppContainer without capabilities plus Job Object) is Windows only, same user; not a defence against a kernel exploit or an administrator | A | phase-01-design.md sections 14 and 15 |
| L-41 | The MP4 reader was fuzzed at exit (two targets, 30 minutes each, 173 million executions after one fix); not run continuously or in CI, and line coverage not measured | A | phase-01-exit-assessment.md section 11 |
| L-42 | The CPU limit acts slowly (7.7 s observed for a 2 s limit); the wall timeout is the dependable bound | A | section 15 |
| L-43 | A crashing worker may be recorded as timed out; either way the file is `unparseable` and kept | A | RR-5 |
| L-44 | Registry and named-pipe access from the worker are now tested and refused (`the_worker_cannot_use_the_registry_or_host_named_pipes`, with unsandboxed controls). Window objects and the clipboard are still untested | O | section 15; section 7 below |

## 5. Platform footprint and removal

| # | Limitation | Kind | Source |
|---|---|---|---|
| L-50 | Opening a library creates the AppContainer profile `pme.phase01.parser` (a registry mapping and a folder under `%LOCALAPPDATA%\Packages`) and a `sandbox\tool` folder in the library with an access entry for the container | O | this document |
| L-51 | `pme_remove_sandbox [library]...` removes the profile and the `sandbox` folders, checks first that each folder holds only the installed worker, and touches nothing else. It is not wired to an installer, because none exists | O | 25.K.1 |
| L-52 | The access entry is added with `icacls`, not through the security API | A | H11 |

## 6. Performance evidence

| # | Limitation | Kind | Source |
|---|---|---|---|
| L-60 | 01-A4 ran on one machine with a real selection at RD-S counts but about one third of RD-S bytes, library and sources on one laptop HDD | D | acceptance-phase-01.md J1, J3 |
| L-61 | The 300 to 500 MB video ingest threshold is relative to the disk for Phase 01 (Reviewer decision (c)); the absolute 10 s target of the PM profile was not met on this hardware | D | acceptance-phase-01.md section 4 |
| L-62 | No measurement with the network adapter disabled (N2) and no cold browse run (J5) | D | J4, J5 |
| L-63 | RD-M and the Large scenario were not run; RK-T02 is not retired for large libraries | O | phase-01-exit-assessment.md |
| L-64 | The import pipeline is sequential, one sandboxed process per MP4-family file | A | import-pipeline-v1.md section 4 |
| L-65 | Posture cost grows with the audit log (about 111 ms at 10,585 events) | A | browse-read-models-v1.md section 4 |

## 7. Schedule for the open (O) items (Reviewer request, 2026-12-04)

| # | Item | Scheduled in | Task |
|---|---|---|---|
| L-06, L-50, L-51 | Installer for the Windows desktop build, which creates the sandbox footprint on first use and runs `remove_sandbox` on uninstall | Phase 02, with the UI | 26.C |
| L-34 | Power-loss test of the write-once store and the Catalog (hard power-off of a virtual machine during import, then reconcile) | Phase 02, before the Device sync path writes on Android and Linux | 26.D |
| L-44 | Registry and named pipes: **done in the Phase 01 close-out**. Window objects and the clipboard: test with the Windows UI, when one exists | Phase 01 close-out (done); Phase 02 for the rest | 26.G |
| L-63 | RD-M and Large-scenario Catalog runs, and the Hub write-path benchmark that ADR-006 names | Phase 02 Hub on Linux | 26.E |

## 8. Consequences of the Phase 02 platform choice (Android and Linux)

The Reviewer set Phase 02 to assume Android and Linux. Several Phase 01 results are Windows-specific and do not carry over:

1. **Parser isolation** (`pme_sandbox`) uses AppContainer and Job Objects and compiles to nothing elsewhere. Android and Linux each need their own mechanism (for example a seccomp and namespace sandbox on Linux, an isolated service process on Android) and their own IS-1 to IS-9 tests **before any untrusted media is parsed there**. RK-S05 is open again for those platforms.
2. **The import pipeline** (`pme_import`) is Windows-only for the same reason and must be ported with the sandbox.
3. **The Original store** needs hard links. ext4 and f2fs support them, but Android's shared media storage is reached through MediaStore and scoped storage, not plain paths. Untested.
4. **RK-T01** (media-library access and background execution), re-scoped out of Phase 01, becomes a Phase 02 entry item for Android.
5. **The 01-A4 numbers** are from a Windows desktop on an HDD and say nothing about Android storage speed.