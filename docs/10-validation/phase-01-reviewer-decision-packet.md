# Phase 01 Reviewer Decision Packet

| Field | Value |
|---|---|
| Title | Phase 01 Reviewer Decision Packet |
| Status | Draft — awaiting Reviewer decisions |
| Version | 0.1.0 |
| Last updated | 2026-11-30 |
| Linked requirements | [R24.6](../../.kiro/specs/personal-media-ecosystem/requirements.md), [R19.2](../../.kiro/specs/personal-media-ecosystem/requirements.md), [R25.4](../../.kiro/specs/personal-media-ecosystem/requirements.md) |
| Source document | [phase-01-pragmatic-readiness.md v0.1.1](./phase-01-pragmatic-readiness.md) |

---

## 1. Verified repository state

**All 23 task groups complete.** `tasks.md` has no unchecked `- [ ]` items.

**Working-tree state (git status):**

| File | State |
|---|---|
| `.kiro/specs/personal-media-ecosystem/tasks.md` | Modified (task 23 added and checked) |
| `.kiro/specs/personal-media-ecosystem/tasks.meta.json` | Modified |
| `docs/00-product/index.md` | Modified (index v0.12.1) |
| `docs/10-validation/change-register.md` | Modified (task 23 row added) |
| `docs/10-validation/phase-01-pragmatic-readiness.md` | Untracked (new document, v0.1.1) |

No uncommitted deletions. No pre-existing user modifications were overwritten. The backup at `d:\Workspace\Personal Media Ecosystem-backups\20261130-152429\` is unchanged.

**Decision register count:** 108 rows, 20 Decided, 88 Open (authoritative count per section 2.1 of the pragmatic readiness document).

**ADR statuses:**

| ADR | Status | Subject |
|---|---|---|
| ADR-001 | Proposed | UI technology (Flutter / native) |
| ADR-002 | Proposed | Shared core technology (Rust + binding) |
| ADR-006 | Proposed | Database (SQLite) |
| ADR-007 | Proposed | Asset/Revision/Replica modeling |
| ADR-008 | Proposed | Originals immutability mechanism |
| ADR-024 | **Accepted** | Storage abstraction |

---

## 2. Bundle A — Six risk dispositions

> **Important distinction (section 5.1.1 of the readiness document):** not all six require "acceptance". Mitigation, verification, and acknowledgment are each sufficient depending on the risk. Blind acceptance of an unmitigated risk is never the right answer.

### RK-T01 — Flutter/Rust core platform access

| Field | Content |
|---|---|
| Statement | Flutter and the Rust core with UniFFI or flutter_rust_bridge do not give the media, background, and native-module access the Ecosystem needs on one or more platforms (UC-001, UC-002, UC-702) |
| Phase 01 exposure | **Entry.** Phase 01 builds the shell and core binding; the stack is chosen when the first line is written |
| Blocker type | Entry blocker |
| Proposed disposition | **Mitigation:** run a per-platform spike before writing product code. The spike reads the Device media library, calls the Rust core via the binding, and runs a background task. If the spike fails on the initial platform, the Reviewer must decide before continuing |
| Required evidence (Phase 01 exit) | Spike report on the Phase 01 target platform; 01-A1–01-A5 test suite running. If the spike result reopens ADR-001 or ADR-002, those ADRs are updated and the Phase 01 exit records the revised status |
| Missing roadmap criterion | No Phase 01 acceptance criterion currently names a per-platform spike. The roadmap amendment adds: "A per-platform spike demonstrates media library access, core binding, and background execution before the first vertical slice ships" |
| Residual risk after mitigation | Platforms outside the initial target remain unvalidated (Medium/Low). Mitigated by restricting Phase 01 to one platform |
| Explicit acceptance necessary? | **No.** Mitigation (the spike) is sufficient. The Reviewer records "proceed under spike-validated mitigation on [platform]" |
| Reversibility | **Yes.** ADR-001/002 reopen cheaply before Phase 02 commits to the full platform matrix |
| **Reviewer decision required** | (a) Approve the spike criterion as the roadmap amendment, naming the initial platform; (b) confirm that Phase 01 is restricted to that platform until the spike passes |

---

### RK-T02 — Catalog capacity/performance

| Field | Content |
|---|---|
| Statement | SQLite with FTS5 and WAL mode does not sustain Catalog concurrency or size for Large and Very Large Library_Scenarios (UC-003, UC-704, UC-705) |
| Phase 01 exposure | **Exit only.** The capacity question cannot be answered before the catalog exists; 01-A4 is the test |
| Blocker type | Exit condition, not an entry blocker. Phase 01 may start. It must not exit until 01-A4 passes or the gap is recorded |
| Proposed disposition | **Verification.** The 01-A4 benchmark on RD-S (and RD-M if time allows) replaces the Capacity_Model Assumptions for the catalog. If the p95 target is missed, the Reviewer decides whether to fix SQLite tuning, engage the contingency (PostgreSQL split), or adjust the SLO |
| Required evidence (Phase 01 exit) | Benchmark run on RD-S, p95 latency measured against the SLO-01 ingest and SLO-02 browse targets. Hardware and dataset recorded. If a gap is found, an amendment-log entry states the disposition |
| Missing roadmap criterion | The existing 01-A4 references "p95 targets of the SLO section" but J-03 is FAIL because no SLO currently names the specific p95 target value. **Correcting 01-A4** (the J-03 arm) is the other missing criterion — it is an editorial fix to J-03, not a new requirement |
| Residual risk after mitigation | The Large-library scale gap remains open until a future benchmark on RD-L (Phase 02 or 03). That is acceptable: Phase 01 is Small/Medium |
| Explicit acceptance necessary? | **No.** Measurement at exit is the disposition. If the measurement fails, the Reviewer decides the contingency at that point |
| Reversibility | **Yes.** The repository interface (ADR-024, Accepted) keeps the store swappable. SQLite can be replaced before the first Hub deployment |
| **Reviewer decision required** | (a) Confirm that RK-T02 blocks the Phase 01 exit, not the entry; (b) confirm that the J-03 01-A4 target correction is authorized (the specific p95 value from the SLO section must be named in 01-A4) |

---

### RK-T05 — Capacity_Model inputs unmeasured (measurement aspect only)

| Field | Content |
|---|---|
| Statement | Capacity_Model inputs (A-CM01–A-CM30) are unmeasured, so storage, time, and throughput figures are far from real values and tier RPO/RTO targets may be unreachable |
| Phase 01 exposure | **Scoped: measurement aspect at exit.** The RPO half belongs to O-2 and Phase 03. The Phase 01-relevant part is replacing the top-ranked Assumptions with measurements from 01-A4 |
| Blocker type | Exit condition for the measurement arm |
| Proposed disposition | **Verification.** Phase 01's benchmark (01-A4) replaces the top Capacity_Model inputs: disk throughput, catalog ingest rate, browse p95. The O-2 (Critical RPO capacity gap) aspect is deferred to Phase 03 and does not block Phase 01 |
| Required evidence (Phase 01 exit) | The 01-A4 benchmark report lists the actual measured values for the top-ranked Assumptions (A-CM15, A-CM16, A-CM28, A-CM30 and the benchmark plan's B-07/B-10 items) and updates the Capacity_Model where the measurements replace low-confidence estimates |
| Residual risk after mitigation | The O-2 RPO gap stays open (Phase 03 obligation). The Capacity_Model still has 230+ Low-confidence inputs. This is acceptable for Phase 01 |
| Explicit acceptance necessary? | **No.** Verification at exit is the disposition for Phase 01. The O-2 decision is separate (see section 7) |
| Reversibility | Yes |
| **Reviewer decision required** | Confirm that RK-T05 is scoped to its measurement aspect for Phase 01 (O-2 RPO aspect deferred to Phase 03). The Reviewer may also wish to decide now whether to propose raising RK-T05 impact to High (section 4.4 of risk-disposition.md gives the evidence for and against) |

---

### RK-S05 — Untrusted media parsers

| Field | Content |
|---|---|
| Statement | A decoder or parser exploit in a media file runs code in the Device or Hub process (TM-A4) |
| Phase 01 exposure | **Entry (design) and exit (fuzzing).** Phase 01 ingests untrusted media files. The isolation design must exist before writing the import path. Fuzzing runs after the import path exists |
| Blocker type | **Entry:** the isolation design is a LEVEL 1 safety prerequisite. **Exit:** the fuzzing harness run |
| Proposed disposition | **Mitigation:** (1) before code is written, design the parser isolation boundary — parsers open Originals read-only, run behind an isolation boundary (minimum: a process or sandbox boundary that prevents key material access; preferred: a sandboxed process or a securely compiled codec library with no network access); (2) during Phase 01, run a fuzzing harness against the parser set on the initial platform; (3) the isolation boundary type and the fuzzing result are both Phase 01 exit evidence |
| Required evidence | LEVEL 1: a one-page isolation design document naming the boundary type, what cannot cross it (key material, write handles, OS credentials), and how it is enforced on the initial platform. LEVEL 2: a fuzzing run report (minimum: AFL or libFuzzer on the JPEG, PNG, MP4, and RAW parsers used in the slice) |
| Missing roadmap criterion | No Phase 01 acceptance criterion names parser isolation or fuzzing. The roadmap amendment adds: "The import path runs parsers behind a documented isolation boundary. A fuzzing harness runs against the parser set before Phase 01 exits" |
| Residual risk after mitigation | Fuzzing can find known-pattern crashes; zero-days are not guaranteed to surface. Detectability stays Low. The residual is explicitly recorded in the Phase 01 exit record |
| Explicit acceptance necessary? | **For the residual risk, yes.** After the spike and fuzzing pass, the Reviewer records acceptance of the residual risk (zero-days not guaranteed to surface) with the evidence cited |
| Reversibility | The isolation design is reversible. A shipped weak boundary is costly to retrofit — this is why LEVEL 1 must happen first |
| **Stop condition** | If parser isolation is impossible on the selected platform at acceptable cost, Phase 01 stops and the Reviewer decides |
| **Reviewer decision required** | (a) Approve the isolation-design criterion and the fuzzing-harness criterion as roadmap amendments; (b) state the minimum acceptable isolation boundary (process isolation, OS sandbox, or restricted library linking); (c) confirm readiness to record residual-risk acceptance after the Phase 01 exit evidence is submitted |

---

### RK-C04 — Blueprint not validated by implementation

| Field | Content |
|---|---|
| Statement | The Blueprint is not validated by an implementation, so design errors remain until Phase 01 and later |
| Phase 01 exposure | **Entry (live from day 1).** The risk exists because Phase 01 has not happened yet |
| Blocker type | Entry condition (acknowledgment needed); the risk dissolves as Phase 01 progresses |
| Proposed disposition | **Acknowledgment** — not acceptance of a permanent risk. Phase 01 is precisely the first validation run. The residual shrinks as 01-A1–01-A5 pass. Any design error found during Phase 01 is recorded as an amendment-log entry and carried to the Phase 01 exit record |
| Required evidence | Phase 01 exit: 01-A1–01-A5 passing test reports, plus any amendment-log entries recording design corrections found during implementation |
| Residual risk | Errors Phase 01 does not cover (later-phase design) remain open. The Blueprint's amendment process handles them |
| Explicit acceptance necessary? | **No blind acceptance.** The Reviewer records: "Phase 01 is authorized as the first Blueprint validation run. Design corrections are recorded in the amendment log. The risk is acknowledged, not accepted as permanent" |
| Reversibility | N/A — the risk dissolves as evidence accumulates |
| **Reviewer decision required** | Record the acknowledgment: Phase 01 may start, with design corrections recorded in the amendment log as they are found |

---

### RK-C03 — Phase-order violation

| Field | Content |
|---|---|
| Statement | Roadmap complexity ratings and phase ordering are Assumptions, and a later measurement changes the order or the effort |
| Phase 01 exposure | **Exit only.** The exit review re-reads the roadmap ratings against the actual Phase 01 effort |
| Blocker type | Exit condition, not an entry blocker |
| Proposed disposition | **Verification at exit.** At the Phase 01 exit review, the complexity ratings (A-RP01 for Phase 01, A-RP02 for Phase 02, etc.) are re-read against the actual effort. If a later phase's rating is revised, the roadmap is updated through the amendment log |
| Required evidence (Phase 01 exit) | The Phase 01 exit record includes: actual elapsed time vs. the M complexity estimate; whether any roadmap ordering assumption was falsified; amendment-log entries for any ordering change |
| Residual risk | Ordering violations in later phases are not prevented by Phase 01's exit check. Each phase entry repeats the check |
| Explicit acceptance necessary? | **No.** Verification at the exit is the disposition |
| Reversibility | Yes — ratings are Assumptions and change through the amendment log |
| **Reviewer decision required** | Confirm that RK-C03 is a Phase 01 exit condition (re-read at exit) rather than an entry blocker |

---

## 3. Bundle B — D-39 and R24.6

**The requirement:** R24.6 verbatim — "THE final report SHALL state that the Blueprint is ready to begin Roadmap_Phase 01 only when every acceptance group has passed and every open Critical or High risk has a recorded Reviewer acceptance."

The situation: 0 of 11 groups pass under the roadmap-wide standard; 26 High risks have no recorded acceptance. The historical final report verdict is NOT READY and must stay on record. The proposal's scoped entry gate narrows both conditions to Phase 01-relevant items.

### Option A — Scoped Phase 01 authorization (recommended)

**What it means:** The Reviewer records a phase-scoped Phase 01 authorization (D-10) that sits alongside the R24.6 NOT READY verdict. The final report is not rewritten. D-10 notes that the authorization is scoped to Phase 01-relevant conditions (the six risks dispositioned, gate checklist passed) and that the roadmap-wide R24.6 conditions remain open at their own phase gates.

**Normative impact:** None. R24.6 governs what the final report's Blueprint-readiness statement says. It does not govern when engineering may start on a phase whose own gate has been passed. The R24.6 verdict and the Phase 01 authorization are different records.

**Backward compatibility:** The historical NOT READY verdict remains unchanged. All historical acceptance check results remain unchanged.

**Future phase implications:** The same pattern applies to Phase 02–08. Each phase entry records its scoped authorization alongside the evolving NOT READY verdict.

**Governance complexity:** Low. No amendment, no requirement change, no rewrite. One additional record (D-10) in `reviewer-decisions.md`.

**Traceability:** D-10 cites D-39 (this reading), the six risk dispositions (D-09 rows), and the gate checklist.

### Option B — Amend R24.6

**What it means:** Insert an explicit phase-specific readiness interpretation into R24.6 through the amendment process. Example amendment text: "For the purpose of beginning a Roadmap_Phase, 'ready' in this criterion means that every acceptance group relevant to that phase has passed and every High or Critical risk exposed by that phase has a recorded Reviewer disposition, as determined by the phase's entry gate."

**Normative impact:** Changes R24.6's normative meaning. The original wording is preserved in the amendment log and in the historical final report.

**Backward compatibility:** Preserved via the amendment log (Appendix F, next free AM id after AM-15).

**Future phase implications:** Cleaner governance once the amendment is in place, but adds amendment overhead now.

**Governance complexity:** Medium. Requires an amendment entry, an edit to `requirements.md` Appendix F, and updates to the traceability matrix and the final report.

### Recommendation: Option A

Option A requires no normative change and no amendment. The two records (R24.6 NOT READY and D-10 Phase 01 authorized) are logically consistent: the Blueprint as a whole is not ready for all phases; Phase 01 specifically is authorized to start.

Option B is more explicit and self-documenting in `requirements.md`, but adds amendment overhead now for a problem Option A solves with a single record. Option B becomes appropriate if the same interpretation is needed repeatedly across phases, at which point one amendment is cheaper than N records.

**Reviewer decisions required:**

| # | Decision |
|---|---|
| D-39a | Select Option A or Option B |
| D-39b | If Option B: approve the amendment text and direct the Author to apply it |
| D-39c | In both cases: confirm that the historical NOT READY verdict in `final-report.md` is preserved unchanged |

---

## 4. Bundle C — D-40 and ADR statuses

> **Ground rule:** Proposed ADRs are not approved architectural decisions. The entry gate must not silently treat them as such. Where a constraint is already normative through an Invariant, Requirement, or Accepted ADR, that normative source is cited — not the Proposed ADR.

### ADR-024 — Storage abstraction (Accepted)

No decision needed. The storage-abstraction port and the write-once, no-overwrite rule are normative. Phase 01 implements them.

---

### ADR-008 — Originals immutability mechanism (Proposed)

**What is already normative:** INV-001 is an Approved Invariant. Original media may not be altered or deleted by the Ecosystem after ingest. This is non-negotiable.

**What is provisional (ADR-008 Proposed):** The specific mechanism — content-addressed storage, hash-verification reads, the write path in the storage driver. These choices are correct and should be implemented as stated, but ADR-008 as a Proposed record means the Reviewer has not formally approved them.

**Can implementation proceed?** Yes, under provisional constraints:
- The import path must implement the hash-verification design (write checksum at ingest, verify at read, refuse write-open on Originals in the storage interface).
- If Phase 01 implementation reveals that the design cannot enforce INV-001 on the target platform, Phase 01 stops (stop condition 2).
- Phase 01 exit: 01-A1 passes → the design is validated → ADR-008 may be moved to Accepted at that point.

**Irreversible decisions:** The write-once object naming convention and the no-overwrite storage interface. Once the catalog schema carries object addresses derived from this convention, reverting is expensive. **The Reviewer should confirm the convention before the first migration is written.**

**Policy options:**
- **Policy B (recommended for ADR-008):** Keep Proposed, with the constraint that INV-001 and the hash-verification design govern the implementation. Resolve to Accepted at Phase 01 exit when 01-A1 passes.

**Reviewer decision required:**
- Confirm that the hash-verification design (write checksum at ingest, verify at read, refuse write-open on Originals) is the approved working model for Phase 01.
- Confirm that ADR-008 will be moved to Accepted at Phase 01 exit if 01-A1 passes, or reopened if it fails.

---

### ADR-007 — Asset/Revision/Replica modeling (Proposed)

**What is already normative:** INV-012 (no merge on checksum alone) is an Approved Invariant. The five-aggregate shape (Media_Asset, Media_Revision, Media_Component, Stored_Object, Replica) is defined in the domain model.

**What is provisional (ADR-007 Proposed):** The precise data-model shape — the Replica sub-object structure, the Stored_Object vs. Media_Revision boundary, the Replica row's fields. The domain model document defines these but ADR-007 as Proposed means the Reviewer has not formally approved the full model.

**Can implementation proceed?** Yes, under provisional constraints:
- Phase 01 builds the five-aggregate shape as specified in the domain model.
- The Catalog schema must carry a `schema_version` from the first migration, so later phases can walk schema versions.
- Phase 01 exit: 01-A2 passes (no merge on checksum) → ADR-007 survives. If INV-012 cannot be enforced as modeled, the model is revised through the amendment log.

**Irreversible decisions:** The aggregate identity rules. Once assets have been ingested with a particular Media_Asset identity scheme, changing the identity scheme is a breaking migration. **The Reviewer should confirm that equal-checksum → equal Stored_Object but NOT equal Media_Asset is the approved identity rule before the first asset is ingested.**

**Policy options:**
- **Policy B (recommended for ADR-007):** Keep Proposed, with the constraint that the five-aggregate shape and the equal-checksum identity rule govern the implementation. Resolve to Accepted at Phase 01 exit when 01-A2 passes.

**Reviewer decision required:**
- Confirm: "Two files with the same checksum and no pairing rule that relates them produce two distinct Media_Assets, backed by one Stored_Object." This is the equal-checksum identity rule.
- Confirm that ADR-007 will be moved to Accepted (or reopened) at Phase 01 exit based on the 01-A1/01-A2 evidence.

---

### ADR-006 — Database: SQLite (Proposed)

**What is already normative:** The roadmap names ADR-006 as a Phase 01 exit deliverable: "confirm or reopen after the 01-A4 benchmark." The Catalog schema version rule (R30.3, offline-versioning-migration section 4) is normative regardless of the database engine.

**What is provisional:** The SQLite choice itself. If 01-A4 shows SQLite cannot hold the Small-scenario p95 targets, ADR-006 is reopened. The repository interface (ADR-024, Accepted) keeps the store swappable.

**Can implementation proceed?** Yes. SQLite is the working model for Phase 01. The contingency (PostgreSQL split) is documented in ADR-006 and in the risk register.

**Irreversible decisions:** The schema format is engine-independent (SQL, carried in the catalog schema version). The store swap preserves the schema.

**Policy options:**
- **Policy B (recommended for ADR-006):** Keep Proposed, resolve at Phase 01 exit based on 01-A4.

**Reviewer decision required:**
- Confirm that SQLite is the Phase 01 working model and that ADR-006 is confirmed or reopened at Phase 01 exit based on 01-A4 results.

---

### ADR-001 — UI technology: Flutter (Proposed)

**What is already normative:** Nothing in the Invariants or Requirements mandates a specific UI framework. The roadmap names ADR-001 as a Phase 01 deliverable.

**What is provisional:** The Flutter choice and the flutter_rust_bridge binding.

**Can implementation proceed?** Yes. The per-platform spike (RK-T01 condition) is the Phase 01 validation vehicle. If the spike fails, ADR-001 is reopened before Phase 01 exits.

**Irreversible decisions:** Low. The core is behind a contract (ADR-002's binding interface); swapping the UI before Phase 02 commits to the platform matrix is feasible.

**Policy options:**
- **Policy B (recommended for ADR-001):** Keep Proposed, confirm or reopen at Phase 01 exit based on the spike result.

**Reviewer decision required:**
- Confirm that Flutter (with flutter_rust_bridge for the Rust core) is the Phase 01 working model and that ADR-001 is confirmed or reopened at Phase 01 exit.

---

### ADR-002 — Shared core technology: Rust + flutter_rust_bridge (Proposed)

Same analysis as ADR-001. The core language (Rust) has a stronger lock-in than the binding. Rewriting the core in Phase 02 is expensive. The Reviewer should note this.

**Irreversible decisions:** Rust as the core language, once more than a few thousand lines exist, is expensive to replace. This is the one decision where Policy A (accept before implementation) has a reasonable case — but the spike evidence is exactly what would justify acceptance, so Policy B with a Phase 01 exit record is still the cleaner sequencing.

**Reviewer decision required:**
- Confirm that Rust + flutter_rust_bridge is the Phase 01 working model and that ADR-002 is confirmed at Phase 01 exit (or, if the Reviewer prefers, accepted before implementation given the higher lock-in cost of Rust).
- Note: if the Reviewer chooses Policy A (accept ADR-002 before code), the Phase 01 spike must still run to confirm ADR-001.

---

### Summary: D-40 policy decisions

| ADR | Recommended policy | Key irreversible decision | Phase 01 exit trigger |
|---|---|---|---|
| ADR-024 | Accepted (already) | — | — |
| ADR-008 | B (Proposed, constrained) | Write-once object naming convention | 01-A1 passes |
| ADR-007 | B (Proposed, constrained) | Equal-checksum identity rule | 01-A2 passes |
| ADR-006 | B (Proposed, confirm at exit) | Schema format (engine-independent) | 01-A4 benchmark |
| ADR-001 | B (Proposed, confirm at exit) | Flutter binding surface | Spike result |
| ADR-002 | B preferred; Policy A also defensible | Rust as core language | Spike result |

**Reviewer decision required (D-40):** For each ADR above, confirm Policy A or Policy B. For ADR-007 and ADR-008, confirm the specific working-model constraints stated above (equal-checksum identity rule; hash-verification design).

---

## 5. Bundle D — Hygiene authorization

### Items authorizable now (Author pass, no Reviewer approval needed beyond this table)

| Item | Location | Action | Safe? | Notes |
|---|---|---|---|---|
| `__pycache__/capacity_model.cpython-314.pyc` | `docs/10-validation/__pycache__/` | Delete the directory and `.pyc` | **Yes** | Generated by `python` without `-B`. Re-created whenever `capacity_model.py` is imported without `-B`. No content loss |
| Stray file: see below | `docs/00-product/rd-05-run-liveness-proposal.md` | Move or index: see below | **See below** | Requires the Reviewer's choice |

### Stray file analysis

**Copies:**

| Path | Size | Last written | Content |
|---|---|---|---|
| `docs/00-product/rd-05-run-liveness-proposal.md` | 51,989 bytes | 2026-11-30 ~18:21 | An older version of `tasks.md` (530 lines, through task 21.x checkboxes) |
| `docs/10-validation/rd-05-run-liveness-proposal.md` | 140,082 bytes | 2026-11-30 ~20:18 | The actual RD-05 run-liveness proposal (a Blueprint document, written in task 21.3) |

**Authoritative source:** `docs/10-validation/rd-05-run-liveness-proposal.md`. The `docs/00-product/` copy is a misplaced copy of `tasks.md` written by a sub-agent in error; it has no Blueprint content.

**Proposed action:** Delete `docs/00-product/rd-05-run-liveness-proposal.md` (it is not a Blueprint document, is not indexed, and has no unique content). The authoritative document in `docs/10-validation/` is unaffected.

**Risk of deletion:** None. The file is an accidental duplicate of an older `tasks.md`. The authoritative version at `docs/10-validation/rd-05-run-liveness-proposal.md` is untouched.

### Metadata corrections requiring evidence

The following items require the Reviewer's authorization for the date-convention reason (future-dated headers cannot be replaced without evidence of the true edit date, per the CONVENTIONS.md date-convention policy):

| Item | Current state | Recommended action |
|---|---|---|
| 26 future-dated headers (2026-12-01 to 2026-12-04) | Classified as "unverified future date" in `date-audit.md` | The CONVENTIONS policy (section 5) classifies them as such. They remain until an authoritative date can be established. The Author may set them to `date not recorded` as an alternative |
| 7 placeholder `2025-01-01` headers | No real date recorded | CONVENTIONS section 5: retain as `2025-01-01 (placeholder)` |
| ADR status vocabulary | Now documented in CONVENTIONS 3.1 | Confirmed correct. No edit needed |
| `design.md` link rule (D-37) | 4 links from docs/ to design.md | Author may convert to plain text citations. Low priority. Does not affect Phase 01 |

### Hygiene decisions required from the Reviewer

| # | Decision |
|---|---|
| H-1 | Authorize deletion of `docs/00-product/rd-05-run-liveness-proposal.md` (the misplaced `tasks.md` copy) and an index update |
| H-2 | Authorize `__pycache__` and `.pyc` removal |
| H-3 | Authorize the date treatment: retain future-dated headers as "unverified future date" (current policy), or authorize the Author to set them to `date not recorded` |
| H-4 | Authorize the `design.md` link fix (D-37), if desired, as a low-priority Author pass |

---

## 6. Bundle E — D-10: Phase 01 entry gate

The 10-item checklist from section 14 of `phase-01-pragmatic-readiness.md`.

| # | Gate item | Existing supporting evidence | Missing evidence | Responsible | Entry or exit |
|---|---|---|---|---|---|
| 1 | 01-A1 to 01-A5 defined and measurable; 01-A4 target corrected | J-01, J-02, J-13 (PASS); 01-A1–01-A5 in roadmap 5.2 | The corrected 01-A4 SLO reference (J-03 arm — editorial fix); other four J-03 arms defer to Phases 04–07 | Author (editorial fix), Reviewer (confirms scope) | Exit |
| 2 | INV-001/012/016 enforcement design in executable-testable form | C-03, C-04, C-08, C-09, C-10 (PASS); K-06 (PASS); FF-001, FF-012, FF-016 defined | Executable test designs (property statements, PBT generators) as artifacts — none yet exist as runnable files | Author (writes test designs) | Entry/Level 1 |
| 3 | Parser isolation design (RK-S05) | H-01 to H-08 (PASS: threat model, media as untrusted input) | Isolation-design document (1 page); fuzzing harness plan | Author (writes); Reviewer (approves roadmap amendment, risk disposition for RK-S05) | **Entry (design), Exit (fuzzing run)** |
| 4 | Single-writer catalog model | A-11, E-01, E-02, D-02–D-05 (PASS) | A write-ownership statement in the Phase 01 design (structural, one page) | Author (writes) | Entry/Level 1 |
| 5 | Catalog schema version rule from first release | D-07, K-01 (PASS) | The Phase 01 design names the version constant and the change-log file | Author (writes) | Entry (design) |
| 6 | Six Phase 01-exposed High risks dispositioned by the Reviewer | J-08 (FAIL), D-09 rows | **The Reviewer's decisions** (this document, section 2) | **Reviewer** | **Entry** |
| 7 | Deferred capabilities explicitly excluded in the Phase 01 design | J-05, J-06 (PASS) | Exclusion list restated in the Phase 01 design document | Author (writes) | Entry (documentation) |
| 8 | No unresolved Phase 01-critical safety blocker; authorized hygiene pass completed | Various PASS checks | Hygiene pass authorized and executed (this document, section 5); mechanical-validation Run 3 | Author (executes); **Reviewer (authorizes)** | Entry (hygiene) |
| 9 | Two RD-05 boundary caveats as explicit constraints in the Phase 01 design (schema version; aggregate shape) | D-05a-8 (open, Phase 03); schema version already in the gate above | The constraints written into the Phase 01 design document (no RD-05 decision needed) | Author (writes) | Entry (documentation) |
| 10 | **Reviewer approval of the gate** | D-10 (open) | **This approval** | **Reviewer** | **Entry** |

**Items 2, 3, 4, 5, 7, 9** are small Author documentation artifacts (test designs, isolation design, ownership statement, exclusion list). They can be completed in one to two days once the Reviewer authorizes the gate.

**Items 1, 6, 8, 10** require Reviewer action: the 01-A4 target correction (editorial, then confirmed), the six risk dispositions, the hygiene authorization, and the gate approval itself.

---

## 7. Optional: O-2 decision

The O-2 Critical 1-hour RPO capacity gap is **not a Phase 01 blocker**. It concerns backup machinery first enforced in Phase 03.

Recommendation (from section 12.3–12.5 of `phase-01-pragmatic-readiness.md`): **defer the 1-hour commitment for Large and Very Large libraries until Phase 03 provides benchmark evidence; initially restrict Critical-tier eligibility to Small and Medium libraries.**

The five-alternative comparison is in section 12.3 of that document. No alternative has been shown to satisfy the 1-hour RPO without quantitative evidence. No parameters are finalized, no G1-C is adopted, AM-16 is not created.

This decision can be made after Phase 01 starts, before Phase 03 planning. It does not gate Phase 01.

---

## 8. Exact decisions requested from the Reviewer

Decisions in **bold** must be made before Phase 01 can start. Decisions in normal weight can be made in parallel or later.

| # | Decision | Bundle | Blocking? |
|---|---|---|---|
| **D-RK-T01** | Approve the spike criterion (platform, media library access, background task, core binding) as a roadmap amendment; confirm Phase 01 is restricted to the named platform | Bundle A | **Yes** |
| **D-RK-T02** | Confirm that RK-T02 blocks the Phase 01 exit (not entry); confirm authorization to fix the 01-A4 target reference (J-03 arm) | Bundle A | Yes (exit gate) |
| **D-RK-T05** | Scope RK-T05 to its measurement aspect for Phase 01; defer O-2 to Phase 03 | Bundle A | **Yes** |
| **D-RK-S05** | Approve the isolation-design criterion and fuzzing-harness criterion as roadmap amendments; name the minimum acceptable isolation boundary | Bundle A | **Yes** |
| **D-RK-C04** | Record the acknowledgment: Phase 01 is authorized as the first Blueprint validation run | Bundle A | **Yes** |
| **D-RK-C03** | Confirm that RK-C03 is a Phase 01 exit condition | Bundle A | Yes (exit) |
| **D-39a** | Option A or Option B for R24.6 | Bundle B | **Yes** |
| **D-40-ADR-008** | Confirm the hash-verification working model; confirm Policy B (Proposed, constrained; Accepted at exit if 01-A1 passes) | Bundle C | **Yes** |
| **D-40-ADR-007** | Confirm the equal-checksum identity rule; confirm Policy B | Bundle C | **Yes** |
| D-40-ADR-006 | Confirm SQLite as working model; Policy B; confirm at exit based on 01-A4 | Bundle C | No (exit) |
| D-40-ADR-001 | Confirm Flutter + flutter_rust_bridge as working model; Policy B | Bundle C | No |
| D-40-ADR-002 | Policy A or B for Rust core | Bundle C | No (but high lock-in) |
| **H-1** | Delete the stray file `docs/00-product/rd-05-run-liveness-proposal.md` | Bundle D | Soft-yes (keeps record clean) |
| H-2 | Delete `__pycache__` and `.pyc` | Bundle D | No |
| H-3 | Date treatment for future-dated headers | Bundle D | No |
| H-4 | `design.md` link fix | Bundle D | No |
| **D-10** | Approve the Phase 01 entry gate checklist | Bundle E | **Yes** |
| O-2 | Optional interim posture for the Critical RPO gap | Section 7 | No |

**Minimum decisions to unblock Phase 01:** D-RK-T01, D-RK-T05, D-RK-S05, D-RK-C04, D-39a, D-40-ADR-008, D-40-ADR-007, H-1 (recommended), and D-10. D-RK-T02, D-RK-C03, and the remaining D-40 decisions complete the picture but can be recorded concurrently.

---

## 9. What is NOT required to unblock Phase 01

This packet follows the YAGNI principle. The following are confirmed **not** required:

- Resolving RD-05 (all sub-decisions deferred to Phase 03 entry).
- Selecting the cryptographic library (ADR-026, Phase 02 K1 gate).
- Accepting the 20 non-Phase-01 High risks.
- Passing any additional acceptance checks beyond those in the Phase 01 entry gate.
- Resolving DD-06 (Phase 02 concern).
- Choosing the O-2 interim posture (can decide after Phase 01 starts).
- Finalizing k, D_min, D_cap for the verification deadline (Phase 03).
- Adopting AM-16 (reserved, not created).
- Making the R24.6 final report verdict say READY (it stays NOT READY under roadmap-wide criteria).

---

*This packet is authored by the engineering agent. No decisions in this packet have been approved. No risk has been accepted. No ADR has been adopted. No amendment has been recorded. All items await explicit Reviewer approval before Stage B may begin.*

---

## 10. Final Reviewer Action Summary (Task 24A clarification)

This section resolves the five ambiguities raised in Task 24A, provides the definitive consolidated decision table, and gives the complete git working-tree inventory.

### C-A — What is H-1?

**H-1 is a shorthand label used only in this packet (Tasks 24 and 24A).** It is NOT a register entry in `reviewer-remediation-plan.md`. The formal register entry is:

- **D-20b** (register open, `reviewer-remediation-plan.md` section 9): "Stray file `docs/00-product/rd-05-run-liveness-proposal.md` — remove or move."

The packet used H-1/H-2/H-3/H-4 as local hygiene shorthand for items that do not need new register rows. The authoritative identifiers are:

| Packet label | Register id | Subject |
|---|---|---|
| H-1 | D-20b | Delete or move the stray file |
| H-2 | D-20 | Delete `__pycache__` and `.pyc` |
| H-3 | D-04a / D-04b | Date treatment for placeholder and future-dated headers |
| H-4 | D-37 | `design.md` link fix |

**H-1 is fully independent of D-40.** It concerns a misplaced file (a 530-line copy of `tasks.md` written in error at `docs/00-product/`). It has no relationship to ADR-002 or any architectural decision.

**What happens if the Reviewer does not approve it?** The stray file remains un-indexed and in the wrong directory. This is cosmetic. It does not block Phase 01. The minimum decisions table in section C-D below marks it optional.

**When must it be resolved?** Before or during Phase 01 (before the implementation change register begins, to keep records clean). It is not a hard entry blocker, but it is recommended as part of gate item 8.

---

### C-B — RK-T05: definitive interpretation

The register entry `D-09/RK-T05` reads: *"Decide first, RD-05 O-2, then Phase 01."* That is the register's historical phrasing. The pragmatic readiness document (section 5.1, section 8) refined it. Here is the reconciled view:

**What RK-T05 actually requires in Phase 01:**

- At entry: the Reviewer records a disposition scoping RK-T05 to its **measurement aspect** for Phase 01. This is a register record (D-09/RK-T05 answered), not a measurement.
- At exit: 01-A4 benchmark replaces the top Capacity_Model inputs (A-CM15, A-CM16, A-CM28, A-CM30) with measured values. ADR-006 is confirmed or reopened.

**What belongs exclusively to O-2 and Phase 03:**

- The Critical 1-hour RPO commitment for Large and Very Large libraries.
- G1-C guard structure, verification deadline parameters (k, D_min, D_cap), run liveness.
- AM-16 (not created).

**Does RK-T05 need a Reviewer decision before entry? YES.** The existing register question asks whether the Reviewer accepts the residual risk of RK-T05 for the start of Phase 01. The answer needed is: *"Accept for Phase 01 start, scoped to the measurement aspect; the O-2 capacity gap is deferred to Phase 03 (D-09/RK-T05)."* This is a standard risk disposition record, not a new mechanism.

**Is RK-T05 an entry condition or exit condition?** Both. The **entry** condition is the Reviewer's disposition record (D-09/RK-T05 answered). The **exit** condition is the 01-A4 benchmark replacing the Assumptions.

**O-2 does not accidentally become a Phase 01 blocker.** The scoping of D-09/RK-T05 to the measurement aspect explicitly defers the O-2 RPO question to Phase 03. The Reviewer must only confirm this scoping at entry.

---

### C-C — D-39 versus D-39a: definitive interpretation

**D-39 does NOT exist in the current decision register** (`reviewer-remediation-plan.md`). The register's last entry is D-38. D-39 and D-40 were proposed in `phase-01-pragmatic-readiness.md` v0.1.1 (section 5.1.2 and section 12.2) as new decision items to be recorded. They are **proposals, not existing register rows**.

The confusing shorthand "D-39a" appeared in the previous minimum-decisions table in section 8 of this packet. Here is the correction:

| What the packet said | What it actually means | Authoritative action |
|---|---|---|
| D-39a (select Option A or B for R24.6) | A new decision the Reviewer must record. No existing register row. | The Reviewer records a Phase 01 scoped authorization (Option A) or directs an amendment to R24.6 (Option B). If Option A, the Author adds D-39 to the register as Decided. |
| D-40 (ADR treatment) | A new decision the Reviewer must record. No existing register row. | The Reviewer records per-ADR treatment. If approved, the Author adds D-40 and sub-items to the register as Decided. |

**The identifier that establishes the scoped Phase 01 authorization is D-10** (already in the register, Open: "Reviewer's Phase 01 start decision"). D-10 encompasses the gate approval, which includes recording the R24.6 reading and the per-ADR constraints. D-39 is the R24.6 sub-question, and it only needs to be a separate register row if the Reviewer wants that level of traceability. Option A is cleaner: answer D-10, cite the R24.6 reading inside D-10's decision text, and add D-39 as a Decided sub-entry.

**Required Reviewer action (using the exact authoritative identifier):** Approve D-10 (the Phase 01 start decision), recording inside its decision text: (1) the R24.6 reading chosen (Option A or B), (2) the six risk dispositions, and (3) the per-ADR working-model constraints. D-39 and D-40 are bookkeeping sub-entries that the Author creates afterward.

---

### C-D — Minimum Reviewer decisions: consolidated table

Every independent decision. Grouped decisions are shown. Total independent decisions: **12 mandatory + 6 optional**.

| Decision ID | Subject | Required Reviewer action | Entry or exit blocker | Consequence if not approved |
|---|---|---|---|---|
| **D-09/RK-T01** | Platform access (Flutter/Rust) | Disposition: mitigate. Approve the per-platform spike criterion as a roadmap amendment. Name the initial platform. | Entry | Phase 01 cannot start until the platform is named and the spike criterion approved. |
| **D-09/RK-T02** | Catalog scale | Disposition: verify at exit. Confirm RK-T02 blocks Phase 01 exit (not entry). Authorize the 01-A4 target correction (D-38 arm). | **Exit only** | Phase 01 may start but may not exit until 01-A4 produces measured results. |
| **D-09/RK-T05** | Unmeasured capacity inputs | Disposition: scope to measurement aspect. Record acceptance for Phase 01 start with the O-2 RPO aspect explicitly deferred to Phase 03. | Entry (record) + Exit (measure) | Without the entry record, J-08 stays FAIL. Without the exit evidence, 01-A4 is unresolved. |
| **D-09/RK-S05** | Media parser exploit | Disposition: mitigate. Approve the isolation-design criterion and fuzzing-harness criterion as roadmap amendments. Name the minimum acceptable isolation boundary. | Entry (design) + Exit (fuzz) | A missing isolation design is a LEVEL 1 safety prerequisite. Phase 01 must not begin writing the import path without it. |
| **D-09/RK-C04** | Blueprint not validated | Disposition: acknowledge. Record that Phase 01 is authorized as the first Blueprint validation run; design corrections go to the amendment log. | Entry | A formal acknowledgment record. No technical blocker, but required for J-08 scope. |
| **D-09/RK-C03** | Roadmap ordering risks | Disposition: verify at exit. Confirm this is a Phase 01 exit condition (ratings re-read at exit). | **Exit only** | Phase 01 may start. The exit review checks ratings. |
| **D-10** | Phase 01 entry gate | Approve the gate checklist from section 6 of this packet. Record inside D-10: (a) the R24.6 reading (Option A recommended); (b) the six risk dispositions; (c) per-ADR working-model constraints for ADR-007 and ADR-008 (see below). | Entry (gate approval) | No gate approval = no authorized Phase 01 start. |
| **ADR-007 working model** (sub-item of D-10 or separate D-40 record) | Asset identity rule | Confirm: "Two files with equal checksums and no pairing rule produce two distinct Media_Assets backed by one Stored_Object." Confirm Policy B (Proposed, constrained; confirm or reopen at Phase 01 exit when 01-A2 passes). | Entry (confirm before first ingest) | Without this confirmation, the equal-checksum identity rule is unapproved. Reversing it after first ingest is expensive. |
| **ADR-008 working model** (sub-item of D-10 or separate D-40 record) | Originals immutability mechanism | Confirm: "Parsers open Originals read-only; storage interface refuses write-open on Originals; hash verified at ingest; write-once object naming." Confirm Policy B (Proposed, constrained; confirm at Phase 01 exit when 01-A1 passes). | Entry (confirm before first import path is written) | Without this confirmation, the write-once convention is unapproved. Reversing it after the catalog schema is built requires a migration. |
| **D-20b (H-1)** | Stray misplaced file | Authorize deletion of `docs/00-product/rd-05-run-liveness-proposal.md` and index update. | Soft-entry (hygiene; recommended before Phase 01 starts) | The file remains un-indexed. Does not block Phase 01 technically, but pollutes the record. |
| **D-20 (H-2)** | Generated `.pyc` and `__pycache__` | Authorize removal of `docs/10-validation/__pycache__/` and its `.pyc` file. | Optional | Validation 14 continues to report a FAIL. No safety concern. |
| **R24.6 reading** (inside D-10 or separate D-39 record) | Phase 01 authorization reading | Confirm Option A (Phase 01 may start under the scoped entry gate while the R24.6 NOT READY verdict stands) or Option B (amend R24.6). Recommended: Option A. | Entry (must be part of D-10 record) | Without this reading, the scoped gate is a silent narrowing of a normative requirement. |

**Optional decisions (do not block Phase 01 start):**

| Decision ID | Subject | Note |
|---|---|---|
| D-40-ADR-006 | SQLite (ADR-006) | Confirm as working model; resolve at Phase 01 exit with 01-A4. |
| D-40-ADR-001 | Flutter (ADR-001) | Confirm as working model; resolve at Phase 01 exit with spike. |
| D-40-ADR-002 | Rust core (ADR-002) | Policy A (accept before code) or Policy B (confirm at exit). High lock-in; Reviewer may prefer Policy A. |
| D-04a / D-04b (H-3) | Date treatment | Retain "unverified future date" classification or authorize setting to `date not recorded`. |
| D-37 (H-4) | `design.md` links | Convert 4 Blueprint-to-design.md links to plain text citations. |
| O-2 | Critical RPO interim posture | Decide before Phase 03 planning. |
| D-12a | RK-T05 / RK-C01 rating changes | Bookkeeping only. No Phase 01 impact. |

**Count:** 12 mandatory independent decisions (the six D-09 rows, D-10, ADR-007 working model, ADR-008 working model, D-20b, D-20, R24.6 reading). The ADR-007/ADR-008 working-model confirmations may be recorded inside D-10 rather than as separate rows.

---

### C-E — Complete git working-tree inventory

There is exactly **one commit** in the repository (`289342b`, "first commit", 2026-12-01 09:41:56 +0700). Every working-tree change since the initial commit happened during the Blueprint tasks (tasks 1–24A). There is no prior uncommitted user work to protect.

| Path | Status | Change type | Task that made the change | Committed? |
|---|---|---|---|---|
| `.kiro/specs/personal-media-ecosystem/tasks.md` | Tracked, modified | Added tasks 22, 23, 24 (checkboxes + entries in the JSON wave table); task 23 checked | Tasks 22, 23, 24A (this session) | No |
| `.kiro/specs/personal-media-ecosystem/tasks.meta.json` | Tracked, modified | Execution history entries for tasks 1–21 were in HEAD; tasks 22–24A execution added by the agent | Tasks 22–24A | No |
| `docs/00-product/index.md` | Tracked, modified | Added rows for `phase-01-pragmatic-readiness.md` and `phase-01-reviewer-decision-packet.md`; version bumped from 0.9.0 (HEAD) to 0.13.0 | Tasks 22, 24 | No |
| `docs/10-validation/change-register.md` | Tracked, modified | Added rows 22, 23, 24; version bumped; change-register itself was in HEAD | Tasks 22, 23, 24 | No |
| `docs/10-validation/phase-01-pragmatic-readiness.md` | **Untracked** (new) | Created in task 22; corrected to v0.1.1 in task 23 | Tasks 22, 23 | No (never committed) |
| `docs/10-validation/phase-01-reviewer-decision-packet.md` | **Untracked** (new) | Created in task 24 | Task 24 | No (never committed) |

Evidence: `git log --all --oneline` shows one commit. `git diff HEAD --name-status` lists the four modified files. `git ls-files --others --exclude-standard` lists the two untracked files. All changes since HEAD are traceable to tasks 22–24A in this session.

**No pre-existing user modifications were overwritten.** The repository had exactly one commit before this session began.

---

### C-F — Hygiene authorization (confirmed)

| Item | Path | Safe to remove/change? | Action | Evidence |
|---|---|---|---|---|
| Misplaced stray file | `docs/00-product/rd-05-run-liveness-proposal.md` | **Yes.** It is 51,989 bytes and matches an older state of `tasks.md`. The authoritative RD-05 run-liveness proposal is at `docs/10-validation/rd-05-run-liveness-proposal.md` (140,082 bytes, task 21.3). The two files have different sizes and different content; the `docs/00-product/` copy has no unique content. | Delete + update index | File size comparison; task 21.3 audit trail |
| `__pycache__` | `docs/10-validation/__pycache__/capacity_model.cpython-314.pyc` | **Yes.** Generated by Python. Re-created when `capacity_model.py` is imported without `-B`. No content loss. | Delete the directory | Standard generated file |
| Future-dated headers (26 files) | Various | **Do not change.** No authoritative date can be established (see `date-audit.md`). | Retain classification "unverified future date" | CONVENTIONS.md date-convention policy |
| Placeholder dates (7 files) | Various | No change needed. CONVENTIONS declares `2025-01-01` a placeholder. | Retain | CONVENTIONS.md |
| `design.md` links | 4 links in Blueprint docs to `design.md` | **Optional author edit** only; no Reviewer approval required. | Convert to plain-text citations when the files are next edited | Low priority |

---

### C-G — ADR implementation boundaries

| ADR | Status | Reviewer decision before code? | Reason | Proposed treatment |
|---|---|---|---|---|
| ADR-024 | **Accepted** | No | Already normative. The storage-abstraction port and no-overwrite rule are binding. | Implement as specified. |
| ADR-008 | Proposed | **Yes — before writing the import path** | The equal-checksum write-once convention is an identity commitment. Once the catalog schema uses object addresses derived from this convention, reverting is a migration. The constraint is correct and must be implemented; but it must be a **Reviewer-approved provisional constraint**, not an unapproved proposal. | Policy B: confirm the hash-verification design as the working model; ADR-008 moves to Accepted when 01-A1 passes at Phase 01 exit. |
| ADR-007 | Proposed | **Yes — before writing the first asset row** | The equal-checksum identity rule (two files, one Stored_Object, two Media_Assets) is an identity commitment. This is INV-012's implementation; INV-012 is normative, but the specific Stored_Object vs. Media_Asset boundary shape is in ADR-007 (Proposed). | Policy B: confirm the equal-checksum rule as the working model; ADR-007 moves to Accepted when 01-A2 passes at Phase 01 exit. |
| ADR-006 | Proposed | No (exit only) | SQLite is the working model. The contingency (PostgreSQL) is documented. The schema format is engine-independent. 01-A4 is the validation vehicle. | Policy B: implement SQLite; confirm or reopen at Phase 01 exit based on 01-A4. |
| ADR-001 | Proposed | No (exit only) | Flutter is the working model. The per-platform spike (RK-T01 condition) is the Phase 01 validation vehicle. The UI layer can be swapped before Phase 02. | Policy B: implement Flutter; confirm or reopen at Phase 01 exit based on the spike result. |
| ADR-002 | Proposed | **Reviewer's choice** | Rust as the core language has the highest lock-in. Rewriting the Rust core in Phase 02 is expensive. Policy B is still feasible (the spike result at Phase 01 exit confirms it), but Policy A (accept before code) is also technically justified. | Reviewer decides: Policy A (accept ADR-002 before the first line of Rust core code) or Policy B (confirm at Phase 01 exit). Both are compatible with the entry gate. |

**Key distinction:**
- An **Approved Invariant** (INV-001, INV-012) is already a binding architectural decision. No ADR approval needed to enforce it.
- A **Reviewer-approved provisional implementation constraint** (the hash-verification design; the equal-checksum identity rule) is an authorized working model the engineer may code against, with an obligation to confirm or revise at Phase 01 exit.
- An **unapproved proposal** (a Proposed ADR where the Reviewer has not confirmed the working model) must not be treated as an approved decision. Implementing it without the Reviewer's confirmation is an unauthorized commitment.

ADR-007 and ADR-008 are currently in the third category. The Reviewer's confirmation moves them to the second category, allowing Phase 01 implementation to proceed.

---

**Files changed in this clarification (Task 24A):** Only `docs/10-validation/phase-01-reviewer-decision-packet.md` was updated (this section appended). No normative documents, risk statuses, ADR statuses, historical acceptance results, or requirements were modified.
