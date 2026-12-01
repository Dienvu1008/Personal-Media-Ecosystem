# Requirements Review: Personal Media Ecosystem
| Field | Value |
|---|---|
| Title | Requirements Review: Personal Media Ecosystem |
| Status | Draft |
| Version | 0.1.0 |
| Last updated | 2026-11-30 |
| Linked requirements | [R1 to R24](../.kiro/specs/personal-media-ecosystem/requirements.md) (all requirements reviewed) |

| Field | Value |
|---|---|
| Document under review | `requirements.md` (spec `personal-media-ecosystem`), 24 requirements, 148 acceptance criteria |
| Reference baseline | Master Prompt V2.0 (approved) |
| Review date | 2026-11-30 |
| Scope | Requirements analysis only. No Tech Design, Task List or code was produced. `requirements.md` was NOT modified. |
| Method | Full read of every requirement and criterion; each criterion checked for testability; requirements cross-checked against Master Prompt sections 0-25; interactions between requirements analysed. |
| Limits | Technical statements are judged by engineering reasoning, not by external sources. No claim about a vendor, product or API was verified on the Internet in this review. |

---

## Author's correction to the earlier hand-off message

When `requirements.md` was first delivered, the hand-off said that the Master Prompt did not list all 28 invariants, did not define the 10 DR scenarios, did not define topologies A-F and did not list all 25 engineering rules. **That statement was wrong.** Master Prompt V2.0 defines all four: INV-001..INV-028 (section 14.1), 10 DR runbook scenarios (section 9.6), topologies A-F (section 7.2) and 25 engineering rules (section 21). The requirements document replaced or omitted them. This is recorded as finding RF-13 (High). The DR scenario list in Requirement 12.11 differs from the approved list.

---

## 1. Executive Summary

`requirements.md` is structurally complete. All 24 groups map to Master Prompt chapters, the EARS format is applied, and the phase constraints are respected. It is not yet precise enough to drive Tech Design without rework.

**Main weaknesses**

1. **Load-bearing semantics are left undefined.** Many criteria say "THE Blueprint SHALL define X" without stating what X must guarantee. The risky ones are the Recovery_Point lifecycle, ownership vs. read models, the media model, protection tiers and the ingestion boundary.
2. **Requirement 12.7 conflates four different facts** (transfer finished, bytes verified, backup committed, recoverability demonstrated) and mandates an impractical "restore validation per run". A precise four-state model is proposed in section 8.
3. **Split-brain coverage stops at "disable automatic promotion in two-node mode".** Manual promotion, device routing, storage-layer fencing, clock assumptions, catalog divergence and restore-as-promotion remain open (RF-02, section 7.1).
4. **No requirement owns mobile ingestion.** Nothing says when a phone may delete its local copy, and the roadmap places protection after ingestion (RF-03, RF-14).
5. **Device Synchronization has no design requirement at all** (manifest, idempotency, offline, conflicts), although it is one of five separated subsystems (RF-04).
6. **The document is not self-contained and diverges from the approved Master Prompt** in the DR list, topology list, invariant list, rule list and directory layout (RF-13).
7. **Roadmap dependency errors.** Backup and Vault-tier encryption need key management, which is scheduled in Phase 08, after Phase 04 (RF-14).

**Findings:** 29 in total. Critical 3, High 12, Medium 13, Low 1. All Critical and High findings have a proposed resolution in sections 7 and 8.

**Recommendation:** READY AFTER REQUIRED CORRECTIONS (section 10).

### Severity scale used

| Severity | Meaning |
|---|---|
| Critical | If left, the design can cause data loss or two authoritative writers, or a core requirement contradicts a Master Prompt invariant. |
| High | A load-bearing term or requirement is missing or ambiguous, so independent designers would reach different, incompatible designs. |
| Medium | Verification, coverage or evidence gap. Design can start, but acceptance cannot be judged. |
| Low | Wording or consistency issue with no design impact. |

---

## 2. Completeness Assessment

### 2.1 Coverage of Master Prompt V2.0

| Master Prompt area | Covered by | Status |
|---|---|---|
| Vision, principles (1) | R1 | Covered |
| Operating modes A-D (2) | R2 | Covered; mode transitions underspecified (RF-19) |
| Subsystem separation (3) | R3 | Covered; boundary contracts missing (RF-03, RF-04) |
| Research (4) | R4, R5, R6 | Covered; evidence classes and coverage gaps (RF-20, RF-21) |
| System architecture (5) | R7, R8 | Covered; 14 layers not enumerated (RF-13) |
| Domain model (6) | R9 | Weak: media model, ownership, node/target (RF-05, RF-06, RF-07) |
| Distributed storage (7) | R10 | Partial: staleness, under-replication, independence evidence (RF-15, RF-16) |
| Failover and split-brain (8) | R11 | Partial (RF-02, RF-11) |
| Backup, DR (9) | R12 | Contains Critical finding RF-01; DR list diverges (RF-13) |
| Media discovery (10) | R13 | Partial: timeline, search, playback, map not mentioned (RF-27) |
| AI (11) | R14 | Partial (RF-22) |
| Security (12) | R15 | Partial: Vault isolation, node trust (RF-22) |
| Governance (13), invariants (14) | R16 | Fields missing (RF-25) |
| Capacity (15), SLOs and health (16) | R17, R10.10 | Partial (RF-23) |
| Risks (17), ADRs (18) | R20, R18 | Fields missing (RF-25) |
| Roadmap (19), MVP | R19 | Dependency errors (RF-14, RF-24) |
| Repository (20), rules (21) | R21, R22 | Layout differs (RF-13) |
| Working method, constraints (22-23) | R23 | Calculation-artifact conflict (RF-28) |
| Acceptance, final report (24, 25) | R24 | Covered |

### 2.2 Missing requirements by type

| Type | Missing item | Finding |
|---|---|---|
| Functional | Device synchronization design (manifest, idempotent retry, resumable transfer, offline, conflicts) | RF-04 |
| Functional | Ingestion handoff and device-side cleanup gating | RF-03 |
| Functional | Deletion, tombstone and purge semantics across sync, replication and backup | RF-10 |
| Functional | Catalog (metadata database) replication and standby | RF-11 |
| Functional | Node lifecycle: enrol, decommission, replace, drain | RF-19 |
| Functional | Restore scopes (file, asset, album, library, catalog, node, ecosystem, Vault) | RF-18 |
| Functional | Timeline, search, favorites, playback, map views | RF-27 |
| Non-functional | Recovery-point validation levels, deadlines, sampling | RF-01 |
| Non-functional | Sensitivity analysis, benchmark plan, time-at-risk, repair headroom, numeric SLO baselines | RF-23 |
| Non-functional | Offline and Hub-less operation; schema and protocol versioning; upgrade and migration | RF-27 |
| Architectural constraint | Fencing enforced at the storage layer, epoch tokens on every write | RF-02 |
| Architectural constraint | Authoritative data vs. read models | RF-07 |
| Architectural constraint | Node vs. target vs. repository separation | RF-06 |
| Security | Backup credential isolation stated as mandatory, not "where available" | RF-17 |
| Security | Vault exclusion from gallery, search, AI, unencrypted backup (INV-005, INV-011) | RF-22 |
| Security | Tamper-evidence and retention of the audit log | RF-22 |
| Security | Key management must precede encrypted off-site backup | RF-14 |
| Operational | Under-replication handling, last-healthy-copy protection, repair headroom | RF-15 |
| Operational | Failure-domain independence evidence | RF-16 |
| Operational | Time-at-risk reporting after a failure | RF-23 |

---

## 3. Consistency Assessment

| # | Inconsistency | Locations | Finding |
|---|---|---|---|
| C1 | Glossary and 12.7 define "valid Recovery_Point" as "restore validation succeeded", while 12.7 also makes the backup run itself "successful" only after that. One word covers four distinct facts. | Glossary, 12.7 | RF-01 |
| C2 | DR scenario list in 12.11 differs from Master Prompt 9.6 (missing: Secondary Node failure, Backup repository failure, Cloud provider unavailable; added: lost Device, silent corruption, NAS loss). | 12.11 | RF-13 |
| C3 | Directory layout in 21.1 differs from Master Prompt 20 (e.g. `03-domain` vs `03-governance`; `invariants.yaml` location; no home for media and synchronization documents). The Master Prompt itself uses both `07-validation` and `10-validation`, which the requirements resolved silently. | 21.1, 9.1, 16.5 | RF-13 |
| C4 | `Storage_Node` includes "cloud targets" (glossary), but a cloud bucket cannot hold an authority epoch or run a scrub. R11 treats every node as capable of lease and epoch handling. | Glossary, R10, R11 | RF-06 |
| C5 | 9.6 "exactly one owning context per data item" conflicts with R10.10, R12.4 and R17 which require derived views (health dashboard, catalog snapshots, indexes). | 9.6 | RF-07 |
| C6 | Domain_Core "owns invariants and state transitions" while Governance_Kernel "governs every state-changing operation". Enforcement responsibility overlaps. | Glossary, R16 | RF-26 |
| C7 | 3.5 "single subsystem owns each feature" cannot hold for ingest, delete, restore, failover and device revocation, which cross subsystems. | 3.5 | RF-03 |
| C8 | 13.6 and 15.4 both define Hidden / Archive / Vault behavior; no statement says which governs. | 13.6, 15.4 | RF-22 |
| C9 | `Vault` is both a Protection_Tier (10.3) and a media area with its own encryption (13.6, 15.4). Protection level and privacy classification are different axes. | 10.3, 13.6, 15.4 | RF-09 |
| C10 | 19.3 forbids effort estimates without a source; Master Prompt 19.1 requires "relative complexity" and an "effort range" per phase. | 19.3 | RF-24 |
| C11 | 23.1 "documentation artifacts only" vs. 17.6 "committed reproducible artifact". A runnable script is not a document. Master Prompt 15.10 allows scripts and spreadsheets. | 23.1, 17.6 | RF-28 |
| C12 | Roadmap places key management and Vault in Phase 08, but Phase 04 backups to untrusted or off-site targets and the Vault tier in 10.3 depend on encryption. | R19, R12, R15 | RF-14 |
| C13 | R10.8 and R11.4 both cover "wrong-node reconnection" and "stale-node rejoin" with different vocabulary. | 10.8, 11.4 | RF-29 |

---

## 4. Ambiguity Assessment

Terms and phrases that two engineers could reasonably implement differently:

| Term / phrase | Location | Why ambiguous | Finding |
|---|---|---|---|
| "restore validation" | Glossary, 12.7 | Full restore? Sampled? Of what scope? When? | RF-01 |
| "Original ... as first ingested" | Glossary | An edit in the camera app, a re-export, or a RAW+JPEG pair: which one is the Original? | RF-05 |
| "Replica: copy of a Media_Asset original" | Glossary | Does a derived or edited file have replicas? Does the catalog? | RF-05, RF-11 |
| "Storage_Node: ... including cloud targets" | Glossary | Node and target are conflated. | RF-06 |
| "backup target" | 12.3, R8 | Never defined; Backup_Repository is not in the glossary. | RF-06 |
| "exactly one owning bounded context" | 9.6 | Owner of authoritative data or of any copy? | RF-07 |
| "minimum Failure_Domain spread" | 10.3 | Unit of spread undefined; how is independence established? | RF-16 |
| "backup requirement" | 10.3 | Which copies, retention, immutability? | RF-09 |
| "apply the 3-2-1-1-0 model to each tier" | 12.8 | Identical rule or a tier-specific target? | RF-08 |
| "where available" | 12.3 | Optional language on a core ransomware defence. | RF-17 |
| "data-preservation guarantees" | 2.4 | Not defined. | RF-19 |
| "storage topologies A through F" | 10.2 | Not enumerated in the requirements. | RF-13 |
| "28 candidate Invariants" | 16.3 | Only six are named in 16.4. | RF-13 |
| "14-layer logical architecture" | 7.2 | The 14 layers are not named. | RF-13 |
| "25 engineering rules" | 22.1 | Only four are named in 22.2-22.4. | RF-13 |
| "reject write commands" | 11.6 | Rejected by whom? The node itself, the storage target, or a peer? Based on which clock? | RF-02 |
| "stale-node rejoin ... reconciles state" | 11.4 | Reconcile by what rule when both sides accepted writes? | RF-02 |
| "one direction only" | 7.3 | Which direction between peer layers (e.g. Sync and Replication)? | RF-26 |
| "single subsystem that owns the feature" | 3.5 | See C7. | RF-03 |
| "consent" | 14.5 | Mechanism, scope, revocation not defined. | RF-22 |
| "without degradation" | 14.6, 8.5 | No measurable threshold. | RF-29 |
| "SLOs for ingest, browse ..." | 17.7 | Metric, percentile, dataset and hardware undefined. | RF-23 |

---

## 5. Technical Feasibility Assessment

| Area | Assessment |
|---|---|
| Documentation scope | Feasible for one author, but large. 13 directories, 25 ADRs, 10 runbooks, a capacity model and traceability. Recommend a Phase 00 checklist that orders the documents by dependency. |
| 12.7 as written | **Not feasible at stated cost.** A full restore after every backup run needs a free target of the full library size and one full read plus one full write of the library per run. For the Large scenario (200k photos, 10k videos) that is impractical on a daily run on typical hardware, and it would put a heavy read load on the repository every day. See RF-01. |
| Two-node automatic failover | Not safely achievable without a third vote. 11.5 handles this correctly by disabling automatic promotion. Manual promotion is feasible only with an explicit fencing step and epoch enforcement at the storage layer (RF-02). |
| Fencing on cloud object stores | Whether an object store can reject writes carrying a stale epoch depends on the provider's conditional-write features. This must be treated as an unverified capability, not assumed (research item for RF-02, RF-06). |
| Lease and epoch rules on mobile | Phones are not suitable lease holders (background restrictions, Master Prompt 4.3). Leases and epochs should apply to Hubs and Storage_Nodes only. Devices are clients of an authority. This is not stated in R11. |
| Backup validation by sampling | Feasible and cheap if validation is incremental by content address. Cost is proportional to the delta, not the library. See section 8. |
| Erasure coding exclusion | Feasible and consistent with the Master Prompt. |
| Deduplication and RAW+JPEG pairing | Feasible, but the identity model must be decided at design time. The requirements must not pre-select it (RF-05). |
| Capacity model as a committed artifact | Feasible. A script using only a standard library, or a spreadsheet, satisfies 17.6 once 23.1 allows it (RF-28). |
| Roadmap | Feasible after the key-management dependency is fixed (RF-14). |

---

## 6. Testability Assessment

Legend: **T** = a Reviewer can decide pass or fail from stated evidence. **P** = partly, a term or threshold is missing. **N** = not testable as written. All 148 criteria were examined. Criteria not listed as P or N are T.

| Req | Flagged criteria | Reason |
|---|---|---|
| R1 | 1.5 P | No method to detect "conflict with a principle". Proposed: each ADR must carry a "principles affected" field. |
| R2 | 2.2 P, 2.4 P, 2.5 P | "every role" has no role list; "data-preservation guarantees" undefined; "conflicting roles" undefined. |
| R3 | 3.1 P, 3.5 P, 3.6 P | "protection guarantees" undefined; 3.5 contradicted by cross-boundary operations; 3.6 forbids a name, not a responsibility, so it can be evaded by renaming. |
| R4 | 4.1 P, 4.2 P, 4.4 P | No per-product analysis dimensions; no evidence classes; "unverified" has no required marker format. |
| R5 | 5.3 P | "documented limits" is vague. |
| R6 | none | |
| R7 | 7.2 P, 7.3 P, 7.5 P, 7.6 P | Layers not named; direction rule undefined between peers; precondition for 7.5 is judged by the Author; modules not listed. |
| R8 | 8.4 P, 8.5 P | "data classes" undefined; 8.5 is a tautology as written. |
| R9 | 9.1 P, 9.6 P | Directory mismatch (C3); ownership vs. read models (C5). |
| R10 | 10.1 P, 10.2 P, 10.3 P, 10.4 P, 10.5 P, 10.6 P, 10.9 P, 10.10 P | Roles, topologies and modes not enumerated; tier attributes incomplete; no staleness state; algorithm-choice criteria missing; "isolates" has no dependency rule; no definition of health status criteria (Master Prompt 16.1 forbids a bare green/red). |
| R11 | 11.3 P, 11.4 P, 11.6 P | Mechanism per topology not required to be justified; rejoin rule undefined; rejecting party and clock model undefined. |
| R12 | 12.1 P, 12.3 P, 12.4 P, 12.6 P, 12.7 N, 12.8 P | See RF-01, RF-08, RF-12, RF-17, RF-18. |
| R13 | 13.1 P, 13.2 P, 13.3 P, 13.5 P, 13.6 P | No format or scenario list; no pairing outcome required; no INV-012 rule. |
| R14 | 14.1 P, 14.2 P, 14.5 P, 14.6 P, 14.7 P | Provenance fields undefined (see RF-22); consent mechanism; measurable non-degradation; invalidation rule undefined. |
| R15 | 15.2 P, 15.3 P, 15.4 P, 15.5 P, 15.7 P, 15.8 P | "revoke" has no latency or offline-device behavior; "node class" undefined; Vault isolation not stated; key-loss outcome not required. |
| R16 | 16.2 P, 16.3 P, 16.5 P, 16.6 P | Commit_Gates not listed; INV text not in requirements; schema field set incomplete; "reviewable" fitness functions have no pass criteria. |
| R17 | 17.5 P, 17.6 P, 17.7 P | Hardware tiers not enumerated; recomputation tooling unspecified; SLOs have no metric definition or baseline. |
| R18 | 18.2 P | ADR list is by topic not by number; mapping ADR-001..025 to topics is not given. |
| R19 | 19.2 P, 19.3 P | Acceptance criteria not required to be measurable; conflicts with Master Prompt 19.1. |
| R20 | 20.3 P | "missing information" judged by Author. |
| R21 | 21.5 P | "one defined term per concept" needs a lint rule (glossary check). |
| R22 | 22.1 P | The 25 rules are not in the requirements. |
| R23 | 23.4 P | "code-like content" boundary unclear for scripts (RF-28). |
| R24 | 24.2 P, 24.6 P | Mapping rule not defined; "ready" criterion not stated. |

**Cross-cutting testability gaps**

- Almost every criterion has the form "THE Blueprint SHALL define X". The Reviewer can check that X exists, but not that X is correct. Where a design could fail in a way that matters, add a **negative or scenario test** (examples in section 8).
- No criterion requires a **scenario catalog** (Master Prompt 6.7). Add one with named scenarios, because scenarios are what make criteria testable.

---

## 7. Findings

Every finding records: severity, requirement, location, problem, example failure scenario, why the current wording is insufficient, proposed correction, dependencies and affected requirements. Proposed wording for the Critical and High findings is in section 8.

### 7.1 Critical findings

#### RF-01 Recovery_Point lifecycle conflates four facts (Critical)
- **Requirement / location:** R12, criterion 12.7; Glossary entry `Recovery_Point`; Invariants INV-002, INV-024, INV-028 as referenced by 16.4.
- **Problem:** 12.7 makes a backup run "successful only after restore validation succeeds" and a Recovery_Point "valid only after that validation". "Restore validation" is undefined. The text merges (a) transfer finished, (b) bytes verified in the repository, (c) backup committed, (d) recoverability demonstrated by an actual restore.
- **Failure scenario:** A Large-scenario library (200k photos, 10k videos, a multi-terabyte total under any plausible size assumption) backs up nightly. If "restore validation" means a full restore, each run needs temporary space equal to the whole library and a full read plus write of the library, so runs overlap and the next backup never starts. If it means "checksums match", then a catalog snapshot that cannot be opened is declared valid. Two designers pick opposite meanings and both claim compliance.
- **Why insufficient:** A single status cannot answer "is my data backed up?" and "can I demonstrably restore it?". The first is true minutes after the run, the second needs evidence that takes longer.
- **Proposed correction:** Replace 12.7 by the four-state model (TRANSFERRED, VERIFIED, COMMITTED, VALIDATED) with defined evidence per state, validation levels, a tier-specific validation deadline and incremental validation by content address. Full text is in section 8 (R-01). The requirement that every declared Recovery_Point is demonstrably recoverable is kept: only a VALIDATED Recovery_Point may be reported as recoverable.
- **Dependencies:** RF-08 (tiers), RF-12 (consistent cut), RF-18 (restore).
- **Affects:** Glossary, 9.5, 12.6, 12.8, 16.4, 17.4, 19.6, 24.3.

#### RF-02 Split-brain controls are incomplete beyond "no automatic promotion" (Critical)
- **Requirement / location:** R11 (11.3-11.7), 10.8 (wrong-node reconnection), 2.5.
- **Problem:** 11.5 correctly disables automatic promotion for two nodes without a witness. The rest of R11 only says "define" mechanisms. The following concrete ways to obtain two writers are not excluded:
  1. **Manual promotion with a reachable old primary.** An operator promotes node B while A is only partitioned. Phones still hold A's address and keep ingesting into A.
  2. **Fencing location.** 11.6 says the Governance_Kernel rejects writes from an outdated epoch, but a stale primary's own kernel will not reject itself. The check must also happen at the receiving Storage_Node or target, with the epoch carried on every write.
  3. **Clock dependence.** Lease expiry relies on time. No bound on clock skew or on process pauses is required.
  4. **Divergent history.** Writes accepted by A during the partition are neither rejected nor reconciled by a stated rule in 11.4.
  5. **Shared Backup_Repository.** A and B both back up to one repository and create two lineages.
  6. **Restore as promotion.** Restoring a node from backup while the original is alive creates a second authority.
  7. **Cloud target.** A target that cannot enforce an epoch check cannot be fenced.
  8. **Witness failure.** A single witness is a new single point of failure and can itself be partitioned.
  9. **Device writes.** Devices are not defined as clients that must present the current epoch.
- **Why insufficient:** The Master Prompt (8.2-8.4) requires fencing, leases, epochs and a stale-node rejoin procedure, and acceptance tests proving no two authoritative writers. R11 does not make any of the nine cases above testable.
- **Proposed correction:** Add requirements for (i) epoch carried and enforced at the write receiver for every authority domain, (ii) manual promotion as a Governance_Kernel command with a mandatory fencing step and operator attestation, (iii) bounded clock-skew assumption and conservative lease expiry, (iv) quarantine of the rejoining node's divergent writes into a review area instead of automatic merge, (v) one writer lineage per Backup_Repository and restore-as-promotion treated as an authority transition, (vi) a capability flag per target that says whether it can enforce an epoch check, (vii) failover tests that inject each of the nine cases. Text in section 8 (R-02).
- **Dependencies:** RF-06, RF-11, RF-17.
- **Affects:** 2.5, 10.8, 11.1-11.8, 12.3, 16.4, 19.6, Invariants INV-019, INV-021, INV-022.

#### RF-03 No owner for mobile ingestion; device cleanup is not gated by protection (Critical)
- **Requirement / location:** R3 (3.5), R10, R12; absence of any requirement for ingestion.
- **Problem:** Moving a photo from a phone into a Hub touches Device_Synchronization (transfer), Domain_Core (asset creation), Storage_Replication (first Replica), Backup_Subsystem (eligibility) and Governance_Kernel (commit). 3.5 says each feature belongs to one subsystem. Nothing defines the handoff points or says when the phone may free local space.
- **Failure scenario:** The phone uploads a photo to the Hub, the Hub acknowledges receipt, the user taps "free up space", and the Hub's single disk fails before replication or backup. The only copy is lost. The requirements do not forbid this because "uploaded" and "protected" are not distinguished.
- **Proposed correction:** Define the ingestion boundary (see answer to Question 5 and R-03): Device_Synchronization owns transport to the Hub's staging area and ends with an `Ingest_Receipt`. The Governance_Kernel's ingest Commit_Gate creates the Media_Asset revision and the first Replica record. Storage_Replication owns every Replica from that point. A device may delete its local copy only after the Hub issues a `Protection_Receipt` that states the tier's minimum requirements are met.
- **Dependencies:** RF-04, RF-09, RF-14.
- **Affects:** 3.5, 9.3, 10.3, 12.2, 13.2, 19 (Phase 02 exit criteria), Invariants INV-006, INV-008, INV-016, INV-025.

### 7.2 High findings

#### RF-04 Device Synchronization has no requirement of its own (High)
- **Requirement / location:** Missing. R3 names the subsystem, ADR-011 appears only in 18.2.
- **Problem:** Master Prompt 3.1 and 6.3 require manifest, device state, incremental changes, offline state, conflicts, authorization, idempotency, sync session, checkpoint, resumable transfer. None appears as a requirement. INV-003, INV-006, INV-009 and INV-010 have no home.
- **Failure scenario:** An offline phone edits a caption that the user also edited on the Hub. No requirement says which wins, so the AI annotation and the user edit may both be applied by the sync layer, violating INV-003.
- **Proposed correction:** Add a new requirement "Device Synchronization" (R-04) covering manifest and checkpoint, idempotent operations with stable operation identifiers, resumable chunked transfer with per-chunk checksum, offline queueing, conflict classes with per-class resolution (user-confirmed vs. AI vs. system), revocation effect, and a device cap on session lifetime.
- **Dependencies:** RF-03, RF-07.
- **Affects:** R3, R9, R14, R15, R19 (Phase 02), directory layout (RF-13).

#### RF-05 MediaAsset / Original / Replica model is insufficient (High)
- **Requirement / location:** Glossary (`Media_Asset`, `Original`, `Replica`), 9.2, 13.3, 13.5.
- **Problem:** Three concepts cannot express an edited version, a RAW+JPEG pair, a Live Photo (image plus motion clip), a sidecar file, the same photo ingested from two devices, or a re-encoded video. `Original` is defined "as first ingested", so after an edit there are several candidates. `Replica` is defined as a copy "of a Media_Asset original", so it is unclear whether an edited or derived file is replicated.
- **Failure scenario:** A user edits a RAW on a laptop, which writes a sidecar and a new JPEG. The system either treats the JPEG as a duplicate and merges it (violating INV-012) or as a new asset (breaking the album). Replication counts replicas of "the original" and reports the asset fully protected while the edited JPEG has no replica.
- **Why insufficient:** Requirement 13.3 asks for pairing rules but gives no concept on which pairing outcomes can be expressed.
- **Proposed correction:** Require the domain model to distinguish at least: **Media_Asset** (logical identity), **Media_Revision** (immutable content version, including each edited variant), **Media_Component** (a member file of a revision, such as the image part and the motion part of a Live Photo, or a RAW and its sidecar), **Stored_Object** (immutable bytes identified by content), **Media_Source** (where an object was discovered: device, path, import event), and **Replica** (copy of a Stored_Object on a node). Do not prescribe the mapping. Require a scenario catalog (RAW+JPEG, Live Photo, Motion Photo, sidecar, edit, re-encode, duplicate ingest, metadata-only change) and one documented outcome per scenario. Redefine `Original` as "the first Media_Revision, immutable after ingest".
- **Dependencies:** RF-07.
- **Affects:** 9.2, 9.5, 10.3, 10.5, 12.4, 13.3, 13.5, INV-001, INV-007, INV-012, INV-025.

#### RF-06 Storage_Node, Storage_Target and Backup_Repository are conflated (High)
- **Requirement / location:** Glossary (`Storage_Node` "including ... cloud targets"), 8.2, 10.1, 12.1, 12.3, 15.3.
- **Problem:** A PC or NAS that runs Ecosystem software can verify, scrub, hold an epoch and enforce policy. A cloud bucket or an SMB share used as a destination cannot. "Backup target" and "Backup_Repository" appear in several requirements but are not in the glossary.
- **Failure scenario:** The authority design assumes every node can reject a stale epoch. A bucket target cannot, so a stale primary overwrites replicas in the bucket. Or a backup repository on the same NAS and with the same credentials as the replica is counted as an independent copy.
- **Proposed correction:** Yes, separate them (see Question 1). Add glossary terms: **Storage_Node** (participant that runs Ecosystem software and can take part in verification and authority), **Storage_Target** (passive endpoint with a capability descriptor: can verify server-side, can enforce an epoch, supports immutability, supports versioning), **Backup_Repository** (a Storage_Target or Storage_Node used under a backup role, with its own credentials and write-only or append-only rules). Require every Replica and every Recovery_Point to reference a node or target and a capability descriptor.
- **Dependencies:** RF-02, RF-16.
- **Affects:** Glossary, 8.2, 10.1, 10.9, 11.3, 12.1-12.3, 15.3, 17.4.

#### RF-07 Single-owner rule ignores derived read models and projections (High)
- **Requirement / location:** 9.6, 9.3, 10.10, 17.
- **Problem:** "Each data item is owned by exactly one bounded context" cannot be satisfied by timeline indexes, FTS indexes, thumbnails, the health dashboard, device-local caches, standby catalogs or backup catalog snapshots, because these copies exist by design.
- **Failure scenario:** A designer treats the dashboard's "replicas: 3" as an owned field and lets the dashboard repair it, which creates a second writer. Or a reviewer rejects every cache as a violation.
- **Proposed correction:** Distinguish authoritative data (one owning context, one write-authority rule per authority domain) from derived read models (many copies allowed, never written to by consumers, rebuildable, with declared source of truth and staleness tolerance). Also separate **ownership** (which context defines the rules) from **write authority** (which node may commit, bound by epoch). Text in R-07 (section 8).
- **Dependencies:** RF-05, RF-11.
- **Affects:** 9.3, 9.4, 9.6, 10.10, 12.4, 13.1, 16.3.

#### RF-08 3-2-1-1-0 is stated as one rule for every tier (High)
- **Requirement / location:** 12.8, 10.3, Master Prompt 9.8.
- **Problem:** The Master Prompt says 3-2-1-1-0 is not mandatory regardless of cost and must be judged per tier and per library size. 12.8 says "apply ... to each Protection_Tier, stating the required copies ...". It does not allow a tier to be below the full model, and it does not say what "0 errors" can mean for a Standard tier.
- **Failure scenario:** Applying the full model to Standard data on a Very Large library (1M photos, 50k videos) multiplies storage cost with no stated benefit. Applying nothing to Critical data because the document only lists "targets" leaves critical data under-protected.
- **Proposed correction:** Yes, make it a target with tier-specific minimums (see Question 3 and R-08). Require an explicit value for each of the five elements per tier, an explicit "not required, because ..." exception where a tier is below target, and a compliance state per asset (`meets target`, `meets minimum`, `below minimum`).
- **Dependencies:** RF-09, RF-23.
- **Affects:** 10.3, 12.5, 12.8, 17.2, INV-016, INV-025.

#### RF-09 Protection_Tier is incompletely specified and mixes two axes (High)
- **Requirement / location:** Glossary (`Protection_Tier`), 10.3, 12.5, 12.8, 13.6.
- **Problem:** 10.3 gives replica count, failure-domain spread and "a backup requirement". Missing per tier: retention (12.5 mentions it elsewhere), encryption at rest and for transit to other nodes, RPO and RTO targets, validation level (RF-01), scrub cadence, restore-drill cadence, tier assignment, default tier, who may change it, and exceptions. `Vault` is both a tier and a privacy area.
- **Failure scenario:** A photo moved from Standard to Critical is not re-replicated because nothing says tier change triggers a compliance re-evaluation. Vault media replicated unencrypted to a node that is "trusted" for ordinary media.
- **Proposed correction:** Require a tier definition table with fixed attributes (listed in R-09) and a rule that tier assignment is a governed command. Separate **Protection_Tier** (Standard / Important / Critical) from **Privacy_Class** (Normal / Hidden / Vault). A Vault item has both. If the Reviewer keeps Vault as a tier, then state its extra attributes and treat it in both tables.
- **Dependencies:** RF-08, RF-22.
- **Affects:** 10.3, 12.5, 12.8, 13.6, 15.4, 17.2, INV-005, INV-011, INV-016, INV-025.

#### RF-10 Deletion, tombstone and purge semantics are missing (High)
- **Requirement / location:** 12.2, 13.2, R10; INV-014, INV-015, INV-020.
- **Problem:** 12.2 says backup retains deleted content. Nothing says how a user deletion becomes a replica deletion, how a deletion on one device reaches others, what happens when a node that missed a deletion rejoins (a deleted file "resurrects"), or how a user can permanently remove sensitive media from backups while retention and immutability apply.
- **Failure scenario:** A device offline for 60 days returns and re-uploads a photo the user deleted. Or the user deletes an intimate photo, and an immutable backup retains it for years with no purge path.
- **Proposed correction:** Add requirements for a deletion lifecycle (trash, tombstone with revision and epoch, replica removal only after the tombstone is committed and every `last verified replica` rule is met), tombstone retention longer than the maximum offline period, resurrection prevention, and a **governed purge** that uses key destruction (crypto-erase) for encrypted objects or waits for retention expiry, with the user told which. Text in R-10.
- **Dependencies:** RF-04, RF-08.
- **Affects:** R10, R12, 13.2, INV-014, INV-015, INV-020, INV-027.

#### RF-11 Catalog replication and divergence are unowned (High)
- **Requirement / location:** R10, R11, 12.4; Master Prompt 8.4.
- **Problem:** The catalog (metadata database) is replicated nowhere. Storage_Replication replicates media. Backup stores catalog snapshots. A promoted secondary needs a current catalog, but nothing defines how the catalog reaches it, how stale it may be, or what happens to catalog entries committed on the old primary after the last transfer. Mode A devices keep a local catalog, which creates a second catalog authority once the device pairs with a Hub.
- **Failure scenario:** Secondary B is promoted with a catalog that is 20 minutes old. Photos ingested on A in those 20 minutes exist as files on A but have no record in B. After A rejoins, B's catalog is treated as authoritative and A's files become "orphans" and are removed by cleanup.
- **Proposed correction:** Require (i) a stated mechanism and lag bound for catalog standby, (ii) authority domain `catalog` with its own epoch, (iii) orphan handling that never deletes, only quarantines, (iv) device-local catalog scope rules for assets not yet ingested.
- **Dependencies:** RF-02, RF-07.
- **Affects:** R3, R10, R11, 12.4, Master Prompt 14 INV-017, INV-022.

#### RF-12 Backup consistency is repair-after-the-fact, not a consistent cut (High)
- **Requirement / location:** 12.4; INV-017.
- **Problem:** 12.4 requires detecting and repairing catalog entries without media and the reverse. INV-017 and Master Prompt 9.3 require that a recovery point preserves consistent relationships. Detecting a mismatch after the backup does not give a point in time that is self-consistent.
- **Failure scenario:** A backup copies the catalog at 02:00:00 and the media directory until 02:07:00. A photo ingested at 02:03:00 appears in the media set and not in the catalog snapshot. Restoring gives an orphan. The reverse case gives a catalog row with no file.
- **Proposed correction:** Require every Recovery_Point to be a consistent cut: catalog snapshot and media manifest taken from the same logical point (for example by freezing the catalog revision and listing only objects committed at or before it), with objects referenced by the catalog guaranteed present in the repository before the manifest is committed. Keep 12.4 as the continuous detection mechanism.
- **Dependencies:** RF-01.
- **Affects:** 12.4, 12.6, INV-002, INV-017, INV-024, INV-028.

#### RF-13 Requirements are not self-contained and diverge from the approved Master Prompt (High)
- **Requirement / location:** 7.2, 10.2, 12.11, 16.3, 21.1, 22.1; Introduction.
- **Problem:** The document refers to a "14-layer" architecture, topologies A-F, 28 invariants and 25 rules, but none of these is enumerated or linked to the Master Prompt. A future reader of `requirements.md` alone cannot test compliance. The DR scenario list in 12.11 differs from Master Prompt 9.6. The directory layout in 21.1 differs from Master Prompt 20 and drops the media and synchronization folders.
- **Failure scenario:** A designer produces runbooks for "lost Device" and "silent corruption" and no runbook for "Backup repository failure" or "Cloud provider unavailable", and each acceptance check still passes.
- **Proposed correction:** (i) Add an "Normative sources" paragraph stating that Master Prompt V2.0 sections 7.2, 9.6, 14.1, 5.2 and 21 define the topology, runbook, invariant, layer and rule lists, and that the Phase 00 documents may add, amend or remove items only through a recorded change. (ii) Restore the DR list to the approved ten and add the three requirement-chosen scenarios (lost device, silent corruption, NAS loss) as extra runbooks. (iii) Reconcile the directory layout with Master Prompt 20 or record the deviation in an ADR, and give media and synchronization documents a folder.
- **Dependencies:** none.
- **Affects:** 7.2, 10.2, 12.9, 12.11, 16.3, 21.1, 22.1, 24.2.

#### RF-14 Roadmap dependency errors: protection and encryption come too late (High)
- **Requirement / location:** R19 (19.1, 19.4, 19.5), R12, R15, 10.3.
- **Problem:** (a) Phase 02 moves the user's media to a Hub where, until Phase 03 and 04, it exists once. (b) Backup to an off-site or untrusted target (Phase 04) needs encryption and key management, which sit in Phase 08. (c) The Vault tier in 10.3 is available only after Phase 08. (d) MVP_B needs Phases 03 and 04, but 19.5 does not state that MVP_B therefore depends on Phase 02, 03 and 04. (e) Multi-node replication with failover complexity (Phase 03) precedes a single independent backup (Phase 04), although a single backup protects against more failure types at lower coordination cost.
- **Failure scenario:** A user adopts Phase 02, accumulates 10 years of photos on one Hub, and the Hub fails before Phase 04 ships.
- **Proposed correction:** Require (i) an **interim protection** exit criterion for Phase 02: at least one verified independent copy (manual or scheduled backup to an external disk), and no device cleanup feature before it exists; (ii) key management and at-rest encryption for backup repositories to be moved into or before Phase 04, with Vault UI and advanced revocation remaining in Phase 08; (iii) the roadmap evaluation to compare ordering "backup before multi-node replication" against the current order; (iv) the Vault tier to be marked unavailable until its dependencies exist.
- **Dependencies:** RF-03, RF-24.
- **Affects:** 19.1-19.6, 10.3, 12, 15.5, MVP evaluation.

#### RF-15 Replica state, staleness and under-replication rules are thin (High)
- **Requirement / location:** 10.5, 10.7, 10.8, Master Prompt 7.6, 7.8.
- **Problem:** 10.5 only says a Replica is healthy after verification. Missing: a STALE state (replica of an older revision), a SUSPECT state, quarantine of a corrupt replica so it is no longer a recovery source (INV-018), a rule that repair never removes the last verified copy, handling when verified replicas fall below the tier minimum, repair headroom, and repair source revision matching.
- **Failure scenario:** A corrupt replica is detected on node B. The repair job copies from node C, which holds an older revision of an edited file, and the asset silently reverts. Or, while repairing, the only other healthy replica is overwritten.
- **Proposed correction:** Require a minimum state set (including STALE, SUSPECT, CORRUPTED, REPAIRING), a source-revision match for repair, quarantine rather than deletion of corrupt copies until a verified replacement exists, an alert and priority queue when verified replicas fall below the tier minimum, and reserved free space for repair.
- **Dependencies:** RF-05, RF-23.
- **Affects:** 10.5-10.8, 10.10, INV-013, INV-018, INV-023.


### 7.3 Medium and Low findings

#### RF-16 Failure-domain independence has no evidence rule (Medium)
- **Requirement / location:** 10.3, 10.2, Glossary `Failure_Domain`.
- **Problem:** "Minimum Failure_Domain spread" depends on knowing that two replicas are independent. Two folders on one disk, two disks in one PC, two PCs in one room, or two NAS units under one admin account are not independent.
- **Failure scenario:** The tier says two failure domains, and the user configures two folders on one HDD. The system reports the asset as meeting policy.
- **Correction:** Require a failure-domain declaration per node and target (disk, host, power, site, administrative credential, provider account), an automatic check that detects shared volumes or hosts where possible, and a status of `declared` vs. `verified` for the claim. Do not count unverified independence toward a tier minimum without a recorded exception.
- **Dependencies:** RF-06. **Affects:** 10.3, 10.8, INV-025, INV-026.

#### RF-17 Backup credential isolation is optional ("where available") (Medium)
- **Requirement / location:** 12.3, INV-027, Master Prompt 9.2.
- **Problem:** Append-only or immutable targets "where available" and "separate credentials" are stated as design options. Ransomware or a compromised Hub with delete rights on the repository defeats the Backup_Subsystem.
- **Correction:** Require that the credentials held by the Hub or any sync/replication component cannot delete or shorten retention of recovery points in a Backup_Repository (write-only or append-only role), that retention changes need a separate administrative action, and that a repository that cannot meet this is labelled `not ransomware-resilient` in the dashboard. The Critical tier requires at least one immutable or offline copy (RF-08).
- **Dependencies:** RF-06, RF-08. **Affects:** 12.3, 15.3, INV-015, INV-020, INV-027.

#### RF-18 Restore requirements lack scopes and a procedure (Medium)
- **Requirement / location:** 12.6; Master Prompt 9.5.
- **Problem:** 12.6 requires only checksum validation of restored content. Missing: scopes (file, asset, album, library, catalog, node, ecosystem, Vault), source and target validation, free-space check, restore to a temporary location, catalog reconciliation, commit, audit.
- **Correction:** Require each restore scope with the eight steps from Master Prompt 9.5 and a rule that restore never overwrites live data without a Governance_Kernel command and a prior snapshot.
- **Dependencies:** RF-01, RF-02. **Affects:** 12.6, 12.9, R16.

#### RF-19 Node lifecycle and mode transitions are underspecified (Medium)
- **Requirement / location:** 2.4, R10, R15.
- **Problem:** No requirement covers enrolling a node (authentication, trust), draining or decommissioning a node, replacing failed hardware, or the data guarantees while moving from Mode A to B to C. "Data-preservation guarantees" in 2.4 is undefined.
- **Correction:** Require lifecycle states and commands for node and device enrolment, decommission and replacement, with the invariant that decommission never reduces verified replicas below the tier minimum without an explicit exception. Define "data-preservation guarantee" as: no Original and no committed metadata is lost or made unreachable by the transition.
- **Dependencies:** RF-06. **Affects:** 2.4, 10, 15.2.

#### RF-20 Research requirements do not separate evidence classes (Medium)
- **Requirement / location:** 4.1-4.6; Master Prompt 4.2, 4.4.
- **Problem:** Google Photos and Apple Photos internals are not public. 4.1 requires "a research document for each" product and 4.4 only distinguishes "verified" from "unverified". A reader cannot tell publicly documented capability from observed behavior or inference.
- **Correction:** Require every research claim to carry one of four labels: **Documented** (official or specification source), **Observed** (behavior that anyone can externally observe, with how), **Inferred** (engineering inference with the reasoning), **Unverified**. Closed-source products (Google Photos, Apple Photos) must not be given an Architecture section that asserts internal design as fact. Cloud durability figures are recorded as provider claims, not as measurements.
- **Dependencies:** none. **Affects:** 4.1, 4.4, 4.5, 20.4.

#### RF-21 Research coverage gaps against the Master Prompt (Medium)
- **Requirement / location:** R3, R4.
- **Problem:** Not required: per-product dimensions (architecture, data model, storage, replication, backup, integrity, security, limitations, lessons, mistakes to avoid); existing backup and snapshot systems; RAID level comparison (RAID 1/5/6/10, ZFS, Storage Spaces, Btrfs profiles) with rebuild risk; erasure coding vs. full copy comparison; the difference between durability, availability, consistency, replication, backup and DR in cloud research (4.2 mentions durability only).
- **Correction:** Add these items to 4.1, 4.2 and 3.4. Keep the erasure-coding exclusion for the MVP.
- **Dependencies:** RF-20. **Affects:** 3.4, 4.1, 4.2.

#### RF-22 Vault isolation, AI provenance and audit integrity are not testable (Medium)
- **Requirement / location:** 13.6, 14.3, 14.4, 15.4, 16.9; INV-003, INV-005, INV-009, INV-011.
- **Problem:** (a) No criterion states that Vault and Hidden media stay out of ordinary gallery, search, normal AI pipeline and unprotected backup. (b) 14.3 provenance omits confidence, timestamp, source revision, processing node and review status, and no rule prevents an older result from overwriting a newer one (INV-009) or an AI result from overwriting user-confirmed metadata (INV-003). 14.4 routes proposals through a command but does not say the Kernel rejects overwrite of user-confirmed data. (c) 16.9 defines audit content but not tamper-evidence or retention.
- **Correction:** Add the isolation criterion with a negative test per surface; extend `AI_Provenance`; add the two overwrite rules; require audit entries to be append-only and tamper-evident with a retention rule. Also state which of 13.6 and 15.4 governs Hidden / Archive / Vault semantics (15.4 for security behavior, 13.6 for visibility).
- **Dependencies:** RF-09. **Affects:** 13.6, 14.3-14.5, 15.4, 16.9, Glossary `AI_Provenance`.

#### RF-23 Quantitative requirements lack sensitivity, benchmark and risk-window outputs (Medium)
- **Requirement / location:** R17, 10.10; Master Prompt 15, 16.
- **Problem:** Missing: sensitivity analysis, the split between estimate and benchmark, a benchmark plan, usable vs. raw capacity and reserved repair capacity, the **time at risk** (period in which fewer verified replicas exist than the tier requires after a failure), and SLO definitions (metric, percentile, dataset, hardware). 17.7 lists SLO names only. 10.10 does not forbid a single Green state without criteria.
- **Correction:** Add the missing outputs. Require that every SLO has a metric, a percentile, a reference dataset and hardware tier, and a benchmark method. Require the health model to state the criteria behind each status.
- **Dependencies:** RF-15. **Affects:** 10.10, 17.2-17.9.

#### RF-24 Roadmap phase attributes are incomplete and conflict with Master Prompt 19.1 (Medium)
- **Requirement / location:** 19.2, 19.3.
- **Problem:** 19.2 omits dependencies on modules, domain capabilities, invariants, security implications, data migration, risks, deliverables, deferred work, and relative complexity. 19.3 forbids unsourced effort estimates, while the Master Prompt asks for a "relative complexity" and an "effort range". Acceptance criteria are not required to be measurable.
- **Correction:** Add the missing attributes. Allow a **relative complexity** rating (S/M/L/XL with a stated rubric) and an effort range, both labelled as Assumptions with a confidence level and no calendar dates. Require every acceptance criterion to name its evidence.
- **Dependencies:** RF-14. **Affects:** 19.1-19.6.

#### RF-25 Schema fields are missing for invariants, ADRs and the risk register (Medium)
- **Requirement / location:** 16.3, 16.5, 18.3, 20.1; Master Prompt 14.2, 17, 18.
- **Problem:** 16.3 lists six fields. Master Prompt 14.2 requires 13: ID, name, statement, rationale, domain, severity, owner module, enforcement point, validation method, negative test, recovery behavior, status, related requirements and ADR. ADRs lack problem, constraints, trade-offs, rejected alternatives, revisit conditions. The risk register lacks detectability, contingency, affected phase, validation method.
- **Correction:** Adopt the Master Prompt field sets and require the `invariants.yaml` schema to be validated by a documented procedure (field presence, ID uniqueness, referential integrity to ADRs and requirements).
- **Dependencies:** RF-13. **Affects:** 16.3, 16.5, 18.3, 20.1.

#### RF-26 Domain_Core vs. Governance_Kernel responsibilities and layer rule are unclear (Medium)
- **Requirement / location:** Glossary, 7.2, 7.3, R16.
- **Problem:** The glossary gives both Domain_Core and Governance_Kernel the job of enforcing invariants. 7.3 states a single direction from outer layers to the Domain_Core, but 14 layers include peers (Synchronization, Replication, Backup) and the Storage Abstraction, which is a dependency inversion.
- **Correction:** State that the Domain_Core defines aggregates and their local invariants, while the Governance_Kernel orchestrates cross-aggregate and cross-subsystem decisions and commit gates. Require a layer table with allowed and prohibited dependencies for each pair so 7.3 can be checked mechanically.
- **Dependencies:** RF-13. **Affects:** Glossary, 7.2, 7.3, 16.1.

#### RF-27 Offline operation, product-level functions and lifecycle NFRs are absent (Medium)
- **Requirement / location:** R2, R8.5, R13, R17.
- **Problem:** Master Prompt section 1 requires operation without Internet or Hub. 8.5 covers only the cloud. Also absent: timeline, search, favorites, playback, map and preview as functional capabilities (13.2 lists only albums and tags); schema, protocol and file-format versioning; upgrade and data migration; long-term readability of exported data.
- **Correction:** Add a requirement "Offline and Hub-less operation" (Mode A works with no network, Mode B clients work with no Hub reachable, with defined reduced capability). Add the missing functional capabilities to 13.2. Add a versioning and migration requirement for catalog, protocol and backup format.
- **Dependencies:** RF-04. **Affects:** 2.1, 8.5, 13.2, new requirements.

#### RF-28 Calculation artifacts conflict with the "documentation only" constraint (Medium)
- **Requirement / location:** 23.1, 23.2, 23.4 vs. 17.6.
- **Problem:** 17.6 needs a reproducible artifact. A script is not a document, and 23.1 allows only documents.
- **Correction:** Allow calculation artifacts (spreadsheet, or a script that uses only a standard library and has no installed dependency) as documentation, and state that they are excluded from "application code".
- **Dependencies:** none. **Affects:** 17.6, 23.1, 23.4.

#### RF-29 Wording and minor consistency issues (Low)
- **Items:** 3.6 forbids a name instead of a responsibility; 8.5 and 14.6 contain no measurable threshold; 10.8 and 11.4 overlap on rejoin; 21.5 needs a glossary lint rule; 1.5 has no detection method; 18.2 lists topics rather than the ADR number to topic map.
- **Correction:** Rewrite 3.6 as "no component SHALL own responsibilities of more than one of the five subsystems"; define "without degradation" as "the non-AI test suite results do not change"; merge rejoin text into R11 and reference it from 10.8; add an ADR-to-topic table in 18.2.
- **Dependencies:** none. **Affects:** the listed criteria.

### 7.4 Answers to the six mandatory questions

#### Question 1. Should StorageNode and StorageTarget be separate domain concepts, particularly for cloud object storage?

**Yes.** They differ in what they can do, and the authority, scrub and fencing rules depend on that difference.

| Property | Storage_Node | Storage_Target |
|---|---|---|
| Runs Ecosystem software | Yes | No |
| Can hold an authority epoch and lease | Yes | No |
| Can verify or scrub locally | Yes | Only if the provider offers it (to be verified per provider) |
| Can enforce a stale-epoch rejection | Yes | Depends on provider conditional-write capability (unverified) |
| Examples | PC, NAS running the Ecosystem agent | S3-compatible bucket, SMB share, external disk used as a plain destination |

A **Backup_Repository** is not a third kind of device. It is a role a node or target plays, with its own credentials, retention and append-only rules. Correction in RF-06, text in R-06.

#### Question 2. Should BackupCommitted and RecoveryPointValidated be separate states?

**Yes.** `COMMITTED` means all data and the manifest are durably written and byte-verified. `VALIDATED` means recoverability was demonstrated at the tier's validation level. Reporting them as one state either makes backups appear to fail for hours after they completed, or makes unvalidated backups appear recoverable. The full model (TRANSFERRED, VERIFIED, COMMITTED, VALIDATED) is in R-01.

#### Question 3. Should 3-2-1-1-0 be a target with tier-specific requirements?

**Yes** (RF-08). The Master Prompt itself says it is not mandatory regardless of cost. Illustrative starting values, to be sized by the Capacity_Model and approved by the Reviewer:

| Tier | Copies | Media types | Off-site | Immutable or offline | "0" meaning |
|---|---|---|---|---|---|
| Standard | 2 (primary plus one versioned backup) | 1-2 | Optional | Optional (versioning plus retention) | Periodic verify-read of backup, errors reported |
| Important | 3 | 2 | Preferred | Preferred | Verify-read plus V1 validation per run |
| Critical | 3 or more | 2 | Required | Required | V1 per run, V2 on schedule, zero undetected errors target |
| Vault (as a privacy class on top of a tier) | Same as its tier, all copies encrypted | Same | Encrypted only | Required | Same as Critical, plus a proven key-recovery test |

#### Question 4. Is the current MediaAsset / Original / Replica model sufficient?

**No** (RF-05). It lacks revision, component, stored-object and source concepts, so edits, RAW+JPEG, Live Photo, sidecars and duplicate ingest cannot be expressed. The requirement should demand the concepts and a scenario catalog, and leave the mapping to design.

#### Question 5. Are Device Synchronization and Storage Replication boundaries clear for initial mobile ingestion?

**No** (RF-03, RF-04). Proposed boundary:

1. **Device_Synchronization** owns transport from the Device to the Hub staging area. It ends with an `Ingest_Receipt` after the Hub has durably staged the content and verified the checksums. Operations are idempotent using a stable operation identifier.
2. The **Governance_Kernel** runs the ingest Commit_Gate. It creates the Media_Asset revision, assigns the Protection_Tier, and records the first Replica.
3. **Storage_Replication** owns every Replica from that point and brings the asset to the tier's replica count.
4. **Backup_Subsystem** picks up committed assets for the next Recovery_Point.
5. The Hub issues a `Protection_Receipt` to the Device when the tier minimum is met. The Device may delete its local copy only after that receipt.

Contracts required across subsystem boundaries:

| # | Operation crossing boundaries | Contract |
|---|---|---|
| X1 | Ingest offer and acknowledgement | `IngestOffer`, `Ingest_Receipt` (idempotent) |
| X2 | Sync to domain | `IngestCommand` |
| X3 | Domain to replication | `ProtectionAssigned` / replica requirement event |
| X4 | Replication to domain | `ReplicaVerified`, `ReplicaDegraded` |
| X5 | Domain to backup | `BackupEligible`, consistent-cut request |
| X6 | Backup to domain | `RecoveryPointCommitted`, `RecoveryPointValidated` |
| X7 | Domain to sync | `Protection_Receipt` (gate for device cleanup) |
| X8 | Authority to all subsystems | Epoch token on every write |
| X9 | Deletion | `DeleteCommand`, tombstone propagation |
| X10 | Repair using backup as source | `RepairFromBackupRequest`, verified-source rule |
| X11 | Restore to catalog | `RestoreReconcile` |
| X12 | Device or node revocation | `AccessRevoked` to sync, replication and backup |
| X13 | AI proposals | `AnnotationProposal` to domain command |
| X14 | Vault policy | `PrivacyClassChanged` to AI, search and backup |

#### Question 6. Does the single-owner rule distinguish authoritative data from read models?

**No** (RF-07). Requirement 9.6 must separate ownership from write authority, and authoritative data from projections, caches and indexes that are rebuildable and never a source of truth.

---

## 8. Recommended Requirement Changes

Nothing in `requirements.md` has been changed. The list below is the proposed revision list for the Reviewer to approve.

**Change classes**

- **Required (R-xx):** must be applied before Tech Design starts. Covers every Critical and High finding.
- **Recommended (P-xx):** improves verifiability or coverage. Apply before the Phase 00 acceptance check.
- **Optional future (F-xx):** valuable, not needed for the Blueprint.

No existing requirement is removed. Where a criterion is replaced, the replaced text and the impact are stated. All confirmed product principles are preserved.

### 8.1 Required corrections

#### R-01 Replace 12.7 with a four-state Recovery_Point model (RF-01, RF-12)

**Replaced text:** 12.7 "THE Blueprint SHALL treat a backup run as successful only after restore validation succeeds, and SHALL treat the resulting Recovery_Point as valid only after that validation."
**Impact:** The intent (never claim recoverability without proof) is kept and made stricter in what it reports, while the per-run cost becomes bounded. INV-002 and INV-024 map to states VERIFIED and VALIDATED. INV-028 maps to 12.7d.

**Proposed text**

- 12.7 THE Backup_Subsystem SHALL record every Recovery_Point in exactly one of the states RUNNING, TRANSFERRED, VERIFIED, COMMITTED, VALIDATED or INVALID, and SHALL NOT report a state before the evidence for it exists.
- 12.7a WHEN all objects and the catalog snapshot of a run are written to the Backup_Repository, THE Recovery_Point SHALL enter TRANSFERRED. A TRANSFERRED Recovery_Point SHALL NOT be counted as a backup of any asset.
- 12.7b THE Recovery_Point SHALL enter VERIFIED only after every object in its manifest has been re-read from the Backup_Repository and matched its recorded checksum, and the manifest and catalog snapshot form a consistent cut (see 12.4a).
- 12.7c THE Recovery_Point SHALL enter COMMITTED only after the manifest is durably written as the final atomic step of the run. A COMMITTED Recovery_Point SHALL be reported as "backed up, recoverability not yet demonstrated" and SHALL NOT be reported as "recoverable".
- 12.7d THE Recovery_Point SHALL enter VALIDATED only after the validation procedure of its Protection_Tier succeeds. The procedure SHALL include: (i) the catalog snapshot is restored to an isolated location and passes its integrity checks and a referential check against the manifest; (ii) a sample of objects is restored end to end through the production restore path and each matches its checksum, where the sample size is derived by a documented formula from a stated detection probability and corruption rate (for example n = ln(1 - c) / ln(1 - p); at c = 95% and p = 1%, n is about 299 objects); (iii) every object referenced by the Recovery_Point has a verify-read result younger than the tier's maximum verification age, where a result obtained for an earlier VALIDATED Recovery_Point is reused by content identity.
- 12.7e IF validation fails, or does not finish within the tier's validation deadline, THEN THE Recovery_Point SHALL remain COMMITTED or become INVALID, an alert SHALL be raised, and THE Backup_Subsystem SHALL NOT prune or replace the most recent VALIDATED Recovery_Point.
- 12.7f THE Blueprint SHALL define, for each Protection_Tier, a periodic restore drill (scope, cadence, target environment, pass criteria) whose results are recorded as evidence for RPO and RTO values.
- 12.4a THE Backup_Subsystem SHALL build each Recovery_Point as a consistent cut: the catalog snapshot and the media manifest refer to the same catalog revision, and every object referenced by the snapshot exists in the Backup_Repository before the manifest is committed.
- Glossary: redefine `Recovery_Point` as "a point-in-time backup state with the lifecycle in 12.7. A Recovery_Point is a valid recovery source only in state VALIDATED."

**Why this keeps the strict requirement:** the system only claims "recoverable" for VALIDATED points. The cost per run is proportional to the changed data plus a fixed sample, because immutable content-addressed objects already verified are reused. Whether a Recovery_Point may be restored from while only COMMITTED is a Reviewer decision (Open Question OQ-01).

**Negative tests:** (1) a repository with a deleted object, where the manifest still lists it, SHALL fail at VERIFIED; (2) a catalog snapshot with a missing replica reference SHALL fail at VALIDATED; (3) a failing run SHALL leave the previous VALIDATED point untouched.

#### R-02 Add split-brain controls to R11 (RF-02)

- 11.9 THE Governance_Kernel SHALL attach the current authority epoch to every write command, and every Storage_Node SHALL reject a write whose epoch is lower than the highest epoch it has seen for that authority domain.
- 11.10 WHERE a Storage_Target cannot enforce an epoch check, THE Blueprint SHALL mark it as non-fenceable and SHALL NOT allow it to be the sole destination of authoritative writes.
- 11.11 THE manual promotion command SHALL (i) increment the epoch, (ii) require a recorded attestation that the previous authority is fenced or powered off, or require the previous authority to confirm demotion, and (iii) be refused if the previous authority is reachable and has not confirmed demotion.
- 11.12 THE Blueprint SHALL state the clock-skew bound assumed by lease rules and SHALL define lease expiry so that the holder stops writing before any other node can acquire the lease.
- 11.13 WHEN a node rejoins with a lower epoch, THE Governance_Kernel SHALL quarantine its writes made after the promotion and present them for review. THE Governance_Kernel SHALL NOT discard or merge them automatically.
- 11.14 THE Blueprint SHALL allow exactly one writer lineage per Backup_Repository, and SHALL treat a restore onto a node as an authority transition governed by 11.11.
- 11.15 THE Blueprint SHALL define Devices as clients that must present the current authority address and epoch, and SHALL NOT assign them leases.
- 11.7 (extend): the failover acceptance tests SHALL include (a) partition with a reachable old primary, (b) promotion while devices keep the old address, (c) clock skew at the bound, (d) rejoin with divergent writes, (e) two nodes backing up to one repository, (f) restore onto a live system, (g) a non-fenceable target, (h) witness unreachable, (i) device submitting a stale epoch.

#### R-03 Add the ingestion boundary and device cleanup gate (RF-03)

- 3.5 (extend): "... except for operations listed in the boundary-contract table, which SHALL name an initiating subsystem, an owning subsystem for each step, and the event or receipt that passes ownership."
- 3.7 THE Blueprint SHALL define the ingestion path from a Device to a Hub as in section 7.4 (Question 5): transport owned by Device_Synchronization up to an `Ingest_Receipt`, ingest commit through the Governance_Kernel, Replica ownership by Storage_Replication.
- 3.8 THE Blueprint SHALL define a `Protection_Receipt` that states the Protection_Tier and the verified copies at the time of issue, and a Device SHALL NOT delete its local copy of a Media_Asset before it holds a Protection_Receipt that satisfies the tier's minimum.
- 3.9 THE Blueprint SHALL list every operation that crosses subsystem boundaries together with its contract (at least X1-X14 of section 7.4).

#### R-04 Add a Device Synchronization requirement (RF-04)

Add a new requirement "Device Synchronization" with these criteria:

- THE Blueprint SHALL define the sync manifest, device state, checkpoint and session, including the data each device may hold and the revision identifier used to detect change.
- THE Blueprint SHALL require every sync operation to carry a stable identifier so that a retried operation produces no duplicate Media_Asset and no duplicate Replica (INV-006).
- THE Blueprint SHALL define resumable transfer with a per-chunk checksum and a rule that an incomplete transfer is never committed (INV-008).
- THE Blueprint SHALL classify metadata by conflict class (user-confirmed, user-edited, AI-derived, system-derived) and state the resolution rule for each. An AI-derived value SHALL NOT overwrite a user-confirmed value (INV-003).
- THE Blueprint SHALL define behavior for a Device that has been offline longer than the tombstone retention period (see R-10).
- WHEN a Device is revoked, THE sync design SHALL refuse new sessions and invalidate existing ones (INV-010), including when the Device is offline at the time of revocation.

#### R-05 Extend the media model (RF-05)

- Glossary: add `Media_Revision`, `Media_Component`, `Stored_Object`, `Media_Source`. Redefine `Original` as "the first Media_Revision of a Media_Asset, immutable after ingest". Redefine `Replica` as "a copy of a Stored_Object on one Storage_Node or Storage_Target".
- 9.2 (extend): THE Blueprint SHALL define how an edited variant, a RAW+JPEG pair, a Live Photo, a Motion Photo, a sidecar, a re-encoded video, a duplicate ingest from two Devices and a metadata-only change are represented, with one documented outcome and one lifecycle diagram for each.
- 9.2a THE Blueprint SHALL state that two Stored_Objects with the same checksum are not merged into one Media_Asset without an explicit, recorded rule and, where the rule is not deterministic, a user confirmation (INV-012).

#### R-06 Separate node, target and repository (RF-06)

- Glossary: redefine `Storage_Node` (runs Ecosystem software) and add `Storage_Target` (passive endpoint with a capability descriptor) and `Backup_Repository` (a role of a node or target with its own credentials and write rules).
- 10.1 (extend): every role and every capability descriptor SHALL be listed, including whether the endpoint can verify content, enforce an epoch, support immutability and support versioning. Provider capabilities SHALL be marked unverified until a Research_Source confirms them.

#### R-07 Replace 9.6 (RF-07)

**Replaced text:** 9.6 "THE Blueprint SHALL assign each data item to exactly one owning bounded context."
**Impact:** The rule stays for authoritative data and no longer forbids caches and indexes.

- 9.6 THE Blueprint SHALL assign each item of authoritative data to exactly one owning bounded context and exactly one write-authority rule per authority domain.
- 9.6a THE Blueprint SHALL list every derived read model, projection, cache and index with its source of truth, rebuild procedure and staleness tolerance. A read model SHALL NOT be written to by its consumers, SHALL NOT be the source for an Invariant decision unless first validated against the source of truth, and SHALL be rebuildable from authoritative data.
- 9.6b THE Blueprint SHALL distinguish ownership (which context defines the rules) from write authority (which node may commit, controlled by epoch).

#### R-08 Make 3-2-1-1-0 a tier-specific target (RF-08)

**Replaced text:** 12.8 "apply the 3-2-1-1-0 model to each Protection_Tier".

- 12.8 THE Blueprint SHALL define, for each Protection_Tier, a target value and a minimum value for each element of 3-2-1-1-0 (copies, media types, off-site copy, immutable or offline copy, verification of errors). WHERE a tier's minimum is below the full model, THE Blueprint SHALL record the reason and the residual risk.
- 12.8a THE Blueprint SHALL derive a compliance state for each asset (`meets target`, `meets minimum`, `below minimum`) and expose it in the health model. THE system SHALL NOT report an asset as fully protected unless it meets its tier's target (INV-025).
- 12.8b THE Blueprint SHALL show the cost of each tier for each Library_Scenario using the Capacity_Model.

#### R-09 Complete the Protection_Tier definition (RF-09)

- 10.3 (extend): the tier table SHALL define for each tier: minimum verified Replica count, Failure_Domain spread (with the independence-evidence rule from P-01), backup requirement, retention, encryption at rest and between nodes, target RPO and RTO, validation level and deadline, scrub cadence, restore-drill cadence, default assignment, who may change the tier, and exceptions.
- 10.3a THE Blueprint SHALL treat tier assignment and tier change as Governance_Kernel commands that trigger a re-evaluation of compliance (INV-016).
- 10.3b THE Blueprint SHALL keep `Privacy_Class` (Normal, Hidden, Vault) separate from `Protection_Tier` and SHALL state the combined rules for a Vault item.

#### R-10 Add deletion lifecycle requirements (RF-10)

- THE Blueprint SHALL define the deletion lifecycle (request, trash, tombstone, replica removal, backup retention, purge) with the owning subsystem of each step.
- THE tombstone SHALL carry the revision and epoch, and SHALL be retained at least as long as the maximum allowed Device or node offline period, so that a returning node cannot restore a deleted asset (INV-014, INV-015).
- THE Blueprint SHALL NOT allow a Replica deletion that would reduce the verified Replica count below the minimum, except through an explicit user purge command.
- THE Blueprint SHALL define a governed purge: for encrypted objects by destroying keys, and otherwise by waiting for retention to expire, and SHALL tell the user which applies (resolving the conflict between retention and the user's wish to delete).

#### R-11 Add catalog replication requirements (RF-11)

- THE Blueprint SHALL define how the catalog reaches a standby node, the maximum lag, and the authority domain and epoch for the catalog.
- THE failover design SHALL state what happens to catalog entries committed after the last catalog transfer, and SHALL quarantine rather than delete files that have no catalog entry after a rejoin.
- THE Blueprint SHALL define the scope of a device-local catalog (assets not yet ingested) and how entries move into the Hub catalog.

#### R-12 Make requirements self-contained and consistent with the Master Prompt (RF-13)

- Introduction: add a "Normative sources" paragraph naming Master Prompt V2.0 as the source of the 14 layers (5.2), topologies A-F (7.2), the 10 DR scenarios (9.6), INV-001..028 (14.1) and the 25 engineering rules (21). Changes to these lists are allowed only through a recorded change.
- 12.11: restore the approved ten scenarios (primary disk failure, primary PC failure, secondary node failure, backup repository failure, ransomware, accidental deletion, database corruption, complete site loss, lost encryption keys, cloud provider unavailable). Keep lost or stolen Device, silent corruption and NAS loss as additional runbooks, which makes 13 runbooks. Update 12.9 from "10" to "at least 10".
- 21.1: align the directory layout with Master Prompt 20, or record the deviation in an ADR, and add folders for media and synchronization documents.

#### R-13 Fix roadmap dependencies (RF-14)

- 19.4 (extend): "... and no capability SHALL depend on a mechanism scheduled in a later phase. In particular, encrypted backup requires key management, and the Vault tier requires Vault encryption."
- 19.7 THE Phase 02 exit criteria SHALL require interim protection (at least one verified independent copy), and THE Phase 02 SHALL NOT ship device-side cleanup before a Protection_Receipt exists.
- 19.8 THE MVP evaluation SHALL state the phase dependencies of MVP_A and MVP_B and SHALL compare the ordering "independent backup before multi-node replication" with the ordering in 19.1.

#### R-14 Strengthen the replica rules (RF-15)

- 10.5 (extend): the Replica state machine SHALL include at least MISSING, PENDING, TRANSFERRING, VERIFYING, HEALTHY, STALE, SUSPECT, CORRUPTED, REPAIRING, with guards.
- 10.7 (extend): repair SHALL also match the source revision, SHALL quarantine the corrupt copy until a verified replacement exists, and SHALL NOT remove the last verified copy.
- 10.11 WHEN verified Replicas fall below the tier minimum, THE system SHALL raise an alert, move the asset to a priority repair queue, and report the time at risk.
- 10.12 THE Capacity_Model SHALL reserve free capacity for repair.

### 8.2 Recommended improvements

| ID | Change | Finding |
|---|---|---|
| P-01 | Failure-domain declaration, verification status, shared-volume check (10.3) | RF-16 |
| P-02 | Backup credential isolation made mandatory, retention changes need separate action, `not ransomware-resilient` label (12.3) | RF-17 |
| P-03 | Restore scopes and the eight restore steps (12.6) | RF-18 |
| P-04 | Node and device lifecycle commands, definition of "data-preservation guarantee" (2.4, R10) | RF-19 |
| P-05 | Evidence labels Documented / Observed / Inferred / Unverified (4.4) | RF-20 |
| P-06 | Research coverage: per-product dimensions, backup tools, RAID comparison, erasure-coding comparison, durability vs. availability (3.4, 4.1, 4.2) | RF-21 |
| P-07 | Vault isolation negative tests, full AI provenance, overwrite rules, tamper-evident audit (13.6, 14.3, 14.4, 15.4, 16.9) | RF-22 |
| P-08 | Sensitivity analysis, benchmark plan, SLO metric definitions, health status criteria, time-at-risk (10.10, 17) | RF-23 |
| P-09 | Phase attributes, relative complexity rubric (19.2, 19.3) | RF-24 |
| P-10 | Field sets for invariants, ADRs, risks (16.3, 16.5, 18.3, 20.1) | RF-25 |
| P-11 | Domain_Core vs. Governance_Kernel statement, layer dependency table (Glossary, 7.2, 7.3) | RF-26 |
| P-12 | Offline and Hub-less operation, product functions, schema and protocol versioning, migration (new requirement, 13.2) | RF-27 |
| P-13 | Allow calculation artifacts without code status (23.1, 23.4, 17.6) | RF-28 |
| P-14 | Wording fixes (3.6, 8.5, 14.6, 10.8 vs. 11.4, 18.2, 21.5, 1.5) | RF-29 |
| P-15 | Add a scenario catalog requirement to R9 and R11 with named, testable scenarios | Section 6 |

### 8.3 Optional future requirements

| ID | Item | Reason to defer |
|---|---|---|
| F-01 | Automatic failover with a witness node for topologies that have three voters | Needs the manual model proven first. |
| F-02 | Erasure coding for Very Large libraries | Excluded from MVP by 3.4. Revisit when the Capacity_Model shows a benefit. |
| F-03 | Multi-user and shared libraries | Master Prompt marks it as "if needed". |
| F-04 | Hash-chained, externally anchored audit log | Tamper-evidence is required (P-07), stronger anchoring can wait. |
| F-05 | Automated documentation lint for glossary terms and links | Helpful for 21.4 and 21.5, not required for acceptance. |

### 8.4 Traceability matrix: Finding to Requirement to Proposed Change to Affected Requirement IDs

| Finding | Severity | Requirement | Proposed change | Affected requirement IDs |
|---|---|---|---|---|
| RF-01 | Critical | 12.7, Glossary | R-01 four-state model, validation levels | Glossary, 9.5, 12.4, 12.6, 12.8, 16.4, 17.4, 19.6, 24.3 |
| RF-02 | Critical | 11.3-11.7, 10.8, 2.5 | R-02 epoch at receiver, promotion command, quarantine | 2.5, 10.8, 11.1-11.8, 12.3, 16.4, 19.6 |
| RF-03 | Critical | 3.5 | R-03 ingestion boundary, receipts | 3.5, 9.3, 10.3, 12.2, 13.2, 19 |
| RF-04 | High | New (R3, 18.2) | R-04 new Device Synchronization requirement | R3, R9, R14, R15, R19 |
| RF-05 | High | Glossary, 9.2, 13.3 | R-05 revision, component, object, source | 9.2, 9.5, 10.3, 10.5, 12.4, 13.3, 13.5 |
| RF-06 | High | Glossary, 10.1, 12.1 | R-06 node, target, repository | 8.2, 10.1, 10.9, 11.3, 12.1-12.3, 15.3, 17.4 |
| RF-07 | High | 9.6 | R-07 authoritative vs. read model | 9.3, 9.4, 10.10, 12.4, 13.1, 16.3 |
| RF-08 | High | 12.8 | R-08 tier-specific target | 10.3, 12.5, 17.2 |
| RF-09 | High | 10.3, Glossary | R-09 complete tier table | 12.5, 12.8, 13.6, 15.4, 17.2 |
| RF-10 | High | 12.2, 13.2 | R-10 deletion lifecycle | R10, R12, 13.2 |
| RF-11 | High | R10, R11, 12.4 | R-11 catalog replication | R3, R10, R11, 12.4 |
| RF-12 | High | 12.4 | R-01 (12.4a consistent cut) | 12.4, 12.6 |
| RF-13 | High | 7.2, 10.2, 12.11, 16.3, 21.1, 22.1 | R-12 normative sources, DR list, layout | 7.2, 10.2, 12.9, 12.11, 16.3, 21.1, 22.1, 24.2 |
| RF-14 | High | 19.1-19.5 | R-13 dependency rules | 19.1-19.6, 10.3, 12, 15.5 |
| RF-15 | High | 10.5-10.8 | R-14 replica states, quarantine, time at risk | 10.5-10.12 |
| RF-16 | Medium | 10.3 | P-01 | 10.2, 10.3, 10.8 |
| RF-17 | Medium | 12.3 | P-02 | 12.3, 15.3 |
| RF-18 | Medium | 12.6 | P-03 | 12.6, 12.9 |
| RF-19 | Medium | 2.4 | P-04 | 2.4, R10, 15.2 |
| RF-20 | Medium | 4.4 | P-05 | 4.1, 4.4, 4.5, 20.4 |
| RF-21 | Medium | 3.4, 4.1, 4.2 | P-06 | 3.4, 4.1, 4.2 |
| RF-22 | Medium | 13.6, 14.3, 14.4, 15.4, 16.9 | P-07 | 13.6, 14.3-14.5, 15.4, 16.9 |
| RF-23 | Medium | 10.10, R17 | P-08 | 10.10, 17.2-17.9 |
| RF-24 | Medium | 19.2, 19.3 | P-09 | 19.1-19.6 |
| RF-25 | Medium | 16.3, 16.5, 18.3, 20.1 | P-10 | 16.3, 16.5, 18.3, 20.1 |
| RF-26 | Medium | Glossary, 7.2, 7.3 | P-11 | 7.2, 7.3, 16.1 |
| RF-27 | Medium | 2.1, 8.5, 13.2 | P-12 | 2.1, 8.5, 13.2, new requirement |
| RF-28 | Medium | 17.6, 23.1, 23.4 | P-13 | 17.6, 23.1, 23.4 |
| RF-29 | Low | 3.6, 8.5, 14.6, 10.8, 11.4, 18.2, 21.5, 1.5 | P-14 | same |

---

## 9. Open Questions

| ID | Question | Why it matters | Default if unanswered |
|---|---|---|---|
| OQ-01 | May a COMMITTED (not yet VALIDATED) Recovery_Point be used for a restore? | Affects RTO during the validation window. | Yes, with a visible "unvalidated" warning. |
| OQ-02 | Which validation deadline and drill cadence per tier? | Needs the Capacity_Model. | Set as Assumptions with Low confidence. |
| OQ-03 | Should `Vault` stay a tier or become a Privacy_Class on top of a tier? | Changes the tier table (RF-09). | Privacy_Class. |
| OQ-04 | Is the first Media_Revision always the Original even when the first file seen is an edited export? | Defines Original for imports from third-party libraries. | Yes, record the discovery source. |
| OQ-05 | Is a RAW+JPEG pair one asset with two components or two linked assets? | Affects protection and album semantics. | One asset, two components, to be decided in design with a scenario. |
| OQ-06 | Which cloud targets can enforce a conditional or stale-epoch write? | Decides whether cloud can ever hold authoritative writes. | Treat all as non-fenceable until a Research_Source confirms. |
| OQ-07 | Is a single maximum offline period for Devices and nodes needed to size tombstone retention? | RF-10. | 180 days, Low confidence. |
| OQ-08 | Do Mode A devices keep their local catalog authoritative for un-ingested assets after pairing? | RF-11. | Yes, until ingest. |
| OQ-09 | Should Phase 04 (backup) move ahead of Phase 03 (multi-node replication)? | RF-14. | Evaluate in the MVP comparison, do not decide in requirements. |
| OQ-10 | Do the three extra DR runbooks (lost Device, silent corruption, NAS loss) stay? | RF-13. | Keep, as extras. |
| OQ-11 | Is the Vault excluded from all backups or only unencrypted ones? | INV-005, INV-011. | Backed up, encrypted only. |
| OQ-12 | Are the numeric default values in Question 3 acceptable as a starting point? | RF-08. | Use as illustrative only, size later. |

---

## 10. Final Readiness Recommendation

**Completion check**

| Criterion | Status |
|---|---|
| All 24 requirement groups reviewed | Done (section 6, section 7) |
| All 148 acceptance criteria checked for testability | Done (section 6) |
| Contradictions and ambiguities identified | Done (sections 3, 4) |
| Six mandatory questions answered | Done (section 7.4) |
| Critical and High findings have proposed resolutions | Done (section 8.1) |
| Readiness assessed | Below |

**Basis for the recommendation**

- No finding shows that the requirements are fundamentally unworkable. The product principles, the subsystem separation and the phase constraints are sound and are preserved.
- Three Critical findings (RF-01, RF-02, RF-03) would, if left unchanged, lead independent designers to incompatible designs or to a design that can lose data. Twelve High findings leave load-bearing terms undefined.
- Every Critical and High finding has a concrete, bounded correction (R-01 to R-14). None needs new research before it can be applied. Several open questions (OQ-01, OQ-03, OQ-05, OQ-06) need Reviewer decisions, and each has a stated default.

**Recommendation: READY AFTER REQUIRED CORRECTIONS.**


---

## Appendix A. Decision Disposition (added after the Reviewer approved the plan)

The sections above, including the original findings and the recommendation "READY AFTER REQUIRED CORRECTIONS" in section 10, are unchanged. They describe `requirements.md` as reviewed on 2026-11-30. This appendix records what was done in response. The requirement IDs below refer to the revised `requirements.md` (31 requirements, Appendices A to G). Appendix G of `requirements.md` carries the same mapping.

### A.1 Required changes: applied

| Change | Findings | Applied in |
|---|---|---|
| R-01 Four-state Recovery_Point model, consistent cut | RF-01, RF-12 | 12.5, 12.8-12.18, 12.27 |
| R-02 Split-brain controls | RF-02 | 11.4-11.16 |
| R-03 Ingestion boundary, Protection_Receipt | RF-03 | 3.7, 3.8, 26 |
| R-04 Device Synchronization requirement | RF-04 | 26, 30 |
| R-05 Media model (revision, component, object, source) | RF-05 | 9.2-9.8 |
| R-06 Node, target, repository | RF-06 | Glossary, 10.1, 11.5-11.8 |
| R-07 Authoritative data vs. Read_Model | RF-07 | 9.13, 9.14, 28.7 |
| R-08 3-2-1-1-0 as tier-specific target | RF-08 | 12.21-12.23 |
| R-09 Complete tier definition | RF-09 | 10.3, 10.4, 15.4 |
| R-10 Deletion lifecycle | RF-10 | 27 |
| R-11 Catalog replication | RF-11 | 28 |
| R-12 Self-contained normative baseline | RF-13 | 25, Appendices A-F, 21, 22 |
| R-13 Roadmap dependencies | RF-14 | 19 |
| R-14 Replica rules | RF-15 | 10.6, 10.8-10.10 |

### A.2 Recommended changes: applied

| Change | Finding | Applied in |
|---|---|---|
| P-01 Failure-domain evidence | RF-16 | 10.14, 10.15 |
| P-02 Backup credential isolation mandatory | RF-17 | 12.3, 12.4 |
| P-03 Restore scopes and steps | RF-18 | 12.19, 12.20 |
| P-04 Node and device lifecycle | RF-19 | 2.4, 29 |
| P-05 Evidence labels | RF-20 | 4.7, 4.8 |
| P-06 Research coverage | RF-21 | 3.4, 4.2-4.5 |
| P-07 Vault isolation, AI provenance, audit | RF-22 | 14.5, 14.6, 15.5, 16.10 |
| P-08 Sensitivity, benchmarks, SLO definitions | RF-23 | 10.13, 17 |
| P-09 Phase attributes | RF-24 | 19.2, 19.3 |
| P-10 Schema fields | RF-25 | 16.3, 16.5, 18.4, 20.1 |
| P-11 Core vs. Kernel, layer table | RF-26 | 7.3, 7.4, 7.8 |
| P-12 Offline operation, versioning, migration | RF-27 | 13.2, 30 |
| P-13 Calculation artifacts | RF-28 | 17.6, 23.1, 23.4 |
| P-14 Wording fixes | RF-29 | 1.5, 3.6, 8.6, 14.8, 18.3, 21.8 |
| P-15 Scenario catalog | Section 6 | 31 |

### A.3 Optional changes: deferred

F-01 automatic failover with three voters, F-02 erasure coding, F-03 multi-user and shared libraries, F-04 externally anchored hash-chained audit log, F-05 automated documentation linting. They are recorded in the "Deferred Capabilities and Future Considerations" section of `requirements.md` and are not MVP requirements. Tamper-evident, append-only audit stays required (16.10).

### A.4 Findings disposition

| Finding | Severity | Disposition |
|---|---|---|
| RF-01 | Critical | Resolved by R-01 |
| RF-02 | Critical | Resolved by R-02 and OQ-06 |
| RF-03 | Critical | Resolved by R-03 and OQ-09 |
| RF-04 | High | Resolved by R-04 |
| RF-05 | High | Resolved by R-05, OQ-04, OQ-05 |
| RF-06 | High | Resolved by R-06, OQ-06 |
| RF-07 | High | Resolved by R-07 |
| RF-08 | High | Resolved by R-08, OQ-12 |
| RF-09 | High | Resolved by R-09, OQ-03 |
| RF-10 | High | Resolved by R-10, OQ-07 |
| RF-11 | High | Resolved by R-11, OQ-08 |
| RF-12 | High | Resolved by R-01 (consistent cut) |
| RF-13 | High | Resolved by R-12, OQ-10 |
| RF-14 | High | Resolved by R-13, OQ-09 |
| RF-15 | High | Resolved by R-14 |
| RF-16 to RF-29 | Medium, Low | Resolved by P-01 to P-14 as in A.2 |

### A.5 Open questions: decisions

| ID | Decision | Applied in |
|---|---|---|
| OQ-01 | A COMMITTED, unvalidated Recovery_Point may be used for best-effort emergency restore if VERIFIED and COMMITTED. It is labelled unvalidated, never reported as proven, the latest VALIDATED point is preserved, the restore is audited. | 12.16, 12.17 |
| OQ-02 | No fixed deadlines or drill intervals. Tier policies derive from the Capacity Model and benchmarks. Assumptions with confidence until measured. | 12.18 |
| OQ-03 | Protection_Tier (Standard, Important, Critical) is separate from Privacy_Class (Normal, Hidden, Vault). | 10.3, 10.4, 15.4 |
| OQ-04 | Original is the initial ingested revision with a provenance status. Camera-original is never claimed unless established. | 9.3, 9.4 |
| OQ-05 | RAW+JPEG supports one asset with components, two related assets, user-confirmed pairing and uncertain pairing. No merge on filename, time or size alone. Same scenario analysis for Live Photo, Motion Photo, sidecar. | 9.5-9.7 |
| OQ-06 | Passive cloud targets are non-fenceable by default. A node or trusted gateway may enforce the epoch. Provider capability must be verified against authoritative documentation. | 11.5-11.8 |
| OQ-07 | Configurable maximum offline periods. Tombstone retention exceeds them plus a documented margin. Mandatory reconciliation. No fixed 180 days. | 27.3-27.5 |
| OQ-08 | A Device is authoritative for not-yet-ingested assets. The Hub owns the shared catalog after ingest commit. | 26.5, 26.6, 28.6 |
| OQ-09 | Independent backup precedes advanced replication. Interim protection in Phase 02. No cleanup before a Protection_Receipt. Both orderings compared. | 19.6-19.10 |
| OQ-10 | 13 runbooks: the approved ten plus lost or stolen Device, silent corruption, NAS loss. | 12.25, 12.26, Appendix E |
| OQ-11 | Vault backup only through an explicit encrypted policy. Recovery keys protected independently and key recovery validated. Backup disabled or incomplete is reported. | 15.5-15.8 |
| OQ-12 | 3-2-1-1-0 values are illustrative. Each tier needs justified target and minimum values. | 12.21, 12.22 |

### A.6 Wording adjusted from the review, with rationale

1. **Validation deadline and drill cadence (R-01):** the review said "tier-specific deadline". Replaced by a policy derived from the Capacity Model, labelled Assumption until measured (OQ-02).
2. **Sampling formula (R-01):** kept only as an illustrative example. Added stated assumptions, stratification by media type, size, target, failure domain, age and recent change, and an independent full checksum and catalog check (clarification A).
3. **Tier values (R-08):** the review's example table is not in the requirements. Each tier needs justified target and minimum values (OQ-12).
4. **Vault (R-09):** the review kept Vault as a possible tier. The requirements make it a Privacy_Class only (OQ-03).
5. **Original (R-05):** the review said "first Media_Revision". The requirements add a provenance status (OQ-04).
6. **Capability flag (R-02, R-06):** the review proposed a per-target capability flag. The requirements default to non-fenceable and allow a gateway or verified provider capability (OQ-06).
7. **Tombstone retention (R-10):** the review's 180-day default is removed (OQ-07).
8. **Roadmap (R-13):** the review asked to compare orderings. The requirements fix the order (Phase 03 backup, Phase 04 replication) and require the comparison in the MVP evaluation (OQ-09).
9. **DR runbooks (R-12):** the review said "at least 10" plus extras. The requirements demand at least 13 (OQ-10).
10. **Emergency restore (R-01):** the review left it open (OQ-01). Now allowed with labelling and audit.
11. **Receipts (R-03):** added the Protection_Receipt content list and the rule that the device's own file, staging files and deletion-propagating mirrors do not count (clarification B).
12. **Crypto-erasure (R-10):** added the shared-object condition and retention-based fallback (clarification C).
13. **Catalog (R-11):** copying a live database file is not assumed valid. Consistent revision, mechanism and lag bound required, orphans quarantined (clarification D).
14. **Read models (R-07):** five conditions added (clarification E).
15. **Interim backup (R-13):** a simple unversioned mirror may not be called ransomware-resistant or a full backup (clarification F).
16. **Directory layout (R-12):** the domain model, deployment topologies, failover design and threat model are placed in `02-architecture`, `06-storage` and `03-governance`, because the Master Prompt layout has no folder for them. Recorded as amendment AM-01. This placement is an Author decision and needs Reviewer confirmation.
17. **New invariant candidates INV-029 to INV-034:** added as design-phase candidates. Not in the review. INV-001 to INV-028 are verbatim.

### A.7 Remaining items

- Confirm the placement in item 16 (AM-01).
- Phases 03 and 04 are swapped relative to the Master Prompt roadmap (AM-04). This follows OQ-09.
- No provider capability (cloud conditional writes) has been verified. It is a research task for the Blueprint.
- Pairing rules, tier numbers, validation deadlines, drill cadence and offline limits are intentionally left to design or measurement.
- A reviewer should spot-check the Appendix G mapping in `requirements.md`.
