# RD-05 Critical RPO Capacity Gap Assessment (O-2)

| Field | Value |
|---|---|
| Title | RD-05 Critical RPO Capacity Gap Assessment (O-2) |
| Status | Draft, analysis for the Reviewer. The Critical 1-hour RPO concern is **OPEN** |
| Version | 0.2.0 |
| Last updated | 2026-11-30 |
| Linked requirements | [R12](../../.kiro/specs/personal-media-ecosystem/requirements.md) (12.10, 12.12, 12.26), [R17](../../.kiro/specs/personal-media-ecosystem/requirements.md) (17.1, 17.10), [R10](../../.kiro/specs/personal-media-ecosystem/requirements.md) (10.3) |

Terms are defined in the [glossary](../02-architecture/glossary.md).

### Revision history

| Version | Date | Change | Task |
|---|---|---|---|
| 0.1.0 | 2026-11-30 | First assessment: RPO versus deadline, evidence states, copy classes, full re-read test (N and S) for all four Library_Scenarios, alternatives (a) to (e) described separately | 20.x (O-2) |
| 0.2.0 | 2026-11-30 | Added sections 8.7 to 8.12: the five alternatives evaluated against one set of criteria with a graded matrix and prose (Requirement 12.10 text and compliance class, COMMITTED and VALIDATED semantics, data integrity, recovery correctness, complexity, storage and network overhead, failure behavior with the [run-liveness proposal](./rd-05-run-liveness-proposal.md), verifiability and invariants), a combined view for Large and Very Large in the low, base and high cases, and a record of what stays unsatisfied. Added decision 7 to section 9, assumption A-CG05 and limits. The gap stays **OPEN**. Nothing is adopted, AM-16 stays unadopted | 21.4 |

## 1. Status and scope

This document assesses open item O-2 of the [verification-deadline proposal](./rd-05-deadline-proposal.md): the step 8 re-read of every manifest object ([backup-architecture, section 5.1](../07-backup-recovery/backup-architecture.md#51-construction)) against the Critical RPO of 1 hour (tier table row 15, A-115, Low).

It does the following and nothing else:

- It separates the RPO from the verification deadline (section 2).
- It states which evidence state supports which statement about RPO (section 3).
- It states which copies the 1-hour RPO is written for (section 4).
- It tests the full manifest re-read against the Critical RPO with the [Capacity_Model](./capacity-performance-model.md), for all four Library_Scenarios and the low, base and high cases (sections 5 and 6).
- It lists the alternatives (a) to (e), each separately (sections 8.1 to 8.5), and evaluates all five against one set of criteria, singly and in combination (sections 8.7 to 8.12).

What it does **not** do:

- **It does not weaken the RPO.** The tier-table value stays 1 hour. A figure that the design cannot reach is reported as a gap and is not renamed, rounded or reinterpreted.
- **It does not approve or implement any alternative.** Section 8 documents options. None is recommended, approved or adopted. Any change to the RPO, to its meaning per copy, or to the VERIFIED guard needs an amendment in the [amendment log](./amendment-log.md) with a Reviewer decision.
- **It edits no other document.** The effects on other documents are in section 7 as findings, not as edits.
- **It changes no figure of the Capacity_Model.** The script `capacity_model.py` was run read-only (no file written). Every figure below is derived from its functions `storage` and `rates` and its inputs, and is an estimate with confidence **Low**.

Requirement 17.10 says that the Author revises the topology, the RPO or the RTO when a calculated result contradicts it, and records the change. This document records the contradiction. The choice among a revision of the topology, a revision of the RPO, or a change to the design is a Reviewer decision (section 9).

## 2. RPO and the verification deadline are different things

| | RPO (tier table row 15) | Verification_Deadline ([deadline proposal, section 3](./rd-05-deadline-proposal.md)) |
|---|---|---|
| Question answered | How much recent data may be lost if a failure happens now | How long the Backup_Subsystem waits for one Recovery_Point to reach VERIFIED before it stops the run |
| Definition | The maximum tolerated data-loss window: the **age of the newest recoverable state at the time of failure** | `D_V = min(D_cap, max(D_min, k × T_verify))`, counted from the recorded TRANSFERRED time |
| Applies to | The whole protection promise of a tier, over time | One run |
| Value for Critical | 1 hour (A-115, Low) | Not approved. Under the proposal's options K2, F2 and C1 it is `max(1 h, 3 × T_verify)` capped at 72 h |
| Nature | A promise to the user | A give-up bound. It is not a target and not a promise |
| Moves when a run is slow | Yes, the window grows while no newer point exists | No, it is fixed when the run enters TRANSFERRED |

Rules that follow:

1. **A deadline can be met while the RPO is missed.** Large, base case, reference tier HT-3: `T_verify` is 6.95 h (section 6), so `D_V` = 3 × 6.95 = 20.9 h. A run that verifies in 20 h is "in time" and the newest backed-up state is then at least 20 h old.
2. **A deadline is not a bound on RPO and is not set from it.** The proposal's option C3 (cap equal to the tier RPO) would make a Critical run of a Large library expire by design. The proposal already rejects C3 for that reason (its section 4.1).
3. **Reaching VERIFIED in time is not evidence of RPO compliance.** RPO compliance is a statement about the age of the newest COMMITTED point (section 3). It cannot be derived from "no deadline expired".
4. **A shorter deadline does not repair a gap.** Making `D_V` shorter makes more runs INVALID. It does not shorten the read.

## 3. Which evidence state supports which statement about RPO

The age of a point is measured from its **cut**: the catalog revision R pinned at step 2. Objects committed after R are not in the point (step 4, and [section 3 item 5](../07-backup-recovery/backup-architecture.md): the window between two runs is the RPO of the tier). This is Assumption A-CG03 (section 10).

| State | Evidence that exists | Statement the product may make | Statement about RPO that this state supports | Not supported |
|---|---|---|---|---|
| RUNNING | None about the data. A run is in progress | "Backup in progress" | None. The point does not count | Any backup or RPO claim |
| TRANSFERRED | Every object and the catalog snapshot are written (R12.9) | "Data written, not yet verified" | None. A TRANSFERRED point is never counted as a backup of any asset (R12.9). Its time is part of the latency of the next COMMITTED point | "Backed up". Any RPO claim |
| VERIFIED | Every manifest object re-read and matched, and the cut check passed (R12.10) | Internal eligibility to be committed. INV-002's interpretation note counts an asset as backed up from VERIFIED internally and reports it from COMMITTED | None for the user. VERIFIED is a necessary step. Reaching it before `D_V` says nothing about the age of the cut | "Backed up" to the user. Any RPO claim. "In time" as proof of RPO |
| COMMITTED | The manifest is written durably as the final atomic step (R12.11) | "Backed up, not yet validated". This is the only state that supports the statement "backed up" | **The only state that supports an RPO statement about backups.** At time t, the backup RPO is met for the Critical tier if the cut of the newest COMMITTED point is at most 1 hour old at t | "Validated" or "proven recoverable" (INV-034) |
| VALIDATED | The validation procedure of the tier succeeded (R12.12) | "Validated recovery source". This is the only state that supports that statement (R12.17) | A statement about the age of the newest **validated** source. It is a separate figure. It cannot be younger than the COMMITTED figure and is older by at least the validation latency (up to 72 h for Critical, tier row 11) | A claim that the newest COMMITTED point is validated |
| INVALID | The point failed (R12.14, deadline or failed objects) | None. The previous point remains the recovery source (INV-028) | None. The age of the newest recoverable state falls back to the newest earlier COMMITTED or VALIDATED point | Any claim from the INVALID point |

Consequences:

- **"Verified within the deadline" and "backed up within the RPO" are different claims.** Only the cut age of the newest COMMITTED point supports the second.
- **"Validated recovery source within 1 hour" cannot be guaranteed by the current design.** Row 11 gives the Critical validation deadline as 72 hours from COMMITTED. A validated source can therefore be older than 1 hour by design, even if every run were instant. The documents must not say that a VALIDATED point meets the 1-hour RPO. See finding F-CG3 in section 7.
- **TRANSFERRED supports nothing.** Moving the 1-hour measurement to TRANSFERRED, or to "the end of the transfer", would be a reinterpretation of verification completion and is not done here.

## 4. For which copies is the 1-hour Critical RPO stated?

### 4.1 What the sources say

| Source | Statement | Reading |
|---|---|---|
| [Tier table row 15](../06-storage/storage-architecture.md#62-the-tier-table) | "RPO target": 24 hours, 4 hours, 1 hour (A-115, Low). One value per tier | One value. The row does not say which copy class it applies to. (Row 7 is the immutable or offline copy of the 3-2-1-1-0 model and has no RPO.) |
| Requirement 10.3 | The replica placement Policy maps each tier to a Replica count, a Failure_Domain spread, a backup requirement, retention, encryption, **RPO and RTO targets**, a validation policy, and other attributes | RPO is an attribute of the whole tier Policy. It is not assigned to Replicas or to backups |
| Requirements 12.21 to 12.23 | Target and minimum values for each 3-2-1-1-0 element, the reasons and residual risk below the full model, and the compliance state. AM-09: the table is one artifact, and 10.3 is the attribute list | They give no RPO value and do not say which copy class the RPO covers |
| Requirement 12.26 | An RPO and RTO matrix with values for each of the 13 scenarios and each topology | The matrix states RPO per scenario and topology, so a copy class is chosen per cell, not by the tier row |
| [Deployment topologies, section 3.1](../02-architecture/deployment-topologies.md) | Separate terms: Catalog RPO, Media RPO (an Original with a `Protection_Receipt` counts as protected), and Backup RPO ("the age of the newest usable Recovery_Point") | The topologies already treat Replica-based RPO and backup-based RPO as separate quantities, and use the tier row for both |
| [RPO and RTO matrix, RM-F5](./rpo-rto-matrix.md) | The runbooks quote the tier RPO for "restore from a Recovery_Point". Daily Interim_Backup (topologies DT-1 to DT-3, DT-4a, DT-4b) cannot meet 4 h or 1 h. The tier RPO is stated as reached "only where a Backup_Subsystem cadence meets it" (A-D02, A-RM06) | The matrix reads the tier RPO as applying to **backups** in the restore rows |
| RM-F6 | The off-site RPO of a burst (DT-6) and of the cloud copy (DT-7) exceeds 1 h in the high case (high 72 GB needs about 160 Mbps, the high uplink is 10 Mbps) | The matrix also reads the tier RPO as applying to the **off-site copy** |

### 4.2 Conclusion

The 1-hour Critical RPO is written **once**, per tier, and is **not partitioned by copy class** in the tier table, in Requirement 10.3 or in Requirements 12.21 to 12.23. In practice the topologies and the matrix apply it to both: to Replicas (Media RPO, through the `Protection_Receipt`) and to backups (Backup RPO, through Recovery_Points). That is a reading by the documents. It is not a decision stated in the requirements. This is recorded as the open point for alternative (e) in section 8.5.

### 4.3 What the RPO means for each copy class

| Copy class | Evidence | Meaning of the 1-hour RPO | Does step 8 apply? |
|---|---|---|---|
| Replica copies | Replica state HEALTHY after integrity verification (R10.6). A `Protection_Receipt` for an Original with a verified second Replica | Media RPO 0 once the receipt exists. Before the receipt, the burst lag of the import applies (model F3: 9.5 to 11.5 min base, 2.7 to 3.1 h high). Catalog RPO at most 5 min (A-C01) | **No.** Replicas do not pass step 8 |
| Recovery_Points | COMMITTED (backed up), VALIDATED (validated source) | The age of the cut of the newest point (section 3) | **Yes.** Step 8 sits in the path of every Recovery_Point |

Replicas protect against hardware loss. They do not protect against a deletion that propagates, ransomware that reaches the Replicas, corruption that propagates, or loss of the site. These cases depend on Recovery_Points. In the grid of the [matrix](./rpo-rto-matrix.md) they are the rows for ransomware (5), accidental deletion (6), database corruption (7), complete site loss (8) and silent corruption (12), insofar as the Replicas are also affected. A Replica RPO of 0 does not cover them. This is why the gap in section 6 matters even though Replica RPO may be met.

### 4.4 Per topology

| Topology | Backup source in the matrix | Where the 1-hour Critical RPO can come from | Does the step 8 gap apply? |
|---|---|---|---|
| DT-1 Standalone | Interim_Backup, daily | Not reachable by backup (24 h, A-DT01, RM-F5) | No. No Recovery_Point and no step 8 |
| DT-2 Single hub | Interim_Backup, daily | Not reachable by backup (24 h). Content not yet ingested is still on the Device | No |
| DT-3 Primary plus secondary | Interim_Backup, daily | Replica: Media RPO 0 with a receipt. Backup: not reachable (24 h) | No for backup, because no Backup_Subsystem is assumed |
| DT-4 PC plus NAS | 4a and 4b: daily Interim_Backup. 4c: Backup_Subsystem at the tier cadence (A-RM06) | 4a, 4b as DT-3. 4c: Recovery_Points | **Yes for 4c** |
| DT-5 Primary, secondary, backup | Backup_Subsystem at the tier cadence | Replica 0 with a receipt. Backup: Recovery_Points | **Yes.** Suits Medium, Large and Very Large (matrix section 4.1) |
| DT-6 Multi-site | Backup_Subsystem, one repository per site | As DT-5. The off-site leg adds RM-F6 | **Yes.** Suits Large and Very Large |
| DT-7 Optional cloud | Encrypted cloud Recovery_Points over the WAN | Age of the newest VALIDATED cloud point, plus upload lag (A-DT04: 35 min base, 16.0 h high for a burst) | **Yes**, and the verify read crosses the WAN (section 6.3) |

The Backup_Subsystem is the only source of a sub-24-hour backup RPO. The topologies where the 1-hour RPO could be met by backup are exactly those where the gap applies.

## 5. Method

### 5.1 The test

The step 8 re-read reads every manifest object once per run (Requirement 12.10: "every object in its manifest has been re-read"). Its duration is a lower bound of the run latency, because gathering and writing (steps 5 and 7) come before it and the commit (step 9) after it. Two tests follow.

| Test | Condition | What a result means |
|---|---|---|
| N (necessary) | `T_verify` is at most 1 h | If it fails, the age of the cut of the newest COMMITTED point is more than 1 h **at every instant**, for every cadence. The gap is certain. If it passes, the RPO is not shown to be met, because gather, write, snapshot and commit time are not included |
| S (sequential runs) | `T_verify` is at most 0.5 h | With runs one after the other, the worst age is just before the next commit, about 2 × run latency (A-CG04). `T_verify` at most 0.5 h is the least that a 1-hour worst case needs. It also ignores the other steps, so passing it is not proof |

### 5.2 The figure

```
B          = orig + db                       (F-01, F-03 of the Capacity_Model: Originals plus Catalog and AI data)
R_read     = disk_MBps x 1e6 x eta_disk      (F-10: effective disk rate, case-dependent)
T_verify   = B / R_read
```

This is the checksum-read term `B / disk` of F-17, the same derivation as [section 4.3 of the deadline proposal](./rd-05-deadline-proposal.md) and gives the same figures (its Large HT-3 base 6.95 h and high 25.8 h, Very Large HT-5 base 4.35 h and high 16.2 h are reproduced). Assumptions: A-CG01 (section 10), A-CM15, A-CM16, A-CM28, A-CM30. Units are decimal. Confidence of every figure is **Low**.

Stated limits of the figure:

- One repository copy, local, one stream, no other load. In the high case `backup_copies` is 2 (A-CM10). The figures are per copy. Two repositories on different devices can be read in parallel. Two copies on one device would double the time.
- The re-read is limited by the disk rate. The encryption rate (A-CM28) is at least the disk rate on every tier (HT-1: 150 against at most 100 MB/s), so it does not bind.
- Derived content is not in the manifest and is not counted.
- The manifest is the whole library for the scope. A Recovery_Point for a Critical-only scope is not assumed (see section 8.6).

## 6. Results

### 6.1 Reference tier of each scenario (model section 7.3)

Reference tiers (F-23): Small HT-1, Medium HT-1, Large HT-3, Very Large HT-5. Cases: low is optimistic, high is pessimistic. R is the effective read rate, `T_verify / 1 h` is the multiple of the 1-hour limit.

| Scenario | Tier | Case | B | R_read | T_verify | T_verify / 1 h | N (at most 1 h) | S (at most 0.5 h) |
|---|---|---|---|---|---|---|---|---|
| Small | HT-1 | Low | 105.1 GB | 100 MB/s | 0.29 h | 0.29 | Passes | Passes |
| Small | HT-1 | Base | 250.4 GB | 80 MB/s | 0.87 h | 0.87 | Passes | **Fails** |
| Small | HT-1 | High | 581.4 GB | 50 MB/s | 3.23 h | 3.23 | **Fails** | **Fails** |
| Medium | HT-1 | Low | 450.5 GB | 100 MB/s | 1.25 h | 1.25 | **Fails** | **Fails** |
| Medium | HT-1 | Base | 1.05 TB | 80 MB/s | 3.65 h | 3.65 | **Fails** | **Fails** |
| Medium | HT-1 | High | 2.41 TB | 50 MB/s | 13.37 h | 13.37 | **Fails** | **Fails** |
| Large | HT-3 | Low | 2.10 TB | 250 MB/s | 2.34 h | 2.34 | **Fails** | **Fails** |
| Large | HT-3 | Base | 5.01 TB | 200 MB/s | 6.95 h | 6.95 | **Fails** | **Fails** |
| Large | HT-3 | High | 11.63 TB | 125 MB/s | 25.84 h | 25.84 | **Fails** | **Fails** |
| Very Large | HT-5 | Low | 10.51 TB | 2,000 MB/s | 1.46 h | 1.46 | **Fails** | **Fails** |
| Very Large | HT-5 | Base | 25.04 TB | 1,600 MB/s | 4.35 h | 4.35 | **Fails** | **Fails** |
| Very Large | HT-5 | High | 58.14 TB | 1,000 MB/s | 16.15 h | 16.15 | **Fails** | **Fails** |

Reading the table:

- **Large and Very Large fail test N in all three cases**, on their reference tier. Very Large fails on HT-5, the fastest tier of the model. Against the full manifest re-read, the design as written cannot meet the Critical 1-hour RPO for these two libraries, in the optimistic case as well as the base and high cases. The gap is the ratio in the column `T_verify / 1 h`: 2.3, 7.0 and 25.8 times for Large; 1.5, 4.3 and 16.2 times for Very Large.
- **Medium fails test N in all three cases** on HT-1.
- **Small passes test N in the low and base cases and fails it in the high case.** It passes test S only in the low case. A pass is not proof of compliance (section 5.1).
- No case shows the RPO met. Cases that pass N have not been shown to meet the RPO. Cases that fail N are known not to meet it.

### 6.2 Other hardware tiers (Large and Very Large)

`T_verify` in hours. The reference tier is shown in bold. The tier is the repository host's disk. Values at most 1.00 are marked "ok (N)".

| Scenario | Tier | Low | Base | High |
|---|---|---|---|---|
| Large | HT-1 | 5.84 | 17.39 | 64.60 |
| Large | HT-2 | 3.89 | 11.59 | 43.06 |
| Large | **HT-3** | 2.34 | 6.95 | 25.84 |
| Large | HT-4 | 1.17 | 3.48 | 12.92 |
| Large | HT-5 | 0.29 (ok, N) | 0.87 (ok, N) | 3.23 |
| Very Large | HT-1 | 29.20 | 86.93 | 322.98 |
| Very Large | HT-2 | 19.47 | 57.96 | 215.32 |
| Very Large | HT-3 | 11.68 | 34.77 | 129.19 |
| Very Large | HT-4 | 5.84 | 17.39 | 64.60 |
| Very Large | **HT-5** | 1.46 | 4.35 | 16.15 |

Only Large on HT-5 in the low and base cases passes test N. No tier of the Capacity_Model passes it for Very Large in any case.

Effective read rate that test N needs (`B / 3600 s`), against the best tier:

| Scenario | Low | Base | High | HT-5 effective rate (low / base / high) |
|---|---|---|---|---|
| Large | 584 MB/s | 1,391 MB/s | 3,230 MB/s | 2,000 / 1,600 / 1,000 MB/s |
| Very Large | 2,920 MB/s | 6,955 MB/s | 16,149 MB/s | 2,000 / 1,600 / 1,000 MB/s |

### 6.3 Cloud repository (DT-7)

If the repository is remote, a re-read by the Backup_Subsystem crosses the WAN downlink. The model's transfer time of Originals plus Catalog over the typical WAN downlink (section 7.2) is a lower bound on `T_verify`, because the verify read cannot be faster than the bytes arrive. Low, base and high:

| Scenario | Downlink transfer of the whole manifest |
|---|---|
| Small | 28.0 min / 2.8 h / 25.8 h |
| Medium | 2.0 h / 11.7 h / 4.5 d |
| Large | 9.3 h / 2.3 d / 21.5 d |
| Very Large | 46.7 h / 11.6 d / 107.7 d |

Every figure exceeds 1 hour except the low case of Small (28.0 min). For Large and Very Large the margin is wide (9.3 hours at best). The same finding holds for a cloud repository unless the verification is done at the provider (alternative (d)).

### 6.4 Sustained load

A full re-read per run also sets the read load. At one run per hour, which a 1-hour RPO would need at least, every run reads `B` again. Base case, 24 runs per day:

| Scenario | Read per run | Read per day at hourly runs |
|---|---|---|
| Small | 250 GB | 6.0 TB |
| Medium | 1.05 TB | 25.2 TB |
| Large | 5.01 TB | 120.2 TB |
| Very Large | 25.04 TB | 600.9 TB |

For comparison the Critical scrub cadence reads each Replica once in 14 days (tier row 12). The model finds the scrub utilisation within the cap (model section 7.3). The hourly full re-read would be a second, much heavier read load on the repository disks. The model does not include it. It is not tested here.

### 6.5 Statement of the gap

| Library | Can the full re-read per run meet the Critical 1-hour RPO? |
|---|---|
| Very Large | **No**, in the low, base and high cases, on every hardware tier of the Capacity_Model (test N). Minimum shortfall: 1.46 times the limit, on HT-5, in the optimistic case |
| Large | **No** on its reference tier HT-3 in all three cases (2.3 to 25.8 times the limit). It can pass test N only on HT-5 in the low and base cases, which is not its reference tier, and it does not pass in the high case on any tier |
| Medium | **No** on its reference tier HT-1 in all three cases. It can pass test N on HT-2 in the low case (0.83 h), HT-3 in the low case (0.50 h), HT-4 in the low and base cases (0.25 h, 0.73 h) and HT-5 in all three (0.06 h, 0.18 h, 0.67 h) |
| Small | Not shown to be met. Test N passes in the low and base cases and fails in the high case on HT-1. Passing is not proof (other steps are not counted) |

The gap is a property of reading the whole manifest in every run. It does not come from the deadline value, from the tier assignment or from the Replica copies.

### 6.6 What this result does not show

- It does not show that Critical protection fails in practice. All figures are Low-confidence estimates. The throughput inputs (A-CM15, A-CM16, A-CM28) have not been measured.
- It does not include gather, write, snapshot, cut check and commit time, so it understates the run latency. The shortfall is a lower bound.
- It does not model parallel or off-host reads. A-CM30 states that the single-stream choice overstates times where parallelism exists. The model has no figure for parallel verification.
- It does not model the change volume per hour. The model has only the import burst (A-CM27) and no steady ingest rate. Alternative (a) cannot be sized from the model (section 8.1).

## 7. Findings for other documents

None of these documents is edited here. The owner of each document decides after the Reviewer's decision on section 9.

| Id | Finding | Where | Effect |
|---|---|---|---|
| F-CG1 | The full re-read cannot meet the Critical 1-hour RPO for Large and Very Large (and for Medium on its reference tier). Assumption A-RM06 says that a Backup_Subsystem run can meet the tier cadence, and that the claim for an incremental run was untested. Step 8 is not incremental | [rpo-rto-matrix.md](./rpo-rto-matrix.md) A-RM06 and the grid | The cells marked OK for DT-4c, DT-5 and DT-6 in the backup-dependent rows (scenarios 5, 6, 7, 12 and the backup part of 8) assume that the 1-hour Critical RPO is reachable by backup. For Medium, Large and Very Large that is not shown by this assessment. The code OK ("met in the base and the high case") is not supported for the Critical RPO |
| F-CG2 | The deadline proposal flags the point as O-2 and sizes against the whole manifest (B1, assumption A-B09) | [rd-05-deadline-proposal.md](./rd-05-deadline-proposal.md), sections 2, 4.2, 12 | This document supplies the arithmetic for O-2. B1 stays the sizing basis until a decision on B2 |
| F-CG3 | "Backup RPO" is defined as "the age of the newest usable Recovery_Point" (topologies section 3.1), but the DT-4c and DT-5 rows give it as "the age of the newest VALIDATED Recovery_Point". A VALIDATED point is older than its COMMITTED successor by the validation latency, up to 72 hours for Critical (tier row 11). A 1-hour RPO measured on VALIDATED age cannot be guaranteed whatever the speed of step 8 | [deployment-topologies.md](../02-architecture/deployment-topologies.md) (the DT-4 and DT-5 media RPO rows and the DT-7 row), [rpo-rto-matrix.md](./rpo-rto-matrix.md) | The measurement basis (COMMITTED or VALIDATED) needs a Reviewer decision. Section 3 shows which statement each supports. This document keeps both figures separate and does not choose |
| F-CG4 | The step 8 re-read runs for every run. At one run per hour, the sustained read load is as in section 6.4 and is not in the Capacity_Model | [capacity-performance-model.md](./capacity-performance-model.md) | The model has no verify-read figure and no steady change volume. A model extension is a candidate (not made here) |

## 8. Alternatives

> **None of these alternatives is approved, recommended or implemented.** They are documented for the Reviewer. Each one changes the meaning of VERIFIED or of an RPO, or both, and each needs an amendment before any change. Requirement 12.10 says in its text that a Recovery_Point enters VERIFIED "only after every object in its manifest has been re-read from the Backup_Repository and matched its recorded checksum". Alternatives (a), (b) and (c) therefore conflict with the wording of Requirement 12.10 and need the Reviewer to rule on that wording (the file `requirements.md` is not edited by this document).
>
> The order (a) to (e) is not a ranking. No alternative removes the need to say honestly what a COMMITTED point proves.

Arithmetic available for the alternatives: the reference-tier `T_verify` of section 6.1, the requested read rates of section 6.2, and, for scale only, one import burst of 10.5 GB (base) and 72 GB (high) (A-CM27) which a read at the rates of section 6.1 verifies in 0.88 min (HT-3, base) or 9.6 min (HT-3, high). These burst figures are not a steady change volume. The model has none.

### 8.1 Alternative (a): incremental verification

**Description.** Step 8 re-reads only the objects that are new since the last VALIDATED point. For every other manifest object it reuses a verify-read result of the repository copy, by content identity, from a VALIDATED point. The reuse rule is the one already stated for check 3 of validation (Requirement 12.12, [validation-policy section 3.3](../07-backup-recovery/validation-policy.md)): the result must come from a read of the repository copy, must be fresh under the maximum verification age of the tier (30 days for Critical), and must come from a VALIDATED point. INV-024 is the invariant that governs validation. The reuse rule itself is in Requirement 12.12 and the validation policy and not in the text of INV-024.

**Effect on the arithmetic.** `B_reread` falls from the whole manifest to the new objects. The reference-tier rates of section 6.1 verify 288 GB per hour on HT-1 (base), 720 GB on HT-3 and 5.76 TB on HT-5 (base). Whether the new objects since the last VALIDATED point fit in the RPO depends on the ingest rate and on the validation latency, because the window "since the last VALIDATED point" is at least the validation latency (up to 72 h for Critical). The Capacity_Model has no such figure.

**Architectural implications.**

- The VERIFIED guard changes from "every manifest object re-read" to "every manifest object has a matched read in this run, or a fresh reused result". The [domain-lifecycle guard](../02-architecture/domain-lifecycle.md#55-recovery_point) and the CG-06 evidence table change with it.
- **Coupling of RPO to validation health.** The set of objects "new since the last VALIDATED point" grows while validation is delayed or failing. A stalled validation therefore lengthens every later verify read and lengthens the age of the newest COMMITTED point. The RPO then depends on a second subsystem.
- The first run of a chain, and every object whose result passes the maximum verification age, needs a full read. Amortised, a Critical object is re-read about every 30 days (Large base: 5.0 TB in 30 days is about 167 GB per day).
- A presence and size check of every manifest object is cheap and could stay in step 8, so that the negative test of Requirement 12.27 (a deleted object listed in the manifest fails at VERIFIED) is kept. A silent change of bytes of a reused object is not caught until the age limit.
- Reuse requires a trusted source point. [Validation-policy section 3.4](../07-backup-recovery/validation-policy.md) already says that a failure found in a reused result discards the others from the same point.

**Invariants and documents affected.**

| Item | Effect |
|---|---|
| INV-002 | "Integrity verification succeeds" is read as a fresh result from the repository copy, not only a read in this run. The interpretation note ("backed up from VERIFIED, reported from COMMITTED") needs a restatement. The text of the invariant is not changed |
| INV-017 | The cut check item 4 ("every manifest object's re-read checksum equals its recorded checksum") must accept a reused result. Items 1 to 3 stay |
| INV-024 | Unchanged in its text. The reuse rule gains a second consumer (step 8). The validation policy's reuse rules must cover both uses |
| INV-028 | A damaged point must not replace a verified one. A reused result from a point that is later found damaged makes every point that reused it suspect |
| INV-034 | The wording of COMMITTED ("backed up, not yet validated") must say what evidence sits behind it |
| backup-architecture | Section 5.1 step 8, section 5.2 item 4, section 8 (evidence and reporting rules, rule E0) |
| domain-lifecycle 5.5 | The VERIFIED row of the guard table |
| governance-kernel CG-06 | The evidence required for the VERIFIED transition |
| validation-policy | Sections 3.3 and 4.5 (the reuse rules now serve two procedures) |
| rd-05-deadline-proposal | Option B2 and assumption A-B09 (the deadline is sized from `B_reread`, formula unchanged) |
| requirements.md | The wording of Requirement 12.10 (not edited here) |

**Evidence required before adoption.**

- A steady change-volume figure for the Library_Scenarios (the model has only the burst of A-CM27), and a benchmark of the delta verify at that volume on each hardware tier.
- A measurement of how much of the new set accumulates between validations, at the validation deadlines of row 11.
- Negative tests: an object corrupted in the repository after its last VALIDATED read, and a reused result older than the maximum age (must be re-read); an object deleted from the repository (must fail at VERIFIED); a corrupted source point.
- A property test that a result is reused only for the same content identity and only from a VALIDATED point.
- Evidence of repository-bytes decay rates (open question OQ-12 says no corruption-rate evidence exists), or an explicit statement of the exposure window to the user.

**Risks.**

- **Undetected damage for up to the maximum verification age** (30 days for Critical) on reused objects. The user sees "backed up" for a point that holds an object last read earlier.
- Feedback between validation delay and RPO (above).
- A reading of INV-002 in which "verification succeeded" does not mean "read in this run". This is a change of meaning, to be decided by the Reviewer.
- It does not help a first full run or the periodic full read, which still take `T_verify` of section 6.1.

### 8.2 Alternative (b): chunk-level or Merkle-style verification

**Description.** Objects are divided into chunks, each with a recorded checksum, and a hash tree (or the chunk list) yields a root per object or per point. Verification can compare roots, read only changed or unverified chunks, and verify chunks in parallel or resume them.

**What it does and does not do to the arithmetic.** A hash tree on its own does not reduce the bytes that must be read to show that the repository bytes still match. Objects are held by content identity (step 5), so a changed file is a new object, and a chunk structure adds little for unchanged objects. The tree reduces the read only together with reuse as in (a), and then mostly for partial reads of large objects (large videos), resumable verification and parallel verification inside one object. The bit rot of an unchanged chunk is found only by reading it. This is an analysis and not a measurement.

**Architectural implications.**

- The manifest and the Stored_Object record gain chunk checksums or a tree root. Existing objects have no chunk checksums and need one full read to obtain them.
- The restore path ([restore architecture](../07-backup-recovery/restore-and-protection-policy.md)) can use the same chunks to verify partially, which is an advantage for restore and not only for verification.
- The checksum scheme of the object model is affected. The ADR that fixes it must be located and revisited at amendment time.
- A provider-side checksum or attestation could play the role of a chunk checksum, but the provider capabilities are Unverified claims (R10.1).

**Invariants and documents affected.**

| Item | Effect |
|---|---|
| INV-002 | What "integrity verification" is (per object, per chunk, or by root) |
| INV-017 | Cut check item 4 compares roots or chunk lists instead of one checksum per object |
| INV-024 | The reuse unit becomes the chunk, and the validation report lists reused chunks. Check 3 changes |
| INV-028 | "Damaged" is now possible at the chunk level, and partial damage needs a rule |
| backup-architecture | Step 3 (manifest content), step 8, section 5.2 |
| domain-model, glossary | The Stored_Object and checksum definitions |
| validation-policy | Sections 3.3, 4.4 (strata by object size) |
| storage-architecture and replication documents | If the Replica checksum is also changed, the scrub and repair rules |

**Evidence required before adoption.**

- Hashing throughput per hardware tier against the disk rate (the CPU cost on HT-1 and HT-3).
- Storage overhead of the tree measured at the proposed chunk size for each Library_Scenario.
- Tests that one flipped bit in one chunk of one object is found, that a root mismatch is reported to the right object, and that the migration of existing objects works.
- A comparison with (a) on a real workload, to show the gain beyond (a).

**Risks.** New format and migration. A new component with its own failure modes. Little gain over (a) for immutable, content-addressed objects. It does not address the risk of reusing old evidence.

### 8.3 Alternative (c): sampled verification at VERIFIED, full verification deferred to VALIDATED

**Description.** Step 8 re-reads a sample of the manifest objects, plus a presence and size check of all objects. The full checksum read of every object moves to check 3 of validation, which already reads every manifest object that has no fresh result (validation-policy section 3.3 item 4). The sampling plan could follow the method of Requirement 12.13 (illustrative formula, assumptions of independent corruption and uniform random selection).

**What it does to the arithmetic.** The VERIFIED read falls to the sample. The full read does not disappear: it moves to the validation window. Full manifest re-read times from section 6.1 compared with the Critical validation deadline of 72 hours: Large high 25.8 h on HT-3, Very Large high 16.2 h on HT-5, both inside. Very Large high on HT-3 (129 h) or on HT-2 (215 h) would not be, and a Large library on HT-1 high (64.6 h) is close. The validation also has its own work (restore sample, catalog restore).

**Architectural implications.**

- COMMITTED, and so "backed up", would be reached with only sampled evidence for the bytes. A bad object found at VALIDATED later makes the point INVALID after the product showed "backed up". The sampled detection probability is a probability of finding a corruption rate, not a guarantee that a given object is intact (n = 299 objects detects a 1% rate with 95% probability, not one bad object).
- Presence and size checks keep the negative test of Requirement 12.27 for a deleted object. They do not keep detection of a single corrupt object.
- The label of COMMITTED must say how it was verified, or the claim "backed up" is weaker than INV-002 reads today.

**Invariants and documents affected.**

| Item | Effect |
|---|---|
| INV-002 | The condition "integrity verification succeeds" is met by a sample. This is a weaker reading and needs an explicit amendment |
| INV-017 | Cut check item 4 applies to the sample only at VERIFIED, and to every object at VALIDATED |
| INV-024 | Check 3 is no longer a reuse check only. It is the only full read of the new objects |
| INV-028 | The window in which a damaged point looks backed up is the validation latency |
| INV-034 | The reporting of COMMITTED and VALIDATED needs a statement of the evidence level |
| backup-architecture | Step 8, section 5.2, section 8 (reporting rules, rule E0) |
| domain-lifecycle 5.5, CG-06 | The VERIFIED guard and its evidence |
| validation-policy | Sections 3.3, 4 (sampling plan applies to two places), 5 (per-tier deadlines must cover the full read) |
| requirements.md | The wording of Requirement 12.10 |

**Evidence required before adoption.**

- Corruption-rate evidence for repositories (none exists, OQ-12) and the sampling parameters per tier for the VERIFIED sample.
- A fault-injection test: one corrupt object among N, with the detection probability measured at VERIFIED and at VALIDATED.
- A benchmark that the full read at VALIDATED finishes inside the validation deadline for each tier, scenario and case.
- A user-facing wording test for COMMITTED that does not claim more than the evidence.

**Risks.**

- It moves the same read from one state to the next. It does not remove the capacity gap of the full read. It moves it to the validation deadline.
- It weakens what COMMITTED proves, and the RPO statement of section 3 would rest on weaker evidence. It is the alternative most likely to be read as a silent weakening if the wording is not changed.
- The product may show "backed up" for a point that is later found bad.

### 8.4 Alternative (d): parallel or off-host verification

**Description.** The re-read is spread over several disks or hosts, or done on a different host from the writer, or at the provider (for a cloud repository).

**Effect on the arithmetic.** The number of read paths of the reference-tier rate needed for test N, rounded up from section 6.1:

| Scenario | Tier | Low | Base | High |
|---|---|---|---|---|
| Large | HT-3 | 3 | 7 | 26 |
| Very Large | HT-5 | 2 | 5 | 17 |

(Values are `ceil(T_verify / 1 h)` read paths of equal rate, assuming linear scaling and no other limit.) These values equal the requested rate of section 6.2 divided by the rate of one reference tier. The Capacity_Model assumption A-CM30 states that the one-stream choice overstates times where parallelism exists, but the model has no figure for the scaling. A single disk is a physical limit. Parallelism helps only if the repository volume consists of several disks or hosts.

**Architectural implications.**

- A verifier on another host needs the read-only backup reader credential (backup-architecture section 4.1, three credential classes). The verifier can then not delete, but it becomes a new party whose statement "matched" is evidence for CG-06.
- The authority of the evidence: who signs the VERIFIED evidence, and how the Backup_Subsystem trusts it. A lying or faulty verifier would create a false VERIFIED.
- Clock and deadline: the deadline runs on the repository host clock with the monotonic check (backup-architecture section 11). An off-host verifier needs a shared time rule.
- For a cloud repository, verification at the provider needs a provider capability that is an Unverified claim until a Research_Source confirms it (R10.1). The egress or read cost of re-reading in the cloud is not modelled.
- It does not reduce the read load of section 6.4. It spreads it.

**Invariants and documents affected.**

| Item | Effect |
|---|---|
| INV-002 | Verification is by a party other than the writer, which makes the evidence independent. This helps the invariant |
| INV-017 | The cut check can run off-host. The Consistent_Cut definition is unchanged |
| INV-024 | Unchanged. If validation also moves off-host, its isolated-location rules apply |
| INV-028 | Unchanged. A faulty verifier must not invalidate or replace points |
| INV-027 | The verifier credential must be read-only, so that the repository stays not deletable |
| backup-architecture | Step 8, section 4.1 (credentials), section 11 (clock) |
| governance-kernel CG-06 | Evidence source and authentication |
| capacity-performance-model | A verify-read figure and a parallel-scaling input |
| deployment-topologies | The hardware needed per topology (HT-1 users cannot add read paths) |
| rd-05-deadline-proposal | `R_read` in the formula |

**Evidence required before adoption.**

- Benchmarks of read scaling on the repository classes of the topologies (USB disk, NAS array, cloud object store).
- A threat analysis of the verifier role and a test that a verifier without write or delete rights cannot damage the repository (INV-027).
- Tests of verifier failure, partial failure and false positive and false negative reports.
- Cost and energy figures for the sustained read load (section 6.4).

**Risks.** Hardware cost, and no help for single-disk repositories (HT-1, the reference tier of Small and Medium). A new trusted party. Read load of 120 TB per day (Large base, hourly runs) on disks and, for cloud, on egress cost. For Very Large high, 17 equal read paths are needed, which is outside the home setups of the topologies.

### 8.5 Alternative (e): changing which RPO applies to which copy

**Description.** The 1-hour Critical RPO is stated for Replica copies only (Media RPO through the `Protection_Receipt`), and Recovery_Points get a different RPO or a cadence. Or the tier row 15 is split into a Replica RPO and a Backup RPO. This is a change of the tier table and of the promise to the user, not a technical measure.

**Effect on the arithmetic.** None on `T_verify`. It changes the target the figures are compared with. Section 6.1 gives the shortest Backup RPO the full re-read supports: not less than the `T_verify` of the reference tier, and about twice that with sequential runs (A-CG04). For example, Large base on HT-3: a Backup RPO of at least 6.95 h at best and about 14 h with sequential runs, before gather and write. A value is not proposed here.

**Architectural implications.**

- Tier table row 15 (and A-115) gets a second dimension, or a note, and Requirement 10.3 needs a reading that says whether RPO is per copy class.
- The protection view must say which RPO each statement refers to, so that "1 hour" is not read as covering deletion, ransomware or site loss.
- Compliance (R12.23, INV-025: "fully protected only at policy target") needs to say whether the Backup RPO is part of the target.
- It does not make the Critical backup safer. It changes what is promised.

**Invariants and documents affected.**

| Item | Effect |
|---|---|
| INV-002, INV-017, INV-024, INV-028 | None in their text. The capacity gap is removed from the Critical claim by changing the claim and not the mechanism |
| INV-025 | The target against which "fully protected" is derived |
| INV-034 | Unchanged |
| storage-architecture | Tier table row 15, A-115, and the reasons table of section 6.2 (R12.22: a minimum below the model needs a reason and a residual risk) |
| deployment-topologies | Sections 3.1 and the RPO rows of every topology, A-DT01 |
| rpo-rto-matrix | Every RPO cell, RM-F5, RM-F6, RM-F7, A-RM06 |
| runbooks | A-D02 and the "expected RPO" of every runbook |
| validation-policy, backup-architecture | The cadence text, section 3 item 5 |
| risk-register | RK-T05 and the entry for this gap (a candidate, not created here) |
| requirements.md | Requirement 10.3 and the reading of 12.21 to 12.26 (not edited here) |

**Evidence required before adoption.**

- The Reviewer's decision, recorded as an amendment, with the reason and the residual risk (as R12.22 does for a minimum below the model).
- The shortest backup RPO per scenario that measured throughput supports, from the benchmark of the backup (the model's figures are estimates).
- A user-need statement for Critical assets in the backup-dependent scenarios (ransomware, deletion, site loss).
- Corresponding changes to all documents named above, each checked by the consistency review.

**Risks.**

- It lowers the promise for exactly the scenarios where Replicas fail (section 4.3). This is the main risk, and why it is a decision for the Reviewer and not for the Author.
- It could be done by wording and not by amendment. That would be a silent weakening. This document does not do it.
- It may suggest that the gap is closed. The mechanism still cannot meet 1 hour.

### 8.6 Observation, not an analysed alternative: a Critical-only scope

The Consistent_Cut request is made for a scope (step 1). Whether a Recovery_Point may have a Critical-only scope is not decided in the documents, so it is not one of the alternatives (a) to (e) and is not analysed. For scale only, the full re-read of a Critical-only scope (Critical Originals plus the whole Catalog and AI data, `orig × share_crit + db`) on the reference tier has these `T_verify`, low / base / high:

| Scenario | Tier | B (low / base / high) | T_verify (low / base / high) |
|---|---|---|---|
| Small | HT-1 | 2.2 / 12.9 / 88.4 GB | 0.006 / 0.045 / 0.49 h |
| Medium | HT-1 | 9.5 / 54.1 / 365.9 GB | 0.027 / 0.19 / 2.03 h |
| Large | HT-3 | 44.3 / 257.3 / 1,767 GB | 0.049 / 0.36 / 3.93 h |
| Very Large | HT-5 | 221.5 / 1,286.6 / 8,835.6 GB | 0.031 / 0.22 / 2.45 h |

The high case still exceeds 1 hour for Medium, Large and Very Large, because the Critical share of the high case is 15% of Original bytes (A-CM12). This table does not show that a Critical-only scope is allowed, and does not show that the RPO would be met.

### 8.7 Evaluation: criteria, grades and the graded matrix

> **No alternative is adopted, recommended or approved here. AM-16 stays unadopted. The Critical 1-hour RPO concern stays OPEN.** Grades are qualitative and are not summed. A sum would hide that one failed criterion (for example "weakens what COMMITTED proves") is not offset by a good grade elsewhere.
>
> **The Reviewer has said not to weaken the RPO.** Nothing in this section redefines verification completion as RPO compliance. Reaching VERIFIED, COMMITTED or VALIDATED, in time or not, is not evidence that the 1-hour RPO is met (section 3).

Baseline for every comparison: the current step 8, which re-reads every manifest object once per run (sections 6.1 and 6.5).

**Grades.**

| Grade | Meaning |
|---|---|
| OK | Equal to the baseline or better on this criterion, for the reason given in the prose |
| COND | Equal or better only if a stated condition holds. The condition is not measured |
| WEAK | Worse than the baseline: it weakens a statement, adds an exposure window or adds a new trusted party |
| UNK | Cannot be graded from the Capacity_Model or from the documents. The inputs needed are listed in section 8.9 |

**Matrix.** `T_verify` effect is the effect on the verify-read time of section 6.1. It is not RPO compliance.

| Criterion | (a) Incremental | (b) Chunk or Merkle | (c) Sampled at VERIFIED, full at VALIDATED | (d) Parallel or off-host | (e) Change which RPO applies to which copy |
|---|---|---|---|---|---|
| R12.10 compliance class (8.8) | **Amendment** | **Reading** if every chunk of every object is read. **Amendment** if reads are reduced | **Amendment** | **Literal** for parallel reads by the Backup_Subsystem. **Reading** for an off-host or provider-side verifier | **Literal** for 12.10 (not touched). **Amendment** for the RPO attribution (10.3, 12.26, tier row 15) |
| COMMITTED semantics | WEAK | COND | WEAK | OK | OK for the mechanism, WEAK for the promise |
| VALIDATED semantics | COND | COND | WEAK | OK | OK |
| Data integrity (undetected corruption) | COND | COND | WEAK | OK for parallel, COND for off-host | OK for the mechanism |
| Recovery correctness | COND | COND | WEAK | OK for parallel, COND for off-host | OK |
| Implementation complexity | COND | WEAK | COND | WEAK | OK technically, WEAK in governance |
| Storage overhead | UNK | UNK | OK | OK | OK |
| Network overhead | OK | OK | OK at VERIFIED, load moves to VALIDATED | WEAK | OK |
| Failure behavior | COND | COND | COND | WEAK | OK |
| Verifiability and acceptance evidence | COND | COND | COND | COND | OK for tests, WEAK as evidence of protection |
| Effect on the Critical 1-hour RPO for Large and Very Large | COND (change volume unmeasured) | None by itself | COND (the full read moves, the gap does not close) | COND (needs the paths of 8.9) | **None**: the mechanism still cannot meet 1 hour. The target changes |
| Touches INV-002, INV-017, INV-024, INV-028, INV-034 (8.10) | 002, 017, 024, 028, 034 | 002, 017, 024, 028 | 002, 017, 024, 028, 034 | 002, 017 (helps), 028, 027 | 025 (derivation), 034 (wording). The five named invariants are unchanged in text |

### 8.8 Requirement 12.10 and the compliance class of each alternative

Requirement 12.10, quoted from [requirements.md](../../.kiro/specs/personal-media-ecosystem/requirements.md) (line 277):

> "THE Recovery_Point SHALL enter VERIFIED only after every object in its manifest has been re-read from the Backup_Repository and matched its recorded checksum, and the manifest and catalog snapshot form a Consistent_Cut."

Three words decide the classes: **every** object, **re-read** (a read of the repository copy, which the text does not limit to this run, the same run or a given host), and **its recorded checksum** (one recorded value per object). Requirement 12.12 shows that the requirements know how to allow reuse. It says "reusing results by content identity from earlier VALIDATED Recovery_Points" for the validation check. 12.10 has no such wording.

Classes: **literal** means the alternative complies with the text as written. **Reading** means it complies only if the Reviewer rules that a stated interpretation of the words is intended, and no text changes. **Amendment** means it conflicts with the text, and the text would have to change.

| Alt | Class | Reason |
|---|---|---|
| (a) | **Amendment** | An object whose result is reused is not "re-read" for this Recovery_Point. A reading that "re-read" means "has a fresh read result from any run" would make "every ... has been re-read" mean something that 12.12 says separately and explicitly. That reading is strained, so this document classes it as an amendment |
| (b) | **Reading** (full chunk read), **Amendment** (reduced read) | If every chunk of every object is read and each matches, the object was re-read. The reading needed is that "its recorded checksum" may be a chunk list or tree root. If chunks are skipped through reuse or sampling, the class is that of (a) or (c) |
| (c) | **Amendment** | Only a sample is re-read at VERIFIED. "Every object" is not met. The full read moves to VALIDATED, so the sentence would have to say that VERIFIED needs a sample plus a presence and size check |
| (d) | **Literal** for parallel reads by the Backup_Subsystem on several disks or hosts it controls. **Reading** for an off-host verifier (is a read by another party "re-read from the Backup_Repository" by the Recovery_Point's owner?) and for provider-side verification (a provider attestation is not a re-read) | The text does not say which host reads or how many streams. Provider capabilities are Unverified claims (R10.1) |
| (e) | **Literal** (12.10 is not touched) and **Amendment** for the RPO attribution | It changes Requirement 10.3 (RPO as an attribute of the tier Policy), the reading of 12.21 to 12.26, and tier row 15 and A-115. Section 8.11 treats it |

### 8.9 Evaluation by criterion

#### 8.9.1 COMMITTED and VALIDATED semantics

What each state may claim today (section 3): COMMITTED supports "backed up, not yet validated" (R12.11, INV-002 note), and VALIDATED supports "validated recovery source" (R12.12, R12.17, INV-024, INV-034). The table gives what each alternative would change.

| Alt | What COMMITTED may then claim | What VALIDATED may then claim | What changes |
|---|---|---|---|
| (a) | "Backed up", but some manifest bytes were last read in an earlier run, up to the maximum verification age (30 days for Critical) | Unchanged in words. Check 3 of validation and step 8 now draw on the same stored results, so the two are no longer independent evidence of the same bytes | The word "backed up" rests on older reads for the reused objects. A statement of the evidence age has to appear in the report (INV-034 wording) |
| (b) | Unchanged if every chunk is read. Else as (a) | As (a) if chunk results are reused | The checksum unit. Partial damage becomes possible and needs a state for it |
| (c) | "Backed up" on sampled evidence. This is the largest weakening of what COMMITTED proves | "Validated" would also be the first full read of the new bytes. A point can be shown to the user as backed up, then become INVALID at VALIDATED (up to 72 hours later for Critical) | The meaning of "backed up" falls from "every object re-read" to "a sample re-read". The user-visible claim must say so, or the product claims more than it knows |
| (d) | Unchanged | Unchanged | Who produces the evidence for off-host verification. For parallel reads, nothing |
| (e) | Unchanged | Unchanged | The meaning of "within RPO" for the user. Section 8.11 |

No alternative lets COMMITTED or VALIDATED be reported earlier than the evidence for it exists (R12.8). None changes the rule that only VALIDATED supports "validated" (INV-034).

#### 8.9.2 Data integrity: what undetected-corruption probability each leaves

No corruption-rate evidence exists (open question OQ-12). This document therefore gives **no probability of corruption per byte, per object or per month**. It states the window in which a corruption is not looked for, and, for sampling, the detection chance under the sampling assumptions of Requirement 12.13 (independent corruption, uniform random selection), which are assumptions and are not tested.

| Alt | What is left undetected at VERIFIED | For how long | What can be said as a number |
|---|---|---|---|
| Baseline | A change of the repository bytes between the write and the re-read is detected. A change after the re-read is not detected until the next read of that object | Until the next read of that object (the re-read of the next run, or a restore) | None |
| (a) | A reused object whose repository bytes changed after its last read | Up to the maximum verification age of the tier, 30 days for Critical (R12.12), and longer if the age rule is not enforced | None. The probability depends on the repository decay rate, which has no evidence |
| (b) | As (a) for chunks that are not read. For chunks that are read, as the baseline | As (a) | None |
| (c) | Any corrupt object that the sample does not contain | Until the full read at VALIDATED completes: up to the validation latency (72 hours for Critical, tier row 11) | If objects are N and the sample is n, and one object is corrupt, the chance that the sample misses it is `1 − n/N`. With n = 299 and N equal to the asset count (a lower-bound stand-in, the manifest object count is not in the model): Large `1 − 299/210,000` = 99.86% missed, Very Large `1 − 299/1,050,000` = 99.97% missed. Under a 1% independent corruption rate, `0.99^299` = 4.9% missed (the formula of 12.13, assumptions untested) |
| (d), parallel | As the baseline | As the baseline | None |
| (d), off-host or provider | As the baseline, plus a **false VERIFIED** if the verifier errs or lies | Until a later read corrects it | None |
| (e) | As the baseline | As the baseline | None |

Reading: (a), (b) and (c) add an exposure window that the baseline does not have. Only (c) adds one that is short (hours to 72 h) and bounded by a procedure already required. (a) and (b) add a window of weeks. (d) and (e) add none, except that an off-host verifier adds a trust risk.

#### 8.9.3 Recovery correctness: could a point reach VERIFIED or COMMITTED and still fail restore?

**Yes, under the baseline too.** VERIFIED means that every object matched its recorded checksum and the cut check passed. It does not mean that the restore path, the key, the decryption, the catalog restore or the reference checks work. INV-024's rationale says that checksums alone do not show recoverability, and this is why VALIDATED exists. The alternatives change the extra ways to fail:

| Alt | Ways a point at VERIFIED or COMMITTED can still fail restore, beyond the baseline |
|---|---|
| (a) | A reused object has changed since its last read. The restore of that object fails its checksum. The first read that finds it is the next full read or the restore itself |
| (b) | A chunk that was not read is bad. A root or tree that is stale or wrongly computed makes a good object fail or a bad object pass. Existing objects without chunk records must be read once |
| (c) | Any unsampled corrupt object. It is found at VALIDATED or at restore, whichever comes first |
| (d) | A verifier that reads through another path (cache, mirror, provider) and reports a match for bytes the restore path would not get |
| (e) | None added |

None of the alternatives makes a COMMITTED point restorable by itself. Restorability is shown only at VALIDATED (INV-024), and an emergency restore from a COMMITTED point stays labelled unvalidated (INV-034, FF-034).

#### 8.9.4 Implementation complexity

| Alt | Assessment | Main costs |
|---|---|---|
| (a) | COND. Medium | A store of verify results keyed by content identity and source point. A reuse rule shared by step 8 and check 3 of validation. A rule for what happens to results from a point later found damaged. Age enforcement |
| (b) | WEAK. High | A new object and manifest format. A migration of every existing object (one full read each). Hashing cost per tier. New tests for partial damage |
| (c) | COND. Medium-low in code, high in wording | A sampling plan at VERIFIED, a presence and size check, and a full read in validation. The user-facing wording and the "VERIFIED then INVALID" path |
| (d) | WEAK. Medium to high | Parallel read scheduling, or a verifier role with its own credential, attestation and clock rule. Hardware that the topologies do not assume |
| (e) | Low in code, high in governance | An amendment and edits to every document that quotes the RPO (the list in 8.5) |

#### 8.9.5 Storage and network overhead (Capacity_Model, read-only)

The model was run read-only with `python -B` (import of `storage` and `rates`, no file written). The model **has no** verify-read figure, no steady change volume, no object count (only assets), no chunk size, no digest size, no verify-result record size, no sample fraction, no parallel-scaling figure and no verifier link. Where a figure needs one of these, it is listed in the "Inputs needed" column and **no figure is invented**.

Base arithmetic on the reference tiers (`B = orig + db`, `R = disk × eta_disk`, `T = B / R`), reproduced from the model:

| Library | Case | Assets | B | R (MB/s) | T_verify = B / R | Paths for T ≤ 1 h: ceil(T / 1 h) | Paths for T ≤ 0.5 h: ceil(T / 0.5 h) | Read per path per hour, R × 3,600 s | One import burst (A-CM27) | Burst time at R |
|---|---|---|---|---|---|---|---|---|---|---|
| Large, HT-3 | Low | 210,000 | 2.102 TB | 250 | 2.34 h | 3 | 5 | 900 GB | 1.35 GB | 5.4 s |
| Large, HT-3 | Base | 210,000 | 5.007 TB | 200 | 6.95 h | 7 | 14 | 720 GB | 10.5 GB | 52.5 s |
| Large, HT-3 | High | 210,000 | 11.627 TB | 125 | 25.84 h | 26 | 52 | 450 GB | 72 GB | 576 s |
| Very Large, HT-5 | Low | 1,050,000 | 10.511 TB | 2,000 | 1.46 h | 2 | 3 | 7.2 TB | 1.35 GB | 0.7 s |
| Very Large, HT-5 | Base | 1,050,000 | 25.037 TB | 1,600 | 4.35 h | 5 | 9 | 5.76 TB | 10.5 GB | 6.6 s |
| Very Large, HT-5 | High | 1,050,000 | 58.136 TB | 1,000 | 16.15 h | 17 | 33 | 3.6 TB | 72 GB | 72 s |

Example of the arithmetic: Large base, `B / R` = 5.007e12 B / (250e6 × 0.8 = 200e6 B/s) = 25,035 s = 6.95 h. The burst is `500 × 5 MB + 20 × 400 MB` = 10.5 GB, and 10.5e9 / 200e6 = 52.5 s. Paths: ceil(6.95) = 7. The burst is one import and is **not** a steady change volume. It is shown only to give a scale.

| Alt | Storage overhead | Network overhead | Inputs needed |
|---|---|---|---|
| (a) | One verify-result record per object. Count at least the assets (210,000 for Large, 1,050,000 for Very Large). Bytes per record: not in the model. The Catalog row is 4, 8 or 16 KB per asset (A-CM06), which is a different thing | The re-read falls from `B` to the new objects. Local: no network. For a cloud repository (DT-7), the burst of 10.5 GB over the base downlink of 200 Mbps takes 10.5e9 / 25e6 = 420 s, against 2.3 d (Large) or 11.6 d (Very Large) for the whole manifest (section 6.3). Low: 1.35 GB at 500 Mbps = 21.6 s. High: 72 GB at 50 Mbps = 11,520 s = 3.2 h | Steady change volume per hour. Verify-result record size. Share of objects past the age limit at any time |
| (b) | Chunk checksums or tree: `(B / chunk size) × digest size`, plus interior nodes. Not computable: chunk size and digest size are not in the model | As (a) for the part that is reused. No reduction for the part that is read | Chunk size, digest size, share of large objects, hashing rate per tier against the disk rate (the model has an encryption rate per tier, A-CM28, and no hashing rate) |
| (c) | None at VERIFIED | The VERIFIED read falls from `B` to `f × B` plus metadata operations on every object, where `f` is the sampled byte share. The model has no `f` and no metadata-operation rate. The full read (`T_verify` above) moves to VALIDATED. Against the 72 h Critical validation deadline: Large high 25.84 h (HT-3), Very Large high 16.15 h (HT-5), and Large HT-1 high 64.60 h and Very Large HT-4 high 64.60 h leave 7.4 h for restore sampling, catalog restore and queueing. Very Large HT-3 high (129.19 h) and HT-2 high (215.32 h) do not fit (section 6.2) | Sampled byte share per tier. Metadata-operation rate. Validation time without the full read |
| (d) | None for parallel reads on the disks that hold the repository. A second repository copy exists only in the high case (A-CM10: `backup_copies` 2). Per-copy repository size, from the model: Large 2.12 / 5.18 / 12.88 TB, Very Large 10.62 / 25.89 / 64.38 TB | Not reduced. It is spread. Off-host over one 10 Gbps link: 10e9/8 × eta_net = 1,175 / 1,062.5 / 812.5 MB/s (low / base / high). Rate that test N needs (section 6.2): Large 584 / 1,391 / 3,230 MB/s, Very Large 2,920 / 6,955 / 16,149 MB/s. One link passes test N only for Large low (584 ≤ 1,175). It fails Large base (1,391 > 1,062.5), Large high and Very Large in all cases. Several links or a verifier at each repository host are needed | Parallel scaling on real repositories. Verifier placement and link. Egress cost for a cloud repository |
| (e) | None | None | Not applicable to overhead |

Reading: only (a) and (c) reduce the bytes read per run, and (d) reduces the time but not the bytes. None is shown here to fit the 1-hour RPO, because the inputs that decide it are not in the model.

#### 8.9.6 Failure behavior: partial failure, crash, stale worker

The [run-liveness proposal](./rd-05-run-liveness-proposal.md) is a proposal and is not adopted. This section reads its terms (an Ended run needs one RunTerminated entry, section 3.1; terminal events, section 5; epoch and fencing of stale workers, section 8; crash recovery and the classification of an orphaned partial point, section 9; the case where termination cannot be established, section 10). It also reads the findings LF-3 (fencing without breaking credential isolation) and LF-5 (a run that terminates while VERIFIED).

| Alt | Partial failure | Crash | Stale worker | Link to the proposal |
|---|---|---|---|---|
| (a) | A failure while writing the new results leaves some objects without a result. The point must not reach VERIFIED. Results of a failed run must not be reused as if they came from a VALIDATED point | The result store must be updated atomically with the VERIFIED evidence, or the crash leaves a point with reused results that are not recorded. A crash after VERIFIED and before COMMITTED is LF-5 | A stale worker that writes a result for an object must not make it count. The result needs the run fence token (`lineage_epoch`, `run_seq`) so that a late write is rejected (section 8.1 and 8.2 of the proposal) | The reuse store is a new writer of evidence. It needs the same fence rule. A reused result from a point later found damaged makes every point that used it suspect (8.1 above) |
| (b) | A chunk that fails leaves the object partly verified. A rule is needed: the object fails and the point stays below VERIFIED | As (a). A resumable chunk verify keeps progress across a crash, which is an advantage if the progress record is itself fenced | As (a) | As (a). Resume state must carry the fence token |
| (c) | A failure in the sample stops the point at TRANSFERRED. A failure in the full read at VALIDATED makes a COMMITTED point INVALID after it was reported as backed up. INV-028: the previous VALIDATED point stays | A crash between COMMITTED and VALIDATED leaves a COMMITTED point with an incomplete full read. The restart must resume or repeat it | A stale validation worker must not mark the point VALIDATED. The same fence rule | The window "COMMITTED, full read unfinished" is a new interim state that the proposal's classification of orphaned points (section 9.3) does not cover. It would need a row |
| (d) | One of N readers fails: the point stays below VERIFIED, and the others' work is kept or repeated by rule. An off-host verifier that times out gives no evidence | A crash of the verifier is a worker crash. The run waits for the lease to expire (the `L + E` wait of the proposal) | An off-host verifier is a second worker. It needs its own lease and the fence token, or its "matched" report can arrive after the run was fenced | Directly the proposal's case LF-3: the verifier has a read-only credential (INV-027) so a stale verifier cannot damage the repository, but a late report of VERIFIED must still be rejected by the evidence rule |
| (e) | Unchanged | Unchanged | Unchanged | No new failure mode. The gap in protection is a longer RPO, not a new failure path |

None of the alternatives may let a failed or stale run replace the previous VALIDATED point (INV-028, FF-028).

#### 8.9.7 Verifiability and acceptance evidence

Evidence that would have to exist before any alternative could be accepted. None of these tests exists yet for the alternatives.

| Alt | Tests | Benchmarks | Invariants and fitness functions |
|---|---|---|---|
| (a) | A property test that a result is reused only for the same content identity, from a VALIDATED point and under the age limit. A negative test of an object corrupted after its last read (must be caught at the age limit at the latest). A deleted-object test (FF-017 still fails the point). A test that a result from a damaged point is discarded | Delta verify at the steady change volume of each scenario and hardware tier. The share of new objects that accumulate between validations | FF-002 (backed-up status from VERIFIED), FF-017 (missing object fails at VERIFIED), FF-024, FF-028, FF-034 re-read with the new meaning of "verified" |
| (b) | A one-bit flip in one chunk is found and reported on the right object. A root mismatch test. A migration test for existing objects | Hashing throughput per tier. Tree size at the chosen chunk size for each scenario. Gain over (a) | FF-002, FF-017, FF-024 and FF-028 as above |
| (c) | A fault injection of one corrupt object among N, with detection measured at VERIFIED and at VALIDATED. A test that "backed up" is never shown without the evidence level. A VERIFIED-then-INVALID path test | Full read at VALIDATED inside the tier deadline, for each scenario, tier and case | FF-002, FF-017, FF-024, FF-034. The wording test of FF-034 becomes critical |
| (d) | Read scaling on the repository classes. A test that a verifier without write or delete rights cannot damage the repository (FF-027). Tests of verifier failure and of false reports | Scaling curve on a USB disk, a NAS array and a cloud store. Sustained read load (section 6.4) | FF-017, FF-027, FF-028 |
| (e) | A test that the protection view names which RPO each statement refers to (derivation in INV-025, FF-025). A document consistency check of every cell that quotes the RPO | Measured shortest backup RPO per scenario | FF-025, FF-034. The named five are not changed |

The tests of the invariants INV-002, INV-017, INV-024, INV-028 and INV-034 are those of FF-002, FF-017, FF-024, FF-028 and FF-034 in the [fitness functions](../03-governance/fitness-functions.md). They must still fail an unsound point under every alternative.

### 8.10 Invariants touched

| Invariant | Statement (from invariants.yaml) | (a) | (b) | (c) | (d) | (e) |
|---|---|---|---|---|---|---|
| INV-002 | An asset cannot be marked backed up before integrity verification succeeds | Meaning of "succeeds" (fresh or reused) | Unit of verification | **Weakened** if only a sample passes | Unchanged. Independent evidence helps | Unchanged |
| INV-017 | A backup recovery point must preserve consistent relationships between media objects and catalog metadata | Item 4 of the cut check accepts reused results | Compares roots or chunk lists | Item 4 applies to the sample at VERIFIED | Unchanged. The cut check can run off-host | Unchanged |
| INV-024 | A recovery point cannot be marked valid until restore validation succeeds | Reuse rule gets a second consumer | Reuse unit is a chunk | Check 3 is the only full read | Unchanged | Unchanged |
| INV-028 | A damaged or incomplete backup snapshot must not replace a previously verified recovery point | Damaged-source rule | Partial damage rule | Window for a damaged point to look backed up | Unchanged. A faulty verifier must not invalidate or replace points | Unchanged |
| INV-034 | "Validated" only for state VALIDATED (see fitness function FF-034) | Wording of the evidence age | Unchanged | Wording of COMMITTED must state the evidence level | Unchanged | The claim must say which RPO |

### 8.11 Alternative (e): what an RPO attribution amendment would mean

(e) is recorded **only as an option**. **The Reviewer has said not to weaken the RPO.** This document does not propose it, does not draft its wording and does not treat it as a way to close the gap.

What the amendment would be: a change to tier row 15 and A-115, and to the reading of Requirement 10.3, so that the 1-hour Critical RPO applies to some copy classes (for example Replicas through the `Protection_Receipt`) and a different, longer figure or a cadence applies to Recovery_Points. The shortest Backup RPO the current full re-read supports, from section 6.1, is no better than `T_verify` of the reference tier (Large base 6.95 h, Very Large base 4.35 h), and about twice that with sequential runs (A-CG04), before gather, write and commit.

What it would mean:

- **It weakens or reinterprets the RPO unless the Reviewer approves it.** The stated promise for Critical assets in the backup-dependent scenarios (ransomware, accidental deletion, database corruption, site loss, silent corruption; section 4.3) would become longer than 1 hour for backup, while a Replica RPO of 0 does not protect against these cases.
- **It does not change the mechanism.** The full re-read still cannot meet 1 hour. The gap would not be closed. It would be moved out of the claim.
- **It can be done silently by wording.** That is the main risk. Any change of wording of the RPO in a document, without an amendment-log entry and a Reviewer decision, is the weakening that is not allowed (Requirement 17.10 requires a recorded change).

Status: **not adopted, not recommended, and contrary to the Reviewer's stated direction**. Kept here so that the decision list in section 9 is complete.

### 8.12 Combined view: Large and Very Large, low, base and high

Question: which combination of the alternatives, if any, could satisfy the Critical 1-hour RPO for Large and Very Large libraries, and what would remain unsatisfied?

"Satisfy" is tested only for the verify read (tests N and S of section 5.1) because no other step is in the model. A pass is **not** proof of RPO compliance.

Percent figures below use these inputs and nothing else: one burst per hour as a scale (not a steady rate), `T_verify` of section 6.1, and a 30-day maximum verification age (720 h, R12.12).

| Library | Case | (d) alone, literal: paths for N (≤ 1 h) / S (≤ 0.5 h) | (a) with (d), one path: read per hour against one burst | Periodic full read, fraction of one path's time over 30 days: T_verify / 720 h | (c) with (a): what moves |
|---|---|---|---|---|---|
| Large | Low | 3 / 5 | 900 GB per hour against 1.35 GB (0.15%) | 2.34 / 720 = 0.33% | The full read of 2.34 h moves to VALIDATED |
| Large | Base | 7 / 14 | 720 GB against 10.5 GB (1.5%) | 6.95 / 720 = 0.97% | 6.95 h moves |
| Large | High | 26 / 52 | 450 GB against 72 GB (16.0%) | 25.84 / 720 = 3.6% | 25.84 h moves |
| Very Large | Low | 2 / 3 | 7.2 TB against 1.35 GB (0.019%) | 1.46 / 720 = 0.20% | 1.46 h moves |
| Very Large | Base | 5 / 9 | 5.76 TB against 10.5 GB (0.18%) | 4.35 / 720 = 0.60% | 4.35 h moves |
| Very Large | High | 17 / 33 | 3.6 TB against 72 GB (2.0%) | 16.15 / 720 = 2.2% | 16.15 h moves |

How to read the table:

- **(d) alone** is the only single alternative that is literally compliant with 12.10 (parallel reads by the Backup_Subsystem). It needs 3 to 26 equal read paths for Large and 2 to 17 for Very Large to pass test N, and 5 to 52 and 3 to 33 to pass test S. The model has no scaling figure, and the topologies do not assume that many paths. Over one 10 Gbps link an off-host verifier passes test N only for Large low (8.9.5).
- **(a) with (d)** makes the verify read small if the new objects per hour are small. One import burst takes 0.15% to 16.0% of one path's hour for Large and 0.019% to 2.0% for Very Large. This is a scale, not a result. The steady change volume is unknown, the validation lag makes "new since the last VALIDATED point" grow up to 72 h of change, and the periodic full read still happens (0.20% to 3.6% of one path's time over 30 days in these figures). It needs an amendment of 12.10 and of the meaning of INV-002 (8.8, 8.10).
- **(b)** adds resumability and partial reads and gives no gain in RPO beyond (a). It is not a way to meet 1 hour alone.
- **(c) with (a)** moves the whole full read to VALIDATED and leaves a short, cheap VERIFIED. It needs two amendments, weakens what COMMITTED proves (8.9.1, 8.9.2), and the full read must still fit in the validation deadline (8.9.5).
- **(e)** adds nothing to the mechanism (8.11).

**What no combination here satisfies, in any of the six cases:**

1. **Literal 12.10 together with a short verify read** for Large and Very Large, unless the hardware has the number of paths in the column (d). Every other combination needs an amendment of Requirement 12.10.
2. **A 1-hour age of the newest VALIDATED source.** Validation takes up to 72 hours (tier row 11), so no alternative to step 8 can make the validated source 1 hour old. Only the measurement basis (decision 2 of section 9) changes whether this counts.
3. **The other steps of the run** (gather, write, snapshot, cut check, commit). None is in the model. A pass of test N or S is a necessary condition, not proof.
4. **The RPO claim from verification completion.** Reaching VERIFIED, COMMITTED or VALIDATED, in time or not, is not RPO compliance. Only the age of the cut of the newest COMMITTED point supports an RPO statement (section 3).
5. **The first full run and the periodic full read.** They still take `T_verify` of section 6.1.
6. **Evidence.** None of the combinations has a measured steady change volume, parallel scaling, hashing rate or corruption rate behind it.

Conclusion: **no combination is shown to satisfy the Critical 1-hour RPO for Large and Very Large libraries in the low, base and high cases.** The only combination that could bring the verify read below 1 hour without reducing what VERIFIED proves is (d) with enough paths, and its cost is outside the Capacity_Model's tiers. The combinations that reduce the read in a more practical way, (a) and (c), need an amendment of Requirement 12.10 and weaken or move what COMMITTED proves. The concern stays **OPEN**.

## 9. What the Reviewer must decide

None of the following is decided here.

| # | Decision | Notes |
|---|---|---|
| 1 | Accept that the Critical 1-hour RPO is not reachable by the full re-read for Very Large, Large and Medium libraries on the reference tiers, and keep the concern OPEN | Section 6.5. Keeping it open means the RPO stays 1 hour in the tier table and the gap is shown in the documents that quote it |
| 2 | Decide the measurement basis for the Backup RPO: age of the newest COMMITTED point, or age of the newest VALIDATED point | Finding F-CG3 and section 3. Both can be shown. The wording must name which one |
| 3 | Decide which alternative, if any, to evaluate further, or none | Section 8. Each needs an amendment. None is recommended |
| 4 | Decide whether a ruling on the wording of Requirement 12.10 ("every object re-read") is needed for (a), (b) or (c) | `requirements.md` is not edited here |
| 5 | Decide how the documents that assume the 1-hour backup RPO are treated meanwhile (the OK cells for DT-4c, DT-5, DT-6 and the runbook expected RPO) | Finding F-CG1. An amendment-log entry is needed for any change (Requirement 17.10) |
| 6 | Decide whether the Capacity_Model gets a verify-read figure and a steady change-volume input | Finding F-CG4. A model extension is a separate task |
| 7 | Decide whether to evaluate further any of (a), (b), (c) or (d) (sections 8.7 to 8.12), knowing that (a), (b) in reduced form and (c) need an amendment of Requirement 12.10, that (d) with an off-host verifier needs a reading, and that (e) would weaken or reinterpret the RPO unless the Reviewer approves it. The Reviewer has said not to weaken the RPO | Section 8.12 shows that no combination is shown to satisfy 1 hour for Large and Very Large. AM-16 stays unadopted and nothing is adopted |

A change to the RPO needs an amendment in the [amendment log](./amendment-log.md). No amendment is created by this document, and the identifier of any amendment is allocated at approval.

## 10. Assumptions introduced by this document

| Identifier | Statement | Confidence | Revisit when |
|---|---|---|---|
| A-CG01 | `T_verify = (orig + db) / (disk_MBps × 1e6 × eta_disk)` for one local repository copy, one stream, no concurrent load, with the inputs of the Capacity_Model. It is derived, not part of the generated output of `capacity_model.py` | Low | The benchmark of the verify read, or a model extension |
| A-CG02 | The latency of a run is at least `T_verify`, and the age of the cut of a point at its commit is at least the run latency, because the cut is pinned at step 2 and the point holds nothing committed after it | Low | The run latency is measured |
| A-CG03 | The data-loss window of a backup is measured as the age of the cut of the newest COMMITTED point (and, as a separate figure, of the newest VALIDATED point), as at section 3. This follows steps 2 and 4 and section 3 item 5 of the backup architecture. It is a reading and not a stated rule | Low | The Reviewer decides the measurement basis (decision 2) |
| A-CG04 | Runs of one repository do not overlap. The architecture does not define concurrent runs. Under this assumption the worst age is about twice the run latency. The test S depends on it. Test N does not | Low | A rule for concurrent runs is defined |
| A-CG05 | In section 8.9.2 the number of manifest objects is taken as at least the asset count (210,000 Large, 1,050,000 Very Large) and the sample of 299 follows the illustrative formula of Requirement 12.13 with independent corruption and uniform random selection. The model has no object count | Low | An object count is added to the model, or OQ-12 gets corruption-rate evidence |

These assumptions are not yet in the [assumptions log](./assumptions-log.md) or the [unverified claims index](./unverified-claims-index.md). Their consolidation is a separate step (this task edits no other file).

## 11. Limits of this document

- It is analysis only and states no approved value. The gap is OPEN, nothing is adopted and AM-16 is unadopted.
- The grades of section 8.7 are qualitative judgements by the Author, not measurements, and are not summed.
- The Requirement 12.10 text in section 8.8 is quoted from `requirements.md` line 277 as read on 2026-11-30.
- The statement that the Reviewer has said not to weaken the RPO is taken from the task instruction for 21.4. No Reviewer decision record containing it was found in `reviewer-decisions.md`.
- Every figure is an estimate derived from Low-confidence assumptions. None is measured.
- The Capacity_Model has no steady change volume, no verify-read figure and no parallel-read figure. Alternatives (a), (b) and (d) cannot be sized from it.
- The Capacity_Model figures are quoted from the script run read-only on 2026-11-30 and match section 4.3 of the deadline proposal where they overlap.
- Documents whose text is quoted here (matrix, topologies, tier table, backup architecture, validation policy, requirements) were read as they stand on 2026-11-30. None is changed.
- The requirement sentences cited (R10.3, R12.9 to R12.12, R12.17, R12.21 to R12.23, R12.26, R12.27, R17.1, R17.10) are read from `requirements.md`. The text of Requirement 12.10 is quoted by meaning where it conflicts with an alternative.
