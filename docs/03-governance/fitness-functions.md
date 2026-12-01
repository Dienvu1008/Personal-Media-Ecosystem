# Fitness_Functions

| Field | Value |
|---|---|
| Title | Fitness_Functions |
| Status | Draft |
| Version | 0.1.1 |
| Last updated | 2026-11-30 |
| Linked requirements | [R16](../../.kiro/specs/personal-media-ecosystem/requirements.md) (16.6, 16.8) |

## 1. Purpose and rules

A Fitness_Function is a check that shows whether the architecture conforms to an Invariant. Each one has a pass criterion that a Reviewer can evaluate on the documents now and that an automated check can evaluate in a later phase (Requirement 16.6). The Invariants are defined in [invariant-catalog.md](./invariant-catalog.md) and [invariants.yaml](./invariants.yaml). The field rules are in [invariants-schema.md](./invariants-schema.md).

Rules:

1. Every Active or Adopted Invariant has exactly one Fitness_Function. The identifier `FF-nnn` carries the number of its Invariant (`FF-004` checks `INV-004`). The numbers 031 and 032 are not issued because those Invariants are Retired. Their rules are checked by `FF-021` and `FF-014`.
2. **Review now** (R) is a document review. The check passes only when every listed item is found in the named documents. A missing item makes the Invariant incomplete (Requirement 16.8).
3. **Automate later** (A) is the same pass criterion as a check that returns pass or fail with no human judgement. The phase in which it is first possible is given in section 4.
4. A negative test is the input or fault named in the `negative_test` field of the Invariant. Each A criterion runs that negative test and passes only when the stated refusal or unchanged state is observed.
5. If an Invariant changes, its Fitness_Function changes in the same edit. A new Invariant needs a new `FF-nnn` in the same change (Requirement 25.2).

### 1.1 Common review check (R0)

Every Fitness_Function includes this check in its R criterion, so the tables below do not repeat it. The Invariant entry in `invariants.yaml` has a non-empty `enforcement_point` and `negative_test`, and the named Commit_Gate, guard or component is defined in the design documents.

## 2. Fitness_Function catalog

Column "R" is the pass criterion for review now, in addition to R0. Column "A" is the pass criterion for the automated check.

### 2.1 Media

| FF | Invariant | R (review now) | A (automate later) |
|---|---|---|---|
| FF-001 | INV-001 | No indexing, thumbnail or extraction path in the design holds a write handle on an Original. Derived content goes to separate Stored_Objects. | The checksum of every Original is equal before and after an indexing run. An open-for-write call by an indexer on an Original is refused. |
| FF-012 | INV-012 | Every pairing rule that can merge assets is recorded and has a Scenario_Catalog entry. No rule merges on checksum alone. | Ingest of two files with equal checksums and no pairing rule gives two Media_Assets and no merge. |

### 2.2 AI

| FF | Invariant | R (review now) | A (automate later) |
|---|---|---|---|
| FF-003 | INV-003 | The conflict classes show that a user-confirmed field is outside the AI write path. The Policy stage rejects an AnnotationProposal for such a field (CG-09). | An AI proposal for a user-confirmed field is rejected, the confirmed value is unchanged and the proposal is stored as a proposal. |
| FF-009 | INV-009 | The proposal envelope carries the revision identifier and the Decision stage compares it with the current revision (CG-09). | An AI result for revision N against an asset at N+1 is rejected and the asset is unchanged. |

### 2.3 Sync

| FF | Invariant | R (review now) | A (automate later) |
|---|---|---|---|
| FF-006 | INV-006 | The operation-ID rule is defined, and CG-01 condition 2 checks it. | The same ingest operation sent twice gives one revision and one Replica. The second call returns the first outcome. |
| FF-008 | INV-008 | The resumable-transfer state machine has no transition from a partial transfer to a committed Replica. Chunk checksums are required. | A transfer cut before the last chunk, or with one corrupted chunk, commits no Replica or revision. |
| FF-029 | INV-029 | The cleanup guard requires a Protection_Receipt for the revision. An Ingest_Receipt is not enough. The Hub issues the Protection_Receipt only at the tier minimum. | Local cleanup with only an Ingest_Receipt is refused. A Hub storage failure between the two receipts leaves the Device copy intact (Property 23). |
| FF-030 | INV-030 | The session state machine checks offline duration and requires reconciliation before submission. Tombstone retention exceeds the Maximum_Offline_Period plus a margin. | A Device beyond the period that uploads a deleted asset without reconciling is not accepted (Property 24). |

### 2.4 Security

| FF | Invariant | R (review now) | A (automate later) |
|---|---|---|---|
| FF-004 | INV-004 | The pairing and session design requires a Device identity check at the Hub, and per-command actor authorization exists at the Policy stage. | An unpaired Device requesting the manifest, a media object and an ingest is refused each time, and each attempt has an audit entry. |
| FF-005 | INV-005 | Each surface (gallery, search, timeline, map view, AI pipeline, unencrypted backup) is listed with its Privacy_Class filter and the source-of-truth check. | An asset set to Hidden or Vault is absent from gallery, search, timeline and map view, before and after a restore. |
| FF-010 | INV-010 | The revocation list is checked at session establishment at the Hub and at each node. The design says how an offline Device learns of revocation. Revocation is committed through CG-08. | A Device revoked while offline is refused on reconnect, and its earlier sessions are invalid. |
| FF-011 | INV-011 | The ai-scheduler job assignment rule excludes Vault. A class change cancels queued jobs and discards late results. | A job queued before the asset becomes Vault is cancelled, and a late result is discarded. |
| FF-033 | INV-033 | The backup encryption gate allows Vault objects only through an explicitly configured encrypted backup policy. | Backup of a Vault asset without an encrypted path is refused. A scan of a repository finds no Vault object in plaintext (Property 13). |

### 2.5 Storage

| FF | Invariant | R (review now) | A (automate later) |
|---|---|---|---|
| FF-013 | INV-013 | The Replica state machine guards VERIFYING to HEALTHY on a verification result. | A move to HEALTHY without a checksum match is refused. |
| FF-014 | INV-014 | Node-failure handling in the placement policy never deletes a Replica on another node. Orphan reconciliation quarantines and does not delete. | After one node is failed, every Replica on other nodes still exists. Media without a Catalog entry is quarantined and not deleted (Property 20, Property 25). |
| FF-018 | INV-018 | Source selection for repair and restore excludes CORRUPTED and SUSPECT Replicas. | With one Replica marked CORRUPTED, a restore or repair does not read it as a source. |
| FF-023 | INV-023 | The repair precondition requires a current verification result and the same revision for the source. | A repair whose only source has no verification result is refused. |
| FF-026 | INV-026 | The health criteria define when status is unknown or critical. Capability_Descriptor derivation does not report healthy capacity in those states. | A node with unknown or critical storage health advertises no healthy capacity and receives no new placement. |

### 2.6 Backup

| FF | Invariant | R (review now) | A (automate later) |
|---|---|---|---|
| FF-002 | INV-002 | The Recovery_Point state machine allows backed-up status only from VERIFIED and reports it from COMMITTED. | An asset in a TRANSFERRED point is not reported as backed up. |
| FF-007 | INV-007 | The backup and sync boundary (X9) shows that backup retention is a Protection_Tier setting and that sync deletion does not reach Recovery_Points. | After a sync deletion, earlier Recovery_Points still contain the asset and it can be restored. |
| FF-015 | INV-015 | The Tombstone path has no step that applies a Tombstone to a Backup_Repository. | After a Replica is removed following a Tombstone, the Backup_Repository content is unchanged. |
| FF-017 | INV-017 | The cut procedure fixes one catalog revision and requires every referenced object to be present at VERIFIED. | A point whose catalog refers to a missing object fails at VERIFIED. |
| FF-020 | INV-020 | A retention change needs a separate administrative command. Sync credentials have no retention right. | A retention reduction with a sync credential is denied. |
| FF-024 | INV-024 | The COMMITTED to VALIDATED transition requires a restore validation result. | A catalog snapshot with a missing Replica reference fails at VALIDATED. A transition without a result is refused. |
| FF-027 | INV-027 | Credential scopes show that Hub and sync credentials have no delete right on the Backup_Repository. A repository that cannot meet this is labelled not ransomware-resilient. | Deletion of repository content with Hub credentials is refused. |
| FF-028 | INV-028 | The repository write protocol writes new points and never edits an existing one. | A run that fails midway leaves the previous VALIDATED point byte-identical. |
| FF-034 | INV-034 | Status wording and emergency restore labels use "validated" only for state VALIDATED. | A report on a COMMITTED point says backed up and not validated. An emergency restore from it is labelled unvalidated (Property 14, Property 15). |

### 2.7 Governance

| FF | Invariant | R (review now) | A (automate later) |
|---|---|---|---|
| FF-016 | INV-016 | The ingest gate assigns a Protection_Tier in the same transaction as the revision (CG-01 condition 5, CG-02). | An ingest whose tier assignment fails does not commit. A query for committed assets without a tier returns none. |
| FF-019 | INV-019 | The authority model gives write authority only through a promotion record, and the epoch check runs at the command stage. | A write from a node with no promotion record for the Authority_Domain is rejected. |
| FF-021 | INV-021 | The authority model and lease expiry rule exclude two simultaneous leases. A Storage_Node rejects a lower Authority_Epoch. | Promotion while the old authority is reachable and has not confirmed demotion is refused. A write with a lower epoch is rejected by the receiving node. The failover matrix of nine scenarios passes (Property 27, Property 28). |
| FF-022 | INV-022 | The rejoin procedure quarantines writes made after promotion and presents them to the user. | A node rejoining with a lower epoch and divergent writes does not change the promoted node's state, and its writes are quarantined (Property 29). |
| FF-025 | INV-025 | The compliance derivation has three states (meets target, meets minimum, below minimum) and "fully protected" maps only to meets target. | After a tier is raised, the asset is not reported fully protected until verified copies meet the new target (Property 16). |

## 3. Coverage

| Check | Result |
|---|---|
| Active and Adopted Invariants | 32 (INV-001 to INV-030, INV-033, INV-034) |
| Fitness_Functions | 32 (one each) |
| Retired Invariants without a Fitness_Function | 2 (INV-031, INV-032) |
| `fitness_function` field in `invariants.yaml` | Holds the matching `FF-nnn` for each of the 32 |

## 4. Automation path

| Phase of first automation | Fitness_Functions | Condition |
|---|---|---|
| Roadmap_Phase 01 | FF-001, FF-012, FF-016 | Local catalog and ingest exist. |
| Roadmap_Phase 02 | FF-003, FF-004, FF-005, FF-006, FF-008, FF-009, FF-010, FF-011, FF-029, FF-030 | Device sync, session and Policy stage exist. |
| Roadmap_Phase 03 | FF-002, FF-007, FF-015, FF-017, FF-020, FF-024, FF-027, FF-028, FF-033, FF-034 | Backup and Recovery_Point states exist. |
| Roadmap_Phase 04 | FF-013, FF-014, FF-018, FF-019, FF-021, FF-022, FF-023, FF-025, FF-026 | Multi-node replication, repair and failover exist. |

The phase assignment is a plan. The roadmap documents give the final scope of each phase. Until a check is automated, the R criterion is the evidence, and the Reviewer marks an Invariant incomplete if the R criterion fails (Requirement 16.8).

## 5. Traceability

| Requirement | Where addressed |
|---|---|
| 16.6 | Sections 1 and 2 (each Fitness_Function has an R and an A pass criterion) |
| 16.8 | Sections 1.1, 2, 3 and 4 (every Active and Adopted Invariant has a Fitness_Function, and an incomplete Invariant is marked) |

The Traceability_Matrix in `docs/10-validation` links each requirement to these identifiers.

## 6. Open items

- The Phase assignments in section 4 are confirmed when the roadmap documents are written.
- The A criteria become executable scripts in the phase named in section 4.
