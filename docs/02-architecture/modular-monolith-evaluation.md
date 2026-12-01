# Modular Monolith Evaluation and Module Catalog

| Field | Value |
|---|---|
| Title | Modular Monolith Evaluation and Module Catalog |
| Status | Draft |
| Version | 0.1.1 |
| Last updated | 2026-11-30 |
| Linked requirements | [R7](../../.kiro/specs/personal-media-ecosystem/requirements.md) (7.5, 7.6, 7.7) |

## 1. Purpose

This document compares a modular monolith with a microservices decomposition for the shared core, records the recommendation and confidence, and lists every module with its boundary and public interface. It supports [ADR-005](../11-decisions/ADR-005.md) (modular monolith versus microservices) in `11-decisions`.

## 2. Evaluation method (Requirement 7.5)

Both options are scored against the same seven criteria with the same weights. Weights are High = 3, Medium = 2, Low = 1. Each option gets a fit score from 1 (poor) to 5 (strong) per criterion. The weighted total is the sum of weight times fit. The fit scores are reviewer judgments, not measurements; no benchmark or prototype exists yet (see section 4).

| # | Criterion | Weight | Modular monolith | Fit | Microservices | Fit |
|---|---|---|---|---|---|---|
| C1 | Deployability on constrained hardware (NAS, phone-adjacent Hub PC) | High (3) | Single process, low overhead | 5 | Needs orchestration, higher baseline resource cost | 2 |
| C2 | Transactional consistency across Governance_Kernel stages | High (3) | In-process transaction and call boundary | 5 | Distributed transaction or saga complexity | 2 |
| C3 | Operational complexity for a home user (no dedicated ops team) | High (3) | One deployable artifact per node | 5 | Multiple services to version, monitor and network | 1 |
| C4 | Team or agent size producing and maintaining the system | Medium (2) | Matches a small team | 4 | Pays a coordination cost not needed at this scale | 2 |
| C5 | Independent scaling of subsystems | Low (1), not a stated requirement | Not available | 1 | Available but unneeded | 4 |
| C6 | Enforcing module boundaries without network isolation | Medium (2) | Needs discipline and static enforcement (ER-01 to ER-05) | 3 | Enforced by process boundary, at higher cost | 4 |
| C7 | Future extraction if a module proves genuinely independent | Medium (2) | Possible later through an ADR | 3 | Already available | 5 |

| Option | Weighted total (maximum 80) |
|---|---|
| Modular monolith | 3×5 + 3×5 + 3×5 + 2×4 + 1×1 + 2×3 + 2×3 = **66** |
| Microservices | 3×2 + 3×2 + 3×1 + 2×2 + 1×4 + 2×4 + 2×5 = **41** |

The weights sum to 16 (3 + 3 + 3 + 2 + 1 + 2 + 2), so the maximum with a fit of 5 on every criterion is 16 × 5 = 80. Microservices lead only on C5, C6 and C7, which are Low or Medium weight and are not stated requirements.

## 3. Recommendation (Requirement 7.6)

**Recommendation:** modular monolith for each node's local process (Device app, Hub service, Storage_Node agent). Nodes talk to each other over the defined network contracts X1 to X14, not through internal microservice calls.

**Why Requirement 7.6 applies:** no documented requirement or quality target needs independent service scaling, and ER-05 ("No microservices where a modular monolith serves better") points the same way. The evaluation therefore shows the modular monolith meets every documented requirement and quality target, and the Blueprint recommends it.

**Confidence:** Medium.

- Basis: the High-weight criteria (C1 to C3) are structural and favor the monolith clearly.
- Limit: scoring is judgment-based and no prototype or benchmark has tested it.
- Revisit condition ([ADR-005](../11-decisions/ADR-005.md)): a future module, for example AI job scheduling across many nodes, shows scaling needs that a monolith cannot meet.

## 4. Open assumptions

- Static enforcement of module boundaries (C6) must be backed by Fitness_Functions in `03-governance`. Until they exist, boundary discipline is a convention only.
- Constrained-hardware overhead (C1) is not benchmarked. It belongs in the benchmark plan in `10-validation`.

## 5. Module catalog (Requirement 7.7)

Each node runs these modules inside one process. A module's public interface is the only contract other modules may call. Internal types are never shared across a module boundary (ER-01, ER-02, ER-04). Calls between Synchronization, Replication, Backup and Recovery, and Integrity and Repair modules (layers 7 to 10) cross only through the X1 to X14 contracts.

| Module | Bounded context | Layer(s) | Boundary (owns) | Public interface | Must not |
|---|---|---|---|---|---|
| `catalog-core` | Media | 4, 5 | Asset, Revision, Component and Replica aggregates and their local Invariants | Asset, Revision, Component and Replica commands; queries for Read_Models | Decide cross-aggregate changes (that is `governance-kernel`) |
| `governance-kernel` | Governance | 5 | Policy, audit log, Commit_Gate registry | `submit(Command) -> Decision`; Commit_Gate registry; audit append | Run storage I/O directly; bypass a Commit_Gate |
| `storage-abstraction` | Storage | 6 | Storage driver configuration, capability descriptors | `put`, `get`, `verify` on StoredObject; capability descriptor query | Depend on any layer above it; hold domain policy (ER-06) |
| `sync-engine` | Sync | 7 | Sync sessions, checkpoints, manifests | Manifest exchange; session and checkpoint operations; Ingest_Receipt issuance | Call replication, backup or integrity modules except through X1 to X14 |
| `replication-engine` | Storage | 8 | Replica records, placement | Placement policy; Replica state machine; scrub scheduler | Call sync, backup or integrity modules except through X1 to X14 |
| `backup-engine` | Backup | 9 | Recovery_Point records | Recovery_Point lifecycle; validation sampler; restore orchestrator | Call sync, replication or integrity modules except through X1 to X14 |
| `integrity-repair` | Storage | 10 | Scrub schedules, health facts | Corruption detection; quarantine; verified-source repair | Call sync or backup modules except through X1 to X14 |
| `ai-scheduler` | AI | 11 | AI job state, AI_Provenance | Job assignment; AI_Provenance recording; proposal submission | Change domain state; AI proposes only through `governance-kernel` |
| `security-kernel` | Security | 12 | Key material, trust records, device identity | Device identity; key management; Privacy_Class enforcement | Call upward into layers 4 and 5 (they call into it) |
| `health-observability` | Observability | 14 | Health model facts | Health model; alerts; Time_At_Risk reporting | Mutate domain state (read-only over all layers) |

Layers 1 to 3 (Presentation, Platform Integration, Application) and layer 13 (Infrastructure) are not domain modules. They are the node's outer shell and runtime plumbing. They reach the modules above only through these public interfaces, and the Application layer reaches layers 7 to 14 only through `governance-kernel`.

## 6. Responsibility split (Requirement 7.8)

`catalog-core` defines aggregates and their local Invariants. `governance-kernel` decides cross-aggregate and cross-subsystem changes and operates the Commit_Gates.

## 7. Related documents

- [Glossary](./glossary.md)
- [Documentation conventions](../CONVENTIONS.md)
