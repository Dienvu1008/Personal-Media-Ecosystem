# Technology Evaluation Tables

| Field | Value |
|---|---|
| Title | Technology Evaluation Tables |
| Status | Draft |
| Version | 0.1.1 |
| Last updated | 2026-12-04 |
| Linked requirements | [R6](../../.kiro/specs/personal-media-ecosystem/requirements.md) (6.1, 6.2, 6.3, 6.4, 6.5, 6.6), [R4](../../.kiro/specs/personal-media-ecosystem/requirements.md) (4.6, 4.7) |

This document holds the Evaluation_Tables for UI technology, shared core technology, database, networking, storage and AI runtime (6.1). Claim labels and the source format follow [research-conventions.md](./research-conventions.md). Headers and links follow [CONVENTIONS.md](../CONVENTIONS.md). Sources RS-700 to RS-715 were added to the register by task 3.8. Sources RS-229, RS-230, RS-400, RS-402, RS-403, RS-500 to RS-514, RS-221 and RS-225 come from earlier research tasks and are reused.

## 1. Method

1. **Criteria and weights come first (6.2).** Each table lists its criteria and weights before any option is scored. Weights are integers that sum to 100. The reason for each weight is stated.
2. **Scores.** Each option gets a score from 1 (poor) to 5 (strong) per criterion. The weighted total is the sum of weight times score, divided by 100, so the maximum is 5.00.
3. **Evidence (6.4).** Every score has a supporting claim in the evidence list of its table. Each claim carries one label from the research conventions and cites its Research_Source. A score that rests only on Inferred or Unverified claims is marked in the table with `*`. The scores themselves are the author's judgment. They are not measurements.
4. **No benchmark exists yet.** No option has been prototyped or measured. A total therefore ranks options on documented capabilities and stated reasoning. It does not rank measured performance.
5. **Recommendation (6.3).** Each table ends with a recommendation, a confidence level (Low, Medium or High) with the reason, revisit conditions (6.6) and a slot for the matching ADR (6.5). The slot links to the ADR file in `docs/11-decisions/`.
6. **Margin rule.** A difference between totals of less than 0.30 is treated as a tie that the evidence cannot separate. A tie never produces a confidence above Low.
7. **Preliminary choices.** The preliminary choices in the Technology Evaluation Framework section of the design are tested here. A table may confirm, change or leave open a preliminary choice.

## 2. UI technology

ADR: [ADR-001](../11-decisions/ADR-001.md) (UI technology).

### 2.1 Context

The Ecosystem needs a Device UI on Android, iOS, Windows, macOS and Linux. The NAS platform runs headless and has no Device UI. The team size is assumed to be small. This is an Assumption and is recorded in the assumptions log by task 13.8. Options:

- **Native:** one UI codebase per platform (Kotlin on Android, Swift on iOS and macOS, a native toolkit on Windows and Linux).
- **Flutter:** one Dart UI codebase with platform code through platform channels or FFI.
- **Hybrid:** a web UI inside a native container (Capacitor as the example).

### 2.2 Criteria and weights

| Id | Criterion | Weight | Reason for the weight |
|---|---|---|---|
| C1 | Platform reach: the five UI platforms are supported | 20 | A missing platform breaks the universal-manager goal. |
| C2 | Access to platform media, background and permission APIs | 25 | Media discovery and background sync are core and depend on platform APIs (Requirement 5). |
| C3 | Maintenance cost of the UI code for a small team | 30 | The largest long-term cost for a small team. |
| C4 | Integration with the shared Rust core | 10 | Needed, but the shared core table covers the binding choice. |
| C5 | Rendering performance for large media grids | 10 | Matters for browsing, but is not measured yet. |
| C6 | Maturity and vendor support | 5 | A tiebreaker. |

### 2.3 Scores

| Option | C1 (20) | C2 (25) | C3 (30) | C4 (10) | C5 (10) | C6 (5) | Weighted total |
|---|---|---|---|---|---|---|---|
| Native per platform | 5 | 5* | 1* | 3 | 5* | 5* | 3.60 |
| Flutter | 4 | 3* | 4* | 4 | 3* | 4* | 3.65 |
| Hybrid (Capacitor) | 2* | 3* | 3* | 2* | 2* | 3* | 2.60 |

Arithmetic: Native 100 + 125 + 30 + 30 + 50 + 25 = 360. Flutter 80 + 75 + 120 + 40 + 30 + 20 = 365. Hybrid 40 + 75 + 90 + 20 + 20 + 15 = 260.

### 2.4 Evidence

- Flutter exposes message passing to the host platform for Android (Kotlin, Java), iOS (Swift, Objective-C), Windows (C++), macOS (Objective-C) and Linux (C). [Documented: RS-702] This supports C1 and C2 for Flutter, and the same host languages support C2 for Native.
- Flutter groups platform versions into supported, CI-tested and unsupported, and lists supported versions for mobile and desktop operating systems. [Documented: RS-700] Flutter scores 4 and not 5 on C1 because the Linux support list covers only Ubuntu LTS releases. [Inferred: from RS-700, which names Ubuntu LTS versions as the supported Linux set]
- Flutter binds to native code through `dart:ffi`, and the page recommends a package template with build hooks. [Documented: RS-701] This supports C4 for Flutter.
- Platform channels pass messages asynchronously, and Pigeon, FFIgen and JNIgen are recommended for new projects. [Documented: RS-702] A message hop for each platform call is an added layer. Whether it limits background execution and media access in practice is not established. [Unverified: UC-001]
- Capacitor is described as a native runtime for iOS, Android "and more", with a plugin API in Swift, Java and JavaScript. [Documented: RS-703] The page does not list Windows, macOS or Linux, so C1 is scored 2. [Inferred: from RS-703, whose text names iOS, Android and "more" but no desktop platform] Desktop support and media API access beyond the page read are not established. [Unverified: UC-703]
- Native UI needs one codebase per platform, so five UI codebases. [Inferred: from the definition of the option] C3 for Native is scored 1 for that reason.
- UniFFI generates Kotlin and Swift bindings with full support and the other languages through third-party bindings. [Documented: RS-704] This gives Native a 3 on C4: the two mobile platforms are covered and Windows and Linux are not. [Inferred: from RS-704]
- Flutter's rendering speed for large media grids and native rendering speed are not measured. [Unverified: UC-708] C5 scores for all three options are placeholders that rest on this claim.

### 2.5 Sensitivity

The totals of Flutter (3.65) and Native (3.60) differ by 0.05, which is below the margin rule. If the weights become C1 25, C2 25, C3 20, C4 15, C5 10 and C6 5, Native scores 3.90 and Flutter 3.65. [Inferred: recomputed from the scores in section 2.3 with those weights] The ranking depends on how much a small team's maintenance cost matters. Hybrid ranks last under both weightings.

### 2.6 Recommendation

- **Recommendation:** keep Flutter as the provisional UI technology, with native modules for platform media and background APIs. Treat Native as the fallback and the main alternative. Drop Hybrid.
- **Confidence: Low.** Reason: Flutter and Native tie within the margin rule, and every C2 and C5 score rests on Inferred or Unverified claims (UC-001, UC-708). No prototype exists.
- **Decision test:** a spike in Phase 00 or 01 must show that Flutter with native modules can run Android MediaStore discovery with WorkManager and iOS PhotoKit discovery with BackgroundTasks (see the platform capability matrix, task 3.7). If it cannot, choose Native.
- **Revisit conditions (6.6):**
  - the spike above fails on either mobile platform;
  - a benchmark shows that Flutter grid scrolling misses the browse-latency SLO on the reference hardware tier;
  - Flutter drops support for a target platform version listed in RS-700;
  - the team grows enough that separate native codebases become affordable.
- **Preliminary design choice:** confirmed as a direction, not as a decision.

## 3. Shared core technology

ADR: [ADR-002](../11-decisions/ADR-002.md) (shared core technology).

### 3.1 Context

The design places the Ecosystem logic in one core written in Rust, used by every Device UI and the Hub (modular monolith). This table tests how the core is exposed to the UI. The result depends on the UI table. Options:

- **Rust with UniFFI:** generated bindings for Kotlin, Swift and Python.
- **Rust with flutter_rust_bridge:** generated bindings for Dart.
- **Rust with a hand-written C interface through `dart:ffi`:** manual bindings.
- **No shared core:** logic written per platform.

### 3.2 Criteria and weights

| Id | Criterion | Weight | Reason for the weight |
|---|---|---|---|
| C1 | One core logic base for all platforms | 25 | The reason for a shared core: one set of Invariants enforced once. |
| C2 | Binding fit with a Flutter UI | 25 | Flutter is the provisional UI choice. |
| C3 | Binding fit with a native UI | 10 | Covers the fallback UI choice of section 2. |
| C4 | Async calls, callbacks into the UI and streams | 15 | Sync sessions and AI jobs are long running and report progress. |
| C5 | Coverage of the five UI platforms | 15 | A binding that misses a platform splits the core. |
| C6 | Build and packaging complexity (higher is simpler) | 10 | Affects every contributor's work. |

### 3.3 Scores

| Option | C1 (25) | C2 (25) | C3 (10) | C4 (15) | C5 (15) | C6 (10) | Weighted total |
|---|---|---|---|---|---|---|---|
| Rust + UniFFI | 5 | 2* | 5 | 3* | 3 | 3 | 3.45 |
| Rust + flutter_rust_bridge | 5 | 5 | 1 | 5 | 5 | 4* | 4.50 |
| Rust + manual C interface via `dart:ffi` | 5 | 3 | 3* | 2* | 4* | 3* | 3.50 |
| No shared core | 1 | 3 | 5 | 4* | 5 | 3* | 3.15 |

Arithmetic: UniFFI 125 + 50 + 50 + 45 + 45 + 30 = 345. flutter_rust_bridge 125 + 125 + 10 + 75 + 75 + 40 = 450. Manual C 125 + 75 + 30 + 30 + 60 + 30 = 350. No shared core 25 + 75 + 50 + 60 + 75 + 30 = 315.

### 3.4 Evidence

- UniFFI generates foreign-language bindings for Rust libraries so that business logic stays in one Rust library across platforms. [Documented: RS-704]
- UniFFI has full support for Kotlin, Swift and Python. Other languages, which would include Dart, come from third-party bindings with possibly partial support. [Documented: RS-704] The Dart third-party binding is not examined, so its maturity and async support are not established. [Unverified: UC-702] This gives UniFFI a 2 on C2 and a 3 on C4.
- UniFFI does not help ship a Rust library to a platform. It only avoids hand-written binding code. [Documented: RS-704] This supports a 3 on C6.
- flutter_rust_bridge generates bindings between Flutter and Rust, supports async Rust, Rust calling Dart, and streams, and lists Android, iOS, Windows, Linux, macOS and Web. [Documented: RS-705] This supports C2, C4 and C5.
- flutter_rust_bridge is described by its own documentation as a Flutter Favorite with one-command setup. [Documented: RS-705, as a project claim] The setup effort is not verified in this project, so C6 for it carries a vendor claim. C6 is scored 4 for that reason.
- flutter_rust_bridge binds Dart only, so it has no value for a native UI. [Inferred: from RS-705, which describes a Flutter and Dart binding generator] It scores 1 on C3.
- Flutter supports calling native code through `dart:ffi`, with `ffigen` generating Dart bindings from a C header. [Documented: RS-701] A Rust core can export a C interface. [Inferred: general property of Rust, not covered by a source read] The manual option therefore works, but async and stream handling must be written by hand. [Inferred: from RS-701, which describes plain function binding and does not mention async or streams]
- The Rust language choice itself (memory safety, single-core goal) rests on the design and is not evaluated with a source here. [Unverified: UC-002]

### 3.5 Recommendation

- **Recommendation:** Rust core. If the UI is Flutter, bind with flutter_rust_bridge. If the UI is Native, bind with UniFFI. Do not write the C interface by hand unless both generators fail the integration spike.
- **Confidence: Low.** Reason: the gap between flutter_rust_bridge and the other options is large (at least 1.00) but depends on the UI table, which is a tie, and no prototype shows that the core builds and runs on all five UI platforms (UC-002).
- **Revisit conditions (6.6):**
  - the UI decision of section 2 changes to Native (then use UniFFI);
  - the integration spike cannot build the core for one of the five UI platforms;
  - flutter_rust_bridge or UniFFI loses maintenance, or a breaking release needs a rewrite of the API layer;
  - UniFFI gains documented first-party Dart support.
- **Preliminary design choice:** the design named UniFFI. This table changes the pairing: UniFFI fits a native UI, and flutter_rust_bridge fits a Flutter UI.

## 4. Database

ADR: [ADR-006](../11-decisions/ADR-006.md) (database choice).

### 4.1 Context

The Catalog (media metadata, Read_Models, sync state) runs on Devices and on the Hub. Options:

- **SQLite:** embedded, in WAL mode, with FTS5 full-text search and the sqlite-vec extension for vectors.
- **PostgreSQL:** server database, with pgvector for vectors.
- **Split:** SQLite on Devices and PostgreSQL on the Hub.

### 4.2 Criteria and weights

| Id | Criterion | Weight | Reason for the weight |
|---|---|---|---|
| C1 | Runs embedded on Devices, including offline | 25 | Local-first and offline operation (Requirement 30). |
| C2 | Write concurrency on a Hub | 15 | Several Devices may write at once. Not yet measured. |
| C3 | Full-text search | 10 | Search is a core feature. |
| C4 | Vector search for AI | 10 | Semantic search is an AI use case, not an MVP gate. |
| C5 | Operational burden for a household user (higher is easier) | 20 | A home user will not administer a database server. |
| C6 | Consistent copy for Catalog replication (Requirement 28) | 10 | Replication needs a consistent revision, not a copy of a live file. |
| C7 | One engine and one schema across nodes | 10 | Two engines mean two dialects and two migration paths. |

### 4.3 Scores

| Option | C1 (25) | C2 (15) | C3 (10) | C4 (10) | C5 (20) | C6 (10) | C7 (10) | Weighted total |
|---|---|---|---|---|---|---|---|---|
| SQLite (WAL, FTS5, sqlite-vec) | 5 | 2 | 4 | 3 | 5* | 3* | 5 | 4.05 |
| PostgreSQL (pgvector) | 1* | 4* | 4* | 4 | 2* | 4* | 5 | 2.95 |
| Split (SQLite Devices, PostgreSQL Hub) | 5 | 4* | 4 | 4 | 3* | 4* | 1 | 3.75 |

Arithmetic: SQLite 125 + 30 + 40 + 30 + 100 + 30 + 50 = 405. PostgreSQL 25 + 60 + 40 + 40 + 40 + 40 + 50 = 295. Split 125 + 60 + 40 + 40 + 60 + 40 + 10 = 375.

### 4.4 Evidence

- In WAL mode, readers and one writer run at the same time, and since there is only one WAL file there is only one writer at a time. [Documented: RS-706, section 2.2] This sets the C2 score for SQLite at 2.
- The WAL index uses shared memory, so all readers must be on the same machine, and WAL mode does not work on a network file system. [Documented: RS-706, section 2.2] The Catalog database must therefore sit on the local disk of the node that serves it. This is consistent with an embedded database on each node. [Inferred: from RS-706]
- Write transactions are fast because they append to the WAL, and durability after power loss depends on the `synchronous` setting. [Documented: RS-706, section 2.3]
- FTS5 is a SQLite virtual table module for full-text search with MATCH queries. [Documented: RS-707]
- sqlite-vec is a vector search extension for SQLite, written in C, that runs wherever SQLite runs, and it is pre-v1, so breaking changes are expected. [Documented: RS-708] Performance and result quality at the vector counts of the Library_Scenarios are not established. [Unverified: UC-704] C4 for SQLite is scored 3 for these reasons.
- pgvector adds exact and approximate nearest neighbor search to PostgreSQL, and its documentation lists ACID compliance and point-in-time recovery as PostgreSQL features. [Documented: RS-709] This supports C4 and C6 for PostgreSQL.
- PostgreSQL's write concurrency, built-in full-text search and server administration effort are not described in any source read for this table. The C1, C2, C3, C5 and C6 scores for PostgreSQL rest on general knowledge. [Unverified: UC-705]
- A PostgreSQL server is a separate process to install, upgrade and back up, so it cannot be a library inside a mobile app. [Inferred: from the definition of a server database and from RS-709, which describes installation as a server extension]
- The sustained concurrent write load of the Library_Scenarios on one SQLite file is not measured. [Unverified: UC-003] The online-backup procedure for a consistent Catalog revision is not read for SQLite. [Unverified: UC-705]

### 4.5 Recommendation

- **Recommendation:** SQLite in WAL mode with FTS5 on every node, as the Catalog store. Use sqlite-vec only behind an interface that lets the vector index be rebuilt or replaced. Keep PostgreSQL as a documented Hub option and do not adopt it before a benchmark shows the SQLite write ceiling is reached.
- **Confidence: Low.** Reason: the SQLite margin over the Split option is 0.30, which only just meets the margin rule, and the key risk (one writer at a time) has no measurement against the Library_Scenarios (UC-003). Several scores for PostgreSQL rest on Unverified claims.
- **Revisit conditions (6.6):**
  - a benchmark of the Hub write path at the highest Library_Scenario misses the sync-latency SLO because of the single-writer limit;
  - the Catalog replication design (task 8.7) cannot get a consistent SQLite revision at the stated maximum lag;
  - sqlite-vec reaches a breaking change, loses maintenance or fails the vector-count benchmark;
  - the Hub needs several simultaneous clients beyond one household.
- **Preliminary design choice:** confirmed as a direction, not as a decision.

## 5. Networking

ADR: [ADR-012](../11-decisions/ADR-012.md) (sync protocol). The transport choice is recorded in that ADR.

### 5.1 Context

This table covers the transport for Device sync, ingest and node-to-node replication. It does not cover pairing or authentication (task 11.5) or remote access (the network path from outside the home). Options:

- **HTTPS over TCP with TLS and a resumable chunked-upload protocol:** the resumable protocol is a design on top, with the tus protocol as the reference.
- **QUIC:** a UDP-based transport with built-in TLS and streams, with an application protocol designed on top.
- **HTTPS first, QUIC as a later upgrade:** HTTPS now, behind a transport interface that allows QUIC later.

### 5.2 Criteria and weights

| Id | Criterion | Weight | Reason for the weight |
|---|---|---|---|
| C1 | Resumable transfer of large files | 25 | Video uploads over unstable networks are the main workload (Requirement 26). |
| C2 | Survives a change of network address (Wi-Fi to cellular) | 15 | Devices move between networks during a transfer. |
| C3 | Reachability through NAT and firewalls | 20 | A Hub at home must be reachable by Devices away from home. |
| C4 | Library availability on all platforms | 20 | A transport with no library on one platform cannot be used. |
| C5 | Security of the transport | 10 | All traffic is encrypted (Requirement 15). |
| C6 | Implementation and operation complexity (higher is simpler) | 10 | Affects every node. |

### 5.3 Scores

| Option | C1 (25) | C2 (15) | C3 (20) | C4 (20) | C5 (10) | C6 (10) | Weighted total |
|---|---|---|---|---|---|---|---|
| HTTPS over TCP + resumable protocol | 5 | 2* | 3* | 5* | 4* | 5* | 4.05 |
| QUIC with a custom application protocol | 3 | 5 | 2* | 3* | 5 | 2* | 3.20 |
| HTTPS first, QUIC later | 5 | 3* | 3* | 4* | 4* | 3* | 3.80 |

Arithmetic: HTTPS 125 + 30 + 60 + 100 + 40 + 50 = 405. QUIC 75 + 75 + 40 + 60 + 50 + 20 = 320. Staged 125 + 45 + 60 + 80 + 40 + 30 = 380.

### 5.4 Evidence

- The tus protocol defines resumable uploads over HTTP: a HEAD request returns the current offset (`Upload-Offset`), and a PATCH request resumes from that offset. It does not depend on a specific HTTP version. [Documented: RS-714] This supports a 5 on C1 for HTTPS. The tus protocol is a reference for the design, not a decision to adopt it.
- QUIC provides streams, flow control and connection IDs, and RFC 9000 describes connection migration with path validation. [Documented: RS-713, sections 5, 8 and 9] This supports a 5 on C2 for QUIC.
- A TCP connection is tied to the address pair, so a change of network address ends it and the transfer resumes through a new connection and the offset of the protocol. [Inferred: from RS-714, which defines resumption by a new request with the stored offset, and from RS-713, whose connection migration is described as a QUIC feature] This gives HTTPS a 2 on C2.
- RFC 9000 states that path validation is not designed as a NAT traversal mechanism and that effective NAT traversal needs additional synchronization mechanisms. [Documented: RS-713, section 8.2] QUIC therefore does not solve C3 by itself. Neither option solves NAT traversal, and both need a reachable Hub address or a relay. [Inferred: from RS-713 and the absence of NAT traversal in RS-714] Whether UDP is allowed by home routers and public networks is not established. [Unverified: UC-707] QUIC is scored 2 and HTTPS 3 on C3 for this reason.
- RFC 9000 defines a cryptographic and transport handshake, so encryption is part of the QUIC connection. [Documented: RS-713, section 7] This supports a 5 on C5 for QUIC. TLS for HTTPS is not covered by a source read here, so its C5 score of 4 rests on general knowledge. [Unverified: UC-707]
- QUIC gives streams and flow control but no file-resume semantics. The application protocol (offsets, chunk integrity, idempotent operations) must be designed on top. [Inferred: from RS-713, which defines the transport and no application protocol, as stated in its section 5.3 where it says the document defines no API] This gives QUIC a 3 on C1 and a 2 on C6.
- The availability and maturity of HTTP, TLS and QUIC libraries on Android, iOS, Windows, macOS, Linux and in Rust is not examined, and background networking limits on mobile are not either. [Unverified: UC-707] All C4 scores rest on this claim.

### 5.5 Recommendation

- **Recommendation:** use HTTPS over TCP with TLS and a resumable chunked-transfer protocol with stable operation identifiers (Requirement 26), behind a transport interface so QUIC can be added later. Treat remote access and NAT traversal as a separate open decision with its own ADR section.
- **Confidence: Low.** Reason: the lead over the staged option is 0.25, below the margin rule, and library availability, UDP reachability and mobile background networking are not verified (UC-005, UC-707).
- **Revisit conditions (6.6):**
  - field tests show that TCP connection loss during Wi-Fi to cellular changes breaks transfer completion rates for large videos;
  - a mature QUIC library is confirmed on all five UI platforms and the Hub;
  - a relay or traversal service becomes part of the design, which may change the transport choice;
  - a platform limit on background network connections prevents long TCP transfers.
- **Preliminary design choice:** the design asked to evaluate QUIC against TCP with TLS. This table prefers TCP with TLS for the first release and keeps QUIC open.

## 6. Storage

ADR: [ADR-024](../11-decisions/ADR-024.md) (storage abstraction) for the Storage_Target interface, and [ADR-017](../11-decisions/ADR-017.md) (Storage_Node model) for the default target type.

### 6.1 Context

This table chooses the default technology for a Storage_Target that holds Originals. It does not choose redundancy inside a node (see the [storage-protection comparison](./storage-protection-comparison.md)) or the backup engine (see [backup and snapshot systems](./backup-snapshot-systems.md)). Options:

- **File system:** plain files on a local file system (for example ext4, XFS, ZFS or Btrfs), with Ecosystem-level replication.
- **Self-hosted object store:** an S3-compatible server such as MinIO.
- **Cloud object storage:** S3, GCS or Azure Blob as an optional Storage_Target (see [cloud storage research](./cloud-storage.md)).
- **Distributed cluster:** Ceph as the primary store.

### 6.2 Criteria and weights

| Id | Criterion | Weight | Reason for the weight |
|---|---|---|---|
| C1 | Originals stay readable without the Ecosystem software | 25 | Requirement 30.5 (export layout) and the principle of unmodified Originals. |
| C2 | Integrity detection and repair support | 20 | Silent corruption is a core risk (Requirement 10). |
| C3 | Operational burden for a household (higher is easier) | 20 | The target is a home user, not an administrator. |
| C4 | Conditional-write capability for epoch fencing | 15 | A passive Storage_Target needs a fencing mechanism (Requirement 11.5 to 11.7). |
| C5 | Independence from a vendor, a network and recurring cost | 20 | Local-first and no-cloud operation (Requirement 8). |

### 6.3 Scores

| Option | C1 (25) | C2 (20) | C3 (20) | C4 (15) | C5 (20) | Weighted total |
|---|---|---|---|---|---|---|
| File system | 5* | 4 | 4* | 2* | 5* | 4.15 |
| Self-hosted object store (MinIO) | 3* | 3* | 3* | 3* | 3 | 3.00 |
| Cloud object storage | 3* | 3 | 5* | 4 | 2* | 3.35 |
| Distributed cluster (Ceph) | 2* | 4* | 1* | 2* | 4* | 2.60 |

Arithmetic: File system 125 + 80 + 80 + 30 + 100 = 415. MinIO 75 + 60 + 60 + 45 + 60 = 300. Cloud 75 + 60 + 100 + 60 + 40 = 335. Ceph 50 + 80 + 20 + 30 + 80 = 260.

### 6.4 Evidence

- ZFS verifies block checksums during a scrub and repairs damage on mirror, raidz and draid devices. [Documented: RS-221] Btrfs rates scrub as OK and auto-repair from a correct spare copy as covering DUP, RAID1, RAID10 and RAID56. [Documented: RS-400] A file system with checksums gives integrity detection and repair without an Ecosystem layer. A file system without checksums needs an Ecosystem scrub. [Inferred: from RS-221 and RS-400, which describe checksum features of specific file systems]
- A plain file layout keeps each Original as a file readable by any tool. [Inferred: from the definition of a file system option] The MinIO documentation describes erasure-coded shards across drives, so objects are not plain files on disk. [Documented: RS-230, first part only] This gives MinIO a 3 and Ceph a 2 on C1. [Inferred: from RS-230 and from RS-405 for Ceph erasure coding]
- The MinIO community repository states that it is no longer maintained, and the maintained product is the commercial AIStor. [Documented: RS-229, RS-230] This lowers C5 for the self-hosted object store.
- MinIO checksum verification on read, conditional writes and object lock are not confirmed. [Unverified: UC-213, UC-214, UC-215]
- Ceph scrubbing behavior, security and multi-site replication are not confirmed, and operating effort for a small deployment is not established. [Unverified: UC-210, UC-211, UC-212] The C3 score of 1 for Ceph rests on these claims.
- S3 documents create-if-absent and replace-if-unchanged conditional writes, and GCS documents request preconditions. Azure documents conditional headers for Blob operations. [Documented: RS-501, RS-507, RS-511] No source shows that these preconditions are sufficient for Authority_Epoch fencing. [Unverified: UC-006] Cloud scores 4 on C4 as the best of the four options.
- The cloud providers state durability figures. These are provider claims and are not used as verified values. [Documented: RS-500, RS-505, RS-510, as provider claims] See UC-008.
- S3 pricing and Azure bandwidth pricing show a cost model with request and egress charges. [Documented: RS-504, RS-514] Cloud scores 2 on C5 because it needs a network and a recurring cost. [Inferred: from RS-504 and RS-514]
- A file system target has no conditional-write interface of its own. A passive file target would need a fencing gateway on the node that owns it. [Inferred: from the passive Storage_Target rule of Requirement 11.5 to 11.7] File system scores 2 on C4.
- C3 scores for File system and Cloud (4 and 5) rest on reasoning about administration effort. [Inferred: from RS-229 for the maintenance state of a self-hosted alternative, and from the managed nature of the cloud services in RS-513]

### 6.5 Recommendation

- **Recommendation:** use a local file system as the default Storage_Target type. Let Storage_Targets for cloud object storage plug in through the storage abstraction as an optional target type. Do not adopt a self-hosted object store or Ceph in the MVP.
- **Confidence: Medium.** Reason: the file system leads the next option by 0.80, well above the margin rule, and the lead rests on documented checksum features (RS-221, RS-400) and on local-first requirements. Scores for operational burden and fencing are Inferred, so the confidence is not High.
- **Revisit conditions (6.6):**
  - the fencing design (task 8.3) shows that a gateway in front of a file system target is not workable;
  - a household Library_Scenario exceeds what one node's file system can hold or serve, so a distributed store becomes necessary;
  - a maintained self-hosted object store with confirmed conditional writes and plain-file export appears;
  - UC-006 is resolved to show that cloud conditional writes can fence an epoch, which raises the C4 score of cloud storage.
- **Preliminary design choice:** the design left storage unspecified. This table sets the default.

## 7. AI runtime

ADR: [ADR-014](../11-decisions/ADR-014.md) (AI runtime).

### 7.1 Context

AI use cases include classification, embeddings for semantic search, face detection and recognition, and OCR. The options are not exact substitutes, so each is scored on how much of the need it covers. Options:

- **ONNX Runtime:** a cross-platform inference engine with hardware execution providers.
- **Platform-native runtimes:** Core ML on Apple platforms and ML Kit on Android.
- **OpenCV:** a computer-vision library.
- **Tesseract:** an OCR engine.

### 7.2 Criteria and weights

| Id | Criterion | Weight | Reason for the weight |
|---|---|---|---|
| C1 | Coverage of the planned use cases | 25 | An option that covers one use case is not a runtime. |
| C2 | Portability across platforms with one model format | 25 | A single model set lowers maintenance and gives the same results everywhere. |
| C3 | Hardware acceleration on mobile devices | 15 | Battery and speed on phones. |
| C4 | On-device operation without a cloud service | 15 | Privacy principle and face and contact rules (Requirement 14). |
| C5 | Licence and maintenance | 10 | A dependency must stay usable. |
| C6 | Integration with the Rust core | 10 | The core calls the runtime. |

### 7.3 Scores

| Option | C1 (25) | C2 (25) | C3 (15) | C4 (15) | C5 (10) | C6 (10) | Weighted total |
|---|---|---|---|---|---|---|---|
| ONNX Runtime | 4* | 4* | 3 | 5* | 3* | 3* | 3.80 |
| Platform-native (Core ML, ML Kit) | 4 | 1 | 4* | 4 | 3* | 2* | 2.95 |
| OpenCV | 3* | 3* | 2* | 5* | 3* | 3* | 3.15 |
| Tesseract | 1 | 3* | 1* | 5* | 5 | 4* | 2.80 |

Arithmetic: ONNX 100 + 100 + 45 + 75 + 30 + 30 = 380. Native 100 + 25 + 60 + 60 + 30 + 20 = 295. OpenCV 75 + 75 + 30 + 75 + 30 + 30 = 315. Tesseract 25 + 75 + 15 + 75 + 50 + 40 = 280.

### 7.4 Evidence

- ONNX Runtime uses execution providers to run models on different hardware, and the same API is used across providers. The list includes the default CPU provider, XNNPACK, DirectML, Android NNAPI, CoreML (listed as preview), CUDA and others. [Documented: RS-710] This supports C2 and C3 for ONNX Runtime. The CoreML provider is in preview, so C3 is 3.
- ONNX Runtime runs any model converted to the ONNX format, so it can cover classification, embeddings and detection models. [Inferred: from RS-710, which describes running ONNX models on many providers] Packaging for each target platform and the Rust bindings are not examined. [Unverified: UC-706] Model availability and accuracy for the planned use cases are not examined. [Unverified: UC-004]
- ML Kit offers on-device vision APIs for image labeling, barcode, text, face and object detection, plus embeddings for text and images, for Android and iOS apps. [Documented: RS-711] ML Kit is for mobile only, so it gives no desktop or Hub coverage. [Inferred: from RS-711, which addresses mobile developers and lists Android and iOS only] This gives Platform-native a 1 on C2.
- The Core ML documentation page could not be read. [Documented: RS-715, status Unavailable] Core ML capabilities are not established. [Unverified: UC-700] Platform-native scores on C1 and C3 combine the ML Kit page with this unverified Core ML claim.
- Tesseract is an OCR engine with a neural network (LSTM) mode, support for more than 100 languages, a C and C++ API and an Apache 2.0 licence. [Documented: RS-712] It covers OCR only. [Inferred: from RS-712, which describes an OCR engine and no other model type] Tesseract is complementary to a general runtime and not an alternative.
- OpenCV's capabilities, platform support, licence and acceleration are not examined. [Unverified: UC-701] All OpenCV scores rest on this claim.
- Licence and maintenance of ONNX Runtime and ML Kit are not read. [Unverified: UC-706] C5 scores for them are 3.

### 7.5 Recommendation

- **Recommendation:** ONNX Runtime as the baseline for general inference on all platforms, with acceleration through execution providers where a benchmark shows a gain. Add Tesseract as an optional OCR module. Use ML Kit or Core ML directly only for a use case where the baseline fails the benchmark on a mobile Device.
- **Confidence: Low.** Reason: ONNX Runtime leads by 0.65, but the OpenCV and Core ML claims are Unverified, platform packaging and Rust binding are not examined, and no on-device benchmark exists (UC-004, UC-706).
- **Revisit conditions (6.6):**
  - an on-device benchmark shows ONNX Runtime misses the AI job SLO on the mobile hardware tier while a platform runtime meets it;
  - the CoreML or NNAPI execution provider is removed or stays in preview and blocks acceleration;
  - UC-700 or UC-701 is resolved and shows that Core ML or OpenCV covers the use cases better than the scores here;
  - the chosen face, embedding or OCR models are not available in ONNX format or under a usable licence.
- **Preliminary design choice:** confirmed as a direction, not as a decision.

## 8. Dependencies between tables

| From | To | Dependency |
|---|---|---|
| UI technology | Shared core technology | The binding generator follows the UI: flutter_rust_bridge for Flutter, UniFFI for Native. A change in section 2 changes section 3. |
| Shared core technology | AI runtime | The core calls the AI runtime. The Rust binding for ONNX Runtime is not examined (UC-706). |
| Database | Storage | The Catalog replication design (task 8.7) must copy a consistent database revision to Storage_Targets. The file system default does not change that rule. |
| Networking | Storage | A remote Storage_Target needs a transport and a fencing mechanism. The cloud option uses its own API. |
| Database | AI runtime | The vector index of sqlite-vec holds embeddings produced by the AI runtime. The index must be rebuildable (section 4.5). |

## 9. Summary

| Table | Recommendation | Confidence | ADR slot |
|---|---|---|---|
| UI technology | Flutter with native modules (provisional, tie with Native) | Low | [ADR-001](../11-decisions/ADR-001.md) |
| Shared core | Rust core, bound with flutter_rust_bridge for Flutter or UniFFI for Native | Low | [ADR-002](../11-decisions/ADR-002.md) |
| Database | SQLite with WAL and FTS5 on every node | Low | [ADR-006](../11-decisions/ADR-006.md) |
| Networking | HTTPS over TCP with TLS and resumable chunked transfer, QUIC later | Low | [ADR-012](../11-decisions/ADR-012.md) |
| Storage | Local file system as default Storage_Target, cloud as optional plug-in | Medium | [ADR-024](../11-decisions/ADR-024.md), [ADR-017](../11-decisions/ADR-017.md) |
| AI runtime | ONNX Runtime baseline, optional Tesseract OCR | Low | [ADR-014](../11-decisions/ADR-014.md) |

## 10. Unverified claims

The claims below are indexed in the [unverified-claims index](../10-validation/unverified-claims-index.md). UC-001 to UC-005 were seeded by task 3.1 and now link here. UC-006, UC-008, UC-210 to UC-215 are cited from earlier research tasks.

| Identifier | Used in |
|---|---|
| UC-001 | [Section 2.4](#24-evidence) |
| UC-002 | [Section 3.4](#34-evidence) |
| UC-003 | [Section 4.4](#44-evidence) |
| UC-004 | [Section 7.4](#74-evidence) |
| UC-005 | [Section 5.5](#55-recommendation) |
| UC-700 | [Section 7.4](#74-evidence) |
| UC-701 | [Section 7.4](#74-evidence) |
| UC-702 | [Section 3.4](#34-evidence) |
| UC-703 | [Section 2.4](#24-evidence) |
| UC-704 | [Section 4.4](#44-evidence) |
| UC-705 | [Section 4.4](#44-evidence) |
| UC-706 | [Section 7.4](#74-evidence) |
| UC-707 | [Section 5.4](#54-evidence) |
| UC-708 | [Section 2.4](#24-evidence) |
