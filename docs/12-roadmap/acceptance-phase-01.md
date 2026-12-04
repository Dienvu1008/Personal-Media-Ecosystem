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

## 3. Dataset as run

| Item | Value |
|---|---|
| Files | 10,500: 10,000 photos (`jpg` 9,849, `png` 53, `jpeg` 50, `bmp` 29, `gif` 18, `webp` 1) and 500 videos (`avi` 220, `mp4` 212, `mpg` 39, `mov` 9, `mkv` 8, `flv` 6, `webm` 5, `3gp` 1) |
| Size | 81.84 GB of source files in 159 folders; 77.34 GB stored, because 1,217 objects are shared by 2,480 assets with equal bytes |
| Selection list | SHA-256 `a867b5cb0df0b2ecb2c209866892b452a40d2be66310ee176536ada95086f224` (list kept outside the repository) |
| Difference from RD-S | Same counts as RD-S, about one third of its bytes (RD-S is sized at about 250 GB). Photos average 1.9 MB, not 5 MB. The video mix is whatever the collection holds |

## 4. Results

The run took two parts. Part 1 (import, re-import, reconcile, 01-A2, 01-A3, 01-A1) ran for 8,467 s and was then stopped from outside while the agent's session was interrupted, before 01-A4 browse and 01-A5. Part 2 repeated only the read-only checks on the same library with `phase01_acceptance --checks` (3,010 s). Part 2 takes the "before" size and modified time of each source from the record the importer made while reading it, and the hash it computed then.

| Criterion | Result | Evidence |
|---|---|---|
| **01-A1** checksums unchanged by indexing; open-for-write refused | **PASS** | After the import, a full re-import and a reconcile, all 9,237 stored Originals were re-hashed: 0 mismatched, 0 missing (2,431 s). An open-for-write call was refused on 9,237 of 9,237 Original files. The sandboxed indexer receives only a read-only handle and no path (pme_sandbox tests). The refusal on the files comes from the read-only attribute, which the owner can clear (phase-01-design.md section 11) |
| **01-A2** equal checksums give separate assets | **PASS** | 10,500 files imported gave 10,500 assets and 9,237 stored objects. 1,217 objects are shared by 2,480 assets; none was merged. The synthetic test `equal_bytes_are_separate_assets_sharing_one_object` and the catalog tests T-ID1 also pass |
| **01-A3** failed tier assignment does not commit; no asset without a tier | **PASS** | On the real library: 0 assets without a valid tier, 0 assets without an Original, 0 integrity violations. The fault-injection tests (`failed_commit_leaves_nothing_behind`, `a_fault_at_the_last_step_rolls_back_every_table`) and the `NOT NULL` tier column pass |
| **01-A4** import and browse at RD-S counts, p95 targets | **PASS under the revised video threshold of section 7** (FAIL against the original absolute 10 s) | See the table below and section 7 |
| **01-A5** sources byte-identical | **PASS** | 10,500 of 10,500 selected sources re-hashed after both parts: all equal to the hash taken during import, with unchanged size and modified time; 0 changed, 0 unreadable (100% of files, not a sample) |

### 01-A4 detail

| Operation | Threshold | Measured | Verdict |
|---|---|---|---|
| Browse: page of 100, warm, 1,000 requests at random pages after 200 warm-up requests | p95 at most 300 ms | p50 3.18 ms, **p95 4.27 ms**, max 7.19 ms (105 pages, 10,500 items) | PASS |
| Ingest, photos (all 10,000) | p95 at most 2 s | p50 291 ms, **p95 957 ms**, max 5,657 ms | PASS |
| Ingest, photos of at least 4 MB (1,966) | p95 at most 2 s (informative) | p50 410 ms, p95 1,331 ms | within |
| Ingest, videos of 300 to 500 MB (20) | Original: p95 at most 10 s. Revised (section 7): p95 at most 2.0 times the p95 of a plain copy of the same files on the same disks | p50 13,367 ms, **p95 16,151 ms**, max 18,992 ms; ratio to the plain-copy p95 (10,029 ms) **1.61** | Original: FAIL (1.6 times). **Revised: PASS** |
| Ingest, other videos (480, under 300 MB) | none | p50 2,315 ms, p95 8,696 ms | reported |
| Import overall | none | 10,500 files, 81.84 GB in 5,973 s (13.7 MB/s of source) | reported |
| Re-import of the same selection | none | 0 imported, 10,500 already imported, 21.9 s | reported |
| Posture | none | p50 111 ms, max 118 ms (10,585 audit events) | reported |

Network (N2): no dependency or product source uses the network (section 1, J4). Revision creation: out of Phase 01 scope (phase-01-design.md section 23). Cold browse run: skipped (J5). One observation instead: the first full listing of all 105 pages after the long run took about 58 s, with the Catalog not in the file cache; this is not a measured page time.

### Diagnosis of the video result (not a gated measurement)

The same 20 videos, measured again right after part 2:

| Setup | p50 | p95 | max |
|---|---|---|---|
| Importer, source on D (HDD), library on D (the gated run) | 13.4 s | 16.2 s | 19.0 s |
| Importer, source on D (HDD), library on C (SSD) | 6.2 s | 10.8 s | 15.2 s |
| Plain file copy, D to D, no hashing and no read-back | 7.5 s | 10.0 s | 11.0 s |

On this disk a plain copy of a 300 to 500 MB file already takes about 10 s at p95, so the 10 s threshold cannot be met on the D drive by any design that copies the bytes. The importer costs about 1.6 times a plain copy because it also reads the staged copy back and hashes it (decision S3 of storage-driver-v1). With the library on the SSD it comes within 8% of the threshold. The threshold comes from the PM profile, whose disk is assumed to do 150 MB/s (HT-2); this HDD delivers far less. The source of the threshold is a Low-confidence judgment (A-SB01).

## 5. Limits of this evidence

1. One machine, one dataset from one collection; counts match RD-S but bytes are about a third.
2. The library shares the HDD with its sources (J3), the slow case.
3. Network on during the run (N2); no measurement with the adapter disabled.
4. No cold browse measurement (J5).
5. Ingest timings are per file in a sequential run; the file cache state of each source was not controlled (most sources had not been read recently; RAM is 15.8 GB against 81.84 GB of sources).
6. Part 1 was stopped from outside before its last two checks; part 2 used the importer's recorded size, time and hash as the "before" values for 01-A5, and did not see the sources before the import began.
7. The diagnostic runs happened after part 2 had just read every source, so some of those files may have been in the file cache.
8. The scratch library (77 GB on drive D) still exists for review.

## 6. Status

Task 25.J ran. 01-A1, 01-A2, 01-A3 and 01-A5 pass. 01-A4 passes under the revised video threshold of section 7 and fails against the original absolute 10 s, which is recorded. The scratch library was deleted on 2026-12-04 at the Reviewer's request.

## 7. Revised video ingest threshold (Reviewer decision (c), 2026-12-04)

The Reviewer chose to change the threshold to fit the actual reference hardware, with a reason.

**Threshold for Phase 01.** On the reference machine, the p95 ingest time of the 300 to 500 MB video sample must be at most **2.0 times the p95 of a plain file copy of the same files between the same disks**, measured in the same session.

**Reason.**
1. A plain copy of these files on this disk already takes 10.0 s at p95 (section 4), so the absolute 10 s cannot be met here by any design that copies the bytes. The absolute value came from the PM profile, which assumes a 150 MB/s disk (HT-2), and is a Low-confidence judgment (A-SB01).
2. A plain copy reads the source once and writes once. Put reads the source once, writes once and reads the staged copy back once (S3), so about 1.5 times a copy is the cost of the integrity design itself. The factor 2.0 leaves room for hashing, the Catalog commit and the sandboxed metadata worker, and still fails a design that adds a further full pass over the bytes.
3. A relative threshold measures the importer, not the disk, so it carries over to other hardware.

**Result.** 16,151 ms against a plain-copy p95 of 10,029 ms: ratio **1.61**, **PASS**. The plain-copy baseline was measured after part 2, when some files may have been in the file cache; a faster baseline makes the ratio larger, so this can only make the check stricter.

**What stays.** The absolute 10 s at p95 for a 400 MB video remains the target for hardware that meets the PM profile, and is to be re-measured there (for example in Phase 02 on the Hub). The original FAIL against it is part of the record (L-61).