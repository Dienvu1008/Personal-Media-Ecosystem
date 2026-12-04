# Phase 01 exit assessment (task 25.K)

| Field | Value |
|---|---|
| Title | Phase 01 exit assessment (task 25.K) |
| Status | Draft. Reviewer decisions recorded in section 10 |
| Version | 0.1.0 |
| Last updated | 2026-12-04 |
| Linked requirements | [R19](../../.kiro/specs/personal-media-ecosystem/requirements.md) (19.1, 19.2, 19.11), [R24](../../.kiro/specs/personal-media-ecosystem/requirements.md) (24.6) |
| Criteria source | [roadmap.md](./roadmap.md) section 5.2 (Phase 01: deliverables, risks, acceptance and exit criteria), narrowed by the Reviewer decisions in [phase-01-design.md](./phase-01-design.md) sections 19, 21 and 23 |
| Related | [acceptance-phase-01.md](./acceptance-phase-01.md), [phase-01-limitations.md](./phase-01-limitations.md) |

## 1. Exit criteria

| Exit criterion (roadmap 5.2) | Status | Evidence |
|---|---|---|
| 01-A1 to 01-A5 pass | **Met**, with 01-A4 under the revised video threshold | 01-A1, A2, A3, A5 PASS on 10,500 real files; 01-A4 browse p95 4.27 ms, photo ingest p95 957 ms, video ingest ratio 1.61 against the limit 2.0 (acceptance-phase-01.md sections 4 and 7). The FAIL against the absolute 10 s is recorded |
| FF-001, FF-012, FF-016 A criteria pass, and the R criteria of INV-001, INV-012 and INV-016 are re-read against the implemented components | **Met**, with one wording difference | Section 2 |
| The Catalog benchmark results replace or confirm the Assumptions of RK-T02, and ADR-006 moves to a status the Reviewer records | **Partly met; Reviewer decision needed** | Section 4 |
| The posture display shows the library as single-copy and unreplicated | **Met** | `pme_browse` posture statements "Each Original is stored once, on this Device" and "No copy exists on another Device or disk", tested in `posture_is_honest_about_protection` and shown on the real library |

## 2. Invariant verification (Requirement 19.11)

| Invariant | R criterion (design) re-read against the code | A criterion (test) |
|---|---|---|
| INV-001 Indexing never modifies Originals | **Holds.** No component holds a write handle on an Original: the storage port has no overwrite, append or remove (`pme_storage`, S6); the importer opens sources and stored objects read-only; the parser worker receives one read-only handle and no path (`pme_sandbox`, H7); Catalog triggers refuse changes to Original records. **Wording difference:** the R criterion says derived content goes to separate Stored_Objects. In Phase 01 derived content (none is generated, T3; extracted metadata lives in `revision_metadata`) has a separate cache tree, `DerivedStore`, outside the Original address space and not registered as Stored_Objects. The intent, separation, holds | PASS: 9,237 of 9,237 Originals unchanged after indexing; open-for-write refused on all (01-A1); sources unchanged (01-A5) |
| INV-012 Equal hashes never merge assets | **Holds.** Phase 01 has no pairing rule at all, so none can merge on checksum. Every import commit creates a new asset; equal bytes share only the Stored_Object | PASS: 10,500 assets on 9,237 objects, 1,217 shared objects, no merge (01-A2) |
| INV-016 A committed asset has a Protection_Tier | **Holds.** The tier is written in the same transaction as the asset and its Original revision (`commit_import`, `insert_original`); the column is `NOT NULL` with a vocabulary check; the Rust type has no tier-less constructor | PASS: 0 assets without a tier on the real library; fault injection leaves no rows (01-A3) |

## 3. Deliverables (roadmap 5.2)

| Deliverable | Status |
|---|---|
| Device build of the Catalog and import path | **Delivered** as Rust crates (`pme_catalog`, `pme_storage`, `pme_mp4`, `pme_sandbox`, `pme_import`, `pme_browse`) for Windows. No application binary or UI (U2) |
| Reference dataset runs RD-S and RD-M | **RD-S counts run** on a real selection of about one third of RD-S bytes (D1). **RD-M not run** (no space; not required by the Reviewer's 01-A4 method) |
| UI technology and core decision confirmed or reopened (ADR-001, ADR-002) | **Reviewer decision needed.** ADR-001 (Flutter UI) cannot be confirmed: no UI was built. ADR-002: section 5 |
| Originals immutability mechanism (ADR-008) | **Implemented** as content addressing, write-once publish by hard link, no write path, verification, and read-only attribute as defence in depth. Limits L-30, L-31 |
| Asset and Replica model (ADR-007) | **Implemented**: Media_Asset, Media_Revision, Media_Component, Stored_Object, Replica, with the Replica state machine enforced by the database |
| Deduplication approach (ADR-016) | **Implemented** in the Phase 01 sense: identical bytes are stored once as one Stored_Object and never merge assets |
| Storage abstraction local driver (ADR-024) | **Implemented** as a subset of the port: Put, Get, Verify, Stat, Enumerate, Describe. Remove, Health and Authority_Epoch are not (S6, S7, S10) |

## 4. RK-T02 and ADR-006

**What the benchmark shows.** SQLite in WAL mode with one partial index serves the Small scenario on this machine: timeline page p95 4.27 ms at 10,500 assets on an HDD, re-import of 10,500 files in 21.9 s, posture about 111 ms. Write throughput was never the bottleneck during import; the disk was.

**What it does not show.** RK-T02 concerns Large libraries and FTS5 and sqlite-vec. Phase 01 used neither FTS5 nor sqlite-vec, and ran neither RD-M nor RD-L. The Small result confirms the Assumption only for Small.

**ADR-006** says itself that it stays `Proposed` until a benchmark of the Hub write path at the highest Library_Scenario and a test of a consistent Catalog revision both pass. Neither is Phase 01 work. **Recommendation:** keep ADR-006 `Proposed` with the Small result recorded, and keep RK-T02 open for Large, owned by the Hub phase. The Reviewer records the status.

## 5. ADR-002 reassessment (required by Policy B at Phase 01 exit)

| Point | Finding |
|---|---|
| Measured results | All Phase 01 components were built in Rust 1.98.0 and pass 93 tests plus the acceptance run. The binding spike gave a 1.4 µs synchronous and 171 µs asynchronous call (phase-01-rust-spike.md) |
| Compatibility | Windows desktop only was required and works, including AppContainer and Job Object control from Rust. The Flutter binding was spiked but not used by a product UI |
| Lock-in | The persistent contract is plain SQL (177 lines in three migrations) and documented file layouts, independent of Rust. `unsafe` code is confined to `pme_sandbox` (7 blocks) |
| Replacement cost | About 5,000 lines of product Rust (catalog 1,517, import 1,166, sandbox 551, storage 517, mp4 392, browse 285, acceptance harness 546) and 3,600 lines of tests. The SQL schema, the store layout and the test designs would carry over to another language |
| Open | The binding to a UI, mobile platforms and background execution were out of scope, so the cost of Rust there is unmeasured |

**Options for the Reviewer:** (A) accept ADR-002 for the shared core on Windows desktop and keep the UI binding provisional until a UI exists; (B) keep ADR-002 `Proposed` until the first phase with a UI and a second platform; (C) reopen it. The agent recommends (A) or (B); the evidence gives no reason for (C).

## 6. Phase 01 risks

| Risk | Disposition at entry | Status at exit |
|---|---|---|
| RK-T01 core cannot reach media, background or native APIs | Mitigation (spike) | Windows desktop: met (R1, R2). Mobile and background: re-scoped to later phases (section 19). **Remains open** for those platforms |
| RK-T02 SQLite does not scale to Large | Verification (01-A4, exit) | Confirmed for Small only (section 4). **Remains open** for Large |
| RK-T08 a decoder is missing for a format | Phase 01, Phase 06 | Mitigation in place: the file is always kept, a placeholder is shown, and the metadata status records `unsupported` or `file-time-only` (L-11, L-12). **Remains open** for preview quality |
| RK-S05 parser exploit runs code in the process | Mitigation then verification; isolation before parsing; fuzzing before exit; residual acceptance separate | Isolation done and tested (IS-1 to IS-9, plus registry and named pipes; real B1 reader in the real sandbox on 82 and 222 real files). **Coverage-guided fuzzing done at exit** (section 11): one defect found and fixed, then 173 million clean executions. Retired for Windows desktop; open again for Android and Linux (phase-01-limitations.md section 8). Residual acceptance stays a separate Reviewer decision |
| RK-P05 Hub blocked by firewall or sleep | Phase 01, later | Not applicable: no Hub in Phase 01. **Deferred** to Phase 02 |
| RK-C04 Blueprint not validated by an implementation | Acknowledgment with scope restriction | Partly retired for the Phase 01 slice: the domain model, schema rules, storage port, isolation design and test designs were implemented and held. Gaps found and fixed along the way are recorded (role `video`, unknown duration, AppContainer creation race, MP4 fragments) |
| RK-C03 roadmap ratings and ordering are Assumptions | Verification at exit (re-read at each phase boundary) | Re-read below (section 6.1). The order still holds; four items left Phase 01 and need a place in a later phase |

### 6.1 RK-C03 re-read of the roadmap at the Phase 01 boundary

1. **Order.** Nothing in Phase 01 contradicts the order: Phase 02 (Device sync, controlled ingestion, Protection_Receipt, Interim_Backup) builds on a Catalog, a write-once store and an ingest gate, which now exist.
2. **Items that left Phase 01** by Reviewer decision and have no phase yet: a user interface (U2), revision creation (part of the original 01-A4), photo EXIF (P3) and generated thumbnails (T3). A Device that syncs in Phase 02 will need at least a UI, so the UI and revision creation are likely Phase 02 prerequisites. This is a reading, not a decision.
3. **Platform order.** Phase 01 is Windows desktop only; the roadmap places other platforms in Phase 05. Mobile media access and background execution (RK-T01) therefore stay unverified until then, while Phase 02 names Device sync. The Reviewer should confirm which Device platform Phase 02 assumes.
4. **Complexity rating.** Phase 01 is rated L (A-RP01, confidence Medium). The narrowed slice was delivered; no measurement of effort exists, so the rating stays an Assumption.

## 7. Residual risks RR-1 to RR-15 (phase-01-design.md section 21)

| RR | Now |
|---|---|
| RR-1 deep fuzzing deferred | **Closed**: fuzzed at exit (section 11) |
| RR-2 isolation shown only with a stand-in worker | **Closed in part**: the real B1 reader ran in the real sandbox on 82 (25.H) and 222 (25.J) real MP4-family files; hostile real-world files not tested |
| RR-3 Windows-only, same-user isolation | Open by scope (L-40) |
| RR-4 slow CPU limit | Open; the wall timeout is in product code (L-42) |
| RR-5 crash recorded as timeout | Open (L-43) |
| RR-6 rotation not read | Open (L-17) |
| RR-7 display versus coded size | Open (L-16) |
| RR-8 fragmented MP4 duration | Open, reported as unknown (L-14) |
| RR-9 container creation time quality | Open, labelled (L-15) |
| RR-10 limited B1 corpus | Improved: 536 files in the B1 evaluation, then 82 and 222 more in 25.H and 25.J; still one collection |
| RR-11 hand-written parser maintenance | Open (section 5) |
| RR-12 mobile, Linux, macOS, background | Open by scope (L-01, L-02) |
| RR-13 01-A4 not run | **Closed**: run in 25.J |
| RR-14 AppContainer on hosted CI observed once | **Closed**: the sandbox tests have passed in every CI run since 25.H |
| RR-15 cargokit build flake | Not seen again; no Flutter build in CI. Open |

## 8. Decisions needed from the Reviewer to close Phase 01

1. **Phase 01 exit:** PASS, conditional PASS, or FAIL. The agent does not declare it.
2. **ADR-002**: option A, B or C (section 5).
3. **ADR-006 and RK-T02**: record the status (recommendation: ADR-006 stays `Proposed`, RK-T02 open for Large).
4. **ADR-001**: stays `Proposed` until a UI is built, or other.
5. **RK-S05**: run coverage-guided fuzzing of `pme_mp4` before exit, or accept the residual risk with the smoke test, or defer to a named phase.
6. **RK-C03**: place the four items that left Phase 01 (section 6.1) in later phases, or confirm that they stay unplaced for now.
7. **Limitations of type O** in phase-01-limitations.md (L-06, L-34, L-44, L-50, L-51, L-63): accept as known, or schedule.

## 9. Agent's recommendation

The Phase 01 slice meets its acceptance criteria on the narrowed scope, the three invariants hold in design and in test, and the known gaps are written down. The agent recommends a **conditional PASS**, with the conditions being the Reviewer's answers to items 2 to 6 of section 8, and in particular a recorded decision on fuzzing (RK-S05), which is the one Phase 01 obligation that was deferred rather than done.

## 10. Reviewer decisions (2026-12-04)

| # | Question | Decision |
|---|---|---|
| 1 | Phase 01 exit | **Conditional PASS**, as recommended; the conditions are items 2 to 6 |
| 2 | ADR-002 | **Option A**: Accepted for the shared core on Windows desktop; UI binding and other platforms provisional. ADR-002 and the ADR index are updated |
| 3 | ADR-006 and RK-T02 | ADR-006 stays `Proposed` with the Small result recorded; RK-T02 open for Large |
| 4 | ADR-001 | Stays `Proposed` until a UI is built |
| 5 | RK-S05 fuzzing | **Run coverage-guided fuzzing of `pme_mp4` now.** Result in section 11 |
| 6 | RK-C03 | **UI and revision creation are Phase 02 prerequisites. Phase 02 may assume Android and Linux** |
| 7 | Open limitations | **Schedule them**: [phase-01-limitations.md](./phase-01-limitations.md) sections 7 and 8 |

## 11. Coverage-guided fuzzing of `pme_mp4` (decision 5)

| Item | Value |
|---|---|
| Tool | cargo-fuzz 0.13.1 with libFuzzer, nightly Rust, AddressSanitizer (MSVC runtime), Windows 11 |
| Code | [`core/pme_mp4/fuzz`](../../core/pme_mp4/fuzz): a separate workspace, not part of the core build |
| Targets | `parse_moov` (bytes as a `moov` body) and `read_from` (bytes as a whole file through the seekable path the sandbox worker uses) |
| Checks beyond "no crash, no hang" | A duration of 0 is never reported; a creation time of 0 is never reported; width and height are set together |
| Seeds | 145 `moov` boxes and 145 header-only skeletons (`ftyp` and `moov`, no media data) cut read-only from real files of the Reviewer's collection, one group per brand, extension and metadata shape. The corpus is git-ignored and stays on this machine |
| Limits per input | 256 KB maximum length, 5 s timeout, 2 GB memory |

**Run 1 found a defect within seconds in both targets.** A non-zero duration shorter than 1 ms (for example 1 tick at timescale 90,000) was rounded down and reported as 0 ms, which breaks the rule fixed for E3 (a duration is a positive number or unknown). **Fix:** durations are rounded up to whole milliseconds (`div_ceil`), so a non-zero stored duration is reported as at least 1 ms. Regression assertions were added to `zero_or_all_ones_duration_is_unknown_not_zero`. The change can raise a reported duration by at most 1 ms. Libraries imported before the fix can hold such zero values only for sub-millisecond videos; none was seen in 25.J.

**Run 2, after the fix (30 minutes per target, run in parallel):**

| Target | Executions | Rate | Corpus grown by | Coverage counters at 7 min and at 30 min | Findings |
|---|---|---|---|---|---|
| `parse_moov` | 79,704,487 | 44,255 per s | 1,724 inputs | 122 and 122 | **none** |
| `read_from` | 93,696,691 | 52,024 per s | 1,264 inputs | 136 to 138 and 138 | **none** |

Slowest input under 1 s; peak memory 1,026 MB and 582 MB (most of it the sanitizer's own bookkeeping). Coverage stopped growing early, which fits a small reader (about 160 lines of parsing code).

**Limits.** Line coverage was not measured (`llvm-tools` is not installed). 30 minutes per target is a first campaign, not a continuous one. Only `pme_mp4` was fuzzed; the worker's protocol parser is tested by unit tests only. The fuzz targets are not run in CI, because they need a nightly toolchain.