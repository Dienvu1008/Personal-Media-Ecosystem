# RD-05 Parameter Evaluation: k, D_min and D_cap

| Field | Value |
|---|---|
| Title | RD-05 Parameter Evaluation: k, D_min and D_cap |
| Status | Draft, decision support for the Reviewer (decision D-05a). No set (S1 to S4) is selected and no value of k, D_min or D_cap is finalized. |
| Version | 0.2.0 |
| Last updated | 2026-11-30 |
| Linked requirements | [R12](../../.kiro/specs/personal-media-ecosystem/requirements.md) (12.12, 12.13), [R17](../../.kiro/specs/personal-media-ecosystem/requirements.md) (17.1, 17.7) |
| Task | 20.2 (Reviewer remediation, part 2), revised by 21.2 |

## Revision history

| Version | Date | Task | Change |
|---|---|---|---|
| 0.1.0 | 2026-11-30 | 20.2 | First version. Sections 1 to 12 and Appendix A: re-derivation of the proposal figures, four comparison sets S1 to S4, `T_verify` tables, Critical-tier view, sensitivity, evidence list, ranking. |
| 0.2.0 | 2026-11-30 | 21.2 | Added sections 13 to 19 and Appendix B. (1) Low-to-high variation shown explicitly for every library scenario and hardware tier (section 13). The headroom statement "spread 1.6" is corrected: 1.6 is the base-to-high move of `eta_disk` only, and the low-to-high span is 2.0 (section 3.2 item 5 and section 13.3). (2) Every case in which `D_cap` is below the healthy `T_verify`, with proof that no `k` or `D_min` repairs it (section 14). (3) Infeasible deadline distinguished from failed run (section 15). (4) Effect of removing or changing the cap per scenario and tier (section 16). (5) Critical tier evaluated separately, whole manifest against Critical-only manifest (section 17). (6) Sensitivity with the arithmetic and break-even values (section 18). (7) Decision table of alternatives and the evidence (B-xx) needed to approve each parameter (section 19). Sections 2.3 (PE-8 to PE-10), 3.2 item 5, 7.4 (note) and 12 (items 6 to 8) were amended. **Kept unchanged because still valid:** sections 1, 2.1, 2.2, 3.2 items 1 to 4 and 6 to 10, 4 to 6, 7.1 to 7.3, 8, 9, 10, 11. No set is selected and no value is finalized in either version. |

## 1. Scope and rules of this document

This document compares alternative values for the three parameters of the Verification_Deadline defined in [rd-05-deadline-proposal.md](./rd-05-deadline-proposal.md) section 3.1:

```
D_V = min( D_cap , max( D_min , k × T_verify ) )
T_verify = B_reread / R_read
```

- It **finalizes no value** and **selects none of the sets S1, S2, S3 or S4**. The sets are comparison points. It does not recommend a number. Sections 11 and 19 rank the alternatives on stated criteria and stop there.
- It edits no other file. `capacity_model.py` was run **read-only**: its functions `storage` and `operations` and its tables `PARAMS`, `TIERS` and `SCENARIOS` were imported with `python -B` (no bytecode written), and nothing was written to the repository. The script that produced every derived figure is in Appendix A.
- It starts from sections 3 and 4 of the proposal and **re-derives every number independently** (section 3). Discrepancies are in section 3.2.
- It states no state-machine, gate or invariant change. The guard options G1 and G2 are the subject of task 20.1 and are not used here.

### 1.1 Labels

| Label | Meaning |
|---|---|
| **[S]** | Value taken from a source document, with its identifier. |
| **[A]** | Assumption. Every Assumption here has a source and a confidence. Capacity_Model inputs keep their identifiers A-CM02 to A-CM30. Assumptions introduced by this document are named PE-1 to PE-7 (section 2.3). They are local to this document and are **not** registered in the [assumptions log](./assumptions-log.md). |
| **[D]** | Derived: computed from [S] and [A] values by the formulas of section 2.1. Every derived value has Low confidence, because every input is a Low-confidence estimate (A-CM02, A-CM03, A-CM16, A-CM28 are all Low). |

Units are decimal (1 MB = 1e6 bytes, 1 GB = 1e9, 1 TB = 1e12), as in the Capacity_Model. "h" is hours.

## 2. Method

### 2.1 Formulas

| Id | Formula | Meaning |
|---|---|---|
| PE-F1 | `B = orig + db`, with `orig = photos × photo_mb × 1e6 + videos × video_mb × 1e6` and `db = assets × catalog_kb × 1e3 × (1 + index_overhead) + (photos + videos × video_frames) × ai_kb × 1e3` | `B_reread` under option B1 (whole manifest, one backup copy). `orig` and `db` are the Capacity_Model F-01 and F-03. |
| PE-F2 | `R = disk_nominal × 1e6 × eta_disk` | `R_read` of a local repository, unloaded. Network (`eta_net`) and encryption rate do not enter, see PE-1. |
| PE-F3 | `T_verify = B / R` | Expected verification duration. |
| PE-F4 | `D_V = min( D_cap , max( D_min , k × T_verify ) )` | Proposal section 3.1. |
| PE-F5 | `S_tol = D_V / T_verify` | Slowdown a run can suffer, relative to the estimate, before the deadline invalidates a healthy run. |
| PE-F6 | `T_f = B × [ (1 − f) / R + f / R_wan ]`, `R_wan = min( wan_down_mbps × 1e6 / 8 , R )` | `T_verify` when a share `f` of the manifest bytes is read from a remote repository, read one after the other (A-CM30 style, one stream). |
| PE-F7 | `m_cap = D_cap / ( k × T_verify )` | Factor by which `T_verify` can grow before the cap binds. |

`D_cap` under option C1 is the validation deadline of the highest Protection_Tier in the run scope: Critical 72 h, Important 7 days = 168 h, Standard 14 days = 336 h [S: storage-architecture.md section 6.2 row 11, A-111, Low].

### 2.2 Worked example (reproducible by hand)

Library: Large, base case, hardware tier HT-3. Inputs: photos 200,000, videos 10,000, `photo_mb` 5 (A-CM02), `video_mb` 400 (A-CM03), `catalog_kb` 8, `index_overhead` 0.5 (A-CM06), `ai_kb` 6 (A-CM07), `video_frames` 60 (A-CM08), HT-3 nominal disk 250 MB/s (A-CM28), `eta_disk` 0.8 (A-CM16).

```
orig = 200,000 × 5e6 + 10,000 × 400e6                    = 1.0e12 + 4.0e12 = 5.0e12 B
db_catalog = 210,000 × 8e3 × 1.5                         = 2.52e9 B
db_ai      = (200,000 + 10,000 × 60) × 6e3 = 800,000 × 6e3 = 4.80e9 B
db = 7.32e9 B,  B = 5.00732e12 B
R  = 250e6 × 0.8                                          = 2.0e8 B/s
T_verify = 5.00732e12 / 2.0e8 = 25,036.6 s               = 6.955 h   [D]
```

With k = 3, D_min = 1 h, D_cap = 72 h: `3 × 6.955 = 20.87 h`, `max(1, 20.87) = 20.87`, `min(72, 20.87) = 20.87 h`.

### 2.3 Assumptions introduced by this document

| Id | Statement | Confidence | What replaces it |
|---|---|---|---|
| PE-1 | `R_read` is the disk rate times `eta_disk` (PE-F2). The verification runs on the repository host, so the network is not in the path. The encryption rate is not binding: in every hardware tier of A-CM28 the encryption rate (150 to 4,000 MB/s) is above the nominal disk rate (100 to 2,000 MB/s). | Low | B-07 (disk calibration, including a SHA-256 pass over the same data) |
| PE-2 | `B_reread` is `orig + db` of one backup copy (option B1 of the proposal). The AI part of `db` is counted as if it were in the manifest. Its effect is at most 0.24% of `B` in every case (`db / orig` is 0.10% to 0.24% across Small to Very Large in all three cases). | Low | Manifest definition at step 3 of backup-architecture section 5.1 |
| PE-3 | The Backup_Repository device is on one of the hardware tiers HT-1 to HT-5. A-CM13 places "one separate Backup_Repository device" but does not give its tier. This document reports all five and, as the primary view, the tier that A-CM29 finds as the smallest meeting C1 to C3 in the high case for that scenario (`reference_tier`: Small HT-1, Medium HT-1, Large HT-3, Very Large HT-5). | Low | B-07 per tier, B-10 for the library |
| PE-4 | Concurrent load on the repository is a multiplier `λ` on `R`. Values 1.0 (none), 0.7 and 0.5 are borrowed from `repair_share` (A-CM19: 0.9, 0.7, 0.5) as a proxy. The Capacity_Model has no verify-specific load factor. | Low | B-11 (background work interference), B-07 (second stream on the same volume) |
| PE-5 | The estimate behind `T_verify` at run time is the **base-case rate** of the hardware tier (`eta_disk` 0.8). Slowdowns in section 7.4 are measured against it. | Low | B-07 |
| PE-6 | A library-wide run contains at least one Critical asset (`share_crit` is 2%, 5% and 15% in A-CM12, never zero), so the C1 cap of such a run is the Critical value, 72 h. The 168 h and 336 h caps apply only to a run whose scope excludes Critical assets. No document says whether such runs exist. | Low | Decision on run scope (task 20.4, open item O-2) |
| PE-7 | "Critical-scoped manifest" (section 8.3) is `share_crit × orig + db`. It is a sizing variant for a run whose scope is Critical assets only. It is not adopted. | Low | Decision O-2 |
| PE-8 | Change volume `c`: the share of `orig` that is added, changed or deleted per day is 0.01%, 0.03% and 0.10% (low, base, high). No document gives a change rate (A-SB09: no growth rate is known). Chosen only so that sections 16 and 18 can show the arithmetic. At base, 0.03% a day is about 11% a year. | Low | B-10 (growth per year from file dates) |
| PE-9 | Run interval `I`: one run per lineage every 24 hours, used only to size the data written between two runs and the age of the newest counted point. The documents give RPO values (1 h, 4 h, 24 h) and no run schedule. Section 17 uses 1 h as an alternative. | Low | Scheduling decision, not a benchmark |
| PE-10 | Storage price: 6 USD per TB-month (base) for held bytes, used only to show that held bytes are cheap compared with time exposure. No price appears in the sources. | Low | Provider quote when a repository is chosen |

## 3. Independent re-derivation of the proposal figures

### 3.1 What was re-derived

The 24 `T_verify` figures of proposal section 4.3 (four scenarios, base and high cases, HT-1, HT-3, HT-5) and the five worked-use rows of the proposal's second table were recomputed from `capacity_model.py` with PE-F1 to PE-F4, without reading the proposal's numbers first.

### 3.2 Result and discrepancies

| # | Item | Proposal | This derivation | Finding |
|---|---|---|---|---|
| 1 | The 24 figures of proposal section 4.3 | e.g. 0.87 h, 3.23 h, 6.95 h, 25.8 h, 34.8 h, 129 h, 323 h | Identical to the stated precision in all 24 cells (full table in section 6.1) | **Agree.** |
| 2 | Worked rows, Small base, 3 × 0.35 h | 1.05 h | 3 × 0.3478 = 1.043 h | Rounding only. The proposal multiplies the rounded 0.35. |
| 3 | Other worked rows (Large base 20.9 h, Large high 77.5 h, Very Large base 104 h, Very Large high 388 h, cap binding) | as stated | Same values, same cap findings | **Agree.** |
| 4 | Proposal section 2, finding 2: Critical RPO of 1 h "cannot be met on Large and Very Large libraries" | Large and Very Large | `T_verify` exceeds 1 h on HT-3 base already for **Medium** (1.46 h), on HT-1 and HT-2 base for Medium (3.65 h, 2.43 h), and in the high case for **Small** on HT-1, HT-2, HT-3 (3.23 h, 2.15 h, 1.29 h). Large base on HT-5 is below 1 h (0.87 h). Section 8.2 lists every cell. | **Understated.** The statement depends on the hardware tier. For HT-1 to HT-3 it reaches Medium and, in the high case, Small. The conclusion (RPO is at risk) stands and is stronger. |
| 5 | Option K1 rationale: "spread 0.8 / 0.5 = 1.6, so 2 leaves 25% headroom"; K2: "margin of 1.9" | 2 / 1.6 = 1.25, 3 / 1.6 = 1.875 | Arithmetic agrees. The spread 1.6 is the **base to high** move of `eta_disk` only. The **low to high** move of A-CM16 is 1.0 / 0.5 = 2.0, so k = 2 has headroom 1.0 (none) if the estimate were made at the low-case rate. Concurrent load (PE-4) multiplies the slowdown further (section 7.4). | **Framing gap, corrected in revision 0.2.0.** The headroom depends on which rate the estimate uses (PE-5) and on whether load is included. Correction: the 1.6 spread is only the **base-to-high** move of `eta_disk`. The span the stored `k` has to cover when the estimate is made at the nominal or low-case rate is the **low-to-high** span, 1.0 / 0.5 = **2.0**. Against 2.0, k = 2 leaves headroom 2 / 2.0 = **1.00 (none)**, not 25%, k = 3 leaves 1.50 and k = 5 leaves 2.50. The proposal's "25% headroom" and "margin of 1.9" are therefore valid only for an estimate made at the base-case rate. Section 13.3 gives the full table. |
| 6 | Option C1: "reuses A-111 and introduces no new number"; worked table shows separate Important (168 h) and Standard (336 h) cap columns | Three caps | Under PE-6 a library-wide run always has the 72 h cap. The 168 h and 336 h caps matter only for runs scoped without Critical assets. The proposal does not define such runs. | **Interpretation gap.** The caps of the Important and Standard columns are reachable only if runs can be scoped by tier. Reported in section 7.3 for completeness. |
| 7 | Proposal section 4.4 rule 2: `D_cap` "may not be infinite" | Cap always present | Set S4 (section 5) has no cap by design. | S4 **breaches that proposed rule** on purpose, to show what the cap does. It is not a candidate under the proposal as written. |
| 8 | Source assumptions listed for section 4.3: A-CM15, A-CM16, A-CM28, A-CM30 | A-CM15 included | A-CM15 (`eta_net`) does not enter a local, disk-bound read (PE-1). It enters only when the repository is read over a network. | Minor. A-CM15 is not needed for the local figures. It matters for the remote-share sensitivity (section 9). |
| 9 | Proposal option C3: a 1 h cap is "shorter than the verify-read time of any library above Small on most hardware tiers" | "most" | Base case, whole manifest: Medium exceeds 1 h on HT-1, HT-2, HT-3 (3 of 5 tiers). Large exceeds 1 h on HT-1 to HT-4 (4 of 5). | **Agree.** |
| 10 | Task instruction: "tier table rows 11 and 13" for the validation deadline, Critical RPO 1 h and RTO 24 h | n/a | In [storage-architecture.md section 6.2](../06-storage/storage-architecture.md#62-the-tier-table) row 11 is the validation policy and deadlines (A-111), row 13 is the **restore-drill cadence** (A-113), row 15 is the RPO (A-115) and row 16 is the RTO (A-116). | **Row reference.** This document cites rows 11, 13, 15 and 16 separately. |

No discrepancy changes a number in the proposal. Items 4, 5 and 6 change how the numbers should be read.

## 4. Capacity_Model inputs used

| Input | Meaning in this document | Assumption id | Low / base / high | Confidence |
|---|---|---|---|---|
| Library_Scenarios | photos and videos per scenario | A-CM13 | Small 10,000 + 500, Medium 50,000 + 2,000, Large 200,000 + 10,000, Very Large 1,000,000 + 50,000 | Low |
| `photo_mb` | `orig` | A-CM02 | 3 / 5 / 8 MB | Low |
| `video_mb` | `orig` | A-CM03 | 150 / 400 / 1000 MB | Low |
| `catalog_kb`, `index_overhead` | `db` | A-CM06 | 4, 8, 16 KB and 0.3, 0.5, 1.0 | Low |
| `ai_kb`, `video_frames` | `db` | A-CM07, A-CM08 | 3, 6, 12 KB and 20, 60, 150 | Low |
| `eta_disk` | `R` | A-CM16 | 1.0 / 0.8 / 0.5 | Low |
| Disk nominal rate | `R` | A-CM28 | HT-1 100, HT-2 150, HT-3 250, HT-4 500, HT-5 2000 MB/s | Low |
| `wan_down_mbps` | remote share | A-CM18 | 500 / 200 / 50 Mbps | Low |
| `backup_copies` | number of copies | A-CM10 | 1 / 1 / 2 | Medium |
| `repair_share` | proxy for load `λ` (PE-4) | A-CM19 | 0.9 / 0.7 / 0.5 | Low |
| `share_crit` | Critical-scoped manifest (PE-7) | A-CM12 | 2% / 5% / 15% | Low |
| Scrub cap | stress comparison only | A-135 | 25% idle, 5% busy | Low |
| Bottleneck model | single stream | A-CM30 | n/a | Low |
| Validation deadline | `D_cap` under C1 | A-111 (row 11) | 14 d, 7 d, 72 h | Low |
| Restore-drill cadence | context | A-113 (row 13) | Critical: every 3 months, drill finishes within the RTO | Low |
| RPO | context | A-115 (row 15) | 24 h, 4 h, 1 h | Low |
| RTO | context | A-116 (row 16) | 7 d, 48 h, 24 h | Low |

In the case convention of the model, "low" is the optimistic case and "high" the pessimistic case. In a column "low / base / high" the library and the rates move together (a high-case library is read at the high-case `eta_disk`). Section 9 varies inputs one at a time instead.

Sizes derived from the model (`orig`, `db`, `B`) [D]:

| Scenario | Case | `orig` (GB) | `db` (GB) | `B` (GB) | Critical-scoped `B` (GB) |
|---|---|---|---|---|---|
| Small | low / base / high | 105 / 250 / 580 | 0.11 / 0.37 / 1.36 | 105.1 / 250.4 / 581.4 | 2.2 / 12.9 / 88.4 |
| Medium | low / base / high | 450 / 1,050 / 2,400 | 0.54 / 1.64 / 5.86 | 450.5 / 1,051.6 / 2,405.9 | 9.5 / 54.1 / 365.9 |
| Large | low / base / high | 2,100 / 5,000 / 11,600 | 2.29 / 7.32 / 27.12 | 2,102.3 / 5,007.3 / 11,627.1 | 44.3 / 257.3 / 1,767.1 |
| Very Large | low / base / high | 10,500 / 25,000 / 58,000 | 11.46 / 36.60 / 135.60 | 10,511.5 / 25,036.6 / 58,135.6 | 221.5 / 1,286.6 / 8,835.6 |

## 5. Alternative parameter sets

Parameter values are Assumptions offered for comparison. The first three sets use the options K1 to K3, F1 to F3 and C1 of the proposal (section 4.1). The fourth removes the cap.

Terms used in the cost columns:

- **False invalidation:** a healthy run that is slower than expected is stopped and its point becomes INVALID. Cost: one rerun (the rerun reuses objects already in the repository by content identity, proposal section 7.1), and no backup claim for the assets in that point until a rerun succeeds. If `T_verify` is above the cap, the rerun fails the same way.
- **Delayed invalidation:** a run that is stalled or truly failed is not declared INVALID until `D_V`. Cost: the alert, the rerun and the diagnostic retention clock (A-B04, 14 days) start late. The point never counts as backed up in the meantime (INV-002), so this delay is a delay in reaction and not a false protection claim.

| Set | Name | k | D_min | D_cap | Options | Rationale | Cost of false invalidation | Cost of delayed invalidation |
|---|---|---|---|---|---|---|---|---|
| S1 | Conservative | 2 | 15 min | C1: 72 h Critical, 168 h Important, 336 h Standard | K1, F1, C1 | Shortest wait before a point is declared failed. Keeps the cap well below the cap-binding region for most libraries (section 7). Aimed at a user who wants a failed point reported as early as the estimate allows. | **Highest.** Tolerates a slowdown of 2 times the estimate (section 7.4). A load of 0.7 on the high-case rate (slowdown 2.29) already invalidates healthy runs. D_min of 15 min may be below the total back-off of one object's retry budget, which breaks the proposal's constraint `D_min ≥ total back-off` unless the back-off is below 15 min (retry numbers are not defined, A-133 gives only 3 attempts). | **Lowest.** A stalled Large base run on HT-3 is stopped at 13.9 h (S2: 20.9 h, S3: 34.8 h). |
| S2 | Balanced | 3 | 1 h | C1 (as S1) | K2, F2, C1 | Middle values of every option. Tolerates the base to high move of `eta_disk` (1.6) and the low to high move (2.0) with headroom of 1.9 and 1.5, and a load of 0.7 on the high-case rate. D_min equals the Critical RPO. | **Medium.** Fails when the slowdown is above 3, for example the high-case rate with half of the rate taken by other work (3.2). | **Medium.** Large base on HT-3: 20.9 h. |
| S3 | Relaxed | 5 | 6 h | C1 (as S1) | K3, F3, C1 | Longest wait before declaring failure, to avoid invalidating a healthy but slow run. Covers an overnight repository restart (F3). | **Lowest** where the cap does not bind. Tolerates a slowdown of 5. Where the cap binds (Very Large on HT-1 to HT-4, section 7.3) its advantage is gone: the cap, and not k, sets `D_V`. | **Highest.** `D_min` of 6 h is six times the Critical RPO. Large base on HT-3: 34.8 h. Every tiny run waits at least 6 h to be declared failed. |
| S4 | Derived without the cap | 3 | 1 h | none (`D_V = max(D_min, k × T_verify)`) | K2, F2, no C option | Shows what the cap removes. `k` and `D_min` equal S2, so the only difference to S2 is the cap. The proposal does not offer this option and requires a finite cap (section 3.2, item 7). | **Lowest of S2 and S4** wherever the S2 cap binds, since the deadline stays at 3 times the estimate. | **Unbounded.** `D_V` grows with the library: 77.5 h (Large high, HT-3), 104 h (Very Large base), 388 h = 16.2 days (Very Large high). The last exceeds even the Standard validation deadline of 336 h. |

For every set the retry budget `r` and the guard option (G1, G2) are outside this comparison.

## 6. Expected verification duration, `T_verify` [D]

### 6.1 Whole manifest (B1), local repository, one backup copy, unloaded

`T_verify = B / (disk_nominal × 1e6 × eta_disk)` in hours. Columns are the low, base and high case (library and rates move together).

| Hardware tier | Scenario | Low | Base | High |
|---|---|---|---|---|
| HT-1 (100 MB/s) | Small | 0.29 | 0.87 | 3.23 |
| HT-1 | Medium | 1.25 | 3.65 | 13.4 |
| HT-1 | Large | 5.84 | 17.4 | 64.6 |
| HT-1 | Very Large | 29.2 | 86.9 | 323 |
| HT-2 (150 MB/s) | Small | 0.19 | 0.58 | 2.15 |
| HT-2 | Medium | 0.83 | 2.43 | 8.91 |
| HT-2 | Large | 3.89 | 11.6 | 43.1 |
| HT-2 | Very Large | 19.5 | 58.0 | 215 |
| HT-3 (250 MB/s) | Small | 0.12 | 0.35 | 1.29 |
| HT-3 | Medium | 0.50 | 1.46 | 5.35 |
| HT-3 | Large | 2.34 | 6.95 | 25.8 |
| HT-3 | Very Large | 11.7 | 34.8 | 129 |
| HT-4 (500 MB/s) | Small | 0.06 | 0.17 | 0.65 |
| HT-4 | Medium | 0.25 | 0.73 | 2.67 |
| HT-4 | Large | 1.17 | 3.48 | 12.9 |
| HT-4 | Very Large | 5.84 | 17.4 | 64.6 |
| HT-5 (2000 MB/s) | Small | 0.01 | 0.04 | 0.16 |
| HT-5 | Medium | 0.06 | 0.18 | 0.67 |
| HT-5 | Large | 0.29 | 0.87 | 3.23 |
| HT-5 | Very Large | 1.46 | 4.35 | 16.2 |

Nominal rates [A-CM28]; effective `R` in MB/s (low / base / high): HT-1 100 / 80 / 50, HT-2 150 / 120 / 75, HT-3 250 / 200 / 125, HT-4 500 / 400 / 250, HT-5 2000 / 1600 / 1000.

### 6.2 Reading the table

- The spread inside one row (low to high) is about 11 times for every tier (Small: 0.29 to 3.23). Two inputs cause it: library bytes (2.3 times, A-CM02 and A-CM03) and `eta_disk` (2.0 times). The spread between tiers is up to 20 times (HT-1 to HT-5).
- `B_reread` is **known exactly** at step 3 of the run, because the manifest is built from the Catalog at revision R. At run time only `R_read` is uncertain. Library-size uncertainty (the 2.3 times) matters for **choosing** a value now and does not enter the stored `D_V` of a real run.
- A remote repository (section 9.3) or a second copy read in sequence (section 9.5) multiplies the figures.

## 7. Behavior by library size and case

Rules of the tables: `D_V` is computed by PE-F4 with the `T_verify` of the same case. `*` means the cap binds (`k × T_verify` or `D_min` exceeds the cap, and `D_V` equals the cap). `^` means `D_min` binds (`k × T_verify` is below `D_min`). The Critical-scope cap of 72 h is used (PE-6).

### 7.1 `D_V` in hours on the reference tier of each scenario (PE-3), Critical scope

| Scenario | Case | Tier | T_verify | S1 (2, 15 min) | S2 (3, 1 h) | S3 (5, 6 h) | S4 (3, 1 h, no cap) |
|---|---|---|---|---|---|---|---|
| Small | low | HT-1 | 0.29 | 0.58 | 1.00^ | 6.00^ | 1.00^ |
| Small | base | HT-1 | 0.87 | 1.74 | 2.61 | 6.00^ | 2.61 |
| Small | high | HT-1 | 3.23 | 6.46 | 9.69 | 16.1 | 9.69 |
| Medium | low | HT-1 | 1.25 | 2.50 | 3.75 | 6.26 | 3.75 |
| Medium | base | HT-1 | 3.65 | 7.30 | 11.0 | 18.3 | 11.0 |
| Medium | high | HT-1 | 13.4 | 26.7 | 40.1 | 66.8 | 40.1 |
| Large | low | HT-3 | 2.34 | 4.67 | 7.01 | 11.7 | 7.01 |
| Large | base | HT-3 | 6.95 | 13.9 | 20.9 | 34.8 | 20.9 |
| Large | high | HT-3 | 25.8 | 51.7 | **72.0*** | **72.0*** | 77.5 |
| Very Large | low | HT-5 | 1.46 | 2.92 | 4.38 | 7.30 | 4.38 |
| Very Large | base | HT-5 | 4.35 | 8.69 | 13.0 | 21.7 | 13.0 |
| Very Large | high | HT-5 | 16.1 | 32.3 | 48.4 | **72.0*** | 48.4 |

Cap binds in this view: S1 in 0 of 12 cases, S2 in 1, S3 in 2. S4 has no cap and would exceed 72 h in 1 case.

### 7.2 `D_V` in hours with one tier for all scenarios (HT-3, as in the proposal), Critical scope

| Scenario | Case | T_verify | S1 | S2 | S3 | S4 |
|---|---|---|---|---|---|---|
| Small | low | 0.12 | 0.25^ | 1.00^ | 6.00^ | 1.00^ |
| Small | base | 0.35 | 0.70 | 1.04 | 6.00^ | 1.04 |
| Small | high | 1.29 | 2.58 | 3.88 | 6.46 | 3.88 |
| Medium | low | 0.50 | 1.00 | 1.50 | 6.00^ | 1.50 |
| Medium | base | 1.46 | 2.92 | 4.38 | 7.30 | 4.38 |
| Medium | high | 5.35 | 10.7 | 16.0 | 26.7 | 16.0 |
| Large | low | 2.34 | 4.67 | 7.01 | 11.7 | 7.01 |
| Large | base | 6.95 | 13.9 | 20.9 | 34.8 | 20.9 |
| Large | high | 25.8 | 51.7 | **72.0*** | **72.0*** | 77.5 |
| Very Large | low | 11.7 | 23.4 | 35.0 | 58.4 | 35.0 |
| Very Large | base | 34.8 | 69.5 | **72.0*** | **72.0*** | 104 |
| Very Large | high | 129 | **72.0*** | **72.0*** | **72.0*** | 388 |

Cap binds on HT-3: S1 in 1 of 12 cases, S2 in 3, S3 in 3. For Very Large high (`T_verify` 129 h) the cap of 72 h is **below `T_verify` itself**, so a healthy run cannot finish in time under any `k` or `D_min` (see 7.4).

### 7.3 Where the cap binds, other tiers and other run scopes

Letters name the run scopes in which the cap binds: C = Critical in scope (72 h), I = Important and not Critical (168 h), S = Standard only (336 h). A letter appears when `max(D_min, k × T_verify)` exceeds that scope's cap. A dash means no scope binds. Only rows with at least one binding cell are listed. All other rows (Small and Medium in every case; Large low and base except as listed) are dashes for S1 to S3.

| Set | Scenario, case | HT-1 | HT-2 | HT-3 | HT-4 | HT-5 |
|---|---|---|---|---|---|---|
| S1 | Large, high | C | C | - | - | - |
| S1 | Very Large, base | C, I | C | - | - | - |
| S1 | Very Large, high | C, I, S | C, I, S | C, I | C | - |
| S2 | Large, high | C, I | C | C | - | - |
| S2 | Very Large, low | C | - | - | - | - |
| S2 | Very Large, base | C, I | C, I | C | - | - |
| S2 | Very Large, high | C, I, S | C, I, S | C, I, S | C, I | - |
| S3 | Large, base | C | - | - | - | - |
| S3 | Large, high | C, I | C, I | C | - | - |
| S3 | Very Large, low | C | C | - | - | - |
| S3 | Very Large, base | C, I, S | C, I | C, I | C | - |
| S3 | Very Large, high | C, I, S | C, I, S | C, I, S | C, I | C |

Under PE-6 only the C letter is reachable for a library-wide run. The I and S letters describe a run scoped without Critical assets.

**Cases in which `T_verify` itself exceeds the cap** (healthy runs always invalidated while the cap is C1, every set S1 to S3): Very Large base on HT-1 (86.9 h, cap 72 h), Very Large high on HT-1, HT-2 and HT-3 (323 h, 215 h, 129 h against 72 h; 323 h and 215 h are also above the 168 h Important cap, and 323 h is 13 h below the 336 h Standard cap). Near misses: Large high on HT-1 and Very Large high on HT-4 (64.6 h, `S_tol` 1.11). These are the **verification capacity gaps** of proposal section 3.2 rule 1. No choice of `k` or `D_min` removes them. Only the cap, the byte basis (O-2) or the hardware does.

### 7.4 Slowdown tolerated before a healthy run is invalidated (`S_tol = D_V / T_verify`) [D]

HT-3, Critical scope, same-case `T_verify`. A value below 1 means the run cannot succeed.

| Scenario | Case | T_verify (h) | S1 | S2 | S3 | S4 | `cap / T_verify` |
|---|---|---|---|---|---|---|---|
| Small | low | 0.12 | 2.14 | 8.56 | 51.4 | 8.56 | 616 |
| Small | base | 0.35 | 2.00 | 3.00 | 17.3 | 3.00 | 207 |
| Small | high | 1.29 | 2.00 | 3.00 | 5.00 | 3.00 | 55.7 |
| Medium | low | 0.50 | 2.00 | 3.00 | 12.0 | 3.00 | 143.8 |
| Medium | base | 1.46 | 2.00 | 3.00 | 5.00 | 3.00 | 49.3 |
| Medium | high | 5.35 | 2.00 | 3.00 | 5.00 | 3.00 | 13.5 |
| Large | low | 2.34 | 2.00 | 3.00 | 5.00 | 3.00 | 30.8 |
| Large | base | 6.95 | 2.00 | 3.00 | 5.00 | 3.00 | 10.4 |
| Large | high | 25.8 | 2.00 | 2.79 | 2.79 | 3.00 | 2.79 |
| Very Large | low | 11.7 | 2.00 | 3.00 | 5.00 | 3.00 | 6.16 |
| Very Large | base | 34.8 | 2.00 | 2.07 | 2.07 | 3.00 | 2.07 |
| Very Large | high | 129 | 0.56 | 0.56 | 0.56 | 3.00 | 0.56 |

Reference slowdowns against the base-case estimate (PE-5, estimate at `eta_disk` 0.8) [D]:

| Slowdown | Origin | Value |
|---|---|---|
| a | `eta_disk` **base to high only**: 0.8 / 0.5. Revision 0.2.0: this is not the whole span. | 1.60 |
| b | `eta_disk` **low to high** (the whole span): 1.0 / 0.5, applies if the estimate is made at the nominal rate | 2.00 |
| c | high `eta_disk` with load `λ` = 0.7: 1.6 / 0.7 | 2.29 |
| d | high `eta_disk` with load `λ` = 0.5: 1.6 / 0.5 | 3.20 |
| e | verification held to the idle scrub cap, 25% of the rate (A-135): 1 / 0.25. Not in the Capacity_Model. Stress only. | 4.00 |
| f | verification held to the busy scrub cap, 5% (A-135). Stress only. | 20.0 |

Where `k × T_verify` sets `D_V` (cap and `D_min` not binding):

| Set | k | Covers a (1.6) | Covers b (2.0) | Covers c (2.29) | Covers d (3.2) | Covers e (4.0) | Covers f (20) |
|---|---|---|---|---|---|---|---|
| S1 | 2 | yes, headroom 1.25 | no margin (1.00) | no | no | no | no |
| S2, S4 | 3 | yes, 1.88 | yes, 1.50 | yes, 1.31 | no (0.94) | no | no |
| S3 | 5 | yes, 3.1 | yes, 2.5 | yes, 2.2 | yes, 1.56 | yes, 1.25 | no |

Where the cap binds, `S_tol` falls to `cap / T_verify` (last column of the previous table). For Very Large base on HT-3 it is 2.07 for S2 and S3, so S2 and S3 behave like S1 there (S1 gives 2.00).

## 8. Critical tier

### 8.1 Source values [S]

| Item | Value | Source |
|---|---|---|
| Validation deadline, runs from COMMITTED | Critical 72 h (Important 7 days, Standard 14 days) | storage-architecture.md section 6.2 row 11, A-111 (Low) |
| Maximum verification age of a referenced object | Critical 30 days | row 11, A-111 |
| Restore-drill cadence | Critical every 3 months, drill finishes within the RTO | row 13, A-113 |
| RPO | Critical 1 h | row 15, A-115 (Low) |
| RTO | Critical 24 h | row 16, A-116 (Low) |
| Scrub cadence | Critical 14 days | row 12, A-112 (Low) |

The Verification_Deadline is a different deadline from the row 11 validation deadline (proposal section 1.1). The row 11 deadline starts at COMMITTED. The Verification_Deadline starts at TRANSFERRED. A run that reaches VERIFIED at the last moment, and a COMMITTED point that is validated at the last moment, give a worst-case wait from TRANSFERRED to a validation outcome of `D_V + 72 h` for Critical, so **at most 144 h under C1** (the time from VERIFIED to COMMITTED is not counted) [D].

### 8.2 `T_verify` against the Critical RPO of 1 h

The proposal's B1 re-reads the **whole manifest** on every run. A Critical RPO of 1 h implies at least one run per hour. The cells where one whole-manifest re-read finishes within 1 h (`T_verify ≤ 1 h`) are listed. All other cells in section 6.1 exceed 1 h [D].

| Tier | Cells with `T_verify ≤ 1 h` (case: low / base / high) |
|---|---|
| HT-1 | Small low 0.29, base 0.87 |
| HT-2 | Small low 0.19, base 0.58. Medium low 0.83 |
| HT-3 | Small low 0.12, base 0.35. Medium low 0.50 |
| HT-4 | Small low 0.06, base 0.17, high 0.65. Medium low 0.25, base 0.73 |
| HT-5 | Small, all three cases (0.01, 0.04, 0.16). Medium, all three (0.06, 0.18, 0.67). Large low 0.29, base 0.87 |

Not within 1 h on any tier: Very Large in every case on HT-1 to HT-5 (smallest value 1.46 h on HT-5, low case), and Large high on every tier (smallest 3.23 h on HT-5). This is the capacity gap of open item O-2 (task 20.4). This document does not decide it. It notes that a re-read longer than the RPO means overlapping runs or a verification lag longer than the RPO.

### 8.3 Critical-scoped manifest (PE-7) [D]

If a run could be scoped to Critical assets (open item O-2, not adopted), `B = share_crit × orig + db`. `T_verify` in hours:

| Scenario | Case | HT-1 | HT-3 | HT-5 |
|---|---|---|---|---|
| Small | low / base / high | 0.01 / 0.04 / 0.49 | 0.00 / 0.02 / 0.20 | 0.00 / 0.00 / 0.02 |
| Medium | low / base / high | 0.03 / 0.19 / 2.03 | 0.01 / 0.08 / 0.81 | 0.00 / 0.01 / 0.10 |
| Large | low / base / high | 0.12 / 0.89 / 9.82 | 0.05 / 0.36 / 3.93 | 0.01 / 0.04 / 0.49 |
| Very Large | low / base / high | 0.62 / 4.47 / 49.1 | 0.25 / 1.79 / 19.6 | 0.03 / 0.22 / 2.45 |

With this scope `T_verify ≤ 1 h` holds for most cells on HT-3 and HT-5. The exceptions on HT-3 are Large high (3.93 h), Very Large base (1.79 h) and Very Large high (19.6 h). With such a scope the cap rarely binds (the largest value, 49.1 h on HT-1 Very Large high, times 3 is 147 h, above 72 h).

### 8.4 `D_V` against RPO, RTO and the 72 h cap

`D_V` is not the loss window of a backup. A point counts only from VERIFIED (INV-002), so a late invalidation never turns into a false claim. `D_V` is the time until a stalled or failed Critical run is declared INVALID, and so until the alert and the rerun start.

| Comparison | S1 | S2 | S3 | S4 |
|---|---|---|---|---|
| `D_V` lower bound (`D_min`) against RPO 1 h | 0.25 h, below the RPO | 1 h, equal to the RPO | 6 h, six times the RPO | 1 h, equal |
| `T_verify` at which `D_V ≤ 1 h` (RPO) | ≤ 0.5 h | ≤ 0.33 h | never (D_min 6 h) | ≤ 0.33 h |
| `T_verify` at which `D_V ≤ 24 h` (RTO) | ≤ 12 h | ≤ 8 h | ≤ 4.8 h | ≤ 8 h |
| Whole-manifest cases within the RPO with `D_V ≤ 1 h`, HT-3 | Small low (0.25 h), base (0.70 h). Medium low (1.00 h) | Small low (1.00 h) | none | Small low (1.00 h) |
| Cap that Critical receives | 72 h | 72 h | 72 h | none |
| Worst-case wait TRANSFERRED to validation outcome | `D_V + 72 h` | `D_V + 72 h` | `D_V + 72 h` | `D_V + 72 h`, unbounded |

Critical on HT-3, whole manifest, base case, from section 7.2: S1 13.9 h for Large and 69.5 h for Very Large; S2 20.9 h and 72 h (capped); S3 34.8 h and 72 h (capped); S4 20.9 h and 104 h. Against the RTO of 24 h, `D_V` is within it for Large in S1 and S2 and above it for Large in S3, and above it for Very Large in every set.

Context from the Capacity_Model (F-18, restore of Critical assets and the Catalog on HT-3, [D], not affected by `D_V`): Large 0.10 / 0.72 / 7.90 h and Very Large 0.50 / 3.60 / 39.5 h (low / base / high). The Very Large high figure is above the 24 h RTO whatever deadline is chosen.

### 8.5 Whether the cap binds for Critical

- The Critical cap (72 h) is the lowest of the three C1 caps, so it binds first in every case of section 7.3.
- Under PE-6 every library-wide run has the 72 h cap, because every case has a non-zero Critical share.
- When the cap binds, `D_V` is set by the validation deadline of row 11 (A-111) and not by `T_verify`. A Low-confidence deadline therefore decides the outcome for the Large high, Very Large base and Very Large high cases on HT-3 (section 7.2).
- If `T_verify` exceeds 72 h, a Critical run cannot be verified in time, no matter what `k` and `D_min` are. Every rerun fails the same way, no new Critical point reaches VERIFIED, and the last VALIDATED point ages towards the Critical maximum verification age of 30 days (row 11) [D, reasoning from the rows cited]. The proposal's rule that a capacity gap is recorded and not hidden applies (section 3.2 rule 1 of the proposal).

## 9. Sensitivity to workload and throughput assumptions

Base case, HT-3, whole manifest, local repository, one copy, one input changed at a time. All values are `T_verify` in hours [D]. Formulas PE-F1 to PE-F3 and PE-F6.

### 9.1 Disk throughput, efficiency `eta_disk` and concurrent load

| Scenario | Base (HT-3, eta 0.8) | Disk class HT-2 (150 MB/s) | Disk class HT-4 (500 MB/s) | eta 1.0 | eta 0.5 | Load λ 0.7 | λ 0.5 | λ 0.25 (idle scrub cap, stress) | λ 0.05 (busy scrub cap, stress) |
|---|---|---|---|---|---|---|---|---|---|
| Small | 0.35 | 0.58 | 0.17 | 0.28 | 0.56 | 0.50 | 0.70 | 1.39 | 6.95 |
| Medium | 1.46 | 2.43 | 0.73 | 1.17 | 2.34 | 2.09 | 2.92 | 5.84 | 29.2 |
| Large | 6.95 | 11.6 | 3.48 | 5.56 | 11.1 | 9.94 | 13.9 | 27.8 | 139 |
| Very Large | 34.8 | 58.0 | 17.4 | 27.8 | 55.6 | 49.7 | 69.6 | 139 | 695 |

Factors: `T ∝ 1 / (disk_nominal × eta_disk × λ)`. Swings (largest over smallest): disk class HT-2 to HT-4 is 3.33; `eta_disk` 1.0 to 0.5 is 2.00; load 1.0 to 0.5 is 2.00; the scrub-cap stress cases are 4 and 20. This agrees with SN4 of [sensitivity-benchmark-slo.md](./sensitivity-benchmark-slo.md) (`eta_disk` swing 2.0).

If the verification re-read shares the scrub cap of A-135 (a question the documents do not answer), `T_verify` rises by 4 to 20 times and the Large base figure becomes 27.8 h to 139 h, which exceeds the Critical cap. Whether verification is subject to that cap is an open question that **changes which parameter set is workable** and is not settled here.

### 9.2 Manifest size

Library bytes through `photo_mb` and `video_mb` (A-CM02, A-CM03), HT-3, `eta_disk` 0.8. Values in hours with the factor to base in brackets.

| Scenario | Base (5 MB, 400 MB) | Both low (3 MB, 150 MB) | Both high (8 MB, 1000 MB) | Video only low (150 MB) | Video only high (1000 MB) |
|---|---|---|---|---|---|
| Small | 0.35 | 0.15 (0.42) | 0.81 (2.32) | 0.17 (0.50) | 0.76 (2.20) |
| Medium | 1.46 | 0.63 (0.43) | 3.34 (2.28) | 0.77 (0.52) | 3.13 (2.14) |
| Large | 6.95 | 2.93 (0.42) | 16.1 (2.32) | 3.48 (0.50) | 15.3 (2.20) |
| Very Large | 34.8 | 14.6 (0.42) | 80.6 (2.32) | 17.4 (0.50) | 76.4 (2.20) |

Swing 5.5 (2.32 / 0.42). Average video size dominates, in line with SN1. Because `B_reread` is read from the manifest at run time, this uncertainty affects the choice of a value now and does not change a stored `D_V`. Library growth per year (A-SB09) is not modeled here. With B1 the verification time grows with the library.

### 9.3 Share of a metered or remote repository

`f` is the share of manifest bytes read from a remote repository, read in sequence with the local part (PE-F6), WAN downlink 200 Mbps = 25 MB/s (base, A-CM18). Remote reads run at `min(WAN, disk)`. The model does not cover provider-side hashing, which would avoid the transfer, nor egress cost.

| Scenario | f = 0 | f = 0.25 | f = 0.5 | f = 1 | f = 1, WAN 500 Mbps (low) | f = 1, WAN 50 Mbps (high) |
|---|---|---|---|---|---|---|
| Small | 0.35 | 1.0 | 1.6 | 2.8 | 1.1 | 11.1 |
| Medium | 1.46 | 4.0 | 6.6 | 11.7 | 4.7 | 46.7 |
| Large | 6.95 | 19.1 | 31.3 | 55.6 | 22.3 | 222 |
| Very Large | 34.8 | 95.6 | 157 | 278 | 111 | 1,113 |

Example arithmetic (Large, f = 1, WAN 200 Mbps): `B / R_wan = 5.00732e12 / 25e6 = 200,293 s = 55.6 h`. This is the largest swing of any single input (8.0 times at the base WAN rate, 32 times at the high-case rate). With a remote repository the cap of S2 binds for Large at some `f` between 0.25 and 0.5 (`3 × 19.1 = 57 h` is below 72 h, `3 × 31.3 = 94 h` is above). For `f` = 0.5 S4 gives 94 h, and for `f` = 1 it gives `3 × 55.6 = 167 h`.

### 9.4 Concurrent load as a result of overlapping runs

Overlapping runs against one repository, which B1 and a 1 h RPO can cause (section 8.2), divide `R` among `n` runs, so `T_verify` becomes `n × T_verify`. This is the same effect as `λ = 1/n` in section 9.1.

### 9.5 Number of backup copies

`backup_copies` is 1, 1 and 2 (A-CM10: Medium). The proposal gives one `D_V` per run and does not say how several repositories are verified. Read in sequence, `T` is multiplied by the number of copies: 2 copies on HT-3 base is 0.70 h (Small), 2.92 h (Medium), 13.9 h (Large) and 69.6 h (Very Large). If one copy is local and one remote (`f = 1` for the second), the sum is 3.1 h, 13.1 h, 62.6 h and 313 h. If the copies are read in parallel on separate hosts, the value is the maximum over the copies and equals the slowest one. Whether `D_V` covers each repository separately or all together is an open point of the proposal and changes the cap findings of section 7: with a local plus a remote copy read in sequence, `T` is 62.6 h for Large base and 313 h for Very Large base, so `k × T` is above 72 h for both.

### 9.6 Cap binding under combined changes

`m_cap = D_cap / (k × T_verify)` (PE-F7) for Critical scope (72 h), HT-3, base case, whole manifest. A value below 1 means the cap already binds. The combined slowdowns of section 7.4 (a to d) range from 1.6 to 3.2, and the remote-share multipliers of section 9.3 from 2.7 to 8.0 (f = 0.25 to 1).

| Scenario | `T_verify` base (h) | `m_cap` S1 (k = 2) | S2 (k = 3) | S3 (k = 5) |
|---|---|---|---|---|
| Small | 0.348 | 103 | 69.0 | 41.4 |
| Medium | 1.461 | 24.7 | 16.4 | 9.86 |
| Large | 6.955 | 5.18 | 3.45 | 2.07 |
| Very Large | 34.77 | 1.04 | 0.69 | 0.41 |

For Large on S2 the cap binds at a slowdown of 3.45. That is above slowdowns a to d (1.6 to 3.2) and below e (4.0). A remote share of 0.25 alone gives a factor of 2.75 (19.1 / 6.95), so a remote share of 0.25 combined with slowdown a (2.75 × 1.6 = 4.4) is enough [D]. Very Large already binds in S2 and S3 without any change, and in S1 after a 4% increase.

### 9.7 Sensitivity summary

| Input | Assumption | Swing in `T_verify` | Rank |
|---|---|---|---|
| Remote share and WAN downlink | A-CM18, A-CM10 | 8 (base WAN) to 32 (high-case WAN) | 1 |
| Scrub-cap style limit on verification (if applied) | A-135 | 4 to 20 | 2 |
| Manifest size (video and photo size) | A-CM02, A-CM03, A-CM12 | 5.5 | 3 |
| Disk class (HT-2 to HT-4) | A-CM28 | 3.3 | 4 |
| Number of copies read in sequence | A-CM10 | 2 | 5 |
| `eta_disk` | A-CM16 | 2.0 | 5 |
| Concurrent load | PE-4, A-CM19 | 2.0 | 5 |

## 10. Evidence that would replace each Assumption

| Assumption or parameter | Present value and confidence | Evidence that replaces it | Benchmark (in [sensitivity-benchmark-slo.md](./sensitivity-benchmark-slo.md)) | Which sets it changes |
|---|---|---|---|---|
| `eta_disk` (A-CM16) and PE-1 disk nominal (A-CM28) | 1.0 / 0.8 / 0.5, Low | Measured sequential read of the repository volume, and a SHA-256 pass over the same data | **B-07** (sequential rate, ratio to the nominal rate, second stream, SHA-256 check of A-134) | `k` of S1 to S4: B-07 gives the real spread that `k` is meant to cover |
| Concurrent load PE-4 (A-CM19) | 1.0 / 0.7 / 0.5 proxy, Low | Change in read rate while backup, scrub or repair runs | **B-11** (interference), B-07 (second stream) | `k` and the `m_cap` of section 9.6 |
| Does verification fall under the A-135 scrub cap | Not stated in any document | A design decision, then B-07 check of the scrub cap | B-07 ("the scrub rate cap check") | All sets: the 4 to 20 times of section 9.1 |
| Photo and video size, tier shares (A-CM02, A-CM03, A-CM12) | 3 to 8 MB, 150 to 1000 MB, shares Low | Library survey of at least 5 libraries | **B-10** | The scenario table and whether Very Large is realistic for the cap |
| WAN downlink (A-CM18), network efficiency (A-CM15), remote share | 500 / 200 / 50 Mbps, Low | WAN down throughput on three days | **B-08** | S4 vs S1 to S3 where a remote repository is used |
| Restore and checksum-read throughput on a full library | Not measured | Whole-procedure restore with caches dropped. Includes a read and checksum pass of the whole manifest, so it checks PE-F3 end to end. | **B-06** (SLO-06 full local restore throughput, 35 MB/s median target) | `T_verify` for all sets |
| Per-object overhead of verifying many small objects (O-3) | Not in the model | No existing benchmark measures a verify re-read per object. B-06 and B-07 measure bytes per second. A telemetry or a new benchmark is needed. | none today | `D_min` of S1 to S4 |
| Back-off and retry time of one object, repository restart time (basis of `D_min`) | Not defined (A-133 gives 3 attempts) | Observed retry and back-off times in operation | none today (O-1 of the proposal for run liveness) | `D_min` of S1 (15 min) to S3 (6 h) |
| Number of backup copies and whether a second one is remote (A-CM10, A-103, A-106) | 1 / 1 / 2, Medium | A topology and policy decision, not a measurement | none | Section 9.5 |
| Cap value 72 h / 168 h / 336 h (A-111) | Low | Reviewer decision on policy, supported by B-06 restore results and the first real capacity gap | B-06 (indirect) | `D_cap` of S1 to S3 and the existence of S4 |
| Hardware tier of the repository device (PE-3) | Not given in A-CM13 | Specification of the repository device | B-07 on the tier | Section 6 and 7 |

## 11. Ranking of the alternatives on stated criteria

The ranking states which set is better on each criterion. It does not say which set to adopt, and it does not weigh the criteria against each other. Ranks refer to sections 5 to 9.

| # | Criterion | 1st | 2nd | 3rd | 4th | Basis |
|---|---|---|---|---|---|---|
| 1 | Lowest risk of false invalidation where the cap does not bind (higher `S_tol`) | S3 (5.0) | S2, S4 (3.0) | S1 (2.0) | none | Section 7.4 |
| 2 | Lowest risk of false invalidation where the cap binds, for example Very Large base on HT-3 | S4 (3.0) | S2, S3 (2.07) | S1 (2.00) | none | Section 7.4. S4 is best only because it has no cap. In Very Large high on HT-3 S1 to S3 all give 0.56 and fail |
| 3 | Shortest delay before a stalled run is declared INVALID | S1 | S2 | S3 | S4 (unbounded at the top end) | Sections 7.1, 7.2 |
| 4 | Bounded wait, so that `D_V` never exceeds the validation deadline of its tier | S1, S2, S3 (tied) | none | none | S4 | S4 reaches 388 h, above the 336 h Standard deadline |
| 5 | Fewest cases in which the cap binds on HT-3 (of 12) | S1 (1) | S2, S3 (3) | S4 (cap absent, `kT` exceeds 72 h in 3) | none | Section 7.2 |
| 6 | Closeness of `D_min` to the Critical RPO of 1 h | S2, S4 (equal) | S1 (below) | S3 (6 times) | none | Section 8.4. A `D_min` below the RPO can be called closer or farther by the Reviewer. Listed here by absolute distance: S2 = S4 (0), S1 (0.75 h), S3 (5 h) |
| 7 | Consistency with the rules of the proposal (finite cap, `D_cap` not above C1) | S1, S2, S3 (tied) | none | none | S4 (breaches section 4.4 rule 2) | Section 3.2, item 7 |
| 8 | Dependence on Low-confidence input that cannot be replaced by B-xx | S4 | S1, S2, S3 | none | none | S4 does not use A-111. S1 to S3 use A-111 through the cap, and `D_min` for all four has no benchmark (section 10) |
| 9 | Sensitivity of the outcome to the `eta_disk` and load assumptions | S3 | S2, S4 | S1 | none | Section 7.4: slowdowns a to f |

No set is first on all criteria. Criteria 1 and 2 pull towards larger `k` or no cap. Criteria 3, 4 and 7 pull towards smaller values and a finite cap. The Reviewer weighs them.

## 12. Limits of this evaluation

1. Every figure is derived from Low-confidence estimates. No benchmark result exists ([sensitivity-benchmark-slo.md](./sensitivity-benchmark-slo.md), section 6.6, `benchmark-results.md` does not exist).
2. The comparison assumes B1 (whole manifest). Under option B2 (reuse by content identity, open item O-2) only `B_reread` changes. Every table in sections 6 to 9 would be rescaled by the ratio of the new `B_reread` to `B`. The formulas and sets do not change.
3. Only the disk-bound local read is modeled in detail. Per-object overhead (O-3), provider-side hashing and egress cost are not modeled.
4. The guard options G1 and G2 and the run-liveness definition (O-1) are not evaluated here.
5. The alternatives are comparison points. The numbers 2, 3, 5, 15 min, 1 h, 6 h are the options already in the proposal (K1 to K3, F1 to F3). No new value of `k`, `D_min` or `D_cap` is introduced. Section 16 adds the cap values 1 h (proposal option C3), 168 h and 336 h (the C1 values of the lower tiers) and "none" as comparison points only.
6. (Revision 0.2.0) The inputs PE-8 (change volume), PE-9 (run interval) and PE-10 (storage price) are Low-confidence illustrations without a source. They size held bytes and exposure windows in sections 16 and 17 and do not enter `T_verify`.
7. (Revision 0.2.0) Whether the runs of one lineage are serial or may overlap is not defined in any document (open item O-1). Sections 16 and 17 give both readings.
8. (Revision 0.2.0) The classes of an infeasible deadline (section 15) and the exception path are described for the Reviewer. No state, guard, cause code or alert text is adopted, and no other file is changed.

## 13. Low-to-high workload variation (revision 0.2.0)

Sections 6 to 9 of version 0.1.0 already tabulate low, base and high. This section states the **whole low-to-high span** explicitly, separates its two causes, and corrects the headroom statement. Case convention as in section 4: low is the optimistic case, high the pessimistic case. All values are [D] with Low confidence. The sources are A-CM02, A-CM03, A-CM06, A-CM07, A-CM08 (size), A-CM16 (rate), A-CM28 (tier rates).

### 13.1 Two causes, multiplied

`T_verify = B / R` (PE-F3). `B` changes with the library bytes, `R` with `eta_disk`.

| Factor | Low to base | Base to high | **Low to high** | Arithmetic |
|---|---|---|---|---|
| Size, `B` (Small, Large, Very Large) | 2.38 | 2.32 | **5.53** | `B`: 105.1 / 250.4 / 581.4 GB for Small; the Large and Very Large ratios are the same because the mix is the same |
| Size, `B` (Medium) | 2.33 | 2.29 | **5.34** | 450.5 / 1,051.6 / 2,405.9 GB |
| Rate, `eta_disk` (A-CM16) | 1.25 | 1.60 | **2.00** | 1.0 / 0.8, 0.8 / 0.5, 1.0 / 0.5 |
| `T_verify`, Small, Large, Very Large | 2.98 | 3.72 | **11.06** | 2.38 × 1.25 = 2.98, 2.32 × 1.6 = 3.72, 5.53 × 2.0 = 11.06 |
| `T_verify`, Medium | 2.92 | 3.66 | **10.68** | 2.33 × 1.25, 2.29 × 1.6, 5.34 × 2.0 |

The spread between hardware tiers is `disk_HT-5 / disk_HT-1 = 2000 / 100` = **20** (A-CM28). The full range of `T_verify` over the five tiers and the three cases is therefore about 11.06 × 20 = **221** (Medium 214).

### 13.2 Every library scenario over the tier range, whole manifest, local repository

Hours. Each cell is low / base / high. The full 60-cell table is section 6.1. `R` (MB/s, low / base / high): HT-1 100 / 80 / 50, HT-3 250 / 200 / 125, HT-5 2000 / 1600 / 1000.

| Scenario | HT-1 (slowest) | HT-3 | HT-5 (fastest) | Smallest value, largest value | Span |
|---|---|---|---|---|---|
| Small | 0.29 / 0.87 / 3.23 | 0.12 / 0.35 / 1.29 | 0.015 / 0.04 / 0.16 | 0.015 h (HT-5 low), 3.23 h (HT-1 high) | 221 |
| Medium | 1.25 / 3.65 / 13.4 | 0.50 / 1.46 / 5.35 | 0.06 / 0.18 / 0.67 | 0.06 h, 13.4 h | 214 |
| Large | 5.84 / 17.4 / 64.6 | 2.34 / 6.95 / 25.8 | 0.29 / 0.87 / 3.23 | 0.29 h, 64.6 h | 221 |
| Very Large | 29.2 / 86.9 / **323** | 11.7 / 34.8 / **129** | 1.46 / 4.35 / 16.2 | 1.46 h, 323 h | 221 |

Largest value as a multiple of the Critical cap of 72 h: Small 3.23 / 72 = 0.045, Medium 13.4 / 72 = 0.19, Large 64.6 / 72 = 0.90, **Very Large 323 / 72 = 4.49**. Only Very Large exceeds the cap. Section 14 lists the cells.

### 13.3 Headroom of `k`, corrected

The earlier statement (proposal section 4.1 options K1 and K2, repeated in section 3.2 item 5) used the **base-to-high** move of `eta_disk` (1.6). The table below gives headroom `k / slowdown` for the spans that matter. Headroom below 1 means a healthy run at that slowdown is invalidated. Applies where neither `D_min` nor the cap binds.

| Slowdown source | Slowdown | k = 2 | k = 3 | k = 5 | Arithmetic |
|---|---|---|---|---|---|
| Base to high, rate only (the old figure) | 1.60 | 1.25 | 1.88 | 3.13 | 2 / 1.6, 3 / 1.6, 5 / 1.6 |
| **Low to high, rate only (whole span)** | **2.00** | **1.00** | **1.50** | **2.50** | 2 / 2.0, 3 / 2.0, 5 / 2.0 |
| Low to high, load 0.7 (PE-4) | 2.00 / 0.7 = 2.86 | 0.70 | 1.05 | 1.75 | 2.0 / 0.7 = 2.857 |
| Low to high, load 0.5 | 2.00 / 0.5 = 4.00 | 0.50 | 0.75 | 1.25 | 2.0 / 0.5 |
| Low to high, two copies read in sequence (section 9.5) | 2.00 × 2 = 4.00 | 0.50 | 0.75 | 1.25 | 2 copies multiply `T` by 2 |

Reading: the "25% headroom" of K1 holds only when the estimate is made at the base-case rate. When the estimate uses the nominal or low-case rate, K1 has no headroom, K2 has 50%, and K2 fails as soon as a second source of slowdown above 1.5 is added (load 0.7 adds 1.43). The **size** span (5.53) does not enter these figures. `B_reread` is read from the manifest at run time (section 6.2), so a stored `D_V` already contains the real size. The size span matters when the Reviewer picks the cap for a **population** of libraries (section 14), not when a single run computes its own deadline.

### 13.4 Mixed cases: size and rate varied independently

Case-matched cells (low size with low rate penalty, and so on) are the diagonal. Real libraries can sit anywhere on the grid. `T = B / (disk × 1e6 × eta_disk) / 3600`. Hours on HT-3 (250 MB/s nominal), Critical cap 72 h.

| Size case (`B`) | `eta` 1.0 (low), R = 250 MB/s | `eta` 0.8 (base), R = 200 MB/s | `eta` 0.5 (high), R = 125 MB/s |
|---|---|---|---|
| **Large** low (2,102.3 GB) | 2.34 | 2.92 | 4.67 |
| Large base (5,007.3 GB) | 5.56 | 6.95 | 11.1 |
| Large high (11,627.1 GB) | 12.9 | 16.1 | 25.8 |
| **Very Large** low (10,511.5 GB) | 11.7 | 14.6 | 23.4 |
| Very Large base (25,036.6 GB) | 27.8 | 34.8 | 55.6 |
| Very Large high (58,135.6 GB) | 64.6 | **80.7** | **129.2** |

Worked cell: Very Large high, `eta` 0.8: `58,135.6e9 / 200e6 = 290,678 s = 80.7 h`, which is above 72 h. The case-matched cells are the diagonal (2.34, 6.95, 25.8 for Large and 11.7, 34.8, 129.2 for Very Large). The off-diagonal cells add **one infeasible cell on HT-3**, Very Large high at the base rate (80.7 h). Section 14 finds all such cells.

### 13.5 What the span does to `D_V` (comparison pair k = 3, D_min = 1 h, cap 72 h; HT-3)

From section 7.2. Hours, low / base / high: Small 1.00 / 1.04 / 3.88. Medium 1.50 / 4.38 / 16.0. Large 7.01 / 20.9 / **72.0** (uncapped 77.5). Very Large 35.0 / **72.0** (uncapped 104) / **72.0** (uncapped 388). The stored `D_V` of a given library varies by the rate span (2.0) between runs. It varies by the full 11 across libraries. A single cap has to serve all of them, which is why the cap, and not `k`, decides the large end.

## 14. Cases in which `D_cap` is below the healthy `T_verify`

### 14.1 Why this is a different kind of failure

`D_V = min( D_cap , max( D_min , k × T_verify ) )` (PE-F4). For any `D_min` and any `k`:

```
D_V  <=  D_cap                       because of the outer min
D_cap < T_verify   =>   D_V < T_verify
```

A healthy run needs `T_verify` to finish, so it is stopped before it can finish. This holds for `k` = 1, 3, 5, 1000 and for every `D_min`: raising `k` or `D_min` raises only the inner `max`, and the outer `min` removes the increase. The proposal's rule 2 (section 4.4) sets only `k ≥ 1`, so `k` may rise, but a larger `k` does not help. It also forbids a `D_cap` above the C1 value of the highest tier in scope, so the cap cannot be raised within the proposal. Only four things can change the outcome: the cap itself, the byte basis `B_reread` (open item O-2), the read rate `R_read` (hardware, load, location), or the run scope. Nothing about the data is wrong in these cases, so repair, rerun and retry cannot help either.

### 14.2 The cells found, Critical in scope (cap 72 h under PE-6)

Method: the script of Appendix B evaluates `T_verify` for the 4 scenarios × 5 tiers × 3 size cases × 3 rate cases = 180 combinations (read-only run of `capacity_model.py` with `python -B`) and lists those above 72 h. 11 of 180 are above. Four are case-matched (the diagonal of section 6.1). Seven need a size case and a rate case that differ.

| # | Scenario, tier | Size case | Rate case (`eta_disk`) | `B` (GB) | `R` (MB/s) | `T_verify` | `T_verify` − 72 h | Case-matched? |
|---|---|---|---|---|---|---|---|---|
| 1 | Very Large, HT-1 | base | base (0.8) | 25,036.6 | 80 | **86.9 h** | +14.9 h | yes |
| 2 | Very Large, HT-1 | base | high (0.5) | 25,036.6 | 50 | 139.1 h | +67.1 h | no |
| 3 | Very Large, HT-1 | high | low (1.0) | 58,135.6 | 100 | 161.5 h | +89.5 h | no |
| 4 | Very Large, HT-1 | high | base (0.8) | 58,135.6 | 80 | 201.9 h | +129.9 h | no |
| 5 | Very Large, HT-1 | high | high (0.5) | 58,135.6 | 50 | **323.0 h** | +251.0 h | yes |
| 6 | Very Large, HT-2 | base | high | 25,036.6 | 75 | 92.7 h | +20.7 h | no |
| 7 | Very Large, HT-2 | high | low | 58,135.6 | 150 | 107.7 h | +35.7 h | no |
| 8 | Very Large, HT-2 | high | base | 58,135.6 | 120 | 134.6 h | +62.6 h | no |
| 9 | Very Large, HT-2 | high | high | 58,135.6 | 75 | **215.3 h** | +143.3 h | yes |
| 10 | Very Large, HT-3 | high | base | 58,135.6 | 200 | 80.7 h | +8.7 h | no |
| 11 | Very Large, HT-3 | high | high | 58,135.6 | 125 | **129.2 h** | +57.2 h | yes |

The three cases named in the instruction (Very Large base on HT-1, Very Large high on HT-1 to HT-3) are rows 1, 5, 9 and 11. The **others** found are rows 2 to 4, 6 to 8 and 10. No Small, Medium or Large combination exceeds 72 h on any tier. Largest values below the cap, for reference: Large high on HT-1 64.6 h and Very Large high on HT-4 64.6 h (`S_tol` = 72 / 64.6 = 1.11), Very Large base on HT-2 58.0 h (1.24).

Arithmetic for the four matched cells: row 1, `25.0366e12 / 80e6 = 312,957 s = 86.93 h`. Row 5, `58.1356e12 / 50e6 = 1,162,712 s = 322.98 h`. Row 9, `58.1356e12 / 75e6 = 775,141 s = 215.32 h`. Row 11, `58.1356e12 / 125e6 = 465,085 s = 129.19 h`. The cap is `72 × 3600 = 259,200 s`.

With a lower cap value the set grows: against **168 h** (a run scoped without Critical, PE-6, shown for completeness) rows 4, 5 and 9 exceed it (201.9 h, 323.0 h, 215.3 h). Against **336 h** none does (largest 323.0 h, 13 h below). Against **1 h** (proposal option C3) 39 of the 60 case-matched cells of section 6.1 exceed the cap.

### 14.3 What would remove each gap (not selected)

`R_needed = B / cap`. Cap 72 h. The rows are the four case-matched cells.

| Cell | `R` now | `R_needed` = `B / 259,200 s` | Rate factor needed | Share of `B` that fits in 72 h at the present `R` (`72 × 3600 × R / B`) | Cap that would suffice (= `T_verify`) |
|---|---|---|---|---|---|
| Very Large base, HT-1 | 80 MB/s | 96.6 MB/s | 1.21 | 20.736e12 / 25.0366e12 = 82.8% | 86.9 h |
| Very Large high, HT-1 | 50 MB/s | 224.3 MB/s | 4.49 | 12.96e12 / 58.1356e12 = 22.3% | 323.0 h |
| Very Large high, HT-2 | 75 MB/s | 224.3 MB/s | 2.99 | 19.44e12 / 58.1356e12 = 33.4% | 215.3 h |
| Very Large high, HT-3 | 125 MB/s | 224.3 MB/s | 1.79 | 32.40e12 / 58.1356e12 = 55.7% | 129.2 h |

Four directions follow, each with a cost the Reviewer weighs. (a) **Raise the cap** above the tier value: this breaches rule 2 of proposal section 4.4 and lengthens the wait for every stalled run (section 16). (b) **Reduce `B_reread`** (Critical-only runs, incremental re-read under B2): changes what a run verifies, open item O-2 (section 17). (c) **Faster read path** (a faster tier, less load, a local copy): HT-4 nominal 500 MB/s gives `R` of 250 MB/s at the high rate, `T` = 58,135.6e9 / 250e6 = 64.6 h, which is within 72 h. (d) **Do not start the run** (section 15). Nothing in the proposal as written gives a fifth way.

### 14.4 Cases in which the cap binds but a healthy run still finishes

For comparison with section 14.2: a cap below `k × T_verify` but above `T_verify` still lets a healthy run finish at the cost of less headroom. With the comparison pair k = 3, D_min = 1 h: Large high on HT-1, HT-2, HT-3, Very Large low on HT-1, Very Large base on HT-2 and HT-3, Very Large high on HT-4 (7 cells, in addition to rows 1, 5, 9 and 11 above). The slowdown they tolerate is `72 / T_verify`: 1.11 (Large high HT-1), 1.67, 2.79, 2.47, 1.24, 2.07, 1.11. These are the cells where the Low-confidence assumption A-111 decides the outcome. The tolerated slowdown in all of them is below the 2.0 low-to-high span of section 13.3, except Large high HT-3 (2.79) and Very Large base HT-3 (2.07) and Very Large low HT-1 (2.47).

## 15. Infeasible deadline versus failed run

### 15.1 Definitions

| Term | Definition | Condition | When it can be known |
|---|---|---|---|
| **Infeasible deadline** | The cap `D_cap` is below the time a healthy run needs: `D_cap < T_verify`. Every healthy run would time out. | A configuration and capacity condition. It depends on `B_reread`, `R_read`, `D_cap`. | **Before the run.** `B_reread` is known at step 3 of the run (backup-architecture section 5.1), `D_cap` is a Policy value, and `R_read` is an estimate. |
| **Failed run** | A run that ended, or exhausted its retries, with at least one failed object recorded (proposal section 8: cause codes `missing`, `checksum-mismatch`, `unreadable-after-retries`), or that ended without completion with run-end evidence. | An event during the run. | Only **during or after** the run. |
| **Stalled run** (neighbouring case, not a third type) | A live run that makes no progress. Reaches the deadline path (`verification-deadline-expired-incomplete`). | An event during the run. | At the deadline, or earlier if run liveness (O-1) is defined. |

The two differ in what repetition does. A failed run can succeed on rerun after repair, a restored repository or a lost object being rewritten. An infeasible run is invalidated again on every rerun until `B_reread`, `R_read` or `D_cap` changes, because the same size and the same rate give the same `T_verify`.

### 15.2 Classes of infeasibility, by how certain the prediction is

The estimate of `R_read` is the only uncertain input. Classify each (scenario size case, tier) pair by the rate that makes `T_verify` exceed the cap. Rates: `eta_disk` 1.0 (nominal, unloaded, the best admissible), 0.8 (base), 0.5 (high). The comparison pair for class D is k = 3.

| Class | Condition | Meaning | Cells (of 60 size-case × tier pairs) |
|---|---|---|---|
| A, certain | `T(eta 1.0) > cap` | No admissible rate lets a healthy run finish. | Very Large high on HT-1 (161.5 h), HT-2 (107.7 h): **2** |
| B, infeasible at the estimate | `T(eta 0.8) > cap ≥ T(eta 1.0)` | Infeasible at the base-case rate. Feasible only if the disk runs at its nominal rate. | Very Large base on HT-1 (69.5 / **86.9** / 139.1 h), Very Large high on HT-3 (64.6 / **80.7** / 129.2 h): **2** |
| C, at risk | `T(eta 0.8) ≤ cap < T(eta 0.5)` | Feasible at the estimate, infeasible at the high-case rate or under load. | Very Large base on HT-2 (46.4 / 58.0 / 92.7 h): **1** |
| D, cap binds | `T(eta 0.5) ≤ cap < k × T(eta 0.8)` | Feasible at every admissible rate, but the cap, not `k`, sets `D_V`. Not infeasible. | Large high HT-1, HT-2, Very Large low HT-1, HT-2, Very Large base HT-3, Very Large high HT-4: **6** |
| ok | `k × T(eta 0.8) ≤ cap` | | 49 |

Counts if the pre-run check declares "infeasible" at each threshold: A only 2, A + B 4, A + B + C 5, A to D 11 of 60. The first threshold gives no false alarm under the stated assumptions and misses the 2 class B pairs, which fail at the estimated rate. The second threshold (A + B) is the same four pairs as the case-matched cells of section 14.2 (rows 1, 5, 9, 11). The later thresholds declare a gap for runs that may still finish. The right threshold depends on how well `R_read` is known, which is benchmark B-07 (section 19).

### 15.3 How the two are told apart in the records

| Aspect | Infeasible deadline | Failed run |
|---|---|---|
| Trigger | `D_cap < T_est`, `T_est = B_reread / R_est` | Run-end evidence, or failed-object record with retries exhausted |
| Known before the run | **Yes** (`B_reread` from step 3, `D_cap` and `R_est` from Policy and measurement) | No |
| Objects | None failed. Unverified objects at an eventual deadline carry the code `unverified-at-deadline` and are **not** counted as failed | One or more failed objects with a cause code and the number of attempts |
| Data | Not suspected. No repair, scrub or corruption alert applies | `missing` and `checksum-mismatch` are suspected damage. `unreadable-after-retries` is not reported as corruption (proposal section 8, rule 4) |
| Rerun | Same outcome until `B_reread`, `R_read` or `D_cap` changes | May succeed |
| Reaction at the pre-run check | **Report a verification capacity gap** (proposal section 3.2 rule 1) and **do not start** a run that is certain to be invalidated. A run may start only under an **explicit exception approved by the Reviewer** (for example to gather B-07 evidence), recorded with the cell, `T_est` and `D_cap` | Not applicable. The run has started |
| Reaction after an unannounced overrun | If it was not predicted, it appears as a deadline expiry (`verification-deadline-expired-incomplete`) and looks like a stall. The log should say whether `T_est` was above the cap, so the rerun is not repeated blindly | Invalidation under the guard (G1 or G2, task 20.1) |
| Effect on the latest VALIDATED point | None (INV-028) | None (INV-028) |
| Product wording (proposal section 7.5) | A third wording would be needed: for example "Verification not started. This library cannot be read within the allowed time." No wording is adopted here | "Failed. Objects could not be verified. The previous validated point remains the recovery source." |

### 15.4 Cost of starting a run that is certain to be invalidated

The read is wasted. Bytes read before the stop are `D_V × R`. With the cap binding, `D_V = 72 h`.

| Cell (case-matched) | `R` | Bytes read in vain per run, `72 × 3600 × R` | Runs in 30 days if runs follow each other (`720 / 72`) | Bytes read in 30 days with no VERIFIED point |
|---|---|---|---|---|
| Very Large base, HT-1 | 80 MB/s | 20.7 TB | 10 | 207 TB |
| Very Large high, HT-1 | 50 MB/s | 13.0 TB | 10 | 130 TB |
| Very Large high, HT-2 | 75 MB/s | 19.4 TB | 10 | 194 TB |
| Very Large high, HT-3 | 125 MB/s | 32.4 TB | 10 | 324 TB |

Each of these runs also ties up the repository read path for 72 h, so it lowers the rate for other work (the load factor of PE-4). After 720 h (10 invalid points in a row) no new verified point exists, and the Critical maximum verification age of 30 days (tier row 11, A-111) can be reached [D, reasoning from the row cited]. The capacity gap then becomes a protection gap that no failed object ever signalled. This is the argument for detecting the condition before the run and not at the deadline. It is **not** an argument for any particular fix.

### 15.5 Options for the Reviewer (none adopted)

| Option | Behavior when `T_est > D_cap` | For | Against |
|---|---|---|---|
| X1 | Report the capacity gap before the run. Do not start. | No wasted read. Gap visible at once. | Needs `R_est`, which has Low confidence until B-07. A wrong estimate withholds a run that would have finished. |
| X2 | As X1, but a run may start under a recorded Reviewer exception. | Allows measurement runs (B-07, B-06) on a real library. | Exception handling and an audit entry are needed. The run still ends invalid unless `D_cap` or `R` changes for that run, so an exception that does not change them only buys evidence. |
| X3 | Start the run and let it expire (proposal as written, with the gap recorded). | No new pre-run check. | Section 15.4: 20 TB read in vain per run for Very Large base on HT-1, repeated until the 30-day maximum age. |

## 16. Effect of removing or changing the cap (revision 0.2.0)

The comparison pair is k = 3, D_min = 1 h (the values of S2 and S4). It is used only because at a binding cap the result does not depend on `k` and `D_min` (section 14.1). Nothing here selects S2. The cap alternatives are: 72 h (C1 Critical value), 168 h and 336 h (C1 values of the lower tiers, see PE-6), 1 h (proposal option C3 for Critical), and none (S4).

### 16.1 What each effect means and how it is computed

| Effect | Definition | Formula | Inputs and confidence |
|---|---|---|---|
| Time a stalled run sits abandoned and uncounted | From its start of verification until the Backup_Subsystem stops it. Never counts toward a claim, a pin or compliance (backup-architecture sections 7.5 and 8, rule 7) | `D_V` | PE-F4. Low |
| Time before invalidation | From TRANSFERRED to the transition to INVALID. Under G1 the deadline is the earliest moment even when the run has ended. Under G2 an evidenced end invalidates at once, but a stall with no end evidence still waits for `D_V` | `D_V` | Task 20.1 chooses G1 or G2. Not decided here |
| Age of the newest counted point when the stall is declared | Age of the latest VALIDATED (or later counted) point at that moment, not less than | `W = D_V + I` | PE-9. Low |
| Bytes held only because of the stalled point (upper bound) | Changed bytes written in the window. Most of them are referenced by the next point and would be stored anyway, so the extra cost is below this bound | `held = c × orig × W / 24 h` | PE-8. Low |
| Hold time | Diagnostic retention of an INVALID or abandoned point is 14 days (A-B04, Low). The admin prune action that follows is not modeled | `hold = D_V + 336 h` | A-B04. Low |
| Storage cost of the bound | | `held[TB] × 6 USD × hold / 720 h` | PE-10. Low |
| Effect on pruning | The latest VALIDATED point is never replaced or pruned, whatever happens to a newer point (INV-028, backup-architecture section 7.3 rule 1). Objects referenced only by the stalled point stay until the point is INVALID, 14 days have passed and the administrator prunes (section 4.1 rule 5: prune is an administrative action, never part of a run) | `hold` above | Sources cited |
| Effect on retention pins | An INVALID or abandoned point never pins. A Tombstone committed in the window pins the latest earlier COMMITTED-or-later point `P_prev` (backup-architecture section 3, rule 2). `P_prev` and its objects are kept until the Tombstone time plus the tier retention (30, 180 or 365 days, tier row 9, A-109). A longer window therefore puts more Tombstones on `P_prev` | Extra bytes at most `held` | Deleted share of `c` unknown. Low |

### 16.2 Per scenario and tier

All other cells (every Small and Medium cell, and every Large and Very Large cell not listed) have `3 × T_verify ≤ 72 h`, so `D_V` is **identical** with and without the cap. For them removing or changing the cap among 72 h, 168 h, 336 h and none has no effect. The largest `3 × T_verify` among them is 48.5 h (Very Large high on HT-5) for the larger libraries and 40.1 h (Medium high on HT-1) for the smaller. Table values are case-matched (size, rate, `c` from the same case), HT-n as marked, k = 3, D_min = 1 h. `D_V` in hours. "OK" means a healthy run finishes (`T ≤ D_V`). "INV" means a healthy run is invalidated at `D_V`. Held bytes in GB (bound). Cost in USD for the bound over the hold time. `c × orig` per day is 11.6 GB (Large high), 1.1 GB (Very Large low), 7.5 GB (Very Large base) and 58.0 GB (Very Large high).

| Scenario, case, tier | `T_verify` | Cap 72 h: `D_V`, healthy run | No cap: `D_V` (= 3 T) | Extra time uncounted without cap | Held, cap 72 h / none (GB) | Hold, cap 72 h / none (h) | Cost, cap 72 h / none (USD) |
|---|---|---|---|---|---|---|---|
| Large high HT-1 | 64.6 h | 72.0, OK | 193.8 | +121.8 h | 46 / 105 | 408 / 530 | 0.16 / 0.46 |
| Large high HT-2 | 43.1 h | 72.0, OK | 129.2 | +57.2 h | 46 / 74 | 408 / 465 | 0.16 / 0.29 |
| Large high HT-3 | 25.8 h | 72.0, OK | 77.5 | +5.5 h | 46 / 49 | 408 / 414 | 0.16 / 0.17 |
| Very Large low HT-1 | 29.2 h | 72.0, OK | 87.6 | +15.6 h | 4 / 5 | 408 / 424 | 0.01 / 0.02 |
| Very Large base HT-1 | 86.9 h | 72.0, **INV** | 260.8 | +188.8 h | 30 / 89 | 408 / 597 | 0.10 / 0.44 |
| Very Large base HT-2 | 58.0 h | 72.0, OK | 173.9 | +101.9 h | 30 / 62 | 408 / 510 | 0.10 / 0.26 |
| Very Large base HT-3 | 34.8 h | 72.0, OK | 104.3 | +32.3 h | 30 / 40 | 408 / 440 | 0.10 / 0.15 |
| Very Large high HT-1 | 323.0 h | 72.0, **INV** | 968.9 (40.4 d) | +896.9 h | 232 / 2,400 | 408 / 1,305 | 0.79 / 26.09 |
| Very Large high HT-2 | 215.3 h | 72.0, **INV** | 646.0 (26.9 d) | +574.0 h | 232 / 1,619 | 408 / 982 | 0.79 / 13.25 |
| Very Large high HT-3 | 129.2 h | 72.0, **INV** | 387.6 (16.2 d) | +315.6 h | 232 / 995 | 408 / 724 | 0.79 / 6.00 |
| Very Large high HT-4 | 64.6 h | 72.0, OK | 193.8 | +121.8 h | 232 / 526 | 408 / 530 | 0.79 / 2.32 |

Worked cell, Very Large high on HT-1, no cap: `D_V = 3 × 322.98 = 968.9 h`. `W = 968.9 + 24 = 992.9 h`. `held = 0.001 × 58,000 GB × 992.9 / 24 = 58 GB × 41.37 = 2,400 GB`. `hold = 968.9 + 336 = 1,304.9 h`. `cost = 2.4 TB × 6 × 1,304.9 / 720 = 26.1 USD`. With the 72 h cap: `W = 96 h`, `held = 58 × 4 = 232 GB`, `hold = 408 h`, `cost = 0.232 × 6 × 408 / 720 = 0.79 USD`.

Reading: (a) Storage cost is small in every cell. The bound is at most 4.1% of `orig` (2,400 / 58,000) even without a cap. Money is not the deciding effect. (b) Time is. A stalled Very Large high run sits uncounted for 3 days under the cap, and for up to 40.4 days without it. (c) Without the cap the 4 infeasible cells of section 14 become feasible: the healthy run finishes at `T_verify` (86.9, 323.0, 215.3, 129.2 h). A healthy run that finishes is not abandoned, so for it the dwell time is `T_verify` and not `D_V`. The long dwell applies only to stalled or failed-late runs.

### 16.3 Changing the cap among alternatives, six reference cells

Each entry: `D_V` in hours, then OK (healthy run finishes) or INV (invalidated at `D_V`), then the held-bytes bound in GB. k = 3, D_min = 1 h. Values above 72 h for a run with Critical assets breach rule 2 of proposal section 4.4. They show the effect of the change and are not options within the proposal.

| Cell (`T_verify`) | Cap 1 h | Cap 72 h | Cap 168 h | Cap 336 h | No cap |
|---|---|---|---|---|---|
| Large high HT-3 (25.8 h) | 1.0, INV, 12 | 72.0, OK, 46 | 77.5, OK, 49 | 77.5, OK, 49 | 77.5, OK, 49 |
| Very Large base HT-3 (34.8 h) | 1.0, INV, 8 | 72.0, OK, 30 | 104.3, OK, 40 | 104.3, OK, 40 | 104.3, OK, 40 |
| Very Large base HT-1 (86.9 h) | 1.0, INV, 8 | 72.0, **INV**, 30 | 168.0, OK, 60 | 260.8, OK, 89 | 260.8, OK, 89 |
| Very Large high HT-3 (129.2 h) | 1.0, INV, 60 | 72.0, **INV**, 232 | 168.0, OK, 464 | 336.0, OK, 870 | 387.6, OK, 995 |
| Very Large high HT-2 (215.3 h) | 1.0, INV, 60 | 72.0, **INV**, 232 | 168.0, **INV**, 464 | 336.0, OK, 870 | 646.0, OK, 1,619 |
| Very Large high HT-1 (323.0 h) | 1.0, INV, 60 | 72.0, **INV**, 232 | 168.0, **INV**, 464 | 336.0, OK, 870 | 968.9, OK, 2,400 |

Reading: each step up in the cap lets one more infeasible cell finish and lengthens the stall dwell of the cells already feasible. Of the 60 case-matched cells of section 6.1, a healthy run is invalidated in 39 cells at a cap of 1 h, 4 at 72 h, 2 at 168 h and 0 at 336 h or no cap. The cap of 1 h is below `T_verify` for Medium and Large cells that no one regards as capacity problems. Its effect is therefore to invalidate every run above Small on most tiers, which is the same statement as in proposal option C3.

### 16.4 Effect on the next run on the same lineage

The documents do not say whether the runs of one lineage are serial or may overlap (open item O-1, PE-9). Both readings:

| Reading | What happens to the next run | Numbers |
|---|---|---|
| Serial: the next run starts only after the previous run has ended or is INVALID | The next run starts `D_V` after the stalled one began. During that time the newest counted point does not advance. A rerun after INVALID is a new point. It reuses already-written objects by content identity (backup-architecture section 5.1 step 5) but re-reads the whole manifest again (B1, finding 2 of the proposal), so it costs `T_verify` again | Delay of the next start: `D_V`. Very Large high HT-1: 72 h with the cap, 968.9 h without. With the cap and an infeasible cell, every rerun fails again: 10 invalid points in 720 h (section 15.4) |
| Overlapping: the next run starts on schedule `I` | Runs divide the read rate (section 9.4): `T_eff = n × T_verify`. Utilisation `ρ = T_verify / I`. When `ρ > 1` the repository cannot verify as fast as runs arrive, and no `D_V` helps. Without a cap the runs pile up | With `I` = 24 h, `ρ > 1` where `T_verify > 24 h`: 11 of the 60 case-matched cells (Large high on HT-1 to HT-3, Very Large low on HT-1, Very Large base on HT-1 to HT-3, Very Large high on HT-1 to HT-4). Example: Very Large base on HT-3, `ρ = 34.8 / 24 = 1.45` |

The cap bounds the pile-up (a run is stopped at 72 h). Removing it removes the bound: for `ρ = 1.45` the number of runs in flight grows by 0.45 per `I`, and each is slower than its own estimate, which was computed without the overlap, so its `D_V = 3 T` is reached sooner than the run can finish. [D, reasoning from section 9.4.] This is a separate reason for the cap besides stall dwell time. It does not select a cap value.

### 16.5 Cap alternatives against stated criteria

Over the 60 case-matched cells of section 6.1, comparison pair. Rank 1 is best on that criterion. Criteria are not weighed against each other.

| Criterion | 1 h | 72 h | 168 h | 336 h | None | Ranking (best to worst) |
|---|---|---|---|---|---|---|
| Cells in which a healthy run is invalidated | 39 | 4 | 2 | 0 | 0 | 336 h = none, 168 h, 72 h, 1 h |
| Largest stall dwell `D_V` over the 60 cells | 1.0 h | 72.0 h | 168.0 h | 336.0 h | 968.9 h (40.4 d) | 1 h, 72 h, 168 h, 336 h, none |
| Largest held-bytes bound over the 60 cells (GB) | 60 | 232 | 464 | 870 | 2,400 | 1 h, 72 h, 168 h, 336 h, none |
| Conforms to rule 2 of proposal section 4.4 for a run with Critical assets (finite, not above the C1 value of 72 h) | yes | yes | no | no | no | 1 h = 72 h, then the rest |
| New numbers introduced into the design | 1 (1 h, option C3) | 0 (A-111) | 0 (A-111, lower tier value) | 0 (A-111, lower tier value) | 0 | 72 h, 168 h, 336 h, none = 0, 1 h = 1 |

## 17. Critical tier, evaluated separately (revision 0.2.0)

### 17.1 Source values [S] and what this section does not do

| Item | Value | Source |
|---|---|---|
| RPO, Critical | 1 hour | tier row 15, A-115 (Low) |
| RTO, Critical | 24 hours | row 16, A-116 (Low) |
| Validation deadline, Critical, from COMMITTED | 72 hours | row 11, A-111 (Low) |
| Maximum verification age of a referenced object, Critical | 30 days | row 11, A-111 |
| Cap under C1 for any run with Critical assets | 72 hours | proposal section 4.1, PE-6 |

This section **does not redefine RPO**. It does not say how the RPO is measured or what it promises. It uses the 1 h figure only as a number to compare `T_verify` with: a manifest whose re-read takes longer than an hour cannot be re-read once an hour. A point counts as backed up only from VERIFIED (INV-002), so a long `T_verify` delays a claim and never creates a false one.

Two manifests, per library scenario and case (PE-1, PE-7):

```
whole manifest        B_whole = orig + db                      (option B1)
Critical-only         B_crit  = share_crit × orig + db         (PE-7, not adopted)
share_crit = 2% / 5% / 15% (low / base / high, A-CM12)
```

### 17.2 `T_verify` per scenario and case, hours (whole / Critical-only)

HT-1, HT-3 and HT-5 are shown. All 60 whole-manifest cells are in section 6.1 and all 60 Critical-only cells are in Appendix B output. Rates: section 13.2.

| Scenario | Case | HT-1 | HT-3 | HT-5 |
|---|---|---|---|---|
| Small | low | 0.29 / 0.01 | 0.12 / 0.00 | 0.01 / 0.00 |
| Small | base | 0.87 / 0.04 | 0.35 / 0.02 | 0.04 / 0.00 |
| Small | high | 3.23 / 0.49 | 1.29 / 0.20 | 0.16 / 0.02 |
| Medium | low | 1.25 / 0.03 | 0.50 / 0.01 | 0.06 / 0.00 |
| Medium | base | 3.65 / 0.19 | 1.46 / 0.08 | 0.18 / 0.01 |
| Medium | high | 13.4 / 2.03 | 5.35 / 0.81 | 0.67 / 0.10 |
| Large | low | 5.84 / 0.12 | 2.34 / 0.05 | 0.29 / 0.01 |
| Large | base | 17.4 / 0.89 | 6.95 / 0.36 | 0.87 / 0.04 |
| Large | high | 64.6 / 9.82 | 25.8 / 3.93 | 3.23 / 0.49 |
| Very Large | low | 29.2 / 0.62 | 11.7 / 0.25 | 1.46 / 0.03 |
| Very Large | base | **86.9** / 4.47 | 34.8 / 1.79 | 4.35 / 0.22 |
| Very Large | high | **323** / 49.1 | **129** / 19.6 | 16.2 / 2.45 |

Example arithmetic, Very Large high on HT-1: `B_crit = 0.15 × 58,000 GB + 135.6 GB = 8,835.6 GB`. `T = 8,835.6e9 / 50e6 = 176,712 s = 49.09 h`. For the whole manifest `T = 322.98 h`. The ratio is `322.98 / 49.09 = 6.58`.

### 17.3 Counts over the five tiers, per scenario and case

Number of tiers (of 5) for which `T_verify` is at most the threshold. Whole / Critical-only.

| Scenario | Case | ≤ 1 h (RPO figure) | ≤ 24 h (RTO figure) | ≤ 72 h (cap) | Tiers with `3 × T > 72 h` (cap binds, comparison pair) |
|---|---|---|---|---|---|
| Small | low | 5 / 5 | 5 / 5 | 5 / 5 | 0 / 0 |
| Small | base | 5 / 5 | 5 / 5 | 5 / 5 | 0 / 0 |
| Small | high | 2 / 5 | 5 / 5 | 5 / 5 | 0 / 0 |
| Medium | low | 4 / 5 | 5 / 5 | 5 / 5 | 0 / 0 |
| Medium | base | 2 / 5 | 5 / 5 | 5 / 5 | 0 / 0 |
| Medium | high | 1 / 3 | 5 / 5 | 5 / 5 | 0 / 0 |
| Large | low | 1 / 5 | 5 / 5 | 5 / 5 | 0 / 0 |
| Large | base | 1 / 5 | 5 / 5 | 5 / 5 | 0 / 0 |
| Large | high | 0 / 1 | 2 / 5 | 5 / 5 | 3 / 0 |
| Very Large | low | 0 / 5 | 4 / 5 | 5 / 5 | 1 / 0 |
| Very Large | base | 0 / 2 | 2 / 5 | 4 / 5 | 3 / 0 |
| Very Large | high | 0 / 0 | 1 / 3 | 2 / 5 | 4 / 2 |
| **All 60 cells** | | **21 / 46** | **49 / 58** | **56 / 60** | **11 / 2** |

Findings [D]:

1. **Cap.** With the whole manifest 4 of 60 cells are above 72 h (section 14). With the Critical-only manifest none is: the largest Critical-only value is 49.1 h (Very Large high on HT-1). The slowdown tolerated (`72 / T`) for Critical-only on the formerly infeasible cells: Very Large base HT-1 72 / 4.47 = 16.1, Very Large high HT-3 72 / 19.6 = 3.67, HT-2 72 / 32.7 = 2.20, HT-1 72 / 49.1 = **1.47**. The last is below 2.0 (section 13.3): the cap binds and leaves no `k` headroom.
2. **One-hour figure.** Whole manifest: 21 of 60 cells re-read in at most 1 h. Critical-only: 46 of 60. Critical-only cells above 1 h: Medium high on HT-1, HT-2, Large high on HT-1 to HT-4, Very Large base on HT-1 to HT-3, Very Large high on HT-1 to HT-5 (14 cells).
3. **Interval.** With a run every hour, `ρ = T_verify / 1 h` is above 1 in 39 whole-manifest cells and in 14 Critical-only cells (section 16.4 formulas). With a run every 24 h (PE-9), 11 and 2.
4. **Validation window.** The worst-case time from TRANSFERRED to a validation outcome is `D_V + 72 h`. Under the cap that is at most 144 h (6 days). Without the cap, Very Large high on HT-1 gives `968.9 + 72 = 1,040.9 h = 43.4 days`, which is above the 30-day maximum verification age of Critical (row 11). The cap keeps the sum inside 144 h and inside 30 days, in every cell.
5. **RTO.** `T_verify` is not the restore time. The Capacity_Model restore of Critical assets and the Catalog (F-18) exceeds 24 h in **Very Large high on HT-1, HT-2 and HT-3** (98.4, 65.7 and 39.5 h) and is within it on HT-4 (19.9 h, 83% of the RTO). These are the same three tier cells as rows 5, 9 and 11 of section 14.2. Two independent estimates (verify at `eta_disk`, restore through F-17) therefore point to the same cells, so the capacity gap for Very Large high on HT-1 to HT-3 is not only a verification matter. [D, model run, restore figures not changed by `D_V`.]

### 17.4 Splitting the run by scope: where the gap moves

If a run could be scoped by tier (open item O-2, not adopted), the Critical-only part becomes feasible but the **remainder** (Important and Standard, `B_rest = (1 − share_crit) × orig + db`) is a second run with its own cap. A remainder with Important assets has the cap 168 h (PE-6). Hours, case-matched:

| Cell | `B_crit` (GB) / `T_crit` | `B_rest` (GB) / `T_rest` | Cap 72 h met by Critical-only? | Cap 168 h met by remainder? |
|---|---|---|---|---|
| Very Large base HT-1 | 1,286.6 / 4.5 h | 23,786.6 / 82.6 h | yes | yes |
| Very Large base HT-2 | 1,286.6 / 3.0 h | 23,786.6 / 55.1 h | yes | yes |
| Very Large high HT-1 | 8,835.6 / 49.1 h | 49,435.6 / 274.6 h | yes, `S_tol` 1.47 | **no** (274.6 > 168; 336 h would hold) |
| Very Large high HT-2 | 8,835.6 / 32.7 h | 49,435.6 / 183.1 h | yes, `S_tol` 2.20 | **no** (183.1 > 168; 336 h would hold) |
| Very Large high HT-3 | 8,835.6 / 19.6 h | 49,435.6 / 109.9 h | yes, `S_tol` 3.67 | yes |
| Very Large high HT-4 | 8,835.6 / 9.8 h | 49,435.6 / 54.9 h | yes | yes |

Arithmetic, Very Large high HT-2, remainder: `B_rest = 0.85 × 58,000 + 135.6 = 49,435.6 GB`, `T = 49,435.6e9 / 75e6 = 659,141 s = 183.1 h`. Splitting therefore moves the gap to the remainder for two cells and removes it for the others. It does not remove the need for a cap decision. A split also changes what "a Recovery_Point is verified" means (VERIFIED needs every manifest object, proposal section 6), which is why it is a separate decision.

### 17.5 Whole manifest against Critical-only, summary

| Aspect | Whole manifest (B1) | Critical-only (PE-7) |
|---|---|---|
| Cells above the 72 h cap (of 60) | 4 | 0 |
| Cells where the cap binds at the comparison pair | 11 | 2 |
| Cells re-read within 1 h | 21 | 46 |
| Verifies Important and Standard bytes in the same run | Yes | No. Needs a second run, or those assets have no VERIFIED point (INV-002) |
| Consistent with step 8 of the run as written | Yes | No, changes the VERIFIED guard (O-2) |
| Evidence needed to adopt | B-07, B-11 for `R`; B-10 for `share_crit` | The same, plus a decision on run scope. No benchmark decides it |

## 18. Sensitivity to workload and throughput assumptions, with arithmetic (revision 0.2.0)

### 18.1 One formula

```
R      = disk_nominal × 1e6 × eta_disk × λ                      [B/s]
R_wan  = min( wan_down_mbps × 1e6 / 8 , R )
T      = n_copies × B × [ (1 − f)/R + f/R_wan ] / 3600           [h]
held   = c × orig × (D_V + I) / 24 h                              [B]
```

Inputs: `disk_nominal` (A-CM28, Low), `eta_disk` (A-CM16, Low), `λ` (PE-4, Low), `f` (remote share, no source, Low), `wan_down_mbps` (A-CM18, Low), `n_copies` (A-CM10, Medium), `B` (A-CM02, A-CM03, A-CM06 to A-CM08, Low), `c` (PE-8, Low), `I` (PE-9, Low).

### 18.2 Worked chain, Very Large base on HT-3 (`T` = 34.77 h, 2.07 times below the 72 h cap)

`B = 25.0366e12 B`. `cap = 259,200 s`. Baseline `R = 250e6 × 0.8 = 200e6`: `T = 25.0366e12 / 200e6 = 125,183 s = 34.77 h`.

| Input | Changed value | Arithmetic | `T` (h) | Value at which `T` reaches 72 h (break-even) |
|---|---|---|---|---|
| Disk class, nominal MB/s | HT-2, 150 | 25.0366e12 / (150e6 × 0.8) = 208,638 s | 57.96 | `D* = B / (cap × eta) = 25.0366e12 / (259,200 × 0.8)` = **120.7 MB/s** nominal |
| `eta_disk` | 0.5 | 25.0366e12 / (250e6 × 0.5) = 200,293 s | 55.64 | `eta* = B / (D × cap) = 25.0366e12 / (250e6 × 259,200)` = **0.386** |
| Load `λ` | 0.7 | 25.0366e12 / (200e6 × 0.7) = 178,833 s | 49.68 | `λ* = 34.77 / 72` = **0.483**. `λ` = 0.5 gives 69.55 h |
| Copies read in sequence | 2 | 2 × 34.77 | 69.55 | `n* = 72 / 34.77` = **2.07**. Three copies give 104.3 h |
| Remote share `f`, WAN 200 Mbps = 25 MB/s | 0.25 | 25.0366e12 × (0.75 / 200e6 + 0.25 / 25e6) = 25.0366e12 × 1.375e-8 = 344,254 s | 95.63 | per byte `5e-9 + 3.5e-8 f`; `72 h` needs `1.0353e-8`, so `f* = 5.353e-9 / 3.5e-8` = **0.153** |
| Same, WAN 500 Mbps = 62.5 MB/s | 0.25 | per byte `5e-9 + 1.1e-8 f` | n/a | `f*` = 5.353e-9 / 1.1e-8 = **0.487** |
| Same, WAN 50 Mbps = 6.25 MB/s | 0.25 | per byte `5e-9 + 1.55e-7 f` | n/a | `f*` = 5.353e-9 / 1.55e-7 = **0.035** |
| Average video size | 936 MB break-even | `B = 5e12 + 50,000 × v × 1e6 + 36.6e9 ≤ cap × R = 51.84e12` gives `v ≤ 936 MB` | 72 at 936 MB | base 400 MB, high 1,000 MB (A-CM03): the high-case value is above the break-even |
| Change volume `c` | 0.01%, 0.03%, 0.10% | `T` unchanged under B1. `held` = c × 25,000 GB × (104.3 + 24) / 24 = 13.4, 40.1, 133.6 GB (no cap) | 34.77 | no break-even: `c` changes bytes held and exposure, not `T`. Under B2 (O-2) it would enter `T` |

### 18.3 Effect on the number of infeasible cells (of 60 case-matched cells, cap 72 h)

Each row changes one input for all cells. WAN rates are those of the same case (A-CM18: 500, 200, 50 Mbps), remote reads at `min(WAN, disk)`.

| Change | Cells above 72 h | Added to the four base cells (Very Large base HT-1, Very Large high HT-1, HT-2, HT-3) |
|---|---|---|
| None | 4 | |
| Load `λ` = 0.7 | 7 | Large high HT-1 (92.3 h), Very Large base HT-2 (82.8 h), Very Large high HT-4 (92.3 h) |
| Load `λ` = 0.5 | 8 | The three above and Large high HT-2 (86.1 h) |
| Two copies in sequence | 8 | The same four as for `λ` = 0.5 |
| Remote share 0.25 | 15 | Large high on all five tiers, Very Large base on HT-2 to HT-5, Very Large high HT-4 and HT-5 |
| Remote share 0.5 | 15 | The same set |
| Remote share 1 | 20 | Medium high on all five tiers, plus the 15 above |

Spot checks: Large high HT-1 at `λ` 0.7 is `64.6 / 0.7 = 92.3 h`. Very Large base HT-2 at `λ` 0.7 is `58.0 / 0.7 = 82.8 h`. Large high HT-2 at `λ` 0.5 is `43.06 / 0.5 = 86.1 h`.

### 18.4 Disk rate needed, `D_nominal = B / (cap × 3600 × eta × 1e6)` (MB/s nominal)

For `T ≤ 72 h` and, in brackets, for `3 T ≤ 72 h`. Nominal rates of the tiers (A-CM28): HT-1 100, HT-2 150, HT-3 250, HT-4 500, HT-5 2,000.

| Scenario, case | `B` (GB) | `eta` 1.0 | `eta` 0.8 | `eta` 0.5 |
|---|---|---|---|---|
| Large low | 2,102.3 | 8 (24) | 10 (30) | 16 (49) |
| Large base | 5,007.3 | 19 (58) | 24 (72) | 39 (116) |
| Large high | 11,627.1 | 45 (135) | 56 (168) | 90 (269) |
| Very Large low | 10,511.5 | 41 (122) | 51 (152) | 81 (243) |
| Very Large base | 25,036.6 | 97 (290) | 121 (362) | 193 (580) |
| Very Large high | 58,135.6 | 224 (673) | 280 (841) | 449 (1,346) |

Small and Medium need at most 56 MB/s nominal even for `3 T ≤ 72 h` at `eta` 0.5 (Medium high: 2,405.9 GB gives 28 (1.0), 35 (0.8), 56 (0.5)), which every tier meets. For Very Large high with `3 T ≤ 72 h` only HT-5 (2,000 MB/s) meets the requirement at every `eta`. Example: `25.0366e12 / (259,200 × 0.8) = 120.7e6 B/s`, rounded to 121.

### 18.5 Ranking of inputs by their effect on the infeasible set

1. Remote share (4 to 20 cells, section 18.3): the largest effect, and the least known.
2. Concurrent load and copies read in sequence (4 to 8 cells): each doubles `T` at its limit.
3. Disk class and `eta_disk` (the same 2 to 3.3 times): they decide the four base cells themselves.
4. Library size (5.5 times, video size dominant): decides which scenario is a problem at all. Only Very Large is above 72 h at base rates, and Large only with load.
5. Change volume: no effect on `T` under B1. Affects held bytes and exposure window by a factor of 10 over its range.

## 19. Decision table: alternatives and evidence needed (revision 0.2.0)

This table lists, for each parameter, the alternatives that exist in the proposal or in this document, the criteria on which they differ, and the evidence that would be needed to approve a value. No row recommends a number. "Ranking" is the order on the named criteria only. B-xx are the benchmarks of [sensitivity-benchmark-slo.md](./sensitivity-benchmark-slo.md) section 6.2. Where no benchmark covers the question, the row says so. All present confidence levels are Low.

| # | Parameter | Alternatives | Ranking on stated criteria | Evidence needed to approve a value | Benchmarks | Present evidence |
|---|---|---|---|---|---|---|
| 1 | `k` (safety multiple) | K1 = 2, K2 = 3, K3 = 5 (proposal). Section 13.3 | Headroom over the low-to-high rate span of 2.0 (higher is better): K3 2.50, K2 1.50, K1 1.00. Delay before declaring a stall (shorter is better): K1, K2, K3 | Measured spread of the verification read rate on the repository tier, including load from other work: the ratio of the slowest to the median of at least the number of runs of B-07 and B-11, and the Reviewer's stated percentile. `k` is then compared with that ratio and with the estimate error | B-07 (second stream, ratio to nominal), B-11 (interference) | A-CM16 (0.5 to 1.0), PE-4 proxy. No measurement |
| 2 | `D_min` (floor) | F1 = 15 min, F2 = 1 h, F3 = 6 h (proposal) | Waiting time for tiny runs (shorter is better): F1, F2, F3. Cover for a retry back-off (longer is better): F3, F2, F1 | The total back-off of one object's retry budget `r`, and the longest repository restart that must not invalidate a run. The proposed constraint is `D_min ≥` that back-off | None today. Back-off and per-object overhead are not measured by B-06 or B-07 (section 10, O-1, O-3) | A-133 (3 attempts). No back-off values |
| 3 | `D_cap` (cap) | 72 h (C1 Critical), 168 h, 336 h (C1 lower tiers), 1 h (C3), none (S4). Section 16.5 | Healthy runs invalidated (fewer is better): 336 h = none (0), 168 h (2), 72 h (4), 1 h (39). Stall dwell and held bytes (lower is better): 1 h, 72 h, 168 h, 336 h, none. Rule 2 conformity: 1 h = 72 h | The distribution of `T_verify` in real libraries, from the survey of `B` (B-10) and of `R` (B-07), so that the share of libraries above the cap can be counted. A Reviewer decision on whether a capacity gap is acceptable for a library class, and on the tier values of A-111 | B-10, B-07, B-06 (indirect) | A-111 (Low). Four cells above 72 h at base to high rates (section 14.2) |
| 4 | `B_reread` (byte basis) | B1 whole manifest (proposal, as written). B2 reuse by content identity (O-2). Critical-only run (PE-7). Remainder run (section 17.4) | Cells above 72 h: Critical-only 0, B1 4. Matches step 8 as written: B1 only. Verifies all assets in one run: B1 and B2 | A decision on run scope (task 20.4, O-2) and the effect on the VERIFIED guard. Measured share of unchanged objects between consecutive points (B2) | B-10 (growth, change), none for the guard | Section 17. No measurement of change volume (PE-8) |
| 5 | `R_read` (rate used in the estimate) | Base-case rate (`eta_disk` 0.8, PE-5). Nominal rate. Low-case (pessimistic) rate. Measured rate of the last run on the same repository | Fewest false invalidations: pessimistic, base, nominal. Fewest false capacity-gap reports: nominal, base, pessimistic | Measured sequential read and SHA-256 rate per tier and under load, and its run-to-run variation | B-07, B-11 | A-CM16, A-CM28. No measurement |
| 6 | Pre-run infeasibility check | X1 report and do not start, X2 start only under a Reviewer exception, X3 start and expire (section 15.5). Threshold classes A, A+B, A+B+C, A to D (section 15.2) | Wasted read bytes (fewer is better): X1, X2, X3. Withholding a run that would finish (fewer is better): X3, X2, X1. Threshold: pairs flagged 2, 4, 5, 11 | The accuracy of `R_est` on the repository, from B-07 and B-11, so that false alarm and miss rates of each threshold can be stated. A Reviewer decision on the exception record | B-07, B-11 | Section 15. `R_est` has Low confidence |
| 7 | `r` (retry budget per object) | R1 = 2, R2 = 3, R3 = 5 (proposal) | Time to a failed-object record (shorter is better): R1, R2, R3. Tolerance of a flaky link (higher is better): R3, R2, R1 | Observed rate of transient read errors against a repository, and the back-off between attempts | None today | A-133 (3 attempts, Low) |
| 8 | Several backup copies | One `D_V` for all copies read in sequence. One `D_V` per repository. Copies read in parallel on separate hosts | Cap pressure (lower is better): per repository, parallel, sequence. Simplicity of the record: sequence, per repository, parallel | Topology: whether copies are on separate hosts, and `T` of each | B-07 per repository | A-CM10 (Medium). Section 9.5 |
| 9 | Remote repository share `f` | Verify remotely by reading across the WAN. Use provider-side hashing if verified. Verify only the local copy and test the remote one by sample | Cap pressure (lower is better): sample, provider hashing, WAN read. Strength of the evidence (stronger is better): WAN read, provider hashing, sample | WAN downlink on three days, and whether the provider's hash is accepted as a verify-read by INV-002 | B-08 | A-CM18. Not modeled: provider hashing, egress cost |
| 10 | Run overlap policy (serial or parallel lineage) | Serial. Overlap allowed. Overlap with a limit | Pile-up risk when `T > I` (lower is better): serial, limited overlap, free overlap. Freshness of the newest point (higher is better): free overlap, limited, serial | Definition of run liveness and the writer lease (O-1). `T_verify` and `I` per library | B-11 | Section 16.4 |
| 11 | Critical handling | Whole manifest. Critical-only manifest plus remainder. Whole manifest with a Critical cap | See section 17.5 | Run-scope decision O-2 and its effect on the VERIFIED guard | B-10, B-07 | Section 17 |

### 19.1 What this revision leaves open

Which set (if any) to adopt. The value of `k`, `D_min` and `D_cap`. Whether a capacity gap must stop a run (X1 to X3) and with which threshold. The run scope (O-2), the liveness definition (O-1), the guard option (G1 or G2, task 20.1) and the byte basis. Each depends on the evidence named in the table or on a decision of the Reviewer. This document stops at the ranking.

## Appendix A. Reproduction

Run from `docs/10-validation/`. The script imports `capacity_model.py` and writes nothing (`-B` stops bytecode files). It prints the figures of sections 6, 7 and 9.

```python
import sys; sys.dont_write_bytecode = True
sys.path.insert(0, '.')
import capacity_model as m
H = 3600.0
T = {t['id']: t for t in m.TIERS}

def tv(scn, p, t, load=1.0, f=0.0, copies=1, wan=None, crit=False):
    st = m.storage(scn, p)
    b = st['orig'] * (p['share_crit'] if crit else 1) + st['db']        # PE-F1 (and PE-7)
    rd = t['disk'] * 1e6 * p['eta_disk'] * load                          # PE-F2 (and PE-4)
    rw = min((wan or p['wan_down_mbps']) * 1e6 / 8, rd)
    return b * ((1 - f) / rd + f / rw) * copies / H                      # PE-F3 and PE-F6

def dv(k, dmin, T_h, cap=None):                                          # PE-F4
    v = max(dmin, k * T_h)
    return min(cap, v) if cap else v

for s in m.SCENARIOS:
    for c in m.CASES:
        t = tv(s, m.PARAMS[c], T['HT-3'])
        print(s['name'], c, round(t, 2),
              [round(dv(k, d, t, 72), 2) for k, d in ((2, .25), (3, 1), (5, 6))],
              round(dv(3, 1, t), 2))
```

The set definitions are S1 = (2, 0.25 h, 72 h), S2 = (3, 1 h, 72 h), S3 = (5, 6 h, 72 h), S4 = (3, 1 h, none) for the Critical scope.

## Appendix B. Reproduction of sections 14, 16 and 17 (revision 0.2.0)

Run from `docs/10-validation/` with `python -B` (no bytecode is written, nothing is written to the repository). The script imports `capacity_model.py` read-only. It prints 45 lines: the 11 combinations of section 14.2, the 20 Critical-only rows of section 17.2 (three values each, low, base, high) and the 11 rows of section 16.2. The script was run on 2026-11-30 and its output agrees with the tables above.

```python
import sys; sys.dont_write_bytecode = True
sys.path.insert(0, '.')
import capacity_model as m
H = 3600.0

def T(scn, size_case, tier, rate_case=None, crit=False, load=1.0, f=0.0, copies=1):
    ps, pr = m.PARAMS[size_case], m.PARAMS[rate_case or size_case]
    st = m.storage(scn, ps)
    b = st['orig'] * (ps['share_crit'] if crit else 1) + st['db']            # PE-F1, PE-7
    r = tier['disk'] * 1e6 * pr['eta_disk'] * load                           # PE-F2, PE-4
    w = min(pr['wan_down_mbps'] * 1e6 / 8, r)
    return copies * b * ((1 - f) / r + f / w) / H                            # PE-F3, PE-F6

def dv(k, dmin, t, cap=None):                                                # PE-F4
    v = max(dmin, k * t)
    return min(cap, v) if cap else v

print('Section 14.2: size case x rate case combinations above 72 h')
for s in m.SCENARIOS:
    for t in m.TIERS:
        for a in m.CASES:
            for b in m.CASES:
                x = T(s, a, t, b)
                if x > 72:
                    print(s['name'], t['id'], 'size', a, 'rate', b, round(x, 1), 'matched' if a == b else '')

print('Section 17.2: Critical-only T (low, base, high), all 60 cells')
for s in m.SCENARIOS:
    for t in m.TIERS:
        print(s['name'], t['id'], [round(T(s, c, t, crit=True), 2) for c in m.CASES])

print('Section 16.2: D_V with cap 72 h and without (k=3, D_min=1 h), cells where they differ')
for s in m.SCENARIOS:
    for t in m.TIERS:
        for c in m.CASES:
            x = T(s, c, t)
            if dv(3, 1, x, 72) != dv(3, 1, x):
                print(s['name'], c, t['id'], round(x, 1), round(dv(3, 1, x, 72), 1), round(dv(3, 1, x), 1))
```

The held-byte, hold-time and cost columns of section 16.2 use the formulas of section 16.1 with PE-8 (`c` 0.01%, 0.03%, 0.10% per case), PE-9 (`I` = 24 h) and PE-10 (6 USD per TB-month). The break-even values of section 18.2 are the closed forms printed in the table. The counts of section 18.3 add the arguments `load`, `copies` and `f` to `T`. The Critical-only restore figures of section 17.3 item 5 are `operations(scn, PARAMS[case], tier)['restore_crit'] / 3600` in the model.
