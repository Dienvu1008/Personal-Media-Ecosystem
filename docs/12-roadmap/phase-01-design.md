# Phase 01 Design Constraints, Parser Isolation and Test Designs

| Field | Value |
|---|---|
| Title | Phase 01 Design Constraints, Parser Isolation and Test Designs |
| Status | Draft |
| Version | 0.2.0 |
| Last updated | 2026-11-30 |
| Linked requirements | [R19](../../.kiro/specs/personal-media-ecosystem/requirements.md) (19.1, 19.2, 19.11), [R15](../../.kiro/specs/personal-media-ecosystem/requirements.md) (15.1), [R24](../../.kiro/specs/personal-media-ecosystem/requirements.md) (24.6) |

## 1. Purpose and status

This document holds the Phase 01 entry-gate artifacts that the [pragmatic readiness proposal](../10-validation/phase-01-pragmatic-readiness.md) section 14 lists as "needs new evidence". It writes designs and test designs. It contains no product code. Status of each artifact is stated honestly in section 8.

Authority: the Reviewer authorized Phase 01 under scoped D-10 (Option A) on 2026-11-30. The historical NOT READY verdict under R24.6 is unchanged. The entry gate is **not** declared passed (section 8).

## 2. Scope and exclusions (gate item 7)

Phase 01 is a single-Device, Mode A local media foundation: import a folder, build a local Catalog, preserve Originals, browse.

Excluded, with no code and no stubs: network services, Hub, synchronization, pairing, Device cleanup, backup and recovery, replication, failover and fencing, cloud storage, AI, search index, face recognition, encryption and Vault, multi-platform beyond the first platform, distributed health monitoring. The posture display states: single-copy, unreplicated, library not encrypted by the application.

## 3. Single-writer ownership (gate item 4)

One process (the application) owns every write to the Catalog and to the object store. The Catalog is reached only through one repository interface. Read models never write. The parser worker (section 5) has no handle to the Catalog or the object store. Evidence: the platform spike shows a second concurrent SQLite writer is refused ("database is locked") in WAL mode, so a second process cannot silently become a second writer. This is a design statement (LEVEL 1); the enforcement test is T-SW in section 6.

## 4. Schema version and boundary caveats (gate items 5 and 9)

1. The Catalog carries `schema_version` (MAJOR.MINOR) from its first migration, stored in the database and exposed as one constant, with a change-log file. Rule source: [offline-versioning-migration](../05-synchronization/offline-versioning-migration.md) section 4.
2. The five-aggregate shape of ADR-007 (Proposed, working-model constraint approved) is kept: Media_Asset, Media_Revision, Media_Component, Stored_Object, Replica. Adding or repairing a Replica never changes an Asset or Revision.
3. Equal checksums alone never merge two Media_Assets (INV-012). Equal bytes give one Stored_Object and two Assets unless a pairing rule or user confirmation relates them.
4. Originals are content-addressed, write-once objects (ADR-008, Proposed, working-model constraint approved). No operation in the storage port overwrites or deletes an Original. Derived content lives in a separate tree and cannot share an address space with Originals.
5. File names are never identity: the platform spike observed that names differing only by case collide on NTFS.
6. Neither constraint 2 nor 4 precludes the later Recovery_Point or epoch designs (RD-05 stays open and deferred to Phase 03).

## 5. Parser isolation design (RK-S05, gate item 3)

Threat: a malformed image or video exploits a decoder and runs code in the application process (threat model TM-A4). Phase 01 holds no key material, so the loss to protect is Original integrity, Catalog integrity and the user's other files.

**Boundary.** All decoding and metadata extraction runs in a separate **parser worker process**. The application process never decodes untrusted bytes.

| Control | Design | Evidence class |
|---|---|---|
| Process separation | Worker is a separate OS process started per file or per small batch, never a thread or in-process library call | Test IS-1 |
| Least capability | Worker receives one input path, opens it read-only, and has no handle to the Catalog, the object store or the audit log. Working directory is a private temp directory | Tests IS-2, IS-3 |
| Resource limits | Windows Job Object with kill-on-job-close, a memory ceiling, an active-process limit of 1 (no child spawn), and a CPU time limit; plus a wall-clock timeout enforced by the parent. Spike result: Job Object creation and parent-enforced kill both work | Tests IS-4, IS-5 |
| Bounded output | Worker writes one JSON document to stdout; the parent caps its size and validates it against a schema before any value reaches the Catalog. Anything else is discarded | Test IS-6 |
| Failure semantics | Crash, timeout, oversize or invalid output marks the file `unparseable` with a reason in the import report. The file is still preserved as an Original. A parser failure never fails the whole import and never deletes a file | Test IS-7 |
| Source protection | The worker cannot write to the source folder: the parent opens nothing for write there, and the worker runs with the source readable only | Test IS-8 |

**Known limits to be reported, not hidden:** (a) Job Objects do not block network access; network isolation needs AppContainer or a firewall rule and is **not** claimed in Phase 01; (b) the same OS user runs both processes, so this reduces blast radius but is not a privilege boundary against a determined exploit; (c) video metadata needs a parser choice: `ffprobe` is not on PATH in the spike environment, so the video parser and its packaging are an open implementation decision.

**Gate rule (approved with D-09/RK-S05):** the import path that parses untrusted media is not enabled until IS-1 to IS-8 pass. Fuzzing and the report of remaining limitations are Phase 01 exit obligations. Residual-risk acceptance remains a separate Reviewer decision.

## 6. Executable test designs (gate item 2, LEVEL 1)

Each design names a property a machine can run once code exists. Property-based generators are used where the input space is large.

| ID | Property | Generator or fixture | Pass condition | Maps to |
|---|---|---|---|---|
| T-OR1 | Import never modifies sources | Random trees of files with random bytes, names, nesting, mtimes | After import: every source file has identical bytes, size and mtime | 01-A1, 01-A5, INV-001 |
| T-OR2 | Import failure never damages sources | Same trees with injected faults (read error, full disk, kill) | Sources identical after the fault | 01-A5 |
| T-OR3 | Originals cannot be overwritten | Attempt write-open, overwrite, delete and rename of a stored Original through the port and directly | Port returns an error; direct write-open refused; verification detects any tampering | 01-A1, ADR-008 |
| T-OR4 | Derived content cannot reach Original addresses | Generate derived artifacts with colliding names | No derived write lands in the Originals tree | ADR-008 |
| T-ID1 | Equal checksum never merges Assets | Pairs and N-tuples of files with equal bytes and random distinct names, folders, mtimes | Count(Assets) = count(files); count(Stored_Objects) = count(distinct hashes) | 01-A2, INV-012 |
| T-ID2 | Identity is stable across restart | Import, restart, re-import the same folder | Same Asset ids; no duplicates; no changed rows | stability |
| T-ID3 | Ambiguous sidecars stay unattached | Sidecars with missing or ambiguous targets | Sidecar stored, unattached, not deleted, not merged | C-02 guardrail |
| T-TX1 | Tier assignment is inside the commit | Fault injection that fails tier assignment | Zero Asset rows committed; query for Assets without a tier returns zero | 01-A3, INV-016 |
| T-CR1..4 | Crash and restart | Kill at: after object write before commit; mid-transaction; after commit before audit append; during metadata extraction | Restart leaves a consistent Catalog; orphan objects are detected and quarantined, never deleted; re-running import converges to the same state | crash safety |
| T-RR1 | Re-import is idempotent | Run import twice, and with a changed file | No duplicate rows; changed file handled as a new object under its new hash | import correctness |
| T-SW | Single writer | Second process opens the Catalog and tries to write | Second writer refused; no corruption | gate item 4 |
| T-AU1 | Audit is append-only | Attempt truncate or edit through the audit interface | Interface offers no such operation; hash chain or sequence check detects out-of-band edits | audit |
| T-PF1 | Benchmark harness | RD-S reference dataset (10,000 photos, 500 videos) | Measured inputs and p95 recorded with hardware; target compared or gap recorded | 01-A4 |

## 7. Platform spike result (RK-T01, non-Rust part)

Script: [`spikes/platform-windows/fs_capability_spike.py`](../../spikes/platform-windows/fs_capability_spike.py), run on Windows (NTFS), Python 3.14, 2026-11-30. 13 of 14 probes passed.

| Finding | Consequence for Phase 01 |
|---|---|
| Discovery works for unicode names and paths over 260 characters when the extended-length prefix is used | The importer must use extended-length paths |
| Names differing only by case collide | Identity never uses file names |
| Read-only attribute refuses write-open, but the owner can clear it | The attribute is defence in depth only; INV-001 is enforced by the port (exclusive create, no overwrite API) plus verification |
| NTFS deny-write ACE refuses write-open, owner can remove it | Optional extra layer, not a boundary against the same user |
| Exclusive create refuses overwrite of an existing address | Basis of the write-once store |
| SQLite WAL on NTFS refuses a second writer; an uncommitted transaction disappears after a hard kill | Supports the single-writer model and crash-safe commits |
| fsync plus atomic replace works | Basis of atomic publish |
| EXIF readable (Pillow) | Photo metadata path is feasible |
| **`ffprobe` not available** | **FAIL.** Video metadata needs a decision on a bundled parser |
| Child process can be time-limited and killed; Job Object creatable | Parser worker controls are feasible |

**What this spike does not show:** it does not test the Rust core, the FFI binding or Flutter media access. The RK-T01 entry prerequisite is therefore **only partly met**: the language-independent filesystem and isolation capabilities are confirmed; the binding spike waits for the ADR-002 decision ([adr-002-policy-decision](../10-validation/adr-002-policy-decision.md)). The Windows-first recommendation stays provisional.

## 8. Entry-gate status of Task 25 (superseded by section 13; kept as the earlier record)

| # | Gate item | Status |
|---|---|---|
| 1 | 01-A1..A5 defined; 01-A4 target corrected | Open. 01-A4 still lacks a defined p95 target (J-03 arm, D-38) |
| 2 | Executable test designs | **Written** (section 6). Not yet runnable: no code exists |
| 3 | Parser isolation design | **Written** (section 5). Isolation tests IS-1..IS-8 not yet run. Import path stays disabled until they pass |
| 4 | Single-writer model | **Written** (section 3). Test T-SW not yet run |
| 5 | Schema version rule | **Written** (section 4). Not yet implemented |
| 6 | Six risk dispositions | **Recorded** by the Reviewer 2026-11-30 ([remediation plan](../10-validation/reviewer-remediation-plan.md)). Mitigations not yet completed; no residual risk accepted |
| 7 | Exclusions | **Written** (section 2) |
| 8 | No unresolved safety blocker; hygiene | Hygiene D-20b and D-20 done. **Blocker open: ADR-002 undecided** |
| 9 | RD-05 boundary caveats | **Written** (section 4) |
| 10 | Reviewer approval of the gate | D-10 Option A recorded. Gate status: **NOT PASSED** until items 1, 3 (tests run), and 8 close |

**Consequence:** non-Rust preparation may continue. Rust-core and Rust-dependent code may not be written until the Reviewer chooses Policy A or Policy B for ADR-002.

## 9. Video capability for Phase 01 (proposal, pending Reviewer approval)

Two capabilities are separated, as the Reviewer directed.

**A. Video import and Original preservation.** Needs no parser. A video file is discovered, hashed, stored write-once and cataloged like any other Original. Catalog fields come from the file system (name, size, modified time) and the hash. This is fully supported without any video dependency and satisfies INV-001, INV-012 and 01-A1 to 01-A3, 01-A5 for videos.

**B. Container metadata and preview.** Duration, capture time inside the container, resolution and a poster frame need a container parser or a decoder. The roadmap's Phase 01 criteria name no video preview or video metadata requirement: 01-A4 counts 500 videos in the dataset, and browse must list them. The product walk-through of Task 25 lists "metadata is extracted", which for videos is not defined.

**Proposed minimum for Phase 01:** A in full. For B, videos show a generic placeholder and file-system metadata, labelled "from file time" and not as capture time. No video parser dependency in Phase 01.

**Options if the Reviewer wants B in Phase 01** (none implemented, none approved):

| Option | What it is | Assessment |
|---|---|---|
| B1 | A pure-Rust MP4/MOV box reader that reads only header boxes (duration, creation time, dimensions) inside the isolated worker | Memory-safe language lowers the exploit surface; covers MP4 and MOV only; no preview frame. Needs a crate choice and its own fuzzing |
| B2 | `ffprobe` from FFmpeg, run only inside the isolated worker | Broad format coverage. Open points below |
| B3 | Platform media APIs (Windows Media Foundation or shell properties) | Reuses the OS codecs, but ties behavior to the platform and runs OS decoders on untrusted input |

**`ffprobe` evaluation points (all Unverified until each is researched with a primary source; none is claimed here):**

1. **Distribution and licence.** FFmpeg can be built under LGPL or GPL depending on configuration. The exact binary build to ship, its licence terms and its source-offer obligations must be identified before any bundling. Not researched.
2. **Security.** `ffprobe` is a large C codebase that parses untrusted containers; it must run only inside the isolation boundary of section 5, and the isolation must be verified first (section 10). Its vulnerability history was not reviewed in this task.
3. **Update management.** A bundled binary needs an owner for security updates and a rebuild or replacement path.
4. **Packaging.** A Windows build is feasible; each further platform needs its own build or system dependency.

**Recommendation:** do not add `ffprobe`. Choose A plus the filesystem-metadata display. Decide B (B1 favoured on risk, not yet evaluated) only if the Reviewer wants container metadata in Phase 01. **No dependency is added until approved.**

## 10. Parser isolation review against the Windows findings

IS-1 to IS-8 (section 5) are reviewed against the spike results. A Windows Job Object is **not** a complete sandbox.

| Aspect | What the Job Object gives (shown in the spikes) | What it does not give | Status of the matching test |
|---|---|---|---|
| Process lifecycle | Kill-on-close, active-process limit (a grandchild was blocked), parent timeout and kill | Nothing about what the process may touch | IS-4, IS-5: mechanisms exist and passed in the Rust spike; not yet run against a real parser worker |
| Resource limits | Per-process memory ceiling, CPU limits (configured in the spike) | The memory limit itself was configured, **not yet tested to trigger** | IS-4: add a test that a worker exceeding the ceiling is killed |
| Filesystem access | None | A same-user process can read and write every file the user can, including the source folder, the object store and the Catalog | **IS-2, IS-3, IS-8 are not satisfied by a Job Object.** They need a different mechanism |
| Network access | None | A same-user worker can open sockets | **Not satisfied.** No network restriction is claimed |
| Privilege separation | None | Same user, same integrity level | **Not satisfied** |
| Malformed media handling | n/a | n/a | IS-6, IS-7 are application-level (bounded output, schema check, failure becomes `unparseable`) and testable without OS isolation |

**Conclusion.** With a same-user process and a Job Object, parser isolation would give lifecycle and resource control only. A compromised worker could still read the user's files, overwrite sources or the object store, and use the network. That is not acceptable for the stated goal (INV-001).

**Proposed stronger mechanism (not implemented, to be verified by a spike before the parser path is enabled):** run the worker as a Windows **AppContainer** process (or, at minimum, a restricted-token process at Low integrity), with the Job Object kept for lifecycle and resource limits. In an AppContainer the process has no network capability by default and can access only the paths explicitly granted; the parent grants read-only access to the single input file (or passes an already-open read-only handle) and nothing else. Low integrity alone blocks writes to Medium-integrity user files but does not block reads or the network. **Open points:** whether AppContainer creation works from the Rust core with the needed ACL grants, the cost per file, and whether a decoder library still works inside it. This needs its own spike (call it IS-9) before any untrusted media is parsed. Until IS-1 to IS-9 pass, **untrusted-media parsing stays disabled.**

**What can proceed meanwhile:** import that only hashes and stores bytes (no decoding) does not parse untrusted media. Whether Phase 01 may enable that byte-only path before the isolation passes is a Reviewer decision; this document does not assume it.

## 11. Originals integrity threat model

**Assets:** the user's source files; the stored Originals; the Catalog (hashes and asset rows); the audit log.

| Actor or event | In scope? | Claim made |
|---|---|---|
| Bug in the application's own code | Yes | The application never opens a source or a stored Original for write; there is no overwrite or delete in the storage port. Evidence: tests T-OR1 to T-OR4 when implemented; spike S2 shows the mechanism works |
| Malformed or hostile media file | Yes | Parsers run apart from the stores; a parser failure marks the file `unparseable` and changes nothing. Depends on section 10 |
| Import failure, crash, power loss | Yes | Sources are only read; the store publishes by exclusive create, so a failure leaves an unreferenced temporary object, never a changed Original. Test T-CR1 to T-CR4 |
| Derived content | Yes | Derived content is written to a separate tree and cannot take an Original's address |
| Unexpected modification of a stored Original by something else | **Detected, not prevented** | Re-hashing against the cataloged hash finds a change (spike: tamper detected). Prevention is only the read-only flag, which the owner can clear |
| Another process or malware running as the same user | Out of scope for prevention | Can modify files and also the Catalog hash. The application can detect a mismatch between file and Catalog only if the Catalog was not also changed |
| A user or administrator who controls the OS | **Out of scope** | No tamper-proof claim. They can rewrite an object and its Catalog row consistently |
| Physical media failure or bit rot | Detected only | No repair in Phase 01 (single copy); the posture display says so |

**What may be claimed in Phase 01:** the application does not overwrite or delete Originals (application-level immutability, tested); equal bytes never change an Original; changes by anything else are detected by re-hash when the Catalog is intact. **What must not be claimed:** tamper-proof storage, protection against a hostile same-user process or an administrator, or protection from media failure.

## 12. Proposed 01-A4 target (pending Reviewer approval; no threshold is finalized)

**Current text** (roadmap 5.2): with the network disabled, import, browse and revision creation work for the Small scenario (10,000 photos and 500 videos) and "the Catalog p95 targets of the SLO section are met, or the measured value is recorded against the target". J-03 found that this can be met without a pass or fail result, and the SLO section defines Hub-side targets, not Device-local ones.

**Evidence available.** [sensitivity-benchmark-slo](../10-validation/sensitivity-benchmark-slo.md) defines SLO-01 (ingest commit, photo 2 s and 400 MB video 10 s, on the PM profile with RD-M) and SLO-02 (browse page of 100 items, 300 ms on PM). Their targets are **judgment, confidence Low** (A-SB01, A-SB04, A-SB05), not measured. The same document calls RD-S a "smoke" dataset used for harness checks, while the roadmap uses RD-S as the Phase 01 dataset: the two documents disagree. The spike gives only an early signal (section 7 of the [spike report](../10-validation/phase-01-rust-spike.md)).

**Proposal.**

| Item | Proposal |
|---|---|
| Operation 1: ingest commit | Time from the start of storing one asset (hash, write-once copy, Catalog and tier committed in one transaction) to commit, per asset, for a 5 MB photo and a 400 MB video |
| Operation 2: browse | Time to produce one timeline page of 100 items (newest first, including their stored thumbnail references) from the read model |
| Dataset | RD-S as the roadmap states (10,000 photos, 500 videos), generated from the benchmark plan's manifest with a recorded hash; a synthetic generator is acceptable only if its manifest is recorded |
| Reference hardware | The developer machine used, recorded in full (CPU, RAM, disk type and model, OS build). Not a GitHub-hosted runner. The target profile PM (HT-2: 150 MB/s disk) is the nearest reference; a faster disk makes the result easier, so the report must state the actual disk |
| Cache conditions | Browse: one untimed warm-up pass over 200 random pages, then 1,000 timed requests (warm, as in B-02). Also report one cold run (after a restart) without a pass or fail gate. Ingest: files not in the OS cache, reported with the disk write rate |
| p95 method | Sort the samples; take the value at rank ceil(0.95 n). At least 1,000 browse samples; at least 20 ingest bursts as in B-01 |
| Numeric threshold (provisional) | Browse p95 at most 300 ms (the SLO-02 PM value). Ingest p95 at most 2 s (photo) and 10 s (400 MB video) (the SLO-01 values). These come from the benchmark plan as judgments of Low confidence, not from measurement |
| Pass rule | PASS if every p95 is at or below its threshold on the recorded hardware. FAIL if any is above. A result more than 10 times over the threshold is the stop condition of section 15.8 of the readiness proposal. The result is reported whichever way it falls |
| Limits | Single machine, single dataset, a small sample for video ingest; results do not generalize to the Large scenario or to slower disks; a GitHub-hosted runner must not be used to claim device performance |

**Open for the Reviewer:** (1) accept the SLO-01 and SLO-02 values as the provisional Phase 01 thresholds, or set others; (2) decide whether RD-S or RD-M is the dataset (the two documents disagree); (3) confirm that J-03's four later-phase arms stay deferred. **Nothing here is approved.**

## 13. Entry-gate status after Task 26 (accurate, not declared passed)

| # | Gate item | Status |
|---|---|---|
| 1 | 01-A1..A5 defined; 01-A4 target | **Open.** Proposal in section 12 awaits the Reviewer |
| 2 | Executable test designs | Designs written (section 6). Spike code already runs 9 of the mechanism tests in Rust; the product tests do not exist |
| 3 | Parser isolation | Design reviewed (section 10). **Not satisfied:** a Job Object alone is insufficient; the AppContainer spike (IS-9) and IS-1 to IS-8 have not run. Untrusted-media parsing stays disabled |
| 4 | Single-writer model | Design written. Rust spike confirms a second writer is refused. Product test T-SW not yet written |
| 5 | Schema version rule | Written. Spike carries `schema_version` 1.0. Not yet in a product catalog |
| 6 | Six risk dispositions | Recorded 2026-11-30. Mitigations: RK-T01 partly done (Windows filesystem and Rust binding spike passed; media access and background not tested); RK-S05 isolation not done |
| 7 | Exclusions | Written |
| 8 | No unresolved safety blocker | ADR-002: **resolved as Policy B** (provisional). Open: parser isolation, video decision, 01-A4 target |
| 9 | RD-05 boundary caveats | Written |
| 10 | Gate approval | D-10 Option A recorded. Gate **NOT PASSED** |

## 14. Task 27: Reviewer answers to the Task 26 questions and IS-9 result

Recorded Reviewer answers (2026-12-02):

| # | Question | Answer | Effect |
|---|---|---|---|
| 1 | Commit baseline, push, open PR | Yes | 3 commits on the feature branch, pushed. CI run 1 queued at the time of writing (not yet a result). PR not opened: `gh` is not installed. Open it from the URL GitHub printed on push. |
| 2 | 01-A4 thresholds and dataset | Yes | Thresholds from section 12 are approved as provisional. The answer did not name RD-S or RD-M, so RD-S (the roadmap choice) is assumed. Confirm if RD-M was meant. They stay low-confidence and are re-checked at the 01-A4 run. |
| 3 | Video option | B1 | Pure-Rust MP4/MOV header reader approved for evaluation. It parses untrusted bytes, so it runs only inside the isolated worker once IS-1..IS-9 pass. No ffprobe. |
| 4 | IS-9 AppContainer spike and IS-1..IS-8 tests | Yes | IS-9 spike done (below). IS-1..IS-8 worker tests not yet run. |
| 5 | Byte-only import before isolation | Ok | Allowed: copy, hash, store, catalog. No decoding, thumbnailing or metadata parsing. |
| 6 | Media-library access and background-execution spike | Yes | Authorized. Not yet run. |

### IS-9 result (`spikes/appcontainer`, Windows 11, one machine)

A worker process launched in an AppContainer with zero capabilities, compared with the same worker unsandboxed:

| Probe | Unsandboxed control | AppContainer |
|---|---|---|
| Read a directory granted to the container | yes | yes |
| Read a file in a non-granted directory (Originals case) | yes | **no** |
| Create a file in a non-granted directory | yes | **no** |
| Connect to a host loopback TCP listener | yes | **no** |
| Write into a directory granted read-only | yes | **no** |

Result: PASS for these five probes. Limits: not tested are registry access, named pipes and other IPC, clipboard and window objects, token-integrity details, memory and CPU limits (use the Job Object together with it), a real parser inside the worker, behaviour on other Windows versions, and non-Windows platforms (which need their own mechanism). This shows the mechanism restricts filesystem and loopback network for a worker. It is not a complete security sandbox and does not prove a parser is safe.

### Gate status after Task 27
Still **NOT PASSED**. Open: IS-1..IS-8 worker tests, RK-T01 media-library/background spike, B1 evaluation, first CI result, RD-S/RD-M confirmation, and the Reviewer's own gate decision.

## 15. IS-1..IS-8 results (Task 28)

Reviewer confirmation 2026-12-02: dataset for 01-A4 is **RD-S**. PR #1 merged into `main`; its CI passed. Work continues on branch `feature/phase-01-isolation-tests`.

**Harness:** [`spikes/isolation`](../../spikes/isolation) (Rust, Windows). The worker runs in a Job Object (kill-on-close, active-process limit 1, 256 MiB per-process memory, 2 s per-process CPU) and in an AppContainer with no capabilities. It receives only one inherited handle (stdout pipe). It is a stand-in that does **not parse media**: each mode emulates well-behaved or hostile behaviour. Every hostile case is also run as an **unsandboxed or unlimited control**, so a pass cannot come from a broken test. Run: `cargo test --release --locked` in `spikes/isolation`; 8 of 8 passed, repeated 4 times with no flake (Windows 11, NTFS, one machine).

| ID | Property | Result | Evidence |
|---|---|---|---|
| IS-1 | Separate OS process | **PASS** | Worker reports its own pid; it equals the child pid from `CreateProcess` and differs from the host pid |
| IS-2 | No access to Catalog or object store | **PASS** | Sandboxed worker could not read the Catalog file, read a stored object, or write into the store. Control could do all three (bits 895 vs 513) |
| IS-3 | Input read-only; private work dir | **PASS** | Input readable, not writable; work dir writable; no loopback network. Control could write input and reach the network |
| IS-4 | Memory and CPU limits kill the worker | **PASS, with a latency caveat** | 1 GiB allocation killed under the 256 MiB limit; same worker without limits completed. CPU spin was killed by the 2 s CPU limit, observed after **7.7 s wall** in a parallel run, so the CPU limit is coarse. The wall timeout is the dependable bound |
| IS-5 | Wall timeout; no child process | **PASS** | Hung worker killed at the 2 s timeout, within 8 s. Sandboxed `cmd.exe` spawn did not happen; control spawned it |
| IS-6 | Bounded, validated output | **PASS** | 64 MiB flood ended as `OutputTooLarge` at the 64 KiB cap; non-JSON and an extra-key object were `InvalidOutput`; a valid object was accepted |
| IS-7 | Failure becomes `unparseable`; files never lost | **PASS** | Batch of 5 with a crash, a hang and a garbage case: 2 parsed, 3 `unparseable` with reasons. Sources unchanged. Originals copied before parsing were all present |
| IS-8 | Worker cannot modify the source folder | **PASS** | Sandboxed worker could not write, delete, rename or create in the source folder; bytes unchanged. Control could delete and create |

Together with IS-9 (section 14), IS-1 to IS-9 all pass **for this stand-in worker on this machine**.

**Findings and limits (not hidden):**
1. A crashing worker (`abort`) was classified `TimedOut`, not `Crashed`, in IS-7: Windows crash handling held the process past the 2 s wall timeout. The outcome is still `unparseable` and safe, but the reason text is imprecise. Fix before product use (set the error mode in the worker, or report both).
2. The CPU limit enforcement latency (above) means decoder CPU abuse is bounded mainly by the wall timeout.
3. Tests use a stand-in worker. No real parser, no real malformed media, no fuzzing. Isolation is shown for a worker that behaves as a hostile process; it is not evidence that any particular parser is safe. Fuzzing remains a Phase 01 exit obligation.
4. Not tested: registry, named pipes and other IPC, clipboard and window objects, Windows versions other than this one, and every non-Windows platform (each needs its own mechanism, still open).
5. Same user, same machine: AppContainer plus the Job Object reduces blast radius. It is not claimed to withstand a kernel exploit or an administrator.
6. The AppContainer profile and ACL grants are created per run through `icacls`; production would use the API and must clean up profiles.
7. CI: the new job `isolation-spike` runs these tests on a hosted Windows runner. Whether hosted runners allow AppContainer is **unverified until that job runs**.

**Gate effect:** gate item 3 (parser isolation) moves from "not run" to "IS-1..IS-9 pass on the stand-in worker, Windows only". Untrusted-media parsing stays disabled until the Reviewer confirms the gate and the B1 reader (if used) is evaluated inside this worker.

**CI evidence for section 15:** GitHub Actions run 4 on `feature/phase-01-isolation-tests` (commit `f23d739`) finished with conclusion `success`, which includes the `isolation-spike` job. So AppContainer creation and IS-1..IS-9 also work on a GitHub-hosted Windows runner. This was read from the public run metadata; per-job logs were not inspected.

## 16. RK-T01 remainder: media access and background execution (Task 28)

Tests: [`rk_t01_test.dart`](../../spikes/rust-binding/pme_frb_app/integration_test/rk_t01_test.dart), run with `flutter test integration_test/rk_t01_test.dart -d windows` (debug build, Windows 11, one machine).

| ID | Property | Result | Evidence |
|---|---|---|---|
| R1 | Long Rust work does not block the Dart event loop | **PASS (Windows)** | A 10 ms Dart timer had a worst gap of 40 ms during a 300 MB SHA-256 in Rust (5.6 s, debug build). The idle baseline gap was 65 ms. Threshold used: under 100 ms |
| R2 | Rust reads user media files without any permission prompt | **PASS (Windows, partial)** | Read-only hash of 5 files from `%USERPROFILE%\Pictures` worked; modified times unchanged. Desktop files need no OS grant, so this says nothing about mobile |

**Not tested, so RK-T01 stays open for these:**
1. Android scoped storage and `MediaStore` access, and iOS PhotoKit and permission flows. No Android SDK or device is on this machine, and iOS needs macOS.
2. Background execution when the app is minimized, suspended or killed (Android foreground services and doze, iOS background limits). On desktop, the process was not minimized during R1.
3. Linux and macOS desktop builds.
4. A release build under load. R1 ran a debug build.

**Consequence:** the Rust-in-Flutter binding is shown to work for desktop Windows. The mobile risk (RK-T01) is **not retired**. Phase 01 is scoped to a single Device and a first platform; if that platform is Windows desktop, the remaining items do not block Phase 01 itself, but they block any statement that the Flutter/Rust choice works on mobile. This is a Reviewer scoping decision.

## 17. B1 evaluation: pure-Rust MP4/MOV header reader (Task 28)

Code: [`spikes/isolation/src/mp4.rs`](../../spikes/isolation/src/mp4.rs). A hand-written reader of about 150 lines with **no new dependency**. It reads `moov` > `mvhd` (duration, timescale, creation time) and `moov` > `trak` > `tkhd` (width, height). It never reads `mdat`, decodes nothing, and produces no preview frame.

Bounds: `moov` is capped at 16 MiB; at most 10,000 boxes; nesting depth 6; every box size is checked against the bytes remaining; timescale 0 is rejected; creation time 0 is reported as unknown, not 1904.

| Check | Result |
|---|---|
| Valid version 0 and version 1 (64-bit) headers, `moov` after `mdat` | **PASS** (duration, creation time, dimensions as expected) |
| Malformed input: empty, size below header, overrun, nesting bomb, 20,000-box bomb, timescale 0 | **PASS** (all return `Err`, none panic or hang) |
| Mutation smoke test: 300,000 deterministic random mutants of a valid `moov` | **PASS**: no panic, no hang, 35 ms total; 97,249 accepted, 202,751 rejected |
| Runs inside the isolated worker (Job Object plus AppContainer): valid file parsed; file whose `moov` claims 4 GB rejected with the reader's error exit and no allocation | **PASS** |

**Limits (not hidden):**
1. All inputs are **synthetic**. This machine has no real MP4 or MOV files (the `.mp4` files found on disk are text reference files from an FFmpeg source tree). Real-world compatibility (fragmented MP4, `edts`, 64-bit `co64`, QuickTime variants, files from phones and cameras) is **untested**.
2. The mutation test is a smoke test, not a fuzzing campaign. A coverage-guided fuzzer (for example `cargo-fuzz`) has not been run. Fuzzing stays a Phase 01 exit obligation (RK-S05).
3. Capture time is the container `mvhd` creation time, which many devices set to upload or encode time. It must be labelled "from container" and must not outrank EXIF-style capture dates without a rule.
4. Worker output currently reuses the stand-in schema (`size`, `magic`); a real schema for video metadata is not defined.
5. No poster frame. Videos still show a placeholder.
6. Hand-written parsing code is code the project must maintain. A crate (for example an MP4 parsing crate) was **not** evaluated; adding one is a separate approval.

**Assessment:** B1 is feasible and small, and the bounded design behaved correctly on all synthetic and mutated input. It is **not yet validated on real files**. Recommendation: accept B1 for Phase 01 only after (a) a set of real sample files from the Reviewer's own devices is run through it read-only, and (b) a fuzzing run is recorded. Until then video metadata stays disabled and videos show the placeholder.

## 18. Entry-gate status after Task 28 (not declared passed)

| Gate element | Status |
|---|---|
| 01-A4 target and dataset | Thresholds provisional and approved; dataset **RD-S confirmed**. Benchmark itself not run (no importer exists) |
| Parser isolation IS-1..IS-9 | **PASS** on a stand-in worker, Windows, local and hosted CI. No real parser, no fuzzing |
| RK-T01 binding spike | Desktop Windows PASS. **Mobile access and background execution untested** |
| Video B1 | Feasible; synthetic-only evidence. Needs real samples and a fuzz run |
| Byte-only import before isolation | Approved ("Ok"); not yet implemented |
| Housekeeping | Baseline merged to `main`; CI green |
| Reviewer confirmation of the gate | **Not given.** Gate remains **NOT PASSED** until the Reviewer confirms |

## 19. Task 29: Reviewer scope decisions and B1 run on real files

### Reviewer decisions recorded (2026-12-02)

| Topic | Decision | Effect |
|---|---|---|
| Phase 01 platform scope | **Windows desktop only** | Mobile (Android, iOS), Linux, macOS and background execution while minimized do **not** block the Phase 01 Entry Gate. They are conditions for later phases. RK-T01 mobile items in section 16 are re-scoped, not closed |
| Real video files | Use files under the Reviewer's own media folder | B1 run read-only on them (below) |
| Coverage-guided fuzzing (`cargo-fuzz`) | **Not required now** | The 300,000-mutant smoke test is accepted for the Entry Gate. Deep fuzzing is reconsidered at Phase 01 exit (RK-S05 obligation unchanged) |
| Entry Gate | **NOT PASSED** until the Reviewer confirms after this report | Milestone 25.F onward stays forbidden |

### B1 on real files (read-only)

Tool: [`spikes/isolation/examples/scan.rs`](../../spikes/isolation/examples/scan.rs), which calls the same `mp4::read_file` used in the worker. It opened files read-only, read only `moov`, and wrote a CSV outside the repository. The CSV holds private paths and is **not committed**; only aggregates appear here. The scan ran in-process (not inside the AppContainer worker), because it is a measurement of the reader, not of the isolation.

Corpus: 536 files with extension `.mp4`, `.mov`, `.m4v` or `.3gp` found recursively under the Reviewer's media folder. Counts: 475 `.mp4`, 24 `.mov`, 37 `.3gp`, 0 `.m4v`. The largest file is 10.6 GB. Brands seen: `mp42` 353, `isom` 117, `3gp5` 36, `qt` 6, `iso5` 3, `3gp4` 1, no `ftyp` box 20 (19 start with a QuickTime `pnot` atom and parsed; 1 is the fragment in E1).

| Measure | Result |
|---|---|
| Files parsed | **535 of 536** (99.8%) |
| Source files changed (size or modified time, before vs after) | **0** of 536. Last-access time was not checked |
| Read time per file (moov only, local disk) | p50 23.7 ms, p95 126.9 ms, max 755 ms |
| Independent cross-check of duration against Windows Shell properties, 45 sampled files (15 each of `.mp4`, `.mov`, `.3gp`) | **45 of 45 within 1 s** (the Shell shows whole seconds) |
| Cross-check of width and height against Windows Shell, 45 sampled files that had dimensions | **38 of 45 equal**, 7 differ (explained below) |

### Edge cases found

| # | Finding | Count | Consequence |
|---|---|---|---|
| E1 | One file begins with a `moof` box and has no `moov`: a fragment-only segment of 104 KB. Rejected as `NoMoov` | 1 | Correct rejection. Such a file stays an Original with placeholder metadata |
| E2 | Files with no `ftyp` box, starting with a QuickTime `pnot` atom. All parsed correctly | 19 | The reader must not require `ftyp`. It does not |
| E3 | `mvhd` duration is 0 in fragmented files (brands `isom`/`iso5`, about 100 KB each). The reader reports duration 0 | 10 | **Fixed in Task 30** (commit below): the reader now returns `None` (unknown) for a stored duration of 0 or the all-ones value. Real duration for fragmented files needs `mehd` or `sidx`, not implemented |
| E4 | No usable `tkhd` dimensions (width 0) | 16 | Probably audio-only or fragmented files. The cause was not verified per file. Display no dimensions |
| E5 | Creation time stored as 0 or before 1970, reported as unknown | 54 (about 10%) | Capture date from the container is missing for about one file in ten. File time must remain the fallback and stay labelled |
| E6 | Creation times found range from 2007 to 2021 | - | No future or implausible values seen. A sanity range check is still advisable |
| E7 | `tkhd` width and height are **display** size. They differ from the **coded** size shown by Windows in 7 of 45 samples (for example non-square pixels: 765 vs 718 wide; 1080 vs 1088 high from a clean-aperture crop) | 7 of 45 | Not a parsing error, but "dimensions" must be defined as display size, or the sample entry must be read for coded size |
| E8 | The `tkhd` rotation matrix is not read, so portrait phone videos would report unrotated dimensions. No file in this corpus was checked for rotation | unknown | Untested. Add matrix handling before showing orientation |

### Limits of this evidence
1. One user's collection on one machine; mostly movies, TV episodes, camcorder clips and old phone clips. No sample from current phone cameras was singled out.
2. The duration cross-check uses Windows Shell as the oracle, which is itself a media parser, and it covers 45 of 535 files. The width and height check covers the 45 files that had dimensions.
3. `.mkv`, `.webm`, `.avi`, `.mpg`, `.flv` and `.vob` files exist in the same folder (hundreds of GB) and are **out of B1 scope**; they would get the placeholder.
4. This run did not test hostile input from real files. Hostile input stays covered by the unit and mutation tests only.
5. No video was opened for playback or decoding.

### Assessment after real files
B1 reads metadata for 99.8% of this collection quickly (p95 127 ms, no source file touched) and agrees with Windows on duration for every sampled file. It is fit for Phase 01 on these terms:
1. Fix E3 before use: duration 0 from a fragmented file is reported as unknown.
2. Define dimensions as display size (E7), or defer dimensions to a later phase. Orientation (E8) is not claimed.
3. Container creation time is optional and labelled "from container" (E5).
4. Non-MP4-family containers and fragment-only files get the placeholder.

## 20. Entry-gate status after Task 29 (not declared passed)

| Gate element | Status |
|---|---|
| Platform scope | **Decided: Windows desktop only.** Mobile items are no longer gate blockers |
| 01-A4 | Dataset RD-S, thresholds provisional. Benchmark not run (no importer yet) |
| Parser isolation IS-1..IS-9 | PASS on stand-in worker; local and CI |
| RK-T01 | Windows desktop PASS (R1, R2). Mobile and background re-scoped to later phases |
| B1 video metadata | Evaluated on 536 real files. Three small fixes listed above, none started |
| Fuzzing | Smoke test accepted for the gate; deep fuzzing at Phase 01 exit |
| Byte-only import | Approved, not implemented |
| Reviewer confirmation | **Pending.** Gate remains NOT PASSED |

## 21. Entry Gate decision: CONDITIONAL PASS (Task 30)

**Reviewer decision, 2026-12-02: Conditional PASS** for the Phase 01 Entry Gate. Basis: IS-1..IS-9 pass on Windows desktop and in CI; RK-T01 passes for the agreed Windows-desktop scope; B1 was checked on 536 real files with 535 parsed and no source file changed.

This decision is **not** "Gate fully cleared". The agent may not start milestone 25.F (catalog core) until the Reviewer says exactly: "Gate fully cleared, proceed to 25.F". The Reviewer opens and merges the pull request first.

### Conditions

| # | Condition | Status |
|---|---|---|
| C1 | Fix E3: a `mvhd` duration of 0 returns unknown (`None`), never 0 | **Done.** `Mp4Info.duration_ms` is now `Option<u64>`. 0 and the all-ones values give `None`. New test `zero_or_all_ones_duration_is_unknown_not_zero`. Re-scan of the same 536 files: 535 parsed, 10 now report "duration unknown" (before: 10 reported as 0), 0 source files changed. The worker marks them `-dur-unknown` in its stand-in output |
| C2 | Record residual risks (below) | **Done** |
| C3 | E1, E2, E4, E5, E7, E8 accepted as known limitations at this stage | **Recorded** below |
| C4 | B1 may not be used in the product path until C1 and C2 are met | C1 and C2 are met. B1 still runs only inside the isolated worker |

Verification of C1: `cargo clippy -D warnings` clean; `cargo test --release --locked` in `spikes/isolation` passes (6 unit tests including the new one, 9 integration tests). CI for this commit has not been run at the time of writing.

### Known limitations accepted (E1, E2, E4, E5, E7, E8)

| ID | Limitation | Product behaviour |
|---|---|---|
| E1 | Fragment-only MP4 segments have no `moov` and are rejected | Original kept; placeholder; no metadata |
| E2 | Files without `ftyp` (QuickTime `pnot` first) are accepted | None needed; the reader does not require `ftyp` |
| E4 | Some files give no dimensions; cause unverified per file | No dimensions shown |
| E5 | About 10% of files carry no creation time | Fall back to file time, labelled "from file time" |
| E7 | `tkhd` gives display size; Windows shows coded size | Dimensions are defined as display size, or not shown |
| E8 | Rotation matrix not read | Orientation is not claimed; portrait phone video may show unrotated dimensions |

### Residual risks (open, none accepted by the agent)

| # | Residual risk | Why it remains | Owner and timing |
|---|---|---|---|
| RR-1 | Deep fuzzing deferred. Only a 300,000-mutant smoke test exists. A parser flaw could survive | Reviewer deferred `cargo-fuzz` to Phase 01 exit | Reviewer decision at Phase 01 exit (RK-S05) |
| RR-2 | Isolation was proven with a stand-in worker, not with the real B1 reader under hostile real-world files | Only the synthetic hostile file was run inside the worker | Run B1 inside the worker on the real corpus once the import path exists |
| RR-3 | Isolation is Windows-only (AppContainer plus Job Object), same user, not a defence against kernel exploits or an administrator | By design and by scope | Later phases for other platforms |
| RR-4 | CPU limit enforcement is slow (7.7 s observed against a 2 s limit); the wall timeout is the dependable bound | Measured in IS-4 | Keep the wall timeout in product code |
| RR-5 | A crashing worker is classified as timed out; the failure reason text is imprecise | Windows crash handling delays exit past the timeout | Improve the worker error mode before product use |
| RR-6 | Rotation matrix not read (E8) | Not implemented | Add before showing orientation |
| RR-7 | Display size versus coded size (E7) | Different definitions | Define in the metadata contract |
| RR-8 | Fragmented MP4 duration unknown (E3, now reported as unknown) | `mehd` and `sidx` not read | Optional later improvement |
| RR-9 | Container creation time may reflect upload or encode time, and about 10% have none | Device behaviour | Label "from container"; never override better capture dates without a rule |
| RR-10 | B1 evidence comes from one collection on one machine and 45 cross-checked samples | Limited corpus | Re-check when more sample sets exist |
| RR-11 | Hand-written parser code must be maintained | No crate evaluated | Review at Phase 01 exit |
| RR-12 | Mobile, Linux, macOS and background execution untested | Out of Phase 01 scope by Reviewer decision | Conditions for later phases |
| RR-13 | 01-A4 benchmark not run; thresholds are provisional | No importer yet | Run at the vertical slice, with RD-S |
| RR-14 | Windows-hosted CI runner behaviour for AppContainer was observed once | One CI run | Watch for regressions |
| RR-15 | Build flake: one release build failed in cargokit and passed on retry | Cause undiagnosed | CI should retry once; diagnose if it recurs |

### Gate status
**CONDITIONAL PASS.** Conditions C1 and C2 are done. Pending: Reviewer merges the pull request, then states "Gate fully cleared, proceed to 25.F". Nothing in 25.F or later has been started.

## 22. Gate cleared and milestone 25.F (Task 31)

The Reviewer stated "Gate fully cleared, proceed to 25.F" on 2026-12-02. The Phase 01 Entry Gate is PASSED under the conditions of section 21, with scope Windows desktop only. Residual risks RR-1 to RR-15 stay open as recorded. PR #1 and PR #2 are merged into `main`.

Milestone 25.F (Catalog core) is implemented in `core/pme_catalog` with the contract in [catalog-schema-v1.md](./catalog-schema-v1.md). 25.G onward has not been started and waits for the Reviewer's report review.

## 23. Phase 01 scope decisions after 25.I (2026-12-02)

| Topic | Decision | Effect |
|---|---|---|
| Photo EXIF | P3: none in Phase 01 | Photos carry the file modified time, labelled "from file time" |
| Thumbnails | T3: none generated in Phase 01 | Browse items show placeholders. The thumbnail cache lookup exists and stays empty |
| User interface | U2: none in Phase 01 | 01-A4 browse is measured at the read-model API (`pme_browse`), not through a UI |
| Revision creation in 01-A4 | Removed from Phase 01 | The roadmap text of 01-A4 names "import, browse and revision creation". For Phase 01 the check covers import and browse only. The roadmap text itself is not edited; this record is the scope change, and revision creation stays a criterion for a later phase |

These decisions narrow Phase 01. They do not weaken INV-001, INV-012 or INV-016, and they are collected again in the Phase 01 limitations document (task 25.K.2).
