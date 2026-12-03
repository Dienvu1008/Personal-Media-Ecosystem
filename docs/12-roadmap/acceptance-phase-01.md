# Phase 01 acceptance tests 01-A1 to 01-A5 (task 25.J)

| Field | Value |
|---|---|
| Title | Phase 01 acceptance tests 01-A1 to 01-A5 (task 25.J) |
| Status | Draft |
| Version | 0.1.0 |
| Last updated | 2026-12-03 |
| Linked requirements | [R19](../../.kiro/specs/personal-media-ecosystem/requirements.md) (19.1, 19.2, 19.11), [R24](../../.kiro/specs/personal-media-ecosystem/requirements.md) (24.6) |
| Criteria source | [roadmap.md](./roadmap.md) section 5.2 (01-A1 to 01-A5); method of 01-A4 in [phase-01-design.md](./phase-01-design.md) section 12, approved with RD-S; scope changes in section 23 |
| Harness | `core/pme_acceptance` (binary `phase01_acceptance`) on the real import path `Importer::import_files`, read model `pme_browse::Library` |

## 1. Method decisions (written before the run)

| # | Decision | Reason |
|---|---|---|
| J1 | **Dataset D1**: real files from the Reviewer's media folder, read-only. 10,000 photos of at least 300 KB, 20 videos of 300 to 500 MB (the video ingest sample), 480 videos under 300 MB. Folders already read by the 25.H smoke run, and folders with more non-media than media files (source trees, build output), are excluded. Order: SHA-256 of the path text, first N | Reviewer decision D1. The RD-S size of about 250 GB does not fit: the source plus the library would need about 500 GB, and the largest free space is 162 GB |
| J2 | **Selection by file list, not by folder.** Whole folders could not reach 500 videos within the space: the collection's videos average 418 MB. `Importer::import_files` was added; it shares every step after discovery with `import_folder`, and a test covers it | Exact counts within the space |
| J3 | **Library on drive D**, the same disk as the sources (a 5,400 rpm-class laptop HDD). Reading the source, writing the Original and reading it back all use one disk | As proposed with D1; it is also the slower, more conservative case |
| J4 | **Network: N2.** The run happens with the network on. The evidence that nothing uses the network is: the 28 normal dependencies of the workspace include no network crate; no product source uses `std::net` or a socket API (only sandbox test code does); the parser worker runs in an AppContainer without network capability, and IS-3 shows its loopback connection refused | Reviewer decision N2. Disabling the adapter needs administrator rights |
| J5 | **No cold browse run.** The method asks for one cold run after a restart, without a gate. It is skipped: a restart cannot be done from the agent's session, and Windows offers no way to drop the file cache without administrator tools | Reviewer decision |
| J6 | **Ingest timing** is the wall time per file inside the importer, from the first read of the source to the Catalog commit (Put, read-back, verification, sandboxed metadata, commit). Photos are compared with the 2 s threshold; the 300 to 500 MB videos with the 10 s threshold set for a 400 MB video. Other videos are reported without a gate | Approved operation 1. The threshold for video names 400 MB; the sample covers 300 to 500 MB |
| J7 | **Browse timing**: one page of 100 timeline items from `pme_browse`, 200 untimed warm-up requests at random pages, then 1,000 timed requests at random pages; p95 at rank ceil(0.95 n); threshold 300 ms | Approved operation 2; U2 (no UI) |
| J8 | **01-A1**: after the import, a second import run and a reconcile (the "indexing run"), every stored Original is re-hashed and compared with its address, and an open-for-write call is attempted on every Original file | Criterion text |
| J9 | **01-A5**: before the import, only size and modified time are recorded (reading the sources first would put them in the file cache and distort the ingest timing). After everything, every selected source is re-hashed and compared with the hash the importer computed while reading it, and size and modified time are compared with the first record. This checks 100% of files, not a sample | Criterion text |
| J10 | **01-A2 and 01-A3** are checked on the real library by queries, and by the synthetic tests that already exist (fault injection for 01-A3; N-tuples of equal bytes for 01-A2) | The real dataset may not contain equal-byte files at different paths, and a tier failure cannot be injected into a real run |
| J11 | **Only aggregates are recorded.** No path or file name of the Reviewer's files appears in the repository. The selection list stays outside the repository; its SHA-256 is recorded | Privacy |

## 2. Reference hardware

| Item | Value |
|---|---|
| CPU | 12th Gen Intel Core i5-12400F, 6 cores, 12 threads |
| RAM | 15.8 GB |
| OS | Windows 11 Pro, build 26300 |
| Source and library disk | Drive D: Seagate ST1750LM000 HN-M171RAD, 1.75 TB, HDD, SATA, NTFS |
| Build | Rust 1.98.0, release profile |

## 3. Status

Method written. The run and its results follow.
