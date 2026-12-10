# Phase 02 entry plan (proposal for the Reviewer)

| Field | Value |
|---|---|
| Title | Phase 02 entry plan (proposal for the Reviewer) |
| Status | Draft. Decisions E1 to E9 recorded in section 7 (2026-12-05); increment 02.0 authorized |
| Version | 0.1.0 |
| Last updated | 2026-12-04 |
| Linked requirements | [R19](../../.kiro/specs/personal-media-ecosystem/requirements.md) (19.6, 19.7, 19.11), [R24](../../.kiro/specs/personal-media-ecosystem/requirements.md) (24.6) |
| Source | [roadmap.md](./roadmap.md) section 5.3 (Phase 02); [phase-01-exit-assessment.md](./phase-01-exit-assessment.md) section 10; [phase-01-limitations.md](./phase-01-limitations.md) sections 7 and 8; tasks 26.A to 26.G |

## 1. What Phase 02 asks for

A Device sends media to one Hub under controlled ingestion. The Hub never holds valuable media without an independent protection path (the Interim_Backup). A Device frees its local copy only after a valid Protection_Receipt. The roadmap lists 12 acceptance criteria (02-A1 to 02-A12), 10 fitness functions, the K1 key-management foundation (encrypted Interim_Backup, Recovery_Code confirmed before any encrypted write) and two drills (Hub loss, deletion not propagating to the Interim_Backup). Its complexity is rated L with Low confidence (A-RP02).

Compared with Phase 01, Phase 02 adds a second process role (the Hub), a network protocol, Device identity and pairing, encryption, a backup target, and two new platforms. It is much larger than Phase 01.

## 2. Starting point

| Exists after Phase 01 | Missing for Phase 02 |
|---|---|
| Catalog (schema 1.2), write-once store, import, sandboxed MP4 reader, read models, audit chain, all on Windows desktop | A UI (26.A, prerequisite); revision creation (26.B, prerequisite) |
| ADR-002 Accepted for the core on Windows; ADR-004 and ADR-013 Accepted (Hub as a role on a PC or home server) | ADR-012 (sync protocol) and ADR-011 (sync versus backup) are `Proposed`; wire format and transport not chosen |
| No network code and no network dependency | Transport, TLS, pairing, Device identity, encryption library: every one is a new dependency needing approval |
| Parser isolation for Windows only | An isolation mechanism and IS-1 to IS-9 tests for Linux and for Android, **before any media is parsed there** (RK-S05 open again) |

**Machine facts checked on 2026-12-04:** WSL 2 with Ubuntu 24.04 and Docker Desktop are installed, so Linux builds and tests can run locally and in CI (`ubuntu-latest`). The Android SDK, NDK 28 and 30, and `adb` are installed, but **no emulator image and no physical device were found**. The GitHub CLI is installed and signed in.

## 3. Proposed order: five increments, each with its own gate

Each increment ends with tests, a report and a Reviewer gate, as in Phase 01. No increment enables Device cleanup before the Protection_Receipt guard exists (Phase 02 rule 2).

| Increment | Content | Ends with | Platforms |
|---|---|---|---|
| **02.0 Prerequisites** | 26.F Linux part: the core builds and its tests pass on Linux; a Linux parser-isolation mechanism and IS-1 to IS-9 on Linux. 26.B revision creation (recording an edited file as revision N of an asset, never altering the Original). 26.A UI shell: choose folder, import with progress, timeline, posture, built with the UI technology the Reviewer picks | Core and isolation green on Windows and Linux; revision tests; UI runs on Windows and Linux | Windows, Linux |
| **02.1 Hub and pairing** | Hub process role on Linux; Device identity and pairing with a one-time token and fingerprint confirmation (RK-S06); every Hub command checks identity (INV-004); revocation | 02-A1, 02-A6 | Linux Hub, Windows or Linux Device |
| **02.2 Sync and Ingest_Receipt** | Sessions, manifests, checkpoints, resumable chunked transfer, stable operation identifiers, Ingest_Receipt after staging and checksum verification; offline reconciliation | 02-A2, 02-A3, 02-A5, 02-A8 | same |
| **02.3 K1, Interim_Backup and Protection_Receipt** | K1 foundation (keys, Recovery_Code with confirmation, per-object keys, no plaintext fallback, no key bytes in logs or Catalog); encrypted, versioned, non-deletion-propagating Interim_Backup writer and restore command; Protection_Receipt at the Standard tier minimum; Hub-loss drill | 02-A9, 02-A10, 02-A11, 02-A12 | same |
| **02.4 Cleanup gate and Android Device** | Device cleanup with the Protection_Receipt guard in one release (02-A4); AI-exclusion rule for Vault in job assignment (02-A7, tested against the job queue only, since no AI exists); Android Device: media library access, background transfer (RK-T01), Android parser isolation and its IS tests | 02-A4, 02-A7; Android IS tests; Phase 02 exit | Android Device |

Android comes last because no device or emulator is available yet and because every earlier increment can be built and tested on Windows and Linux. If the Reviewer wants Android earlier, 02.4's Android part can move after 02.0 once a device or emulator exists.

## 4. Decisions needed before 02.0 starts

| # | Decision | Options | Agent recommendation |
|---|---|---|---|
| E1 | Platform roles | (a) Hub on Linux, Devices on Android and Linux, Windows kept as a Device; (b) Hub on Linux, Devices on Android only; (c) other | (a): Windows is where Phase 01 was proved, and keeping it costs nothing extra |
| E2 | UI technology (ADR-001) | Flutter with flutter_rust_bridge (spiked in Phase 01, covers Windows, Linux and Android from one code base); native per platform with UniFFI | Flutter |
| E3 | Increment order | As in section 3, or move Android earlier | As in section 3 |
| E4 | Android test target | An Android device the Reviewer provides over USB; or an emulator image the agent downloads (several GB); or defer the choice to 02.4 | Decide now if possible; an emulator is enough for 02.0 to 02.3 build checks |
| E5 | Linux parser isolation | A dedicated sandbox using Linux namespaces with seccomp (for example through a small wrapper such as bubblewrap, a runtime dependency); or Landlock plus seccomp from Rust (a crate dependency) | Decide in 02.0 after a short spike of both; the agent asks again with measurements |
| E6 | Interim_Backup target for the tests | A second local disk or folder written by a separate process with its own credentials; an S3-compatible bucket with object lock (needs an account); a MinIO container in Docker | MinIO with object lock in Docker for tests (no account, versioning and retention available); the real household target decided before 02.3 exit |
| E7 | K1 in Phase 02 or exception | K1 in Phase 02 (roadmap default); or defer encryption and record the exception under node-trust section 7.3 | K1 in Phase 02 |
| E8 | New dependency classes | Phase 02 cannot be built without a transport and TLS stack, an async runtime, a cryptography library and an object-storage client. The agent proposes each with its alternatives when its increment starts, and adds none without approval | Approve the rule; decide each library when it is proposed |
| E9 | Who merges | Since the GitHub CLI is available: the agent opens PRs and merges documentation and code PRs after CI is green; gate decisions stay with the Reviewer | As stated; the Reviewer can withdraw it at any time |

## 5. Risks of this plan

1. **Size.** Phase 02 is several times Phase 01. The increments keep each step reviewable, but the L rating with Low confidence is probably optimistic.
2. **Android late.** Moving Android to the last increment pushes RK-T01 (media access, background work) to the end, where it is most expensive to fail. A device or emulator early lowers that.
3. **Network and crypto dependencies** enlarge the attack surface. Each one gets a review note (maintenance, licence, security history) before approval.
4. **ADR-012 and ADR-011 are Proposed.** Choosing the wire format in 02.2 is effectively deciding them; the agent will bring that choice to the Reviewer rather than make it silently.

## 6. Status

Decisions recorded (section 7). Increment 02.0 done. Increment 02.1 done, gate passed 2026-12-08 ([hub-pairing-v1.md](./hub-pairing-v1.md) section 11). Increment 02.2 done, gate passed 2026-12-08 ([sync-v1.md](./sync-v1.md) section 12). Next: 02.3, starting with the ADR-026 criteria and the spike.

## 7. Reviewer decisions (2026-12-05)

| # | Decision |
|---|---|
| E1 | Hub on Linux; Devices on Android and Linux; Windows kept as a Device |
| E2 | Flutter with flutter_rust_bridge for the UI. ADR-001 stays `Proposed` until the 02.0 UI shell runs on Windows and Linux |
| E3 | Increments in the order of section 3 |
| E4 | The Reviewer connects a physical Android device over USB with USB debugging. Not connected on 2026-12-05; needed by 02.4 |
| E5 | Spike both Linux isolation options in 02.0 and bring the measurements back before choosing. **Chosen 2026-12-07: B, Landlock plus seccomp** ([linux-isolation-spike.md](./linux-isolation-spike.md)) |
| E6 | MinIO with object lock in Docker for tests; the real household target decided before 02.3 exits. **Changed 2026-12-10 (Q1 of 02.3)**: MinIO is archived and its image cannot be pulled; Versity Gateway, pinned by digest, replaces it ([phase-02-3-proposal.md](./phase-02-3-proposal.md) section 2) |
| E7 | K1 in Phase 02 |
| E8 | Each new dependency is proposed with alternatives when its increment starts; none is added without approval |
| E9 | The agent opens PRs and merges after CI is green; gate decisions stay with the Reviewer |