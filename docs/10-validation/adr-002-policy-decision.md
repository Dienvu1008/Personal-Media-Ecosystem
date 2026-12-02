# ADR-002 — Rust Core: Policy A vs Policy B Decision

| Field | Value |
|---|---|
| Title | ADR-002 Rust Core: Policy A vs Policy B |
| Status | Draft, Reviewer decision recorded: Policy B (2026-11-30) |
| Version | 0.1.0 |
| Last updated | 2026-11-30 |
| Linked requirements | [R19.2](../../.kiro/specs/personal-media-ecosystem/requirements.md), [ADR-002](../11-decisions/ADR-002.md) |

---

## 1. Summary

**Reviewer decision (Task 26, 2026-11-30): Policy B.** ADR-002 stays Proposed. Rust is the provisional Phase 01 core technology. The binding spike is authorized and must pass its criteria before the catalog and storage implementation expands. Original text of this section: no Rust-core code until the Reviewer approves Policy A or B (condition now met for the spike only).

This document presents the two options with their engineering implications so the Reviewer can make an informed decision.

---

## 2. What ADR-002 decides

[ADR-002](../11-decisions/ADR-002.md) (Proposed) covers:
- Rust as the shared core language.
- flutter_rust_bridge as the Flutter ↔ Rust FFI binding.
- UniFFI as the native-shell ↔ Rust binding (if ADR-001 chooses a native UI over Flutter).

The core language is the most significant choice because it pervades all non-UI behavior: catalog operations, file hashing, storage driver, ingest gate, and audit. Everything that is not presentation or platform I/O calls into the Rust core.

---

## 3. What is already normative regardless of ADR-002

The following are binding whether or not ADR-002 is accepted before code is written:

- **INV-001**: Original media is never altered or deleted by the Ecosystem after ingest.
- **INV-012**: Two files with equal checksums and no pairing rule produce two distinct Media_Assets.
- **INV-016**: Tier assignment is part of the ingest commit transaction.
- **ADR-024** (Accepted): storage-abstraction port; the local storage driver attaches at this port.
- **ADR-007 working-model constraint** (Reviewer-approved): equal-checksum identity rule.
- **ADR-008 working-model constraint** (Reviewer-approved): write-once, hash-verification, Original preservation.

These constraints govern the behavior of any implementation, in any language.

---

## 4. Policy A — Accept ADR-002 before writing any Rust core code

**What it means:** The Reviewer moves ADR-002 from Proposed to Accepted. Rust + flutter_rust_bridge is the normative Phase 01 core technology. Implementation begins immediately on that basis.

### Arguments for Policy A

| Argument | Strength |
|---|---|
| **Lock-in is real and costly.** The first time `Cargo.toml` is committed, every later developer must have the Rust toolchain. Once business logic is in Rust, rewriting it in another language before Phase 02 requires either discarding the work or running a full rewrite on a live codebase. | Strong |
| **Phase 01 is proof that Rust works here.** The purpose of the spike (RK-T01) is to validate that flutter_rust_bridge gives acceptable media access, background execution, and native-module interop on the initial platform. The spike is a Phase 01 entry prerequisite. Running the spike on a Proposed ADR is an odd sequencing: the spike's purpose is to confirm the choice, which means the choice is essentially already made before the spike runs. | Moderate |
| **Cleaner governance.** An Accepted ADR means every engineer knows the decision is final. No one is tempted to hedge by writing a "language-agnostic" wrapper that is never used. | Moderate |
| **ADR-001 (UI) and ADR-002 (core) confirm together at Phase 01 exit.** If the spike fails, both ADRs reopen simultaneously, which is a coherent failure mode. If Phase 01 succeeds, both become Accepted at exit. | Moderate |

### Arguments against Policy A

| Argument | Strength |
|---|---|
| **The spike has not run yet.** Accepting before evidence exists is exactly the class of irreversible pre-evidence decision the Blueprint process was designed to prevent. | Strong |
| **The spike could fail.** On some platforms (Linux GTK edge cases, macOS app-sandbox limits on media access), flutter_rust_bridge may require workarounds. Accepting before the spike means a re-open requires a formal amendment. | Moderate |
| **Policy B offers the same practical outcome** without formal adoption before evidence. If the spike passes (the expected case), ADR-002 is confirmed at Phase 01 exit with evidence. The engineering work is identical. | Moderate |

### Practical consequence if Policy A is chosen

Rust-core code may begin immediately after the Reviewer's approval. The spike still runs; it confirms rather than establishes the decision.

---

## 5. Policy B — Keep ADR-002 Proposed, implement under a Reviewer-approved provisional constraint, confirm at Phase 01 exit

**What it means:** ADR-002 stays Proposed. The Reviewer approves a working-model constraint: "Rust + flutter_rust_bridge is the Phase 01 implementation approach; it is confirmed or reopened at Phase 01 exit based on the spike result and 01-A1 to 01-A5." Code is written against this constraint. The ADR is confirmed when the Phase 01 exit evidence exists.

### Arguments for Policy B

| Argument | Strength |
|---|---|
| **Separates evidence from decision.** The Reviewer can confirm ADR-002 when the spike result exists, not before. | Strong |
| **No practical difference in the code written.** The first-day engineering is identical under both policies. The difference is in the register, not in `Cargo.toml`. | Strong |
| **Reversibility without amendment.** If the spike reveals a serious problem (unexpected behavior on Windows), reopening under Policy B requires updating the working-model constraint record. Under Policy A it requires a formal amendment. | Moderate |
| **Consistent with ADR-007 and ADR-008 treatment.** Both are under Policy B with Reviewer-approved constraints. Consistency in governance is easier to maintain than policy-by-policy exceptions. | Moderate |

### Arguments against Policy B

| Argument | Strength |
|---|---|
| **Rust is higher lock-in than ADR-007 or ADR-008.** The equal-checksum identity rule (ADR-007) and the write-once convention (ADR-008) are both derivable from normative Invariants; a language change to something other than Rust is a bigger refactor than a schema migration. | Strong |
| **A Proposed core language is an odd statement.** Telling new engineers "the core is Rust, but we haven't decided" is confusing even if the distinction is administrative. | Weak |

### Practical consequence if Policy B is chosen

Rust-core code may begin once this working-model constraint is recorded: "Rust + flutter_rust_bridge is the Phase 01 implementation approach; ADR-002 is confirmed at Phase 01 exit when the spike result and 01-A1 to 01-A5 are available." The same constraint must be published to the Phase 01 engineering record so every contributor knows the approach.

---

## 6. Lock-in assessment

| Factor | Assessment |
|---|---|
| **Reversal cost before Phase 02** | Medium-High. A Rust core that passes the Phase 01 spike and 01-A1–A5 is ~thousands of lines. Rewriting it in another language is feasible but expensive if done before Phase 02. The contingency (native Swift/Kotlin core per platform) is documented in ADR-002. |
| **Reversal cost after Phase 02** | High. By Phase 02 the core handles sync sessions, ingest receipts, and the ingest gate with real production data. Replacing it requires a coordinated migration and a data-model freeze period. |
| **Reversibility of the Phase 01 work itself** | The storage driver (ADR-024 port) and the catalog schema (ADR-006) are language-independent. The domain model and test logic can be reimplemented. Only the FFI binding is Rust-specific. |
| **Testing implications** | Property-based tests for INV-001 (01-A1) and INV-012 (01-A2) are easiest to express in Rust. The harness is part of the Phase 01 evidence. |

---

## 7. Recommendation

**Policy B, with the following specific working-model constraint wording:**

> "Rust (with flutter_rust_bridge for the Flutter UI binding, or UniFFI for a native UI binding if ADR-001 is reopened) is the Phase 01 core implementation approach. This constraint is Reviewer-approved as of 2026-11-30. ADR-002 is confirmed as Accepted or reopened at Phase 01 exit, based on the per-platform spike result and the 01-A1 to 01-A5 test suite evidence."

The rationale: Policy B provides the same implementation freedom as Policy A while preserving the Blueprint's principle of evidence-before-commitment on irreversible decisions. The spike evidence (expected before the first significant core code ships) will almost certainly confirm ADR-002, at which point the register is updated with no amendment overhead.

The only scenario that argues for Policy A is if the Reviewer finds the "Proposed while implementing" state too confusing for contributors. If so, Policy A is fully acceptable; the Phase 01 engineering outcome is the same.

---

## 8. Required Reviewer decision

**Choose one:**

| Choice | Action |
|---|---|
| **Policy A** | Approve ADR-002 as Accepted. The Author updates the ADR-002 header and the ADR index. Rust-core implementation may begin. |
| **Policy B** | Record the working-model constraint above. ADR-002 stays Proposed. Rust-core implementation may begin under the constraint. |
| **Other** | Specify the alternative. |

**Stop condition:** No Rust-core or Rust-dependent product code may be written until this decision is recorded.
