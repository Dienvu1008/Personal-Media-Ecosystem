# Validation Policy, Sampling Plan and Restore-Drill Policy

| Field | Value |
|---|---|
| Title | Validation Policy, Sampling Plan and Restore-Drill Policy |
| Status | Draft |
| Version | 0.1.0 |
| Last updated | 2025-01-01 |
| Linked requirements | [R12](../../.kiro/specs/personal-media-ecosystem/requirements.md) (12.12, 12.13, 12.18; supports 12.14, 12.15, 12.17) |

This document defines how a COMMITTED Recovery_Point becomes VALIDATED: the three-part validation procedure, the sampling plan for the end-to-end restore sample, and, per Protection_Tier, the validation policy and the restore-drill policy. It builds on the [backup architecture](./backup-architecture.md) and the [storage architecture](../06-storage/storage-architecture.md).

## 1. Scope and reading rules

- The Recovery_Point states, transitions and guards are defined once, in [domain-lifecycle.md, section 5.5](../02-architecture/domain-lifecycle.md#55-recovery_point). The evidence and wording rules per state are in [backup-architecture.md, section 8](./backup-architecture.md#8-the-six-state-recovery_point-lifecycle-evidence-and-reporting-requirements-128-129-1210-1211-1214-1215-1217). This document defines only what the VALIDATED guard checks and how often drills run.
- The tier values for validation (row 11) and restore drills (row 13) are defined once, in the [tier table](../06-storage/storage-architecture.md#62-the-tier-table). Section 5 and section 6 quote them, add the derived values, and do not define a second set. If they differ, the tier table governs and this document is corrected.
- **Every numeric value here is an Assumption.** Each has an identifier `A-VPnn` or points to the tier-table assumption it quotes, and a confidence level. None is measured. Section 9 lists them. They are revisited when the Capacity_Model (`docs/10-validation/capacity-performance-model.md`), library size, change volume, available hardware and benchmark results exist (Requirement 12.18).
- The sample-size formula and its figures are **illustrative examples only** (section 4.3).
- Invariants relied on: INV-002, INV-024, INV-028, INV-034. They are defined in `docs/03-governance/invariants.yaml`.

## 2. What validation proves and does not prove

| Claim | Supported by |
|---|---|
| The catalog snapshot is intact and agrees with the manifest. | Check 1 (section 3.1), over every entry. |
| Every manifest object is present and matches its checksum, recently. | Check 3 (section 3.3), over every object, plus the deterministic checksum verification of section 4.5. |
| The production restore path works and returns the right bytes. | Check 2 (section 3.2), on a sample only. |
| Every object restores. | **Not claimed.** A sample gives a statistical bound under assumptions (section 4), not a proof (INV-034). |
| The Vault backup is recoverable. | Only where the key-recovery validation of the security documents has also passed. A Recovery_Point is not reported as recoverable for Vault content when decryption material cannot be recovered. |

A success of an emergency restore from a COMMITTED point is not validation ([backup-architecture.md, section 9](./backup-architecture.md#9-emergency-restore-from-a-committed-recovery_point-requirement-1216)).

## 3. The three-part validation procedure (Requirement 12.12)

A Recovery_Point enters VALIDATED only after **all three checks** of its tier's policy succeed before the tier's validation deadline. A check that is not run counts as failed. The three checks are independent. They may run in parallel, and none replaces another.

### 3.1 Check 1: catalog snapshot in an isolated location

1. Restore the catalog snapshot of the Recovery_Point to an isolated location. The location has no write path to the live Catalog, to any Replica or to any Backup_Repository, and uses the read-only backup reader credential ([backup-architecture.md, section 4.1](./backup-architecture.md#41-three-credential-classes)).
2. **Integrity check.** The restored Catalog opens, its own integrity check passes, and its catalog revision number equals the revision R recorded in the manifest.
3. **Referential check against the manifest**, in both directions:
   - every Stored_Object that a Media_Revision or Replica record in the snapshot references is listed in the manifest, or is on the run's exclusion list ([backup-architecture.md, section 5.3](./backup-architecture.md#53-gaps-found-while-building-the-cut));
   - every manifest object is referenced by the snapshot;
   - no Replica record references an object that is neither in the manifest nor on the exclusion list (a missing Replica reference fails this check);
   - every entry without an object and every object without an entry is reported (orphan checks of [backup-architecture.md, section 6](./backup-architecture.md#6-orphan-detection-requirement-126)).
4. **Pass:** integrity passes, revision matches, and the referential check finds zero unexplained differences. Any difference fails the check.
5. The isolated location is discarded after the report is written. The report keeps the counts, the differences and the time.

### 3.2 Check 2: end-to-end restore of a stratified sample

1. Select the sample under the sampling plan (section 4).
2. Restore each selected object through the **production restore path**: the same code, credentials class (reader), steps and commit rules as a real restore, targeting a temporary location. A purpose-built test reader does not count. The restore uses the steps of Requirement 12.19 up to checksum validation, and stops before commit, so that no live data is touched.
3. **Pass:** every restored object matches its recorded checksum, and the restored size equals the recorded size. One mismatch, one unreadable object or one object that cannot be decrypted fails the check, and the failure is reported with the stratum it belongs to.
4. Vault objects in the sample are restored in encrypted form and decrypted only where the Vault validation rules allow (INV-033). They are a separate stratum (section 4.2).
5. Check 2 does not use the live Replicas. It reads from the Backup_Repository only.

### 3.3 Check 3: verification age of every referenced object

1. For every object referenced by the manifest, find a **verify-read result**: a checksum comparison of the object's bytes against its recorded checksum, with a timestamp.
2. A result is **fresh** when its age is less than or equal to the tier's maximum verification age (tier-table row 11).
3. Results may be **reused by content identity** from earlier VALIDATED Recovery_Points, so that an unchanged object is not re-read at every validation. A reused result must come from a read of the **Backup_Repository copy**, not of a live Replica. A scrub result of a live Replica does not count, because the repository bytes are what a restore reads.
4. An object without a fresh result is read from the repository and checked now. The read is part of check 3 and counts toward the deadline.
5. **Pass:** every manifest object has a fresh verify-read result and all results match. An object whose result is older than the maximum age and that cannot be re-read before the deadline fails the check.
6. The validation report lists, by content identity, which results were reused and from which Recovery_Point. A reused result from a point that is not VALIDATED is not accepted ([backup-architecture.md, section 8](./backup-architecture.md#8-the-six-state-recovery_point-lifecycle-evidence-and-reporting-requirements-128-129-1210-1211-1214-1215-1217), reporting rule 5).

### 3.4 Outcome and failure behavior

| Event | Result |
|---|---|
| All three checks pass before the deadline | The Recovery_Point is recorded as VALIDATED with the validation report as evidence. |
| Any check fails | The point remains COMMITTED or becomes INVALID as the lifecycle guard states. An alert is raised. The latest VALIDATED point stays unreplaced and unpruned (Requirement 12.14, INV-028). |
| The deadline passes before all checks finish | Treated as failure, with the same effect. The report states which checks were unfinished. |
| A check cannot run (repository unreachable, isolated location unavailable, no free space) | Not a pass. The point stays COMMITTED, the alert states the cause, and validation may be retried while the deadline has not passed. |
| A failure is found in a **reused** result's content identity | The result is discarded, the object is re-read, and the other reused results from the same source point are re-examined (the source point may be damaged). |

Rules:

1. A **partial** validation is never reported as VALIDATED. The product may show progress per check, labelled as in progress.
2. A failed validation is retried only as a new validation run of the same point, against a new sample. The failing sample is kept in the report and is not discarded to obtain a pass.
3. The alert stays until a later point is VALIDATED or the user records a decision ([backup-architecture.md, section 8](./backup-architecture.md#8-the-six-state-recovery_point-lifecycle-evidence-and-reporting-requirements-128-129-1210-1211-1214-1215-1217), reporting rule 4).
4. A validation is a read-only operation on the repository. It never repairs, prunes or alters any object. A found corruption starts the repair-from-backup or repair process of the [replication document](../06-storage/replication-integrity-health.md) under its own rules.

## 4. Sampling plan (Requirement 12.13)

The sampling plan selects the objects for check 2. It does **not** replace the deterministic verification of all manifest objects or the catalog-consistency checks, which run in full (section 4.5).

### 4.1 Stated assumptions

| # | Assumption | Consequence if false |
|---|---|---|
| S1 | **Independent corruption.** Each object in a stratum is corrupt independently of the others, with the same probability. | Corruption that clusters (one bad disk region, one failed upload batch, one bad import) is detected with lower probability than the formula says. Stratification (section 4.2) reduces this risk and does not remove it. The deterministic full checksum check (section 4.5) does not depend on S1. |
| S2 | **Uniform random selection within each stratum.** Each object in a stratum has the same chance of selection, using a random source that the object's content or age does not influence. | A biased selector (always the newest, always the smallest) gives a false sense of coverage. The selector records its seed in the validation report so that the selection can be audited and reproduced. |
| S3 | **Corruption is a property of stored bytes** and shows up when the object is read and compared with its checksum. | A fault that appears only in the restore path (a bug in decryption, assembly or a decoder) is detected only if the sample hits it. This is why check 2 uses the production restore path. |

The plan states these as **assumptions**, not as facts about real storage. No corruption-rate evidence exists yet (OQ-12).

### 4.2 Parameters

Detection probability and the assumed corruption rate are **parameters**, set per tier and revisable. They are not constants of the design.

| Parameter | Symbol | Meaning |
|---|---|---|
| Detection probability (confidence) | c | The probability that the sample contains at least one corrupt object, if the corruption rate in the sampled population is at least p, under S1 and S2. |
| Assumed corruption rate | p | The fraction of objects assumed corrupt for the purpose of sizing. It is a planning value. It is not a measured rate. |
| Population size | N | The number of objects in the stratum (or in the manifest). |
| Sample size | n | The number of objects to restore in check 2. |
| Minimum per stratum | m | A floor, so that a small stratum is not left unsampled. |

The values per tier are in section 5.

### 4.3 Illustrative sample-size formula (example only)

> **Illustrative example only.** The formula and the figures below illustrate the order of magnitude of a sample. They are not a commitment, not a measured result and not a guarantee. Actual sample sizes are set per tier in Tech Design once corruption-rate evidence exists (OQ-12).

Under S1 and S2, and with N large compared with n, the probability that a sample of n objects contains no corrupt object, when the corruption rate is p, is (1 − p)^n. Requiring that probability to be at most 1 − c gives:

```
n = ln(1 - c) / ln(1 - p)        (rounded up to a whole object)
```

| Confidence c | Assumed rate p | n (rounded up) | Note |
|---|---|---|---|
| 90% | 2% | 114 | ln(0.10) / ln(0.98) = 113.97 |
| 95% | 1% | 299 | ln(0.05) / ln(0.99) = 298.07. **About 299 objects at c = 95% and p = 1%.** This is the example figure of Requirement 12.13. |
| 99% | 0.5% | 919 | ln(0.01) / ln(0.995) = 918.7 |

How to read it: with 299 objects, a library whose corruption rate is 1% or higher, with independent corruption and uniform selection, has at least a 95% chance that the sample contains a corrupt object. It does **not** say that a clean sample means fewer than 1% of objects are corrupt with certainty. It does **not** say anything about a library whose corruption is clustered.

Limits of the formula:

- It assumes an infinite population. For a small stratum, the sample size is capped at N (a stratum smaller than n is sampled in full), and a finite-population (hypergeometric) calculation may be used instead. That calculation gives a smaller n and is still illustrative.
- It sizes the sample against a single total rate. It says nothing about the cost of one miss. A miss on a Critical asset costs more than on a Standard one, which is why higher tiers get a higher c and a lower p.
- The size n counts objects, not bytes. A sample of 919 large video files may take far longer than 919 thumbnails. Section 4.4 and the deadline in section 5 handle this.

### 4.4 Strata and allocation

The population (every manifest object, after exclusions) is divided into strata along these dimensions (Requirement 12.13):

| Dimension | Example strata | Reason |
|---|---|---|
| Media type | photo, video, audio, document, sidecar, derived | Different code paths, decoders and corruption patterns. |
| Object size | small, medium, large (boundaries are an Assumption, A-VP05) | Large objects have more bytes exposed to bit rot and to interrupted transfers. |
| Storage_Target | each Backup_Repository target that holds part of the point | A failing target must be seen even if it holds a small share. |
| Storage volume or Failure_Domain | each volume, disk set or Failure_Domain in the repository | Corruption clusters on a device. |
| Ingestion age | recent (younger than the age boundary), mid, old (A-VP05) | Old objects had more time to decay. New objects exercise new code. |
| Recent changes | changed since the previous VALIDATED point, unchanged | Changed objects are the ones the latest run wrote, and their risk is the highest. |
| Privacy_Class | Normal, Hidden, Vault (encrypted objects) | A Vault object exercises key and decryption paths that others do not. Hidden and Vault objects stay out of ordinary pipelines (INV-033). |

Allocation rules:

1. **Strata are formed by the cross of the dimensions that exist.** A cross cell with no objects is dropped. A dimension with one value (a repository with one target) does not split the population.
2. **Total size.** The tier's n of section 5 is the total number of objects restored in check 2 for the point, capped at N.
3. **Proportional base, with a floor.** The allocation to each stratum is proportional to its population share, with a floor of m objects (or all objects, if the stratum has fewer). The total is topped up from the largest strata so that the total stays n. If the floors alone exceed n, n is raised to the sum of the floors, and the report states the raise (A-VP06).
4. **Over-sampling of recent change.** The strata "changed since the previous VALIDATED point" take at least the share that A-VP06 states, because they carry the new risk.
5. **Selection** inside a stratum is uniform random without replacement, from a recorded seed (S2).
6. **Rotation.** The selector excludes objects restored by the sample of the previous VALIDATED point for the same stratum where the stratum has enough other objects, so that repeated validations cover different objects over time. This is a coverage rule and does not change S2 inside the eligible set (A-VP06).
7. **Byte budget.** If restoring n objects cannot finish before the deadline at the benchmarked restore rate, the plan is **not** shortened silently. The Backup_Subsystem reports a validation capacity gap, and the options are a longer deadline (a tier-table change), a smaller n (a lower c, which lowers the tier's claim) or more restore throughput. It is a Risk, not a quiet reduction.

The validation report records, per stratum: population, allocation, selected objects, results and the seed.

### 4.5 What runs independently of the sample

The sample is **in addition to**, not instead of, these deterministic checks, which cover **all** objects and entries (Requirement 12.13):

1. **Checksum verification of all manifest objects.** Every manifest object has a verify-read result in the repository, fresh under check 3. This is a full read of changed objects and a reuse-or-reread of the others. It is deterministic: no sampling, no assumption S1 or S2.
2. **Catalog-consistency checks.** Check 1 runs over every catalog entry and every manifest entry.

The sample's job is narrower: it tests the production restore path end to end. The bytes are already covered by check 3. A reader of a validation report must not read "299 objects" as "299 objects were checked". All objects were checksum-verified, and 299 were also restored.

## 5. Per-tier validation policy (Requirement 12.18)

> **Assumption.** Every value in this section is an Assumption. The tier-table figures (rows 11 and 13) are illustrative, with Low confidence (A-111, A-113). None is derived from measurement yet.

### 5.1 Validation policy

| Attribute | Standard | Important | Critical | Assumption, confidence |
|---|---|---|---|---|
| Validation level | Level 1: check 1, check 3 and a restore sample (check 2). | Level 2: Level 1 plus a stratified restore sample. | Level 3: Level 2 plus a rehearsed restore of the Catalog in an isolated location (section 5.2). | A-111, Low |
| Detection probability c | 90% | 95% | 99% | A-111, Low |
| Assumed corruption rate p | 2% | 1% | 0.5% | A-111, Low |
| Illustrative sample size n (example only, section 4.3) | 114 | 299 | 919 | A-111, Low |
| Minimum per stratum m | 3 | 5 | 10 | A-VP01, Low |
| Validation deadline | 14 days | 7 days | 72 hours | A-111, Low |
| Maximum verification age of a referenced object | 180 days | 60 days | 30 days | A-111, Low |
| Check 1, catalog snapshot isolated restore | Every Recovery_Point | Every Recovery_Point | Every Recovery_Point | A-VP02, Medium |
| Validation trigger | Each COMMITTED point, at most one validation in progress per chain. | Same | Same | A-VP02, Medium |

Notes:

- **Level.** The levels of the tier table are cumulative. All tiers run the three checks of section 3. The levels differ in the sample's confidence and in the rehearsed Catalog restore.
- **An asset of one tier in a point that holds assets of several tiers.** The Recovery_Point is validated under the **highest** tier of any asset it lists, because the point is one unit and the product advertises only VALIDATED points (Requirement 12.17). The cost of that rule is a Capacity_Model input (A-VP03).
- **Validation frequency vs chain thinning.** Validating each COMMITTED point is the simple rule. If validation capacity is short, the Backup_Subsystem may validate every k-th point of a chain, and then the unvalidated points between stay COMMITTED and are reported as such. This is an option, not the default (A-VP03).
- **Deadline start.** The deadline runs from the time the point is recorded COMMITTED.
- The maximum verification age is a bound on the age of the evidence for each object. It is not a scrub cadence. Scrub cadences are defined in tier-table row 12 and apply to live Replicas.

### 5.2 Level 3 rehearsed Catalog restore (Critical)

For a Critical point, check 1 is followed by a **rehearsal**: the restored Catalog in the isolated location is started as a read-only Catalog instance, and a set of queries is run against it. The set covers: the number of assets per tier and per album, ten random asset lookups with a Media_Revision that points to a manifest object, and one lookup by each of the strata of section 4.4. The rehearsal passes when every query returns results consistent with the manifest. It is a rehearsal of the Catalog restore path, with the Catalog served from the restored copy, and is not a drill of the whole library (section 6). Its query set is an Assumption (A-VP04, Low).

## 6. Per-tier restore-drill policy (Requirement 12.18)

A **restore drill** is a planned restore, with a stated scope, that is run to prove that the restore architecture and the people and hardware around it work, and that the time fits the recovery objectives. A validation checks a Recovery_Point. A drill checks the **process**: the restore steps, the target environment, the credentials, the documentation and the elapsed time. A drill is never a substitute for a validation, and a validation never counts as a drill.

> **Assumption.** Every value in this section is an Assumption with a confidence level. The cadences and scopes of tier-table row 13 are Low confidence (A-113).

### 6.1 The policy

| Attribute | Standard | Important | Critical | Assumption, confidence |
|---|---|---|---|---|
| Cadence | Once a year | Every 6 months | Every 3 months | A-113, Low |
| Scope | File and asset sample | Asset, album and Catalog | Library and Catalog. Once a year, also a node rebuild. | A-113, Low |
| Target environment | Isolated location | Isolated location | Isolated location or spare hardware. A node rebuild runs on spare hardware. | A-113, Low |
| Source Recovery_Point | The latest VALIDATED point | The latest VALIDATED point | The latest VALIDATED point, and once a year the oldest point that the retention still requires | A-VP07, Low |
| Pass criteria | Every restored object matches its checksum. | Checksums match and the restored Catalog passes the integrity and referential checks of check 1. | Same as Important, and the drill finishes within the RTO of the tier (tier-table row 16). | A-113, Low |
| Drill size (objects restored, scope sample) | Sample sized as the tier's n of section 5.1 for a file and asset sample. | Sample as the tier's n for asset and album scope. The Catalog is restored in full. | Library scope: every object of the Critical tier plus the tier's n over the rest. The Catalog is restored in full. | A-VP08, Low |
| Drill deadline | Within 14 days of the start. | Within 7 days of the start. | Within the RTO (24 hours) for the Critical scope. | A-VP08, Low |
| Record kept | Drill report: scope, point identity, start and end time, result per object class, deviations. | Same | Same, and the measured elapsed time against the RTO. | A-VP08, Low |

### 6.2 Rules for every drill

1. **No overwrite of live data.** A drill restores into the target environment only. It never writes to the live Catalog, to a live Replica or to a Backup_Repository, and it never replaces live data (Requirement 12.20). A drill that is run as a real restore is a restore, with a Governance_Kernel command and a prior snapshot, and does not count as a drill.
2. **Production restore path.** The drill uses the restore steps of Requirement 12.19 (source and target validation, free-space check, restore to a temporary location, checksum validation, catalog reconciliation), up to but not including commit. Commit is skipped because nothing is promoted to live. The audit step is run.
3. **Fresh environment.** The target has none of the files or credentials of the live system beyond those a real recovery would have. A drill in which the target environment already holds the data under test is invalid. The drill record states what the environment started with.
4. **Credentials as in a recovery.** The drill uses the backup reader credential and, for Vault scope, recovery keys retrieved through the documented key-recovery path, so that missing recovery material is found in a drill rather than in a loss.
5. **Timing.** The drill measures elapsed time for each step. The measured time is an input to the RTO and to the Capacity_Model, and replaces the assumed values when enough drills exist (A-VP09).
6. **Pass and fail.** A drill that misses a pass criterion fails. A failed drill raises an alert, is recorded as a gap in the protection view, and is repeated after the cause is fixed. The drill is not reported as passed because most objects matched.
7. **Reporting.** The last drill's date, scope and result are shown with the tier's protection claim. An overdue drill is shown as overdue. The product does not describe a tier as proven recoverable on the basis of a drill that is overdue or failed.
8. **A drill does not change a Recovery_Point's state.** It is not the validation procedure (INV-034).
9. **Drill cadence is a minimum.** The user may run a drill at any time. A drill after a significant change (a new Backup_Repository, a repository move, a credential rotation, a restore architecture change) is recommended and is counted when it meets the scope of the tier.

### 6.3 Where drills are tested

The test plan that exercises these policies (scope, cadence, environment and pass criteria) is the recovery test plan in `docs/10-validation` (task 13.6). This document defines the policy and the plan applies it.

## 7. Relation to other checks

| Check | Subject | Cadence | What it does not replace |
|---|---|---|---|
| Existence and size check, scrub | Live Replicas (tier-table row 12) | Daily, weekly, 14 to 90 days by tier | Does not validate a Recovery_Point. A scrub result of a live Replica is not a verify-read of the repository copy (section 3.3). |
| Verification at VERIFIED | Every manifest object, re-read after the run ([backup-architecture.md, section 5](./backup-architecture.md#5-consistent_cut-requirements-125-1210)) | Each run | Does not prove that the point restores through the production path. It is also a source of fresh verify-read results for check 3 when it is recent enough. |
| Validation | A Recovery_Point | Each COMMITTED point, before the deadline | Does not test the people, hardware or documentation. |
| Restore drill | The restore process, for a scope | By tier cadence | Does not validate a particular point, unless the drill source is that point and the drill meets the full procedure of section 3. |

The VERIFIED re-read may supply the verify-read results for check 3 of the same point, when the result is within the maximum verification age. The run that wrote the object and the validation that reads it use the same repository bytes. A result for check 3 never comes from a Replica.

## 8. Negative tests

These tests are required by this policy. They extend the negative tests of [backup-architecture.md, section 10](./backup-architecture.md) and are exercised in the recovery test plan.

| # | Setup | Expected result |
|---|---|---|
| NV-1 | A manifest object has a corrupted byte in the repository, and its verify-read result is older than the maximum age. | Check 3 fails. The point is not VALIDATED. An alert is raised. The previous VALIDATED point is preserved. |
| NV-2 | The catalog snapshot has a Replica record that references an object that is not in the manifest and not on the exclusion list. | Check 1 fails (referential). |
| NV-3 | Check 2 passes and check 3 has an unfinished object when the deadline passes. | The point is not VALIDATED. The report states the unfinished check. |
| NV-4 | A corrupted object is in the repository, in a stratum that the sample does not select, and its verify-read result is fresh and shows the mismatch. | Check 3 fails, even though check 2 passes. Shows that the sample is not the only detector. |
| NV-5 | A reused verify-read result comes from a point that is INVALID. | The result is rejected and the object is re-read. |
| NV-6 | A restore drill runs in a target environment that already holds the data of the scope. | The drill is recorded as invalid and does not count toward the cadence. |
| NV-7 | The sample contains one object whose restored checksum does not match. | Check 2 fails, with the stratum in the report. A rerun on a new sample does not erase the failing sample. |

## 9. Assumption register

None of these is measured. Confidence is Low unless stated. Each is revisited when the revisit condition holds.

| ID | Statement | Confidence | Basis and revisit condition |
|---|---|---|---|
| A-111 | Validation level, c, p, n, deadline and maximum verification age per tier, as tier-table row 11. | Low | Defined in the [storage architecture assumption register](../06-storage/storage-architecture.md#65-assumption-register-for-tier-values). Illustrative figures. Revisit with benchmark results, library size and corruption-rate evidence (OQ-12). |
| A-113 | Drill cadence, scope, environment and pass criteria per tier, as tier-table row 13. | Low | Same register. Depends on hardware and on the time a drill takes. |
| A-VP01 | Minimum per stratum m is 3, 5 and 10 for Standard, Important and Critical. | Low | Chosen so that no stratum is ignored. Revisit with the number of strata of real libraries. |
| A-VP02 | Check 1 runs for every Recovery_Point of every tier, and validation is triggered by each COMMITTED point. | Medium | The catalog snapshot is small compared with the objects. Revisit with the Capacity_Model database size and the run frequency implied by the RPO. |
| A-VP03 | A point is validated under the highest tier of any asset in it, and validating every point is affordable. | Low | Depends on change volume and restore throughput. Revisit with the Capacity_Model and benchmark results. |
| A-VP04 | The Level 3 Catalog rehearsal query set of section 5.2 is enough to show that the restored Catalog is usable. | Low | Revisit after the first rehearsal on a real Catalog. |
| A-VP05 | The size boundaries (small, medium, large) and the ingestion age boundaries (recent, mid, old) used for strata are set from the library's own distribution, for example by terciles, and the share of recent changes in the sample is at least 25%. | Low | No library data yet. Revisit with the Capacity_Model library scenarios. |
| A-VP06 | The proportional allocation with floor, the over-sampling share of changed objects (25% of n, where changed objects exist) and the rotation rule of section 4.4 give broader coverage than plain proportional sampling. | Low | Reasoned, not measured. Revisit with corruption-rate evidence and measured restore throughput. |
| A-VP07 | Critical drills also use the oldest required retained point once a year. | Low | Tests the retention claim. Revisit with repository size and drill duration. |
| A-VP08 | Drill sizes and deadlines of section 6.1 are achievable on the hardware that a tier's user owns. | Low | Depends on available hardware. Revisit after the first drills and the benchmark plan. |
| A-VP09 | Drill timings replace assumed restore times in the RTO analysis once at least three drills per tier exist. | Low | Sample count is a judgment. Revisit when drills exist. |

Unverified claims: this document names no provider feature or product capability as a fact. Where a drill or validation depends on a provider's behavior (for example a read-only role at a cloud repository), the behavior is an Unverified claim, tracked in the [unverified-claims index](../10-validation/unverified-claims-index.md), and the validation does not count the copy as protected on that basis.

## 10. Open points

1. **Corruption-rate evidence.** No evidence on real corruption rates exists for home-scale storage. c and p stay parameters until it does (OQ-12).
2. **Clustered corruption.** S1 is likely false for some failure modes. Whether to add a cluster-aware sampler (for example one that samples by volume extent) is open. The deterministic full checksum check covers the risk for stored bytes, not for restore-path faults.
3. **Validation of a point that holds Vault content.** The coupling to the key-recovery validation procedure of the security documents is stated in section 2 and its detail is defined there.
4. **Validation capacity.** Whether validating every point is affordable depends on the benchmark results (section 4.4, rule 7).
