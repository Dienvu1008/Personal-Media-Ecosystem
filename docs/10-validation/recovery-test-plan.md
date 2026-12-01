# Recovery Test Plan

| Field | Value |
|---|---|
| Title | Recovery Test Plan |
| Status | Draft |
| Version | 0.1.1 |
| Last updated | 2026-11-30 |
| Linked requirements | [R17](../../.kiro/specs/personal-media-ecosystem/requirements.md) (17.11), [R12](../../.kiro/specs/personal-media-ecosystem/requirements.md) (12.18; applies 12.12, 12.13, 12.19, 12.20, 12.25, 12.27), [R15](../../.kiro/specs/personal-media-ecosystem/requirements.md) (15.7) |

This plan says how the validation policies and restore drills of Requirement 12 are tested: what is in scope, how often each test runs, in which environment, and what counts as a pass. It applies the policies of the [validation policy](../07-backup-recovery/validation-policy.md) and the [restore architecture](../07-backup-recovery/restore-and-protection-policy.md). It does not define a second set of policy values.

## 1. Scope and reading rules

- **Documentation only. Nothing in this plan has been executed.** No test has run on real hardware, and the design has no implementation. Every result column starts as "not run". This is the Unverified claim UC-D02 of the [runbook overview](../07-backup-recovery/runbooks/00-overview.md#62-unverified-claims-to-register). No document may cite this plan as evidence of recoverability until a run record of section 9 exists.
- **Source of values.** Validation levels, c, p, n, deadlines and maximum verification age are rows 11 of the [tier table](../06-storage/storage-architecture.md#62-the-tier-table). Drill cadence, scope, environment and pass criteria are row 13. RPO and RTO are rows 15 and 16. If a value here differs, the tier table governs and this plan is corrected. RPO and RTO are defined once for each copy class in [section 3.1 of the deployment topologies](../02-architecture/deployment-topologies.md#31-terms-used-in-the-topology-tables), and this plan uses those definitions. The expected values per scenario and topology are in the [RPO and RTO matrix](./rpo-rto-matrix.md). The Backup RPO is measured on COMMITTED evidence, and the age of the newest VALIDATED point is the separate validated-source age. That basis is Proposed, pending Reviewer decision.
- **Every number is an Assumption** with a confidence level (Requirement 12.18). Cadences come from A-113 and A-VP07 to A-VP09. Values introduced by this plan use the prefix `A-RT` (section 12). They are proposals for the [assumptions log](./assumptions-log.md).
- **Test identifiers.** This plan uses `RT-` identifiers. The identifiers NV-1 to NV-7, NT-1 to NT-3, RN-1 to RN-5 and VKV-1 to VKV-8 belong to the documents that define them and are referenced, not renamed. The Scenario_Catalog (`docs/10-validation/scenario-catalog.md`, planned) assigns scenario identifiers. This plan does not.
- **Test and policy are separate.** A test shows that a policy works. Passing a drill never changes the state of a Recovery_Point (INV-034). Passing validation never counts as a drill.
- Invariants relied on: INV-002, INV-017, INV-024, INV-025, INV-028, INV-033, INV-034. They are defined in `docs/03-governance/invariants.yaml`.

## 2. What is tested

| Area | Policy under test | Defined in | Test groups |
|---|---|---|---|
| Recovery_Point lifecycle negative tests | VERIFIED, VALIDATED and failed-run behavior | [backup architecture, section 10](../07-backup-recovery/backup-architecture.md#10-negative-tests-for-the-recovery_point-lifecycle-requirement-1227) | Group A (NT-1 to NT-3) |
| Validation procedure and sampling plan | Three checks, strata, deadline, reuse of verify-read results | [validation policy, sections 3 to 5](../07-backup-recovery/validation-policy.md#3-the-three-part-validation-procedure-requirement-1212) | Group B (NV-1 to NV-7, RT-V1 to RT-V4) |
| Restore architecture | Seven steps and the no-overwrite rule | [restore policy, section 3](../07-backup-recovery/restore-and-protection-policy.md#3-the-seven-steps-and-the-no-overwrite-rule-requirements-1219-1220) | Group C (RN-1 to RN-5, RT-R1, RT-R2) |
| Vault key-recovery validation | VKV procedure and claim rules | [Vault document, section 7](../08-security/privacy-class-and-vault.md#7-key-recovery-validation-requirement-157) | Group D (VKV-1 to VKV-8, RT-K1 to RT-K4) |
| Restore drills per Protection_Tier | Cadence, scope, environment, pass criteria | [validation policy, section 6](../07-backup-recovery/validation-policy.md#6-per-tier-restore-drill-policy-requirement-1218) | Group E (RT-D1 to RT-D3) |
| Disaster recovery runbooks | The 13 runbooks of Appendix E | [runbook overview](../07-backup-recovery/runbooks/00-overview.md) | Group F (RT-DR01 to RT-DR13) |

Out of scope: performance benchmarks B-01 to B-11 of the [benchmark plan](./sensitivity-benchmark-slo.md#6-benchmark-plan), except B-06 (restore throughput), whose results feed drill timing. Fitness_Function evaluation and scrub scheduling are tested elsewhere.

## 3. Test environments

| Id | Environment | Description | Used by |
|---|---|---|---|
| E-ISO | Isolated location | A host and volume with no write path to the live Catalog, any live Replica or any Backup_Repository. It uses only the read-only backup reader credential. It starts empty, and the run record states what it started with. | Groups A to C, E (Standard, Important, Critical), F where the runbook allows |
| E-SPARE | Spare hardware | Hardware not used by the live system, of the hardware class of the node role being rebuilt. It has no live data or live credentials. | Critical node rebuild (RT-D3), runbooks 1 to 3, 8, 13 |
| E-CLEAN | Clean machine | A machine with no key of the live system. It holds only what a user would have after a total loss: the Recovery_Code, a repository copy and a new install. | Group D, runbook 9 |
| E-REPO | Test repository | A Backup_Repository created for the test, with the three credential classes of [backup architecture, section 4.1](../07-backup-recovery/backup-architecture.md#41-three-credential-classes). It holds a known set of Recovery_Points. It is never the production repository. | Groups A, B, C |
| E-DATA | Reference dataset | The datasets RD-S, RD-M and RD-L of the [benchmark plan](./sensitivity-benchmark-slo.md#51-reference-profiles-and-datasets), plus a **fault set** (section 4) with known corrupted, missing and orphaned objects. | All groups |

Environment rules:

1. **Fresh environment.** A test whose environment already holds the data under test is invalid and does not count (NV-6).
2. **No live data.** A test never targets production Replicas, the production Catalog or the production repository. Tests run against E-REPO and E-DATA. The recurring drills of Group E and F also use a restore from a real VALIDATED point, but only into E-ISO or E-SPARE (validation policy, section 6.2, rule 1).
3. **Production code path.** Check 2 and every drill use the production restore path. A purpose-built test reader does not count (validation policy, section 3.2).
4. **Recorded seed.** Each sample selection records its seed (S2 of the validation policy).
5. **Cloud copies.** Where a test needs a cloud Backup_Repository, any provider behavior it relies on is an Unverified claim. A test that cannot run for that reason is recorded as "not run, capability unverified" and never as passed ([failover document, section 13](../06-storage/failover.md)).

## 4. The fault set

A fault set is a recorded list of deliberate faults applied to a copy of E-DATA in E-REPO. It makes the negative tests reproducible.

| Fault | Description | Used by |
|---|---|---|
| FS-1 | One manifest object deleted from the repository after TRANSFERRED. | NT-1 |
| FS-2 | One manifest object with one flipped byte. | NV-1, NV-4, NV-7 |
| FS-3 | A Replica reference in the catalog snapshot to an object absent from the manifest and not on the exclusion list. | NT-2, NV-2 |
| FS-4 | A run interrupted at each of its steps (transfer, re-read, manifest write). | NT-3 |
| FS-5 | A verify-read result copied from an INVALID Recovery_Point. | NV-5 |
| FS-6 | A Vault object written under a key version for which the envelope is missing. | VKV-5 |
| FS-7 | A Recovery_Point whose catalog snapshot does not match the manifest revision. | RT-V2 |

The fault set records the object identities and the checksum of every unchanged object so that a test can tell the fault from noise.

## 5. Group A: Recovery_Point lifecycle negative tests (Requirement 12.27)

Each test runs in E-REPO with E-DATA. The common checks of [backup architecture, section 10](../07-backup-recovery/backup-architecture.md#10-negative-tests-for-the-recovery_point-lifecycle-requirement-1227) apply to all three: the repository contents of the previous VALIDATED point V are byte-identical before and after, the audit log shows the failure and the alert and no state change on V, and no asset is reported backed up from the failed point.

| Id | Test | Fault | Scope and cadence | Pass criteria |
|---|---|---|---|---|
| NT-1 | Deleted object listed in the manifest fails at VERIFIED. | FS-1 | One run on each of E-DATA RD-S and RD-M. Repeated on every change to the VERIFIED guard, and before each phase exit that includes the Backup_Subsystem. | The point stays TRANSFERRED and never reaches COMMITTED. An alert is raised. V is untouched. |
| NT-2 | Catalog snapshot with a missing Replica reference fails at VALIDATED. | FS-3 | One run per Protection_Tier policy (three runs). Same repeat rule as NT-1. | Check 1 fails. The point does not enter VALIDATED. An alert is raised. The latest earlier VALIDATED point is unreplaced and unpruned. |
| NT-3 | A failed run leaves the previous VALIDATED point untouched. | FS-4, one run per interrupted step | At least four runs (repository full, process end, write failure, manifest write failure). Retention and pruning jobs run afterwards in each. | V keeps its state, is readable and is not pruned, thinned, relabelled or replaced. No pin on V is released. The protection view names V as the validated source. |

A test passes only if its expected result holds. A run that fails for another reason does not satisfy the test.

## 6. Group B: validation procedure and sampling plan

### 6.1 Negative tests of the validation policy

| Id | Defined in | Fault | Pass criteria (summary) |
|---|---|---|---|
| NV-1 | [validation policy, section 8](../07-backup-recovery/validation-policy.md#8-negative-tests) | FS-2 with a verify-read result older than the maximum age | Check 3 fails. The point is not VALIDATED. An alert is raised. The previous VALIDATED point is preserved. |
| NV-2 | same | FS-3 | Check 1 fails (referential). |
| NV-3 | same | Check 2 passes, check 3 has an unfinished object at the deadline. Reproduced with a throttled repository reader. | The point is not VALIDATED. The report names the unfinished check. |
| NV-4 | same | FS-2 in a stratum that the sample does not select, with a fresh mismatching verify-read result | Check 3 fails although check 2 passes. |
| NV-5 | same | FS-5 | The reused result is rejected and the object is re-read. |
| NV-6 | same | A drill target that already holds the data of the scope | The drill is recorded invalid and does not count toward the cadence. Run in Group E. |
| NV-7 | same | FS-2 in the sample | Check 2 fails with the stratum in the report. A rerun on a new sample does not erase the failing sample. |

Scope and cadence of NV-1 to NV-7: each runs once per Protection_Tier policy parameter set (Standard, Important, Critical), then again on every change to the validation procedure, the sampling plan or the verify-read reuse rule. NV-6 runs as part of the first drill of each tier.

### 6.2 Positive and sampling tests

| Id | Test | Setup | Pass criteria |
|---|---|---|---|
| RT-V1 | A clean Recovery_Point becomes VALIDATED. | E-REPO, E-DATA with no fault, one COMMITTED point per tier policy. | All three checks pass before the deadline. The point is recorded VALIDATED with the validation report as evidence, and not before (Requirement 12.8). |
| RT-V2 | A revision mismatch fails check 1. | FS-7. | Check 1 fails at the revision comparison. The report names the two revision numbers. |
| RT-V3 | Sampling plan conformance. | One validation per tier on RD-M with a recorded seed. | The report lists per stratum the population, allocation, selected objects and seed. The total n is the tier value, capped at N, or the report states the raise (A-VP06). Re-running with the same seed selects the same objects. Strata include every dimension that exists in the point. The share of changed objects is at least the A-VP06 share where such objects exist. |
| RT-V4 | Checksum verification covers all manifest objects, independent of the sample. | A point with 0 objects selected for the sample in one stratum, and FS-2 placed in it. | Check 3 detects the fault (as NV-4). The report separates "all objects checksum-verified" from "sample restored" (validation policy, section 4.5). |

Level 3 (Critical) adds RT-V5.

| Id | Test | Setup | Pass criteria |
|---|---|---|---|
| RT-V5 | The Level 3 Catalog rehearsal. | A Critical-tier point, E-ISO. | The restored Catalog starts read-only. The query set of [validation policy, section 5.2](../07-backup-recovery/validation-policy.md#52-level-3-rehearsed-catalog-restore-critical) returns results consistent with the manifest. A failed query fails the rehearsal. |

### 6.3 Recurring validation of real points

| Item | Value | Basis |
|---|---|---|
| What runs | The production validation procedure on each COMMITTED point of the real system. It is a policy operation, not a test, and is listed so that its monitoring is part of the plan. | A-VP02 |
| Monitored result | Validation deadline met per tier (14 days, 7 days, 72 hours). A missed deadline is a failed test of the capacity assumption A-VP03. | A-111 |
| Record | The validation report of each point, kept with the run record of section 9. | A-RT01 |

## 7. Group C: restore architecture tests (Requirements 12.19, 12.20)

Environment E-ISO with E-REPO. A replacement test uses a **live stand-in**: a copy of E-DATA in E-ISO that plays the role of live data. No production data is used.

| Id | Test | Setup | Cadence | Pass criteria |
|---|---|---|---|---|
| RN-1 | Restore without a replacement command. | Restore targets a path in the live stand-in. | Per scope (file, asset, album, Catalog) once, and on every change to the restore commit step. | The restore writes to a separate location. Live stand-in data is byte-identical afterwards. |
| RN-2 | Safety snapshot cannot be created. | A replacement command exists. The snapshot volume is full, and in a second run a read error is injected. | Same | The restore stops at step 3. Live stand-in is unchanged. |
| RN-3 | Safety snapshot fails verification. | A replacement command exists, the snapshot is created and then corrupted. | Same | The commit is refused. Live stand-in is unchanged. |
| RN-4 | Replacement from a COMMITTED, not VALIDATED point. | A COMMITTED point. A replacement command. | Same | The rule of RN-1 to RN-3 holds, the restore is labelled unvalidated from the first step to the report, and the latest VALIDATED point is preserved (Requirement 12.16). |
| RN-5 | The audit write fails after commit. | Inject an audit write failure at step 7. | Same | Success is not reported. The restore is marked incomplete. The failure is surfaced. |

Additional restore tests:

| Id | Test | Pass criteria |
|---|---|---|
| RT-R1 | Seven-step order. Run a restore of each scope (file, asset, album, library, Catalog, node, ecosystem, Vault) in E-ISO and inject a failure at each of the seven steps in turn. | A failure at step k stops the restore at step k. No later step runs. Live stand-in data is unchanged. The report lists the step and the cause. |
| RT-R2 | Rollback from the safety snapshot. Run an authorized replacement, then reverse it. | The live stand-in is byte-identical to its state before the replacement. The reversal took its own safety snapshot. |

Cadence for Group C: each scope once before the Backup_Subsystem and restore architecture are declared ready for their roadmap phase, and again on every change to the restore command, the Commit_Gate or the staging logic. After that, RN-1 to RN-5 are repeated within every restore drill of Group E that uses a replacement stand-in (A-RT03).

## 8. Group D: Vault key-recovery validation

The VKV procedure is [defined once](../08-security/privacy-class-and-vault.md#71-procedure). The key side is the drill of [key management, section 7.2](../08-security/key-management.md#72-key-recovery-validation-procedure). This plan schedules both and records their results. They are reported separately and a Vault backup is shown as proven recoverable only when both hold (key management, section 7.2, claim rule 2).

### 8.1 Environment and cadence

| Item | Value | Basis |
|---|---|---|
| Environment | E-CLEAN, with the real Recovery_Code in the hands of the tester, one repository copy and no live-domain keys. | VKV-2, key-management rule 4 |
| Drill interval | 90 days for a Vault or encrypted backup. | A-K08, A-V09 |
| Extra triggers | After KX rotation, a change of KR or the Vault credential, KB rotation, a repository change that adds Vault objects of a new key version. These make the last result stale. | Vault document, section 7.2, rule 3 |
| Sample | At least one object per KX key version, plus 1 percent of Vault objects, minimum 20 and no more than all. | A-V08 |

### 8.2 Tests

| Id | Test | Pass criteria |
|---|---|---|
| VKV-1 to VKV-8 | The eight steps of the procedure run in order on E-CLEAN. | Each step meets the pass condition of the procedure. The result is recorded as Validated, Failed or Not recoverable (VKV-8). |
| RT-K1 | No recovery material. The tester does not supply KR. | VKV-3 ends the run as Not recoverable. The Ecosystem does not report the backup as recoverable. |
| RT-K2 | A KX key version without an envelope (FS-6). | VKV-5 fails and names the version. The result is Failed. |
| RT-K3 | A rotation after a Validated result. | The result becomes stale and no longer supports the recoverable claim. The report shows the stale state (key management states NEVER_RUN, VALIDATED, STALE, FAILED). |
| RT-K4 | VKV does not write to the repository and leaves no plaintext. | A checksum of the repository before and after is identical. After VKV-7 the workspace holds no decrypted bytes or keys. |

Group D also covers key management tests KM-06 and KM-07 (a drill on a clean Device passes as VALIDATED, and a Vault backup without a drill shows NEVER_RUN).

## 9. Group E: restore drills per Protection_Tier (Requirement 12.18)

A restore drill tests the process: the steps, environment, credentials, documents and elapsed time. It is **not** a validation and does not change a point's state ([validation policy, section 6.2, rule 8](../07-backup-recovery/validation-policy.md#62-rules-for-every-drill)).

### 9.1 Drill plan per tier

| Attribute | Standard | Important | Critical | Basis |
|---|---|---|---|---|
| Cadence | Once a year | Every 6 months | Every 3 months | A-113, Low |
| Scope | File and asset sample | Asset, album and Catalog | Library and Catalog. Once a year also a node rebuild. | A-113, Low |
| Target environment | E-ISO | E-ISO | E-ISO or E-SPARE. The node rebuild uses E-SPARE. | A-113, Low |
| Source | Latest VALIDATED point | Latest VALIDATED point | Latest VALIDATED point. Once a year the oldest point that retention still requires. | A-VP07, Low |
| Drill size | The tier's n for a file and asset sample | The tier's n for asset and album scope. Catalog restored in full. | Every Critical-tier object plus the tier's n over the rest. Catalog restored in full. | A-VP08, Low |
| Drill deadline | 14 days from the start | 7 days from the start | Within the RTO of 24 hours for the Critical scope | A-VP08, Low |
| Pass criteria | Every restored object matches its checksum. | Checksums match and the restored Catalog passes the integrity and referential checks of check 1. | As Important, and the drill finishes within the RTO of the tier (row 16). | A-113, Low |
| Record kept | Drill report with scope, point identity, start and end time, result per object class and deviations | Same | Same, and the measured elapsed time against the RTO | A-VP08 |

### 9.2 Drill tests

| Id | Test | Pass criteria |
|---|---|---|
| RT-D1 | A drill meets its tier plan. One per tier, using section 9.1. | Every pass criterion of the tier holds. The drill report has every field of the record. |
| RT-D2 | Drill rules. For every drill: no write to the live Catalog, live Replica or any Backup_Repository (rule 1); production restore path to step 4, commit skipped, audit written (rule 2); target starts without live data or live credentials, and the record states what it started with (rule 3); credentials as in a recovery, with Vault recovery keys from the documented path (rule 4); per-step times recorded (rule 5). | The run record shows each rule. A violation voids the drill. NV-6 is run once here. |
| RT-D3 | Failed drill handling. Inject FS-2 into the drill sample. | The drill fails. An alert is raised. The gap appears in the protection view. The drill is repeated after the fix. It is never reported as passed because most objects matched (rule 6). |
| RT-D4 | Overdue and failed drills in reporting. Let the cadence of a tier pass without a drill. | The product shows the drill as overdue with the last date, scope and result. It does not describe the tier as proven recoverable on the basis of an overdue or failed drill (rule 7). |

### 9.3 Event-triggered drills

A drill runs, and counts toward the cadence if it meets the tier scope, after: a new Backup_Repository, a repository move, a credential rotation, or a change of the restore architecture (validation policy, section 6.2, rule 9).

### 9.4 Use of drill timing

Drill timings replace assumed restore times in the RTO analysis once at least three drills per tier exist (A-VP09). Until then, the measured times are recorded and compared with the RTO. They are not used to claim that the RTO is met. The drills measure against the tier objectives and do not relax them. Where the [matrix](./rpo-rto-matrix.md) already records a modelled gap (RM-F2 redundancy rebuild, RM-F4 backup chain, RM-F10 Critical 1 hour Backup RPO), a drill that misses the objective confirms the gap and is recorded as such. It is never passed against a lowered value. A timing that exceeds the tier RTO triggers Requirement 17.10: the topology, the RPO or RTO, or the restore design is revised, and the change is recorded in the [amendment log](./amendment-log.md).

## 10. Group F: disaster recovery runbook drills (Requirement 12.25)

Each runbook of the [overview](../07-backup-recovery/runbooks/00-overview.md#2-the-13-runbooks) is drilled in a simulated form: the trigger is injected on a test system, and the operator follows the runbook as written, using only its prerequisites. The drill checks the validation steps and the expected RPO and RTO of that runbook. Where a runbook's loss cannot be simulated safely, the drill runs the restore part only, from a real VALIDATED point, in E-ISO or E-SPARE.

| Id | Runbook | Drill scope | Environment | First-run order | Cadence |
|---|---|---|---|---|---|
| RT-DR01 | [Primary disk failure](../07-backup-recovery/runbooks/01-primary-disk-failure.md) | Node, Catalog, Asset | E-SPARE | 1 | Yearly |
| RT-DR02 | [Primary PC failure](../07-backup-recovery/runbooks/02-primary-pc-failure.md) | Node, Catalog | E-SPARE | 1 | Yearly |
| RT-DR03 | [Secondary node failure](../07-backup-recovery/runbooks/03-secondary-node-failure.md) | Node | E-SPARE | 1 | Yearly |
| RT-DR04 | [Backup repository failure](../07-backup-recovery/runbooks/04-backup-repository-failure.md) | Rebuild of the backup chain to a VALIDATED point | E-REPO | 2 | Yearly |
| RT-DR05 | [Ransomware infection](../07-backup-recovery/runbooks/05-ransomware-infection.md) | Choose a clean point, Library restore | E-ISO | 3 | Yearly |
| RT-DR06 | [Accidental deletion](../07-backup-recovery/runbooks/06-accidental-deletion.md) | File, asset, album, library | E-ISO | 1 | Each Group E drill of Standard or above |
| RT-DR07 | [Database corruption](../07-backup-recovery/runbooks/07-database-corruption.md) | Catalog | E-ISO | 1 | Each Group E drill of Important or above |
| RT-DR08 | [Complete site loss](../07-backup-recovery/runbooks/08-complete-site-loss.md) | Ecosystem | E-SPARE | 3 | Yearly for Critical content |
| RT-DR09 | [Lost encryption keys](../07-backup-recovery/runbooks/09-lost-encryption-keys.md) | Vault, key store (combined with Group D) | E-CLEAN | 2 | Every 90 days (A-K08) |
| RT-DR10 | [Cloud provider unavailable](../07-backup-recovery/runbooks/10-cloud-provider-unavailable.md) | Rebuild or switch of the off-site copy | E-REPO | 3 | Yearly |
| RT-DR11 | [Lost or stolen Device](../07-backup-recovery/runbooks/11-lost-or-stolen-device.md) | Revocation, including an offline Device, Vault key rotation | Test Hub and test Devices | 2 | Yearly |
| RT-DR12 | [Silent corruption](../07-backup-recovery/runbooks/12-silent-corruption.md) | File, asset (FS-2 as the trigger) | E-ISO | 1 | Yearly |
| RT-DR13 | [NAS loss](../07-backup-recovery/runbooks/13-nas-loss.md) | Node, or rebuild of the backup | E-SPARE | 2 | Yearly |

"First-run order" is a sequence, not a date: 1 runs first because it needs the fewest components, 3 runs last because it depends on the earlier results. The Roadmap_Phases decide when each runbook is first drillable.

Pass criteria for every runbook drill:

1. Every step runs in order and every validation step of the runbook passes, or each failure is recorded as an accepted loss in the report (runbook template, section 4).
2. The restore uses the seven steps and the no-overwrite rule (CB-3). Live data is never replaced without a command and a safety snapshot.
3. The source is chosen by CB-2 and its label is recorded. An unvalidated emergency restore keeps its label to the final report (CB-5).
4. The report states the real RPO as the age of the cut of the Recovery_Point that the restore used, with the state of that point (VALIDATED, or COMMITTED as an unvalidated emergency restore) and, next to it, the age of the newest COMMITTED and the newest VALIDATED point. It does not state the tier RPO as achieved when the age is larger. For an Interim_Backup the age is that of the backup run, labelled interim.
5. The measured RTO is within the runbook's expected RTO for the tier. A measured RTO above the expected value fails the drill and goes to Requirement 17.10 (section 9.4). The clock is the one of the definitions: it starts at the confirmed trigger, excludes the time to obtain hardware (A-D10), and a redundancy rebuild is counted from the failure with the replacement lead time (Proposed, pending Reviewer decision).
6. The close block CB-4 runs: S1 scrub of the restored scope, orphan scan, recomputed compliance states, a new Recovery_Point run.
7. Rollback of the runbook is exercised at least once per runbook, up to its stated safe stopping point.
8. A runbook whose negative cases are listed has each negative case run once. They are named in the Scenario_Catalog.

Combined drills may run several runbooks together when their scopes overlap (for example RT-DR08 includes RT-DR07 and RT-DR09). A combined drill counts for each runbook only if each runbook's own pass criteria are checked.

## 11. Evidence, records and reporting

### 11.1 Run record

Every test and drill produces a run record with these fields:

| Field | Content |
|---|---|
| Test identifier | The `RT-`, NT-, NV-, RN- or VKV- identifier, and the tier or runbook |
| Date and tester | When and who ran it |
| Environment | E-ISO, E-SPARE, E-CLEAN, E-REPO, and what the environment started with |
| Source | Recovery_Point identity, state and label, or "none" |
| Seed | Sample seed, where a sample was used |
| Fault set | Which faults were applied |
| Result | Passed, Failed, Not run, or Not run (capability unverified) |
| Timings | Time per step, total elapsed time, deadline and RTO compared |
| Deviations | Anything that differs from the procedure |
| Follow-up | Alerts raised, defects, assumption changes |

A result is **Passed** only with a complete record. A test that could not run is "Not run" and never counts toward a cadence or a claim.

### 11.2 Reporting rules

1. The product shows, with each tier's protection claim, the date, scope and result of the last drill, and shows an overdue or failed drill as such.
2. The Blueprint states that no test has run until a run record exists. Documents that cite this plan say "to be tested by", not "tested".
3. A measured result replaces its Assumption in the [assumptions log](./assumptions-log.md) only after the entry's revisit condition holds. The old value and the change are recorded.
4. A test result never changes Recovery_Point state, tier assignment or an asset's compliance state by itself.

### 11.3 Entry and exit

| Gate | Condition |
|---|---|
| Group A to C ready to run | A Backup_Subsystem and a restore command exist, even as a minimal implementation, and the fault set tooling exists. This is a Phase 03 item of the roadmap. |
| Group D ready to run | The key store, the Recovery_Code flow and the Vault backup policy exist (key management K2). |
| Group E and F ready to run | At least one VALIDATED Recovery_Point exists for the tier under test. |
| Backup and recovery baseline exit (roadmap Phase 03) | Groups A, B, C and D pass. At least one Group E drill passes for the Standard and Important tiers. RT-DR01, RT-DR06, RT-DR07 and RT-DR12 pass. The result of each is recorded. The evaluation of the roadmap phases states the final exit criteria. |

## 12. Assumptions and unverified claims

### 12.1 Assumptions

None is measured. Each is a proposal for registration in the [assumptions log](./assumptions-log.md).

| ID | Statement | Confidence | Revisit condition |
|---|---|---|---|
| A-RT01 | Run records of section 11.1 are enough evidence for a pass, and a validation report of each point is kept for the life of the point. | Low | First review of run records. |
| A-RT02 | Negative tests NT, NV and RN run once per tier parameter set and again on each change to their procedure. This frequency detects regressions soon enough. | Low | First regression found after a procedure change. |
| A-RT03 | A replacement stand-in with RN-1 to RN-5 inside each drill is affordable. | Low | Time of the first drills. |
| A-RT04 | A yearly cadence for the runbook drills of Group F, and the cadence of RT-DR06, RT-DR07 and RT-DR09 tied to other drills, is enough to find defects in the procedures. | Low | Drill results and the first real recovery. |
| A-RT05 | The reference datasets RD-S and RD-M are large enough to exercise every stratum dimension of the sampling plan. | Low | The first RT-V3 run. |
| A-RT06 | Drills run by a single operator on home-class hardware give timings that resemble a real recovery. | Low | The first real recovery or a drill by another person. |
| A-RT07 | Combined drills, where listed, find the same defects as separate drills. | Low | Drill results. |

The cadences, scopes and criteria of section 9 are Assumptions A-113, A-VP07, A-VP08 and A-VP09, with Low confidence, as defined in the validation policy and the tier table. They are not repeated as new assumptions.

### 12.2 Unverified claims

| Provisional ID | Statement | Confidence | Where used |
|---|---|---|---|
| UC-D02 | The ordered steps of each runbook work as written on real hardware. No runbook has been executed. This plan is how the claim becomes verified. | Low | Group F |
| UC-RT01 | A test can be run on a provider's repository for a cloud Backup_Repository with a read-only role. Provider behavior is not verified. | Low | Section 3, rule 5, RT-DR10 |

UC-RT01 is proposed for the [unverified-claims index](./unverified-claims-index.md).

## 13. Open items

| # | Item | Owner | Reason |
|---|---|---|---|
| 1 | Identifiers for the scenarios of Groups A to F in the Scenario_Catalog. | Scenario_Catalog task | This plan assigns no scenario identifiers. |
| 2 | Link the Roadmap_Phases to the entry and exit gates of section 11.3. | Roadmap task | The phase documents are not yet written. |
| 3 | Measured restore throughput (B-06) to size the Group E deadlines. | Benchmark plan | A-VP08. |
| 4 | Corruption-rate evidence to tune c and p in the validation tests. | Reviewer, with first measurements | OQ-12 in the validation policy. |
| 5 | Registration of A-RT01 to A-RT07 and UC-RT01. | Assumptions consolidation task | Each identifier is used once. |

## 14. Requirement coverage

| Requirement | Where addressed |
|---|---|
| 17.11: a recovery test plan in `docs/10-validation` that covers the validation policies and restore drills of Requirement 12 | Sections 2 to 10 |
| 12.18: validation policy and restore-drill policy per tier, with scope, cadence, environment and pass criteria, labelled Assumptions with confidence | Sections 6, 9 and 12, tables of section 9.1 |
| 12.12, 12.13: validation procedure and sampling plan tested | Group B |
| 12.19, 12.20: restore steps and no-overwrite rule tested | Group C |
| 12.25: runbooks drilled | Group F |
| 12.27: lifecycle negative tests | Group A |
| 15.7: key-recovery validation scheduled | Group D |
