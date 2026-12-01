# Logical Layers

| Field | Value |
|---|---|
| Title | Logical Layers |
| Status | Draft |
| Version | 0.1.0 |
| Last updated | 2025-01-01 |
| Linked requirements | [R7](../../.kiro/specs/personal-media-ecosystem/requirements.md) (7.2, 7.3, 7.4, 7.8) |

## 1. Purpose

This document defines the 14 logical layers of Appendix A (Normative_Baseline). For each layer it gives a responsibility, the data it owns, and its allowed and prohibited dependencies. It then gives an ordered-pair table so a Reviewer can check each dependency mechanically. The system context is in [context.md](./context.md).

Reading convention: "A depends on B" means code, types or calls in layer A reference layer B. Layer numbers are those of Appendix A.

## 2. Layers

| # | Layer | Responsibility | Owned data | Allowed dependencies | Prohibited dependencies |
|---|---|---|---|---|---|
| 1 | Presentation | Render UI, accept user input | UI view state only | 2, 3 | 4-14 |
| 2 | Platform Integration | Adapt OS APIs (MediaStore, PhotoKit, BackgroundTasks) | Platform handles and tokens | 3 | 1, 4-14 |
| 3 | Application | Orchestrate use cases, call Domain and Governance | Use-case session state | 4, 5, 6 | 1, 2, 7-14 (reaches them only through 5) |
| 4 | Domain | Define aggregates and their local Invariants | Aggregate state (in memory, or persisted through the interface of 6) | 6 (storage interface only) | 1-3, 5, 7-14 |
| 5 | Governance and Policy | Run Commit_Gates, decide cross-aggregate and cross-subsystem changes | Policy, audit log | 4, 6, 12 | 1-3, 7-11, 13, 14 (issues commands that reach 7-11 through the contracts) |
| 6 | Storage Abstraction | Hide disk, NAS and cloud details behind one interface | Storage driver configuration | none | 1-5, 7-14 |
| 7 | Synchronization | Device-to-Hub transport, manifests, sessions | Sync session, checkpoint | 5, 6 | 1-4, 8-14 (peers 8, 9, 10 only through the contracts) |
| 8 | Replication | Multi-node Replica placement and repair | Replica records | 5, 6 | 1-4, 7, 9-14 (peers 7, 9, 10 only through the contracts) |
| 9 | Backup and Recovery | Recovery_Point lifecycle | Recovery_Point records | 5, 6 | 1-4, 7, 8, 10-14 (peers 7, 8, 10 only through the contracts) |
| 10 | Integrity and Repair | Scrubbing, corruption detection | Scrub schedules, health facts | 5, 6, 8 | 1-4, 7, 9, 11-14 (peers 7, 9 only through the contracts) |
| 11 | AI Intelligence | Propose annotations and suggestions | AI job state, AI_Provenance | 5, 6 | 1-4, 7-10, 12-14 (proposes to 4 only through 5) |
| 12 | Security | Identity, keys, encryption, trust | Key material, trust records | 6 | 1-5, 7-11, 13, 14 (never calls up) |
| 13 | Infrastructure | Process and runtime plumbing, scheduling | Runtime configuration | none | 1-12, 14 |
| 14 | Observability | Metrics, health, logs | Health model facts | 1-13 (read-only) | Any mutation of domain state |

Notes on the table:

- Layers 7, 8, 9 and 10 are peers. They interact only through the cross-subsystem contracts X1 to X14 of Requirement 3 criterion 7 (event, command or receipt, routed by 5). The single direct dependency among them is 10 on 8, limited to the published public interface of 8 (Replica records). It carries no access to the internals of 8.
- Layer 13 is wired to the other layers at the composition root of each node. The composition root is not a layer. Layers do not import 13, and 13 calls registered callbacks instead of importing layers.
- Layer 14 reads through query and health interfaces. No layer imports 14. Layers publish facts that 14 collects.

## 3. Ordered-pair dependency table

Each cell answers: may the layer in the row (From) depend on the layer in the column (To)?

- **A** = allowed.
- **P** = prohibited.
- **-** = same layer (not a pair).

All 182 ordered pairs of distinct layers are marked. The table has 35 allowed pairs and 147 prohibited pairs. Allowed pairs with a condition are listed after the table.

| From \ To | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 | 12 | 13 | 14 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| **1 Presentation** | - | A | A | P | P | P | P | P | P | P | P | P | P | P |
| **2 Platform Integration** | P | - | A | P | P | P | P | P | P | P | P | P | P | P |
| **3 Application** | P | P | - | A | A | A | P | P | P | P | P | P | P | P |
| **4 Domain** | P | P | P | - | P | A | P | P | P | P | P | P | P | P |
| **5 Governance and Policy** | P | P | P | A | - | A | P | P | P | P | P | A | P | P |
| **6 Storage Abstraction** | P | P | P | P | P | - | P | P | P | P | P | P | P | P |
| **7 Synchronization** | P | P | P | P | A | A | - | P | P | P | P | P | P | P |
| **8 Replication** | P | P | P | P | A | A | P | - | P | P | P | P | P | P |
| **9 Backup and Recovery** | P | P | P | P | A | A | P | P | - | P | P | P | P | P |
| **10 Integrity and Repair** | P | P | P | P | A | A | P | A | P | - | P | P | P | P |
| **11 AI Intelligence** | P | P | P | P | A | A | P | P | P | P | - | P | P | P |
| **12 Security** | P | P | P | P | P | A | P | P | P | P | P | - | P | P |
| **13 Infrastructure** | P | P | P | P | P | P | P | P | P | P | P | P | - | P |
| **14 Observability** | A | A | A | A | A | A | A | A | A | A | A | A | A | - |

Conditions on allowed pairs:

| Pair (From to To) | Condition |
|---|---|
| 4 to 6 | Storage interface (port) only. Never a driver or implementation. See section 4. |
| 5 to 6 | Storage interface only. Never a driver or implementation. |
| 10 to 8 | Public interface of 8 only. |
| 5 to 12 | Governance calls Security for authorization and trust decisions. 12 never calls 5. |
| 14 to any layer | Read-only. No mutation of domain state. |
| 3 to 5 | The only route from the Application layer to layers 7-11. |

Mechanical check: a dependency from layer X to layer Y is valid if and only if the cell (X, Y) is A and any condition for that pair holds. Any pair not marked A is prohibited. A pair of a layer with itself is not constrained by this table.

## 4. Dependency inversion for Storage Abstraction (Requirement 7.4)

1. Layer 6 publishes a storage interface (port): the operations the rest of the system needs from storage, expressed in Ecosystem terms (Stored_Object, Replica, verification), not in disk, share or object-store terms.
2. Layers 4 and 5 depend on that interface and never on a driver. Disk, NAS share and cloud drivers sit behind the interface inside layer 6.
3. Layer 6 depends on nothing above it. It does not import layers 1-5 or 7-14, so no storage driver can reach the Domain or the Governance_Kernel.
4. The needs of Domain and Governance shape the interface, and the interface is owned and versioned by layer 6. A driver change therefore cannot change Domain code.
5. Layers 7-11 use the same interface through the rule in section 3 (A for 6).
6. This boundary isolates the Domain_Core from local disk, NAS share and cloud object-store details (Requirement 10.12).

## 5. Domain_Core and Governance_Kernel (Requirement 7.8)

- The **Domain_Core** (layer 4) is the deterministic business-logic layer. It defines aggregates and their local Invariants, which are the rules that can be checked within one aggregate.
- The **Governance_Kernel** (layer 5) decides cross-aggregate and cross-subsystem state changes and operates the Commit_Gates. Its pipeline is command, policy, decision, execution, verification, commit and audit.
- Dependencies point from the outer layers (1-3) toward the Domain_Core. The Domain_Core reaches outward only through layer 5, and only layer 5 issues commands toward layers 7-11, through the contracts.
- AI Intelligence (11) proposes and never decides. A proposal reaches the Domain_Core only as a command through 5 and its Commit_Gate.

## 6. Interpretation decisions

The design table in `design.md` is the source for the per-layer dependencies. These points were unclear there and are resolved here. A Reviewer may confirm or change them.

| Point | Source text | Decision here |
|---|---|---|
| Layer 4 and layer 6 | Row 4 says "none below" while row 6 says 4 depends on the interface of 6 | 4 to 6 is allowed for the storage interface only |
| Layer 4 and layer 12 | Row 12 says "4, 5 call into 12" while row 4 prohibits 5 and 7-14 | 4 to 12 is prohibited (the Domain_Core stays deterministic and key-free). 5 to 12 is allowed. |
| Layer 10 and layer 8 | Row 10 allows 8 while layers 7-10 interact only through contracts | 10 to 8 is allowed through the public interface of 8 only |
| Who may depend on 13 and 14 | No row lists 13 or 14 as allowed for a layer other than 14 | Prohibited for all. 13 is wired at the composition root. 14 collects published facts. |
| Prohibited upward dependencies | Rows list only outward-pointing allowed pairs | Any pair not listed as allowed is prohibited |
