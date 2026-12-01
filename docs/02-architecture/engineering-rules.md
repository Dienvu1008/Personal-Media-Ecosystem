# Engineering Rules

| Field | Value |
|---|---|
| Title | Engineering Rules |
| Status | Draft |
| Version | 0.1.1 |
| Last updated | 2026-11-30 |
| Linked requirements | [R22](../../.kiro/specs/personal-media-ecosystem/requirements.md) (22.1, 22.2, 22.3), [R25](../../.kiro/specs/personal-media-ecosystem/requirements.md) (25.5) |

## 1. Purpose

This document holds the 25 Engineering_Rules ER-01 to ER-25 from Appendix D of the requirements. Every ADR and design proposal must comply with them or record an exception under section 6.

The statements in section 3 are verbatim from Appendix D and must not change. Any change to them needs an entry in the amendment log (Appendix F of the requirements), as Requirement 25.2 states. Interpretations appear only in the separate notes of section 5.

## 2. Governing principles (Requirement 22.2)

- **AI components propose. Deterministic components decide and enforce.** An AI result is a proposal. Only the Governance_Kernel accepts, rejects or applies it (ER-07).
- **Original files are immutable after ingest.** No indexing, synchronization, replication, backup, repair or AI operation modifies an Original (ER-09).

## 3. Rules with rationale and links (Requirement 22.1)

Each row has the rule identifier, the verbatim statement, the rationale and the linked Invariants or ADRs. ADR and Invariant identifiers are named without links because the ADR files and `invariants.yaml` are in other directories and their paths are not final. ADR topics are listed in the ADR plan of the design. Invariant statements are in Appendix C of the requirements.

### 3.1 Structure and boundaries

| ID | Statement (verbatim) | Rationale | Linked Invariant or ADR |
|---|---|---|---|
| ER-01 | No single module owns all system authority. | Concentrated authority makes one fault or one defect able to break every guarantee, and makes the module impossible to test in isolation. | ADR-005, ADR-022, INV-019 |
| ER-02 | No God Object or God Service. | A class or service that knows everything couples every change to every other change and defeats the module boundaries. | ADR-005 |
| ER-03 | No abstraction without a practical reason. | Speculative abstraction adds code and indirection for a home-scale system with no stated need. Each abstraction must serve a documented variation, such as the storage abstraction. | ADR-024 |
| ER-04 | Not too many bounded contexts. | Many small contexts raise coordination cost and translation code. The context count should match the real domain seams. | ADR-005, ADR-007 |
| ER-05 | No microservices where a modular monolith serves better. | No requirement needs independent service scaling, and a monolith is cheaper to deploy and operate on a NAS or Hub PC. | ADR-005 |
| ER-06 | Infrastructure must not decide domain policy. | Policy that lives in storage drivers or transports cannot be audited or tested in one place. The Governance_Kernel owns policy. | ADR-024, INV-016 |
| ER-07 | AI has no authority. | AI output is probabilistic and can be wrong or stale. Authority stays with deterministic checks. | ADR-009, INV-003, INV-009, INV-011 |
| ER-08 | Platform logic must not leak into the shared domain core. | Platform code in the core ties the domain to one operating system and blocks reuse across Devices, Hubs and Storage_Nodes. | ADR-001, ADR-002, ADR-024 |

### 3.2 Asset, sync, replication and backup separation

| ID | Statement (verbatim) | Rationale | Linked Invariant or ADR |
|---|---|---|---|
| ER-09 | Do not modify original media when indexing. | The Original is the user's irreplaceable data. Derived data goes in separate objects. | ADR-008, INV-001 |
| ER-10 | Do not merge Asset with Physical File. | One Asset can have many Replicas and Revisions, and one file can be moved or lost without ending the Asset. | ADR-007, INV-012 |
| ER-11 | Do not merge Sync with Replication. | Sync moves user changes between Devices and the Hub. Replication places copies across Storage_Nodes. They have different goals, states and failure handling. | ADR-011, ADR-012, INV-006 |
| ER-12 | Do not merge Replication with Backup. | Replication copies deletions and corruption. Backup keeps independent recoverable versions. | ADR-011, INV-007, INV-015, INV-020 |

### 3.3 Protection and recovery

| ID | Statement (verbatim) | Rationale | Linked Invariant or ADR |
|---|---|---|---|
| ER-13 | RAID is not Backup. | RAID survives some disk failures but not deletion, corruption, ransomware, controller loss or site loss. | ADR-021, INV-025 |
| ER-14 | Multiple folders on one disk are not independent copies. | One disk failure removes every copy on it. Independence needs separate failure domains. | ADR-017, ADR-019, INV-025 |
| ER-15 | Two PCs in one location do not give full disaster protection. | Fire, theft, flood or power events at one site affect both PCs. Disaster protection needs an off-site copy. | ADR-021, ADR-025, INV-025 |
| ER-16 | An unverified replica must not become healthy. | A copy that has not passed an integrity check may be corrupt. Reporting it healthy hides risk. | ADR-020, INV-013, INV-008 |
| ER-17 | Do not automatically propagate deletion into independent backup. | Automatic propagation turns a mistaken or malicious delete into permanent loss. | ADR-011, ADR-021, INV-007, INV-015, INV-027 |
| ER-18 | No automatic promotion in a two-node model without split-brain prevention. | Two nodes cannot form a majority. Without a prevention mechanism, both may accept writes. | ADR-022, ADR-023, INV-021 |
| ER-19 | A stale node must not overwrite newer state. | A node that was offline holds old state. Letting it write on rejoin loses newer changes. | ADR-022, INV-021, INV-022 |
| ER-20 | Do not mark a backup successful merely because the copy succeeded. | A finished transfer does not show that the data is intact or complete. | ADR-021, INV-002, INV-008, INV-028 |
| ER-21 | Do not treat a backup as trustworthy without restore validation. | Only a restore test shows that a backup can be used. | ADR-021, ADR-025, INV-024 |

### 3.4 Cryptography, connectivity and claims

| ID | Statement (verbatim) | Rationale | Linked Invariant or ADR |
|---|---|---|---|
| ER-22 | Do not design custom cryptography. | Custom schemes are rarely correct. Vetted standard cryptography is reviewed and maintained by others. | ADR-010, INV-004, INV-011, key management (`docs/08-security/key-management.md`, planned) |
| ER-23 | Do not assume devices are always online. | Phones, laptops and nodes go offline for hours or weeks. Every flow needs a defined offline behavior. | ADR-012, ADR-004, INV-010 |
| ER-24 | Do not assume all media is on a local filesystem. | Media can sit on network shares, object storage or removable disks, each with different failure and latency behavior. | ADR-024, ADR-017 |
| ER-25 | Do not claim self-healing without tests that prove it. | A repair claim without a test is an unverified claim. Repair must also use a verified source. | ADR-020, INV-023, INV-018 |

## 4. Coverage check

All 25 identifiers ER-01 to ER-25 appear once in section 3, each with a statement, a rationale and at least one linked Invariant or ADR.

## 5. Interpretation notes (kept separate from the statements)

Notes interpret a rule for this Blueprint. They never replace the statement in section 3. ER-20 and ER-21 carry notes from Appendix D. The other notes are Blueprint interpretations that add no new obligation.

| ID | Interpretation note |
|---|---|
| ER-07 | Applies to every AI component, including face, tag, caption and duplicate suggestions. Provenance and review status are recorded for each AI result, and an accepted proposal is applied by the Governance_Kernel. |
| ER-09 | "Original" means the file as committed at ingest. Thumbnails, sidecars, metadata edits and AI output are separate derived objects. |
| ER-13 | RAID or other redundancy inside one machine counts as at most one copy in the Protection_Tier targets. |
| ER-14 | A copy counts as independent only when it sits in a different failure domain, as defined in the storage documents. |
| ER-20 | A run is successful only from state VERIFIED and reported COMMITTED. TRANSFERRED is not success. (Appendix D) |
| ER-21 | A Recovery_Point is trustworthy only in state VALIDATED. A COMMITTED point is usable only for labelled emergency restore. (Appendix D) |
| ER-25 | A document or release note may call a repair path "self-healing" only when a linked Fitness_Function or recovery test demonstrates it. Otherwise the claim goes to the unverified-claims index. |

All other rules (ER-01 to ER-06, ER-08, ER-10 to ER-12, ER-15 to ER-19, ER-22 to ER-24) have no interpretation note.

## 6. Exception procedure (Requirement 22.3)

An ADR or design proposal that violates an Engineering_Rule must record an explicit exception before it can be approved. Silent deviation is not allowed.

1. **Identify.** The author names each violated rule by identifier.
2. **Record.** The ADR or proposal contains an "Engineering rule exception" section with these fields:

   | Field | Content |
   |---|---|
   | Rule | The identifier, for example ER-05 |
   | Scope | What the exception covers and what it does not |
   | Justification | Why compliance is not practical, and which alternatives were considered |
   | Risk | The risk introduced and the mitigation |
   | Expiry or revisit condition | A date or a condition after which the exception is reviewed |
   | Reviewer approval | Reviewer name, decision (approved or rejected) and date |

3. **Approve.** A Reviewer decides. The author cannot approve their own exception. Without a recorded approval the exception is not valid and the proposal stays In review.
4. **Register.** Approved exceptions are listed in the reviewer decisions log in `10-validation`, with a link to the ADR or proposal.
5. **Review.** At the expiry or revisit condition the Reviewer confirms, renews or withdraws the exception. A withdrawn exception requires the proposal to comply.

Limits:

- An exception does not change the rule. The statement in section 3 stays as it is, and only the amendment log can change it.
- An exception cannot waive the two governing principles in section 2 without an amendment log entry.
- An exception to a rule that is linked to an Invariant does not waive the Invariant.
