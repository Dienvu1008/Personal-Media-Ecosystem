# Invariant Catalog and Candidate Evaluation

| Field | Value |
|---|---|
| Title | Invariant Catalog and Candidate Evaluation |
| Status | Draft |
| Version | 0.1.1 |
| Last updated | 2026-11-30 |
| Linked requirements | [R16](../../.kiro/specs/personal-media-ecosystem/requirements.md) (16.3, 16.4), [R25](../../.kiro/specs/personal-media-ecosystem/requirements.md) (25.2, 25.5, 25.6) |

## 1. Purpose and rules

This catalog defines INV-001 to INV-028 of Appendix C with the fields that Requirement 16.3 requires, and records the evaluation of the proposed candidates INV-029 to INV-034 (Requirement 16.4).

Rules:

1. **Verbatim statements.** The statement of INV-001 to INV-028 is copied from Appendix C and is not changed (25.5). Interpretation notes are in a separate field named "Interpretation note".
2. **No identifier reuse.** An identifier is never reassigned (25.6). A merged or rejected candidate keeps its identifier as retired (section 5).
3. **Changes to Appendix C** are made only through the amendment log, [amendment-log.md](../10-validation/amendment-log.md) (25.2). The entries for this catalog are AM-06 to AM-08.
4. **Enforcement.** Every Invariant is enforced by the Governance_Kernel pipeline or by the named owner module. Commit_Gate conditions that enforce an Invariant are in [governance-kernel.md](./governance-kernel.md). The machine-readable form is `invariants.yaml` (task 6.3). The Fitness_Function and pass criterion for each Invariant are in the Fitness_Function document (task 6.5). Neither is linked here because their paths are not final.
5. **ADR references** use the identifiers ADR-001 to ADR-026 (ADR-001 to ADR-025 are the ADR plan of the design document, ADR-026 was added by Reviewer decision RD-02). The ADR files exist in [docs/11-decisions](../11-decisions/README.md).

### 1.1 Field definitions

| Field | Meaning |
|---|---|
| Identifier | `INV-nnn`, unique, never reused. |
| Name | Short label. |
| Statement | The rule. Verbatim for INV-001 to INV-028. |
| Rationale | The failure the rule prevents. |
| Domain | Media, Sync, Storage, Backup, Security, AI or Governance. |
| Severity | Critical (loss or exposure of user media, or false claim of protection), High (loss of a protection guarantee or integrity of state). |
| Owner module | The module in the design module catalog that is accountable for the rule. |
| Enforcement point | Where the rule is checked at run time (Commit_Gate, state-machine guard or component). |
| Validation method | How conformance is reviewed now and checked later. |
| Negative test | An input or fault that must be refused or must leave state unchanged. |
| Recovery behavior | What the system does after the rule has been (or nearly was) violated. |
| Status | `Active` (baseline), `Adopted` (accepted candidate) or `Retired` (merged, identifier not reused). |
| Related requirements and ADRs | Requirement criteria and ADR identifiers. |

## 2. Summary table

| ID | Name | Domain | Severity | Owner module | Status |
|---|---|---|---|---|---|
| INV-001 | Indexing never modifies originals | Media | Critical | `catalog-core` | Active |
| INV-002 | Backed up only after verification | Backup | Critical | `backup-engine` | Active |
| INV-003 | AI never silently overrides confirmed metadata | AI | High | `governance-kernel` | Active |
| INV-004 | Unauthorized devices have no access | Security | Critical | `security-kernel` | Active |
| INV-005 | Hidden and Vault stay out of ordinary indexes | Security | Critical | `security-kernel` | Active |
| INV-006 | Sync retry creates no duplicates | Sync | High | `sync-engine` | Active |
| INV-007 | Backup versions survive sync deletion | Backup | Critical | `backup-engine` | Active |
| INV-008 | Incomplete transfer is never a valid replica | Sync | Critical | `sync-engine` | Active |
| INV-009 | Stale AI result never overwrites newer revision | AI | High | `governance-kernel` | Active |
| INV-010 | Revoked device gets no new session | Security | Critical | `security-kernel` | Active |
| INV-011 | Vault never enters unprotected AI pipeline | Security | Critical | `security-kernel` | Active |
| INV-012 | Equal hashes alone never merge assets | Media | High | `catalog-core` | Active |
| INV-013 | Replica healthy only after verification | Storage | Critical | `replication-engine` | Active |
| INV-014 | Node failure never deletes verified replicas elsewhere | Storage | Critical | `replication-engine` | Active |
| INV-015 | Replication never propagates deletion into backup | Backup | Critical | `backup-engine` | Active |
| INV-016 | Every committed asset has a protection policy | Governance | High | `governance-kernel` | Active |
| INV-017 | Recovery point is a consistent cut | Backup | Critical | `backup-engine` | Active |
| INV-018 | Corrupted replica is never a recovery source | Storage | Critical | `integrity-repair` | Active |
| INV-019 | Write authority needs explicit transition | Governance | Critical | `governance-kernel` | Active |
| INV-020 | Backup retention independent of sync | Backup | Critical | `backup-engine` | Active |
| INV-021 | No two conflicting write leases | Governance | Critical | `governance-kernel` | Active |
| INV-022 | Stale primary never overwrites promoted node | Governance | Critical | `governance-kernel` | Active |
| INV-023 | Repair uses a verified source | Storage | Critical | `integrity-repair` | Active |
| INV-024 | Recovery point valid only after restore validation | Backup | Critical | `backup-engine` | Active |
| INV-025 | Fully protected only at policy target | Governance | High | `governance-kernel` | Active |
| INV-026 | No healthy capacity claim on unknown or critical health | Storage | High | `health-observability` | Active |
| INV-027 | Backup repository not deletable via sync permissions | Backup | Critical | `backup-engine` | Active |
| INV-028 | Damaged snapshot never replaces verified point | Backup | Critical | `backup-engine` | Active |
| INV-029 | Device deletes local copy only with receipt | Sync | Critical | `sync-engine` | Adopted |
| INV-030 | Long-offline party reconciles before submitting | Sync | High | `sync-engine` | Adopted |
| INV-031 | (merged into INV-021) | Governance | n/a | n/a | Retired |
| INV-032 | (merged into INV-014) | Storage | n/a | n/a | Retired |
| INV-033 | No plaintext Vault in any backup | Security | Critical | `backup-engine` | Adopted |
| INV-034 | Unvalidated point never reported validated | Backup | Critical | `backup-engine` | Adopted |

## 3. INV-001 to INV-028

Each entry lists all fields required by Requirement 16.3. "Fitness_Function" mapping is in the Fitness_Function document.

### Media

#### INV-001 Indexing never modifies originals
- **Statement:** Indexing must never modify original media.
- **Interpretation note:** none.
- **Rationale:** An Original is the only proof of what was captured. Indexing, thumbnail generation and metadata extraction run often and on every platform, so any write path there would silently damage the library.
- **Domain / Severity / Owner:** Media / Critical / `catalog-core`.
- **Enforcement point:** CG-01 condition 3 (Original stored immutable). Indexers, thumbnailers and extractors receive read-only handles. Derived content is written to separate Stored_Objects.
- **Validation method:** Review: no indexing code path holds a write handle on an Original. Later: checksum of each Original before and after an indexing run.
- **Negative test:** Run indexing, thumbnail generation and metadata extraction on an Original. Its bytes must be identical afterwards. An attempt to open an Original for write from an indexer is refused.
- **Recovery behavior:** If an Original's checksum no longer matches, mark the Replica CORRUPTED, quarantine it and repair from a verified source. Raise an alert.
- **Status:** Active.
- **Related:** R9.3, R13.4; ADR-008; ER-09.

#### INV-012 Equal hashes alone never merge assets
- **Statement:** The system must not merge logically distinct assets solely because content hashes match.
- **Interpretation note:** none.
- **Rationale:** Identical bytes can be two logical assets (the same photo ingested from two Devices, or a file reused in two albums). Merging them loses identity, provenance and history.
- **Domain / Severity / Owner:** Media / High / `catalog-core`.
- **Enforcement point:** CG-01 condition 4. A merge needs a recorded deterministic pairing rule or user confirmation.
- **Validation method:** Review of pairing rules (each has a Scenario_Catalog entry). Later: test ingest of two equal-checksum files without a pairing rule.
- **Negative test:** Ingest two files with equal checksums and no pairing rule. Two Media_Assets exist afterwards, possibly with an uncertain-pairing record. No merge occurred.
- **Recovery behavior:** An erroneous merge is reversed from the audit entry and the Recovery_Point catalog snapshot. The pairing rule is corrected.
- **Status:** Active.
- **Related:** R9.6, R9.8, R13.5; ADR-007, ADR-016.

### AI

#### INV-003 AI never silently overrides confirmed metadata
- **Statement:** AI-generated metadata must never silently override user-confirmed metadata.
- **Interpretation note:** none.
- **Rationale:** AI output is probabilistic. A user's confirmation is the authoritative value ("AI proposes; deterministic systems decide").
- **Domain / Severity / Owner:** AI / High / `governance-kernel`.
- **Enforcement point:** Policy stage of the pipeline for `AnnotationProposal` commands (X13). Conflict-class rule in the sync metadata resolution.
- **Validation method:** Review of the conflict classes. Later: automated check that a proposal targeting a user-confirmed field is rejected.
- **Negative test:** Submit an AI proposal for a field with a user-confirmed value. The command is rejected, the confirmed value is unchanged and the proposal is kept as a proposal only.
- **Recovery behavior:** The audit entry shows who wrote the value. A wrongly overwritten value is restored from the previous revision or Recovery_Point.
- **Status:** Active.
- **Related:** R14.4, R14.5, R26.4; ADR-009.

#### INV-009 Stale AI result never overwrites a newer revision
- **Statement:** A stale AI inference result must not overwrite a newer asset revision.
- **Interpretation note:** none.
- **Rationale:** AI jobs run for a long time and on other Devices. The asset may have changed meanwhile, so the result describes content that no longer exists.
- **Domain / Severity / Owner:** AI / High / `governance-kernel`.
- **Enforcement point:** Decision stage: the planned change expects the revision the result refers to. A mismatch rejects the command.
- **Validation method:** Review of the proposal envelope (carries revision identifier). Later: automated check with an older revision.
- **Negative test:** Submit an AI result that references revision N when the asset is at N+1. The result is rejected and the asset is unchanged.
- **Recovery behavior:** Mark the result stale and schedule recomputation for the current revision under Policy.
- **Status:** Active.
- **Related:** R14.6, R14.9; ADR-009, ADR-014.

### Sync

#### INV-006 Sync retry creates no duplicates
- **Statement:** A synchronization retry must not create duplicate replicas.
- **Interpretation note:** none.
- **Rationale:** Mobile networks drop connections, so retries are routine. A retry that creates a second Replica or asset wastes space and falsifies the Replica count.
- **Domain / Severity / Owner:** Sync / High / `sync-engine`.
- **Enforcement point:** Stable operation ID checked at the command stage and in CG-01 condition 2.
- **Validation method:** Review of the operation-ID rule. Later: replay the same operation twice.
- **Negative test:** Send the same ingest operation twice. One revision and one Replica exist, and the second call returns the first outcome.
- **Recovery behavior:** A duplicate found by the integrity scan is reported, one copy is kept by Policy, and the Replica count is recomputed from verified Replicas.
- **Status:** Active.
- **Related:** R26.2; ADR-012.

#### INV-008 Incomplete transfer is never a valid replica
- **Statement:** An incomplete transfer must never be committed as a valid replica.
- **Interpretation note:** none.
- **Rationale:** A truncated file counted as a Replica gives false protection and can later be used as a repair source.
- **Domain / Severity / Owner:** Sync / Critical / `sync-engine`.
- **Enforcement point:** CG-01 condition 1 (complete and checksum match). Per-chunk checksum in the transfer protocol.
- **Validation method:** Review of the resumable-transfer state machine. Later: interrupt a transfer and check state.
- **Negative test:** Cut a transfer before the last chunk, or corrupt one chunk. No Replica or revision is committed, and staged bytes are not counted.
- **Recovery behavior:** The transfer resumes from the last verified chunk, or restarts. The Device keeps its copy.
- **Status:** Active.
- **Related:** R26.3; ADR-012.

### Security

#### INV-004 Unauthorized devices have no access
- **Statement:** An unauthorized device must never access protected Hub resources.
- **Interpretation note:** none.
- **Rationale:** The Hub holds the whole library. Access without authentication exposes private media and allows writes.
- **Domain / Severity / Owner:** Security / Critical / `security-kernel`.
- **Enforcement point:** Session establishment at the Hub (Device identity check) and per-command actor authorization at the Policy stage.
- **Validation method:** Review of the node trust model and pairing. Later: connection attempts from an unpaired Device.
- **Negative test:** An unpaired Device requests the manifest, a media object and an ingest. Each is refused and each attempt is audited.
- **Recovery behavior:** Revoke the Device, rotate affected session keys and review the audit log for the attempt.
- **Status:** Active.
- **Related:** R15.2, R15.3; ADR-013.

#### INV-005 Hidden and Vault stay out of ordinary indexes
- **Statement:** Hidden and Vault media must not leak into ordinary gallery indexes.
- **Interpretation note:** Hidden and Vault are Privacy_Classes.
- **Rationale:** Privacy_Class is the user's promise that private media does not show on shared or casual surfaces.
- **Domain / Severity / Owner:** Security / Critical / `security-kernel`.
- **Enforcement point:** CG-07 condition 3 and restore CG-05 condition 7. Read_Models filter by Privacy_Class and consult the source of truth.
- **Validation method:** Review of each surface (gallery, search, timeline, map view, AI pipeline, unencrypted backup). Later: one negative test per surface.
- **Negative test:** Set an asset to Hidden or Vault. It does not appear in gallery, search, timeline or map view, including after a restore.
- **Recovery behavior:** The stricter class stays in effect for any consumer that has not applied the change. Leaked index entries are purged and rebuilt from the source of truth.
- **Status:** Active.
- **Related:** R15.4, R15.5; ADR-010.

#### INV-010 Revoked device gets no new session
- **Statement:** A revoked device must not establish new authorized sessions.
- **Interpretation note:** none.
- **Rationale:** A lost or stolen Device must stop having access at once, including a Device that was offline when revoked.
- **Domain / Severity / Owner:** Security / Critical / `security-kernel`.
- **Enforcement point:** Session establishment checks the revocation list at the Hub and at each node (X12).
- **Validation method:** Review of revocation propagation. Later: revoke an offline Device and reconnect it.
- **Negative test:** Revoke a Device while it is offline, then connect it. The session is refused and its earlier sessions are invalid.
- **Recovery behavior:** Re-enroll as a new Device identity after user confirmation. Data written by the Device before revocation is reviewed.
- **Status:** Active.
- **Related:** R15.11, R29.1; ADR-013.

#### INV-011 Vault never enters an unprotected AI pipeline
- **Statement:** Vault media must never enter an unprotected normal AI pipeline.
- **Interpretation note:** none.
- **Rationale:** AI components may cache, log or transmit content. Vault content must not pass through them without protection.
- **Domain / Severity / Owner:** Security / Critical / `security-kernel`.
- **Enforcement point:** CG-07 conditions 3 and 4. The `ai-scheduler` receives no Vault job and drops results that arrive after a class change.
- **Validation method:** Review of job assignment rules. Later: change class with jobs queued.
- **Negative test:** Queue an AI job for an asset, then set it to Vault. The job is cancelled and a late result is discarded.
- **Recovery behavior:** Delete AI-derived data created for the asset since the change. Record the event in the audit log.
- **Status:** Active.
- **Related:** R15.5, R15.6, R14.7; ADR-010, ADR-014.

### Storage

#### INV-013 Replica healthy only after verification
- **Statement:** A replica cannot be marked healthy before integrity verification.
- **Interpretation note:** none.
- **Rationale:** An unverified copy may be partial or damaged. Counting it as healthy overstates protection.
- **Domain / Severity / Owner:** Storage / Critical / `replication-engine`.
- **Enforcement point:** Replica state-machine guard on the VERIFYING to HEALTHY transition. CG-01 condition 7.
- **Validation method:** Review of the guard. Later: attempt the transition without a verification result.
- **Negative test:** Move a Replica to HEALTHY without a checksum match. The transition is refused.
- **Recovery behavior:** The Replica returns to VERIFYING, or to SUSPECT or CORRUPTED if verification fails.
- **Status:** Active.
- **Related:** R10.6; ADR-020.

#### INV-014 Node failure never deletes verified replicas elsewhere
- **Statement:** Failure of one storage node must not cause deletion of verified replicas on other nodes.
- **Interpretation note:** From the merged candidate INV-032. The system does not delete data that it cannot currently explain. Besides the node-failure case, media without a Catalog entry is quarantined and is never deleted automatically (R28.4, Property 20). See AM-07.
- **Rationale:** A failing node can report wrong state. Automatic cleanup based on that state can destroy the remaining good copies.
- **Domain / Severity / Owner:** Storage / Critical / `replication-engine`.
- **Enforcement point:** CG-03 deletion condition 4 and the verified-Replica floor. Orphan reconciliation in `integrity-repair` quarantines instead of deleting.
- **Validation method:** Review of failure handling in the replica placement policy. Later: fail a node and check surviving Replicas. Orphan media case: restore a Catalog without a media entry and check quarantine.
- **Negative test:** Take one node offline or report it failed. No Replica on another node is removed. Separately, leave media without a Catalog entry. The media is quarantined and not deleted.
- **Recovery behavior:** Start repair from a verified source to restore the Replica count. Quarantined media is reviewed by the user.
- **Status:** Active.
- **Related:** R10.9, R12.6, R27.6, R28.4; ADR-017, ADR-018; Property 20, Property 25.

#### INV-018 Corrupted replica is never a recovery source
- **Statement:** A corrupted replica must not be used as a trusted recovery source.
- **Interpretation note:** none.
- **Rationale:** Restoring from a corrupted copy spreads the damage.
- **Domain / Severity / Owner:** Storage / Critical / `integrity-repair`.
- **Enforcement point:** Source selection for repair and CG-05 condition 2. A CORRUPTED or SUSPECT Replica is excluded.
- **Validation method:** Review of source selection. Later: restore with one corrupted copy present.
- **Negative test:** Mark one Replica CORRUPTED and request a restore or repair. The corrupted Replica is not read as a source.
- **Recovery behavior:** Use another verified Replica or Recovery_Point. If none exists, report the asset as below minimum and keep the corrupt copy for diagnosis.
- **Status:** Active.
- **Related:** R10.8; ADR-020.

#### INV-023 Repair uses a verified source
- **Statement:** Replica repair must use a verified source.
- **Interpretation note:** none.
- **Rationale:** Repair from an unverified source can replace a good copy with a bad one.
- **Domain / Severity / Owner:** Storage / Critical / `integrity-repair`.
- **Enforcement point:** Repair job precondition: source Replica has a current verification result and the same revision. CG-05 condition 2.
- **Validation method:** Review of the repair procedure. Later: repair attempt with an unverified source.
- **Negative test:** Start a repair whose only source has no verification result. The repair is refused.
- **Recovery behavior:** Verify the candidate source first. If it fails, keep the target as is and raise an alert.
- **Status:** Active.
- **Related:** R10.8; ADR-020.

#### INV-026 No healthy capacity claim on unknown or critical health
- **Statement:** A node must not advertise healthy storage capacity when its underlying storage health is unknown or critical.
- **Interpretation note:** none.
- **Rationale:** Placement uses advertised capacity. Advertising a failing disk as healthy sends new data to it.
- **Domain / Severity / Owner:** Storage / High / `health-observability`.
- **Enforcement point:** Capability_Descriptor and health status derivation (status needs criteria). CG-04 condition 4.
- **Validation method:** Review of health criteria. Later: simulate unknown SMART data.
- **Negative test:** Make a node's storage health unknown or critical. Its capacity is not advertised as healthy and it receives no new placement.
- **Recovery behavior:** Drain or repair under the node lifecycle rules. Capacity returns to healthy only after the health criteria pass.
- **Status:** Active.
- **Related:** R10.13, R11.9; ADR-025.

### Backup

#### INV-002 Backed up only after verification
- **Statement:** An asset cannot be marked backed up before integrity verification succeeds.
- **Interpretation note:** An asset counts as backed up only from Recovery_Point state VERIFIED and reported as backed up from state COMMITTED.
- **Rationale:** A transferred but unverified copy may be incomplete. Reporting it as a backup gives false assurance.
- **Domain / Severity / Owner:** Backup / Critical / `backup-engine`.
- **Enforcement point:** CG-06, TRANSFERRED to VERIFIED and condition 3.
- **Validation method:** Review of the Recovery_Point state machine. Later: query backup status of an asset in a TRANSFERRED point.
- **Negative test:** Back up an asset and stop at TRANSFERRED. The asset is not reported as backed up.
- **Recovery behavior:** The run continues to verification or moves to INVALID. The asset stays at its previous backup status.
- **Status:** Active.
- **Related:** R12.8, R12.9, R12.10, R12.11; ADR-011, ADR-021.

#### INV-007 Backup versions survive sync deletion
- **Statement:** Backup must preserve recoverable versions independently from sync deletion.
- **Interpretation note:** none.
- **Rationale:** Sync copies deletions by design. If backup followed it, one wrong delete would remove every copy.
- **Domain / Severity / Owner:** Backup / Critical / `backup-engine`.
- **Enforcement point:** CG-03 deletion condition 3. Backup retention is a Protection_Tier setting, not a sync setting.
- **Validation method:** Review of the backup and sync boundary (X9). Later: delete an asset and restore it from backup.
- **Negative test:** Delete an asset through sync. Earlier Recovery_Points still contain it and it is restorable until retention ends.
- **Recovery behavior:** Restore from the Recovery_Point through CG-05.
- **Status:** Active.
- **Related:** R12.2, R3; ADR-011, ADR-021.

#### INV-015 Replication never propagates deletion into backup
- **Statement:** Replication must not silently propagate deletion into independent backup repositories.
- **Interpretation note:** none.
- **Rationale:** An independent repository protects against replicated mistakes only if deletions do not reach it.
- **Domain / Severity / Owner:** Backup / Critical / `backup-engine`.
- **Enforcement point:** CG-03 deletion condition 3. Tombstones are not applied to a Backup_Repository.
- **Validation method:** Review of the Tombstone path. Later: delete on a replica and inspect the repository.
- **Negative test:** Remove a Replica after a Tombstone. The Backup_Repository content is unchanged.
- **Recovery behavior:** If content was removed, restore it from an earlier Recovery_Point and raise a high-severity alert.
- **Status:** Active.
- **Related:** R12.2, R12.3, R27.6; ADR-011, ADR-018.

#### INV-017 Recovery point is a consistent cut
- **Statement:** A backup recovery point must preserve consistent relationships between media objects and catalog metadata.
- **Interpretation note:** Satisfied by the Consistent_Cut.
- **Rationale:** A catalog that refers to missing objects, or objects without catalog records, cannot be restored correctly.
- **Domain / Severity / Owner:** Backup / Critical / `backup-engine`.
- **Enforcement point:** CG-06 TRANSFERRED to VERIFIED (same catalog revision, every referenced object present). CG-05 condition 4.
- **Validation method:** Review of the cut procedure. Later: catalog snapshot with a missing object reference.
- **Negative test:** Build a point whose catalog refers to an object missing from the repository. It fails at VERIFIED.
- **Recovery behavior:** The point becomes INVALID. The previous VALIDATED point is untouched.
- **Status:** Active.
- **Related:** R12.5, R12.10, R12.27; ADR-021, ADR-023.

#### INV-020 Backup retention independent of sync
- **Statement:** Backup retention must be independent from ordinary synchronization operations.
- **Interpretation note:** none.
- **Rationale:** Retention that changes with sync activity lets a sync fault shorten the recovery window.
- **Domain / Severity / Owner:** Backup / Critical / `backup-engine`.
- **Enforcement point:** Retention change needs a separate administrative command (CG-03 condition 3). Sync credentials have no retention rights.
- **Validation method:** Review of credential scopes. Later: attempt retention change with a sync credential.
- **Negative test:** Use a sync credential to shorten retention. The command is denied.
- **Recovery behavior:** Restore the retention value from the audit log. Re-evaluate Recovery_Point pruning.
- **Status:** Active.
- **Related:** R12.2, R12.3; ADR-011, ADR-021.

#### INV-024 Recovery point valid only after restore validation
- **Statement:** A recovery point cannot be marked valid until restore validation succeeds.
- **Interpretation note:** "Valid" means state VALIDATED.
- **Rationale:** Only a restore test shows that data is recoverable. Checksums alone do not.
- **Domain / Severity / Owner:** Backup / Critical / `backup-engine`.
- **Enforcement point:** CG-06 COMMITTED to VALIDATED.
- **Validation method:** Review of the validation procedure per tier. Later: attempt the transition without a validation result.
- **Negative test:** A catalog snapshot with a missing Replica reference must fail at VALIDATED.
- **Recovery behavior:** The point stays COMMITTED or becomes INVALID. An alert is raised and the latest VALIDATED point is kept.
- **Status:** Active.
- **Related:** R12.12, R12.14, R12.17, R12.27; ADR-021.

#### INV-027 Backup repository not deletable through sync permissions
- **Statement:** A backup repository must not be deletable through ordinary synchronization permissions.
- **Interpretation note:** none.
- **Rationale:** Ransomware or stolen sync credentials must not be able to remove the last good copy.
- **Domain / Severity / Owner:** Backup / Critical / `backup-engine`.
- **Enforcement point:** Credential isolation of the Backup_Repository. A repository that cannot meet it is labelled not ransomware-resilient.
- **Validation method:** Review of credential scopes. Later: attempt deletion with Hub and sync credentials.
- **Negative test:** Attempt to delete repository content with Hub credentials. The attempt is refused.
- **Recovery behavior:** Restore from an immutable or offline copy. Rotate credentials.
- **Status:** Active.
- **Related:** R12.3, R12.4; ADR-011, ADR-021.

#### INV-028 Damaged snapshot never replaces verified point
- **Statement:** A damaged or incomplete backup snapshot must not replace a previously verified recovery point.
- **Interpretation note:** none.
- **Rationale:** A failed run that overwrote the previous point would leave nothing recoverable.
- **Domain / Severity / Owner:** Backup / Critical / `backup-engine`.
- **Enforcement point:** CG-06 additional condition 2. Runs write new points and never edit an existing one.
- **Validation method:** Review of repository write protocol. Later: fail a run midway.
- **Negative test:** A failed run leaves the previous VALIDATED point untouched.
- **Recovery behavior:** Mark the new point INVALID, alert, retry the run. Keep the latest VALIDATED point.
- **Status:** Active.
- **Related:** R12.14, R12.15, R12.27; ADR-021.

### Governance

#### INV-016 Every committed asset has a protection policy
- **Statement:** Every committed asset must have a defined protection policy.
- **Interpretation note:** The policy is the Protection_Tier assigned at the ingest Commit_Gate.
- **Rationale:** An asset with no tier has no target, so nobody notices when it is under-protected.
- **Domain / Severity / Owner:** Governance / High / `governance-kernel`.
- **Enforcement point:** CG-01 condition 5 and CG-02. Tier assignment commits in the same transaction as the revision.
- **Validation method:** Review of the ingest gate. Later: query for assets without a tier assignment.
- **Negative test:** Ingest an asset where tier assignment fails. The ingest does not commit.
- **Recovery behavior:** Assign the default tier from Policy to any asset found without one and audit the assignment.
- **Status:** Active.
- **Related:** R10.3, R10.4; ADR-019, ADR-021.

#### INV-019 Write authority needs explicit transition
- **Statement:** A storage node must not gain write authority without an explicit authority transition.
- **Interpretation note:** none.
- **Rationale:** Implicit authority (for example a NAS that starts writing because it is reachable) leads to two writers.
- **Domain / Severity / Owner:** Governance / Critical / `governance-kernel`.
- **Enforcement point:** CG-04 (promotion) and the epoch check at the command stage.
- **Validation method:** Review of the authority model. Later: write from a node with no promotion record.
- **Negative test:** A node with no promotion record submits a write for an Authority_Domain. The write is rejected.
- **Recovery behavior:** Quarantine the writes and reconcile under the rejoin procedure.
- **Status:** Active.
- **Related:** R2.5, R11.1, R11.9; ADR-022.

#### INV-021 No two conflicting write leases
- **Statement:** Two nodes must not simultaneously hold conflicting authoritative write leases.
- **Interpretation note:** Interpretation note from the merged candidate INV-031. The write receiver enforces this Invariant mechanically: a Storage_Node rejects a write whose Authority_Epoch is lower than the highest it has seen for the Authority_Domain (R11.4, Property 28). See AM-06.
- **Rationale:** Two writers diverge. Merging their changes can lose data.
- **Domain / Severity / Owner:** Governance / Critical / `governance-kernel`.
- **Enforcement point:** CG-04 conditions 1 and 2. Epoch check at the command stage and at each Storage_Node.
- **Validation method:** Review of the authority model and lease expiry rule. Later: failover test matrix (nine scenarios).
- **Negative test:** Promote a node while the old authority is reachable and has not confirmed demotion. The promotion is refused. A write with a lower epoch is rejected by the receiving node.
- **Recovery behavior:** Keep the highest epoch as authority. Quarantine writes from the lower epoch for review.
- **Status:** Active.
- **Related:** R11.3, R11.4, R11.9, R11.10, R11.12; ADR-022, ADR-023; Property 27, Property 28.

#### INV-022 Stale primary never overwrites promoted node
- **Statement:** A stale primary node must not overwrite a newer promoted node during rejoin.
- **Interpretation note:** none.
- **Rationale:** An old primary returning from a partition holds writes the new authority has not seen. Applying them blindly overwrites newer data.
- **Domain / Severity / Owner:** Governance / Critical / `governance-kernel`.
- **Enforcement point:** Rejoin procedure and epoch check. Writes made after the promotion are quarantined (R11.13). CG-04 failure behavior.
- **Validation method:** Review of rejoin steps. Later: rejoin with divergent writes test.
- **Negative test:** Rejoin a node with a lower epoch and divergent writes. Its writes do not overwrite the promoted node's state and are quarantined.
- **Recovery behavior:** Present quarantined writes to the user. Reconcile before the node accepts writes.
- **Status:** Active.
- **Related:** R11.13; ADR-022; Property 29.

#### INV-025 Fully protected only at policy target
- **Statement:** A protected asset must meet the configured protection policy before the system reports it as fully protected.
- **Interpretation note:** Meeting the Protection_Tier target, per Requirement 12.
- **Rationale:** "Protected" is a promise to the user. Reporting it early hides risk.
- **Domain / Severity / Owner:** Governance / High / `governance-kernel`.
- **Enforcement point:** Compliance state derivation (`meets target`, `meets minimum`, `below minimum`). CG-02 condition 4.
- **Validation method:** Review of the derivation rules. Later: raise a tier and check status until copies exist.
- **Negative test:** Raise an asset's tier. It is not reported fully protected until verified copies meet the new target.
- **Recovery behavior:** Show the shortfall and queue replication or backup to reach the target.
- **Status:** Active.
- **Related:** R12.23, R10.10; ADR-021; Property 16.

## 4. Adopted candidates INV-029, INV-030, INV-033, INV-034

These statements come from the proposed candidates of Appendix C. They are not part of the verbatim baseline. All four are adopted (R16.4).

#### INV-029 Device deletes local copy only with receipt
- **Statement:** A Device must not delete its local copy of an asset before it holds a valid Protection_Receipt for that revision.
- **Rationale:** An Ingest_Receipt is only transport acknowledgement. Deleting before protection is verified can leave the only copy on the Hub staging area.
- **Domain / Severity / Owner:** Sync / Critical / `sync-engine`.
- **Enforcement point:** Device sync client cleanup guard. The Hub issues the Protection_Receipt only when the tier minimum is met by independent copies.
- **Validation method:** Review of the cleanup guard and receipt content. Later: automated test of cleanup with and without receipt.
- **Negative test:** Request local cleanup with only an Ingest_Receipt. Cleanup is refused. A Hub storage failure between the two receipts leaves the Device copy intact.
- **Recovery behavior:** Keep the Device copy and re-run protection. If a copy was deleted wrongly, repair from the Hub or a Recovery_Point and raise an alert.
- **Status:** Adopted. Distinct from INV-030 (different trigger and obligation).
- **Related:** R26.7, R26.10 to R26.13; ADR-012; Property 23.

#### INV-030 Long-offline party reconciles before submitting
- **Statement:** A Device or Storage_Node beyond its Maximum_Offline_Period must reconcile against current Tombstones before submitting changes.
- **Rationale:** An offline Device that re-uploads a deleted asset would resurrect it, because the Tombstone may have expired locally.
- **Domain / Severity / Owner:** Sync / High / `sync-engine`.
- **Enforcement point:** Sync session start: the offline duration is checked and reconciliation is a precondition for change submission. Tombstone retention exceeds the maximum offline period plus margin.
- **Validation method:** Review of the session state machine. Later: offline Device scenario in the Scenario_Catalog.
- **Negative test:** An offline Device beyond the period re-uploads a deleted asset without reconciling. The upload is not accepted.
- **Recovery behavior:** Run reconciliation against Tombstones and authority state, then submit the allowed changes. Resurrected content is quarantined for review.
- **Status:** Adopted.
- **Related:** R27.3, R27.4, R27.5, R26.14; ADR-012, ADR-022; Property 24.

#### INV-033 No plaintext Vault in any backup
- **Statement:** Vault media must never appear in plaintext in any backup.
- **Rationale:** INV-011 covers the AI pipeline only. A plaintext Vault object in a backup exposes it to anyone with repository access.
- **Domain / Severity / Owner:** Security / Critical / `backup-engine`.
- **Enforcement point:** CG-07 condition 5 and the backup encryption gate. Vault objects are written only through an explicitly configured encrypted backup policy.
- **Validation method:** Review of backup policy and key handling. Later: scan a repository for Vault object plaintext.
- **Negative test:** Back up a Vault asset without an encrypted path. The backup of that asset is refused and the state is reported.
- **Recovery behavior:** Remove the plaintext object where deletion is permitted for security remediation, rotate keys and report the exposure.
- **Status:** Adopted. Distinct from INV-011 (different surface).
- **Related:** R15.5, R15.6, R15.7, R15.8; ADR-010, ADR-021; Property 13.

#### INV-034 Unvalidated point never reported validated
- **Statement:** A Recovery_Point that is not VALIDATED must never be reported as validated or proven recoverable.
- **Rationale:** INV-024 governs the state transition. INV-034 governs the external claim. A correct internal state can still be reported wrongly.
- **Domain / Severity / Owner:** Backup / Critical / `backup-engine`.
- **Enforcement point:** CG-06 additional condition 4 and every status report and emergency restore label.
- **Validation method:** Review of status wording. Later: query the report for a COMMITTED point.
- **Negative test:** Report on a COMMITTED point. It is labelled backed up and not validated. An emergency restore from it is labelled unvalidated.
- **Recovery behavior:** Correct the report and audit the incorrect claim.
- **Status:** Adopted. Distinct from INV-024.
- **Related:** R12.11, R12.16, R12.17; ADR-021; Property 14, Property 15.

## 5. Candidate evaluation INV-029 to INV-034

Each candidate was checked for uniqueness, owner, enforcement point and negative test (R16.4). The result is recorded as adopted or rejected with a reason. A merge is recorded as adopted as an interpretation note on an existing Invariant. The outcome follows design item DD-03.

| Candidate | Statement (Appendix C) | Disposition | Reason | Amendment |
|---|---|---|---|---|
| INV-029 | A Device must not delete its local copy of an asset before it holds a valid Protection_Receipt for that revision. | Adopted as INV-029 | No baseline Invariant gates Device-side deletion. | AM-08 |
| INV-030 | A Device or Storage_Node beyond its Maximum_Offline_Period must reconcile against current Tombstones before submitting changes. | Adopted as INV-030 | Different trigger (offline duration) and obligation (reconciliation) from INV-029. | AM-08 |
| INV-031 | A Storage_Node must reject a write whose Authority_Epoch is lower than the highest it has seen for the Authority_Domain. | Merged into INV-021 as an interpretation note. Identifier retired. | It is the write-receiver enforcement of INV-021. Two IDs would test the same property (Property 28). | AM-06 |
| INV-032 | Media without a Catalog entry must be quarantined and never deleted automatically. | Merged into INV-014 as an interpretation note. Identifier retired. | Both rules say that the system does not delete data it cannot explain. Test is Property 20. | AM-07 |
| INV-033 | Vault media must never appear in plaintext in any backup. | Adopted as INV-033 | INV-011 covers the AI pipeline only. Backup is a separate surface with its own enforcement point. | AM-08 |
| INV-034 | A Recovery_Point that is not VALIDATED must never be reported as validated or proven recoverable. | Adopted as INV-034 | INV-024 covers the state transition. INV-034 covers the external claim. | AM-08 |

Retired identifiers:

| Identifier | Status | Merged into | Interpretation note location |
|---|---|---|---|
| INV-031 | Retired, never reused | INV-021 | INV-021 interpretation note (section 3) |
| INV-032 | Retired, never reused | INV-014 | INV-014 interpretation note (section 3) |

Result: six candidates evaluated, four adopted as distinct Invariants and two merged. The statements of INV-001 to INV-028 are unchanged by this evaluation.

## 6. Traceability

| Requirement | Where addressed |
|---|---|
| 16.3 | Sections 2 to 4 (fields for INV-001 to INV-028 and adopted candidates) |
| 16.4 | Section 5 (disposition of INV-029 to INV-034 with reasons) |
| 25.2 | Section 5 and amendment log entries AM-06 to AM-08 |
| 25.5 | Section 1 rule 1 and the separate "Interpretation note" field |
| 25.6 | Section 1 rule 2 and the retired identifiers table |

## 7. Open items

- The Fitness_Function and pass criterion for each Invariant are defined in task 6.5 and linked here when that document exists.
- `invariants.yaml` (task 6.3) will carry these fields in machine-readable form. ADR identifiers become links when the ADR files exist.
- Severity ratings and the module owner assignments are design decisions for Reviewer confirmation.
