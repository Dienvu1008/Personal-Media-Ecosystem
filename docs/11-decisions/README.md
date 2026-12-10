# Architecture Decision Records: Index

| Field | Value |
|---|---|
| Title | Architecture Decision Records: Index |
| Status | Draft |
| Version | 0.3.0 |
| Last updated | 2026-12-04 |
| Linked requirements | [R18](../../.kiro/specs/personal-media-ecosystem/requirements.md) (18.1, 18.2, 18.3, 18.4, 18.5, 18.6) |

This directory holds the Architecture Decision Records (ADRs) of the Blueprint. This index defines the file naming scheme, the supersession rule and the table that maps ADR-001 to ADR-026 to topics. ADR-001 to ADR-025 are the ADR plan of the design document. ADR-026 was added by Reviewer decision RD-02. The record structure is in [ADR-TEMPLATE.md](./ADR-TEMPLATE.md). The ADR plan comes from the ADR Plan section of the [design document](../../.kiro/specs/personal-media-ecosystem/design.md).

## 1. Purpose

Each ADR records one decision, the reasons for it, the alternatives rejected and the conditions under which to revisit it. Other documents cite decisions by ADR number (for example `ADR-024`), and link to the ADR file when the path is final.

## 2. File naming scheme

- One file per ADR, named `ADR-NNN.md`, with a three-digit number. Example: `ADR-001.md`, `ADR-025.md`.
- The number is the identifier. It is never reused and never renumbered. The identifier pattern is `^ADR-[0-9]{3}$`, the same pattern the Invariants_Spec uses for `related_adrs`.
- The topic is not part of the file name, so a topic rename does not break links. The topic is in the ADR title and in the table in section 4.
- Relative link, from a file in another `docs/` directory: `[ADR-001](../11-decisions/ADR-001.md)`. From a file in this directory: `[ADR-001](./ADR-001.md)`.
- `ADR-TEMPLATE.md` and this `README.md` are not ADRs and carry no number.
- A new decision outside ADR-001 to ADR-026 takes the next free number (ADR-027 and above) and gets a row in section 4. ADR-026 is the first such decision.

## 3. Rules

### 3.1 Required content (Requirement 18.4)

Each ADR contains these fields, in this order. The template has a section for each.

| # | Field |
|---|---|
| 1 | Problem |
| 2 | Context |
| 3 | Constraints |
| 4 | Decision |
| 5 | Alternatives considered and rejected |
| 6 | Trade-offs |
| 7 | Consequences |
| 8 | Status |
| 9 | Confidence |
| 10 | Revisit conditions |
| 11 | Principles affected |
| 12 | Linked Invariants and requirements |

Requirement 18.6 adds one more rule: each ADR references the Evaluation_Table or Research_Source on which the decision relies. The template has a "Basis" section for this. An ADR with no such source states that explicitly and marks the decision as an Assumption.

### 3.2 Status values

| Status | Meaning |
|---|---|
| Proposed | Written, not yet accepted. Documents that depend on it are not marked `Approved`. |
| Accepted | The decision is in force. |
| Superseded | Replaced by a later ADR. The ADR stays in the directory as history. |

An ADR whose decision is deferred states the deferral in its Decision section, keeps the status `Proposed`, and names the evidence that will settle it.

### 3.3 Supersession rule (Requirement 18.5)

When ADR-B supersedes ADR-A:

1. ADR-B references ADR-A in its "Supersedes" row of the header table, with a relative link.
2. ADR-A changes its status to `Superseded` and fills its "Superseded by" row with a relative link to ADR-B.
3. Both ADRs raise their version and last-updated date.
4. The row for ADR-A in section 4 changes its status to `Superseded by ADR-B`, and the row for ADR-B is added or updated.
5. The body of ADR-A is not rewritten. History stays readable.

Both changes are made in the same revision, so the pair is never inconsistent.

## 4. ADR to topic mapping (Requirement 18.3)

The mapping covers all topics of Requirement 18.2. The status column repeats the Status row of each ADR file and is updated with each ADR revision.

| ADR | Topic | Primary requirement(s) | Status |
|---|---|---|---|
| ADR-001 | UI technology | R6 | Accepted |
| ADR-002 | Shared core technology | R6 | Accepted |
| ADR-003 | Local-first versus cloud | R1, R8 | Accepted |
| ADR-004 | Hub versus peer-to-peer | R2, R7 | Accepted |
| ADR-005 | Modular monolith versus microservices | R7 | Accepted |
| ADR-006 | Database choice | R6 | Proposed |
| ADR-007 | Asset versus Replica modeling | R9 | Proposed |
| ADR-008 | Originals immutability mechanism | R9, R13 | Proposed |
| ADR-009 | AI provenance schema | R14 | Proposed |
| ADR-010 | Vault and Privacy_Class design | R15 | Proposed |
| ADR-011 | Backup versus sync separation | R3, R12 | Proposed |
| ADR-012 | Sync protocol | R26 | Proposed |
| ADR-013 | Hub deployment model | R2 | Accepted |
| ADR-014 | AI runtime | R6, R14 | Proposed |
| ADR-015 | Face and contact privacy | R14 | Accepted |
| ADR-016 | Deduplication approach | R13 | Accepted |
| ADR-017 | Storage_Node model | R10 | Accepted |
| ADR-018 | Replication mode | R10 | Proposed |
| ADR-019 | Placement policy and checksum algorithm | R10 | Accepted |
| ADR-020 | Integrity and scrubbing | R10 | Accepted |
| ADR-021 | Backup retention | R12 | Accepted |
| ADR-022 | Failover and authority | R11 | Accepted |
| ADR-023 | Split-brain prevention and Catalog replication mechanism | R11, R28 | Proposed |
| ADR-024 | Storage abstraction | R7, R10 | Accepted |
| ADR-025 | Disaster recovery and storage health | R12, R10 | Accepted |
| [ADR-026](./ADR-026.md) | Cryptographic library selection (RustCrypto for data at rest, aws-lc-rs for TLS; selected 2026-12-08 after the spike) | R15, R19 | Accepted |

Status count: 26 ADRs, 16 Accepted and 10 Proposed (ADR-002 Accepted 2026-12-04, ADR-001 Accepted 2026-12-07, ADR-026 Accepted 2026-12-08). ADR-026 is outside the topic list of Requirement 18.2. It was added under RD-02 and is tracked by the roadmap criterion 00-A3.

Coverage check against Requirement 18.2 (topic, then ADR): UI (001), shared core (002), local-first versus cloud (003), hub versus peer-to-peer (004), database (006), asset versus replica (007), originals immutability (008), AI provenance (009), Vault and Privacy_Class (010), backup versus sync (011), sync protocol (012), hub deployment (013), AI runtime (014), face and contact privacy (015), deduplication (016), Storage_Node (017), replication (018), placement (019), integrity and scrubbing (020), backup retention (021), failover and authority (022), split-brain (023), storage abstraction (024), disaster recovery and storage health (025). Modular monolith versus microservices (005) is an addition of the design document.
