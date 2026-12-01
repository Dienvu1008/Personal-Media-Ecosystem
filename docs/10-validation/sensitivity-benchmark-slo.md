# Sensitivity Analysis, Benchmark Plan and Performance SLOs

| Field | Value |
|---|---|
| Title | Sensitivity Analysis, Benchmark Plan and Performance SLOs |
| Status | Draft |
| Version | 0.1.0 |
| Last updated | 2026-12-01 |
| Linked requirements | [R17](../../.kiro/specs/personal-media-ecosystem/requirements.md) (17.7, 17.8, 17.9) |

## 1. Purpose and scope

This document extends the [Capacity_Model](./capacity-performance-model.md). It does three things:

1. It shows which inputs of the Capacity_Model move its conclusions most (section 4, Requirement 17.7).
2. It defines how estimated figures are kept apart from measured figures, and how benchmarks replace estimates (sections 3 and 6, Requirement 17.7).
3. It defines six performance service level objectives, each with a metric, a percentile, a reference dataset, a hardware tier and a benchmark method (section 5, Requirement 17.8).

The Blueprint is documentation only (Requirement 23). No benchmark has been run, no harness exists, and no SLO is a promise. Every number here is an estimate or a target, labelled with an Assumption identifier and confidence (Requirement 17.9).

This document does not change the Capacity_Model. It reads the script [capacity_model.py](./capacity_model.py) without modification.

## 2. Terms and the labelling rule

| Term | Meaning |
|---|---|
| Estimated figure | A number computed from Assumptions, or a target chosen by judgment. Label **E**. |
| Measured figure | A number observed in a benchmark run that follows section 6 and is recorded in the benchmark results register (section 6.6). Label **M**. |
| Target | The value an SLO requires. A target is a decision, not a prediction. It is labelled E until a measurement shows that it is achievable. |
| Reference profile | A pair of a hardware tier and a reference dataset (section 5.1). |

Labelling rule (Requirement 17.9). Every figure that derives from an Assumption carries the identifier and confidence of that Assumption, or the identifier of the section that lists them. A figure inherits the lowest confidence of the Assumptions behind it. Assumptions introduced here use the prefix `A-SB` and are listed in section 8.

## 3. Estimated and measured figures

### 3.1 Current state

**Measured figures: none.** Every figure in this document, in the Capacity_Model and in every other Blueprint document is estimated. No Assumption in the [assumptions log](./assumptions-log.md) has been confirmed by measurement.

### 3.2 Separation rules

| Rule | Statement |
|---|---|
| S1 | An estimated figure and a measured figure never share a table cell. A table that shows both has one column per kind, headed `E` and `M`. |
| S2 | A measured figure is recorded only in the benchmark results register (section 6.6). The Capacity_Model keeps the estimate. A comparison states both values and the ratio. |
| S3 | A measured figure names the benchmark identifier, the run date, the hardware actually used, the dataset identifier and the sample count. A measurement without these is not recorded. |
| S4 | A measured figure replaces an estimate only through a recorded change to the owning document and to the Assumption. The estimate stays in the history. |
| S5 | A measurement taken on hardware or data that differ from the reference profile is labelled **M-off-profile**. It informs an Assumption but does not close an SLO. |
| S6 | The confidence of an Assumption rises only by the evidence rules of section 6.7. |

### 3.3 Figure classes

| Class | Examples | Source | Becomes measured by |
|---|---|---|---|
| Environment inputs | Photo and video size, Wi-Fi and WAN throughput, disk and network efficiency, replacement lead time | A-CM02, A-CM03, A-CM15 to A-CM18, A-CM22 | Library survey (B-10) and rate calibration (B-07, B-08) |
| Workload inputs | AI frames per video, AI duty, burst size | A-CM08, A-CM26, A-CM27 | AI calibration (B-09), usage telemetry from the first users |
| Derived estimates | Capacity, restore time, rebuild time, Time_At_Risk | Section 7 of the Capacity_Model | Restore and rebuild benchmarks (B-05, B-06) |
| SLO targets | Section 5 | A-SB01 to A-SB08 | Benchmarks B-01 to B-06 |

## 4. Sensitivity analysis (Requirement 17.7)

### 4.1 Method

The analysis is a one-at-a-time sweep of the Capacity_Model. Each input in the table of section 5 of the Capacity_Model is set to its low value, then to its high value, while every other input stays at its base value. The result is compared with the base result. The swing of an input is the larger of the two results divided by the smaller of the three (low, base, high). A swing of 1.00 means no effect.

The sweep ran against two reference profiles of the Capacity_Model: Medium on HT-1 and Large on HT-3. These are the reference tiers of section 7.3 of the Capacity_Model. The figures were produced by calling the functions of `capacity_model.py` read-only with one input replaced. The model itself was not changed, and the check `python capacity_model.py --check-doc capacity-performance-model.md` still reports that the document matches the model.

Limits of the method:

- It does not show interactions. Section 4.4 adds one combined case.
- It varies each input over the low to high range of its Assumption. The ranges are guesses (Low confidence), so the ranking tells which Assumptions most need evidence. It does not tell the probability of a result.
- Inputs not in the model are not swept (section 4.5).

All figures in section 4 are estimates (E) and inherit confidence Low from the Assumptions of the Capacity_Model (A-CM01 to A-CM30).

### 4.2 Ranking of inputs by result

The table lists, for each result, the inputs with the largest swing and the result at their low and high values. "Low input" and "high input" refer to the input values of section 5 of the Capacity_Model. Inputs with a swing under 1.2 are omitted.

**Medium on HT-1 (base result in parentheses)**

| Result | Input (Assumption) | Swing | Result at low input | Result at high input |
|---|---|---|---|---|
| Raw capacity to provision (7.22 TB) | `video_mb` (A-CM03) | 4.1 | 3.79 TB | 15.45 TB |
| | `disk_redundancy` (A-CM14) | 2.0 | 5.78 TB | 11.55 TB |
| | `photo_mb` (A-CM02) | 1.26 | 6.53 TB | 8.25 TB |
| | `share_std` (A-CM12) | 1.24 | 7.71 TB | 6.24 TB |
| | `backup_copies` (A-CM10) | 1.24 | 7.22 TB | 8.92 TB |
| Full restore, local (7.3 h) | `video_mb` (A-CM03) | 4.1 | 3.9 h | 15.7 h |
| | `eta_disk` (A-CM16) | 2.0 | 5.9 h | 11.7 h |
| | `photo_mb` (A-CM02) | 1.26 | 6.6 h | 8.4 h |
| Full restore, cloud (15.4 h) | `wan_down_mbps` (A-CM18) | 6.0 | 8.4 h | 2.1 d |
| | `video_mb` (A-CM03) | 4.1 | 8.1 h | 32.9 h |
| | `photo_mb` (A-CM02) | 1.26 | 13.9 h | 17.6 h |
| Time_At_Risk of Critical assets (3.0 d) | `replace_lead_h` (A-CM22) | 78.8 | 4.3 h | 14.0 d |
| Scrub utilisation (1.3%) | `video_mb` (A-CM03) | 4.1 | 0.7% | 2.8% |
| | `scrub_run_frac` (A-CM20) | 3.0 | 0.9% | 2.7% |
| | `eta_disk` (A-CM16) | 2.0 | 1.1% | 2.1% |
| | `share_crit` (A-CM12) | 1.74 | 1.1% | 2.0% |
| AI initial pass (39.4 d) | `video_frames` (A-CM08) | 3.9 | 20.8 d | 81.0 d |
| | `ai_duty` (A-CM26) | 3.2 | 24.6 d | 78.7 d |
| | `ai_speed` (A-CM25) | 3.0 | 26.2 d | 78.7 d |
| Burst import lag (0.2 h) | `burst_videos` (A-CM27) | 5.9 | 0.1 h | 0.5 h |
| | `video_mb` (A-CM03) | 4.1 | 0.1 h | 0.4 h |
| | `wifi_mbps` (A-CM17) | 3.7 | 0.1 h | 0.4 h |
| Initial replication (4.4 h) | `video_mb` (A-CM03) | 4.1 | 2.3 h | 9.4 h |
| | `eta_disk` (A-CM16) | 2.0 | 3.5 h | 7.0 h |
| | `share_std` (A-CM12) | 1.75 | 5.1 h | 2.9 h |

**Large on HT-3 (base result in parentheses)**

| Result | Input (Assumption) | Swing | Result at low input | Result at high input |
|---|---|---|---|---|
| Raw capacity to provision (34.38 TB) | `video_mb` (A-CM03) | 4.4 | 17.23 TB | 75.53 TB |
| | `disk_redundancy` (A-CM14) | 2.0 | 27.50 TB | 55.00 TB |
| | `share_std` (A-CM12) | 1.24 | 36.72 TB | 29.69 TB |
| | `backup_copies` (A-CM10) | 1.24 | 34.38 TB | 42.47 TB |
| Full restore, local (14.0 h) | `video_mb` (A-CM03) | 4.3 | 7.1 h | 30.7 h |
| | `eta_disk` (A-CM16) | 2.0 | 11.2 h | 22.4 h |
| Full restore, cloud (2.6 d) | `wan_down_mbps` (A-CM18) | 7.8 | 29.3 h | 9.6 d |
| | `video_mb` (A-CM03) | 4.4 | 31.5 h | 5.7 d |
| Time_At_Risk of Critical assets (3.0 d) | `replace_lead_h` (A-CM22) | 74.6 | 4.5 h | 14.0 d |
| Scrub utilisation (2.5%) | `video_mb` (A-CM03) | 4.4 | 1.3% | 5.5% |
| | `scrub_run_frac` (A-CM20) | 3.0 | 1.7% | 5.1% |
| | `eta_disk` (A-CM16) | 2.0 | 2.0% | 4.0% |
| AI initial pass (37.0 d) | `video_frames` (A-CM08) | 4.3 | 18.5 d | 78.7 d |
| | `ai_duty` (A-CM26) | 3.2 | 23.1 d | 74.1 d |
| | `ai_speed` (A-CM25) | 3.0 | 24.7 d | 74.1 d |
| Burst import lag (0.2 h) | `burst_videos` (A-CM27) | 5.9 | 0.1 h | 0.4 h |
| | `wifi_mbps` (A-CM17) | 4.4 | 0.1 h | 0.4 h |
| | `video_mb` (A-CM03) | 4.1 | 0.1 h | 0.4 h |
| Initial replication (8.4 h) | `video_mb` (A-CM03) | 4.4 | 4.2 h | 18.4 h |
| | `eta_disk` (A-CM16) | 2.0 | 6.7 h | 13.4 h |

### 4.3 What the ranking shows

| Finding | Evidence | Consequence |
|---|---|---|
| SN1. Average video size is the dominant input for capacity, restore, replication and scrub. | Swing 4.1 to 4.4 on every storage and transfer result. | The first benchmark task is a survey of real libraries (B-10). Without it every capacity figure keeps a factor of 4 uncertainty. |
| SN2. The replacement lead time alone decides the Critical Time_At_Risk in 3-node libraries. | Swing 75 to 79 on one input. No other input moves it by more than 1.02. | Finding F1 of the Capacity_Model cannot be settled by any benchmark. It needs a topology or policy decision (a spare node, or a Critical-specific grace). A benchmark cannot improve this figure. |
| SN3. The WAN downlink decides cloud restore. | Swing 6.0 to 7.8. | Finding F4 flips with it: see section 4.4. |
| SN4. Disk efficiency and scrub run share matter more than raw disk speed class. | `eta_disk` swing 2.0 on four results, `scrub_run_frac` swing 3.0 on scrub. | The disk-rate calibration (B-07) is the second benchmark priority. |
| SN5. AI duration depends on three workload inputs, each with swing 3 to 4. | `video_frames`, `ai_duty`, `ai_speed`. | The initial AI pass is the least certain estimate in the model (range 18 to 79 days for Large). It is advisory (C4) and does not change protection. |
| SN6. Scrub utilisation stays low under every single-input change. | Largest value 5.5% of the cap. | A-112 cadences are not at risk from one wrong input. Scrub is a low-priority benchmark. |

### 4.4 Break-even values and combined cases

A break-even value is the input value at which a conclusion of the Capacity_Model changes, with all other inputs at base. Values were found by bisection over the same functions.

| Conclusion that changes | Input | Break-even | Base value | Assumption |
|---|---|---|---|---|
| Large, cloud-only full restore meets the 7-day Standard RTO (F4) | `wan_down_mbps` | at least 69 Mbps | 200 Mbps | A-CM18 (Low), A-116 (Low) |
| Medium, cloud-only full restore meets the 7-day Standard RTO | `wan_down_mbps` | at least 14 Mbps | 200 Mbps | A-CM18 (Low), A-116 (Low) |
| Medium burst reaches its second Replica inside the 1-hour Critical RPO (F3, HT-1) | `wifi_mbps` | at least 24 Mbps | 150 Mbps | A-CM17 (Low), A-115 (Low) |

**Library growth.** The growth factor multiplies photos and videos together. The largest factor at which the tier still meets C1 to C3 of the Capacity_Model:

| Profile | Base case | High case |
|---|---|---|
| Medium on HT-1 | 4.2 times | 1.01 times |
| Medium on HT-2 | 12.6 times | 3.0 times |
| Large on HT-3 | 5.3 times | 1.25 times |

At 10% growth per year, 4.2 times takes about 15 years. At 25% a year it takes about 6.4 years. Both rates are illustrations (A-SB09 below states that no growth rate is known). In the high case the Large library on HT-3 has almost no growth headroom. The criterion that fails first is C1 (raw capacity). The recommendation of section 8 of the Capacity_Model to plan HT-5 for Very Large libraries with large videos follows from this.

**Combined case.** Setting `video_mb` and `disk_redundancy` both to their high values (1,000 MB and 2.0), with all else at base, raises the Medium raw capacity from 7.22 TB to 24.7 TB. This is more than either input alone (15.45 TB and 11.55 TB) and more than HT-1 supports (8 TB per node). Interactions among the capacity inputs are multiplicative, so single-input swings understate the combined range.

### 4.5 Variables not in the model

Requirement 17.7 and the design list three variables for the analysis: corruption rate, network throughput and library growth rate.

| Variable | Treatment | Gap |
|---|---|---|
| Network throughput | Covered. `eta_net`, `wifi_mbps`, `wan_up_mbps` and `wan_down_mbps` are swept (sections 4.2 and 4.4). | None |
| Library growth rate | Covered as a growth factor in section 4.4. A rate per year is an illustration only. | A-SB09 states the missing evidence. |
| Corruption rate | **Not covered.** `capacity_model.py` has no input for silent corruption or disk failure rates, so the sweep cannot vary it. | Adding an input and a formula to the Capacity_Model is a change to that document and to the script. This task may not make it. Proposed for task 13.8 or a later revision: add a corruption event rate per TB-year and compute the repair bytes and the rate of Critical Replica loss. Until then, the repair load per year is unestimated. |

## 5. Performance service level objectives (Requirement 17.8)

### 5.1 Reference profiles and datasets

Each SLO is defined on a reference profile. A profile is a hardware tier of the Capacity_Model plus a reference dataset. The tiers are the Capacity_Model tiers (A-CM28, Low).

| Profile | Hardware tier | Reference dataset | Why this pair |
|---|---|---|---|
| PM | HT-2 (mini PC, 150 MB/s disk, 2.5 Gbps NIC) | RD-M | The Medium library meets C1 to C3 on HT-2 in both the base and the high case (Capacity_Model 7.5). |
| PL | HT-3 (consumer NAS, 250 MB/s disk, 2.5 Gbps NIC) | RD-L | The Large library meets C1 to C3 on HT-3 in both cases (Capacity_Model 7.5). |

The small-board tier HT-1 is not a reference profile for interactive SLOs. It supports Small and Medium but has a 100 MB/s disk and a 1 Gbps NIC, and its SLO results are not claimed.

| Dataset | Content | Size at base inputs |
|---|---|---|
| RD-S (smoke) | 10,000 photos, 500 videos. Used for harness checks only. | About 250 GB |
| RD-M | 50,000 photos, 2,000 videos, the Medium scenario | About 1.05 TB of Originals |
| RD-L | 200,000 photos, 10,000 videos, the Large scenario | About 5.0 TB of Originals |

Dataset rules (A-SB02, Low):

- File sizes follow the base inputs of the Capacity_Model: photo about 5 MB, video about 400 MB, with a spread (photos 2 to 20 MB, videos 20 MB to 4 GB) so that the mean is the base value. The distribution is recorded with the dataset.
- Content is synthetic or a licensed or personal corpus. Synthetic media must decode with the real decoders. Files that are random bytes do not exercise thumbnail generation. The dataset states which kind it is.
- Tier shares follow A-CM12 base (80% Standard, 15% Important, 5% Critical). Albums, people and place metadata follow the Catalog row size of A-CM06.
- The dataset is generated from a fixed seed and described by a manifest of file names, sizes and hashes, so that another Reviewer rebuilds the same dataset.
- The datasets above are specifications. This Blueprint does not create them.

### 5.2 Percentile conventions

| Convention | Rule |
|---|---|
| Latency percentiles | p50, p95 and p99 over all samples of a run set. A p99 is reported only with at least 1,000 samples. With fewer, the benchmark reports the maximum instead. |
| Throughput percentiles | The median (p50) over at least 5 complete runs, and the slowest run. The target applies to the median. The slowest run must be at least 70% of the target (A-SB03, Low). |
| Warm and cold | Latency SLOs state `warm` (after 1 untimed pass) or `cold` (caches dropped). A cold result is never used to meet a warm SLO. |
| Network | Device and client links are LAN unless stated. LAN means wired gigabit or Wi-Fi at the typical value of A-CM17 base (150 Mbps). |
| Foreground load | Unless stated, no scrub, repair, AI job or backup runs during the measurement. B-11 measures the effect of background work on interactive SLOs. |

### 5.3 SLO definitions

Each row defines what is measured. Targets are in section 5.4 and methods in section 6.

| Id | Objective | Metric | Percentile | Reference dataset | Hardware tier | Benchmark |
|---|---|---|---|---|---|---|
| SLO-01 | Ingest | Time from receipt of the last chunk of an asset at the Hub until the asset is committed (Original written, hash verified, Catalog entry committed at the Commit_Gate), measured per asset, for a 5 MB photo and for a 400 MB video | p95 | RD-M ingest of a 50-photo and 5-video burst into a library holding RD-M | HT-2 (PM) | B-01 |
| SLO-02 | Browse latency | Time from a timeline page request (100 items, newest first, thumbnails) to the last byte of the response at the Hub, measured at the Hub's LAN interface, warm | p95 | RD-M, and RD-L for the Large target | HT-2 (PM), HT-3 (PL) | B-02 |
| SLO-03 | Search latency | Time from a metadata query to the last byte of the first 100 results. The query set has three kinds: a date range, an album name and a free-text keyword filter | p95 | RD-M, and RD-L for the Large target | HT-2 (PM), HT-3 (PL) | B-03 |
| SLO-04 | Sync latency | Time from the start of an incremental Device sync session until the Hub reports the session reconciled, for a Device with 100 new metadata changes and no media bytes | p95 | RD-M Catalog, one synthetic Device | HT-2 (PM) | B-04 |
| SLO-05 | Replication lag | Time from the ingest commit of an asset to its second verified Replica, for the Critical and the Important tier, during a reference burst of 500 photos and 20 videos | p95 and p99 | RD-M and the reference burst | HT-2 (PM) | B-05 |
| SLO-06 | Restore throughput | Bytes restored per second of elapsed time for a full restore from a local repository, with the steps of Requirement 12.19 included (transfer, checksum validation, Catalog reconciliation), measured over the whole restore | p50 of at least 5 runs | RD-M | HT-2 (PM) | B-06 |

### 5.4 SLO targets and their basis

All targets are labelled E and have confidence Low (A-SB01 to A-SB08). "Model value" is the estimate from `capacity_model.py` read-only for the profile and is E with confidence Low (A-CM01 to A-CM30). A dash means the model has no figure.

| Id | Target PM (HT-2, RD-M) | Target PL (HT-3, RD-L) | Model value, base (high) | Basis of the target |
|---|---|---|---|---|
| SLO-01 | Photo at most 2 s. Video (400 MB) at most 10 s. | Same | Video write time at 120 MB/s about 3.3 s (75 MB/s, 5.3 s) | The disk write dominates a video. The target is about 3 times the base-case write time (A-SB04). A 1,000 MB video, the high input of A-CM03, needs about 13 s at the high-case disk rate and would exceed it. The SLO states the reference size. |
| SLO-02 | At most 300 ms | At most 400 ms | none | Judgment on perceived responsiveness for a page of cached thumbnails (A-SB05). The model does not compute query time. |
| SLO-03 | At most 500 ms | At most 800 ms | none | Judgment. Assumes an index sized by `index_overhead` of A-CM06 and held on the Hub (A-SB05). AI-assisted search is not covered. It is defined by the AI document and can be added here. |
| SLO-04 | At most 5 s | Same | none | Judgment. 100 changes at the catalog row size of A-CM06 are about 1 MB, so the time is dominated by session set-up and reconcile, not bytes (A-SB06). |
| SLO-05 | p95 at most 5 min. p99 at most 15 min. | p95 at most 5 min. p99 at most 15 min. | The Hub sends the burst (10.5 GB) to a second node at 120 MB/s in about 1.5 min (high-case burst of 72 GB at 75 MB/s, about 16 min). PL base: about 1 min. | The Critical RPO is 1 hour (A-115). The target leaves most of it as margin. The model value excludes queueing and verification, so the target is about 3 times the base value (A-SB07). The Wi-Fi leg is not part of SLO-05. It is part of the Device-to-second-Replica time of F3 in the Capacity_Model. |
| SLO-06 | At least 35 MB/s | At least 60 MB/s | PM about 60 MB/s (high 37). PL about 99 MB/s (high 62) | The target sits just below the high-case model value so that it is met in the pessimistic case (A-SB08). At 35 MB/s the Medium library restores in about 8.3 hours, far inside the 168-hour Standard RTO (A-116). |

Reading the targets:

- SLO-05 is not the RPO. The RPO of a tier (A-115) bounds data-loss exposure. SLO-05 bounds the usual lag of one stage of replication. Finding F3 of the Capacity_Model (the Device-to-Replica time over slow Wi-Fi) is unaffected by it.
- SLO-06 supports RTO claims only for local restore. A cloud-only restore depends on the WAN downlink (section 4.4) and is not an SLO.
- No SLO covers the AI initial pass. It is advisory (C4), depends on three Low-confidence workload inputs (SN5) and has no user-facing latency.

## 6. Benchmark plan

### 6.1 Status

The plan is a specification. It is run when an implementation exists, which is after this Blueprint (Requirement 23). The first benchmark opportunity is the roadmap phase that builds the Hub, Catalog and ingest path. Benchmarks that need only disks, networks or a photo library (B-07, B-08, B-10) can run earlier, on bare hardware.

### 6.2 Benchmarks

| Id | Purpose | Covers | Needs implementation |
|---|---|---|---|
| B-01 | Ingest commit time | SLO-01 | Yes |
| B-02 | Browse latency | SLO-02 | Yes |
| B-03 | Search latency | SLO-03 | Yes |
| B-04 | Incremental sync latency | SLO-04 | Yes |
| B-05 | Replication lag during a burst | SLO-05 | Yes |
| B-06 | Full local restore throughput | SLO-06, restore inputs `eta_disk`, `reconcile_ms` | Yes |
| B-07 | Disk rate calibration: sequential read and write rate, and the share lost to concurrent load | `eta_disk` (A-CM16), A-135, A-134 | No |
| B-08 | Network calibration: LAN, Wi-Fi and WAN throughput on the tester's own links | `eta_net`, `wifi_mbps`, `wan_up_mbps`, `wan_down_mbps` (A-CM15, A-CM17, A-CM18) | No |
| B-09 | AI calibration: images per second, key frames per video, share of time AI may run | `ai_speed`, `video_frames`, `ai_duty` (A-CM08, A-CM25, A-CM26) | Partly |
| B-10 | Library survey: average photo and video size, tier shares, growth per year | `photo_mb`, `video_mb`, `share_*`, growth (A-CM02, A-CM03, A-CM12, A-SB09) | No |
| B-11 | Interference: change in B-02, B-03 and B-01 results while scrub, repair or backup runs | A-135, A-CM19 | Yes |

The order follows the sensitivity ranking: B-10 first (SN1), then B-07 and B-08 (SN3, SN4), then B-09 (SN5), then the SLO benchmarks.

### 6.3 Method of each SLO benchmark

| Id | Setup | Procedure | Samples | Pass rule |
|---|---|---|---|---|
| B-01 | PM loaded with RD-M, all services idle. Device simulated on a wired link so that the Wi-Fi leg is excluded. | Send the burst of 50 photos and 5 videos. For each asset, record the time between the last chunk received and the commit event in the audit log. | At least 20 bursts, so at least 1,000 photo and 100 video samples | p95 of photos at most 2 s and p95 of videos at most 10 s. |
| B-02 | PM and PL loaded with RD-M and RD-L. Thumbnails already generated. Client on the Hub's LAN. | One untimed pass over 200 random pages. Then 1,000 timed requests for random pages. Record the time to last byte. | 1,000 per profile | p95 at most the target of the profile. |
| B-03 | As B-02. | A fixed query set of 300 queries (100 date range, 100 album name, 100 keyword) drawn from the dataset manifest, run in random order after one untimed pass. | 300 per profile, repeated 3 times | p95 at most the target of the profile for each of the three kinds, and for all together. |
| B-04 | PM with RD-M Catalog. A synthetic Device with 100 queued metadata changes. | Start a sync session, record the time until the Hub marks the session reconciled. Reset the Device state between runs. | At least 100 sessions | p95 at most 5 s. |
| B-05 | PM and a second node on the same LAN, RD-M present. | Inject the burst of 500 photos and 20 videos directly at the Hub, at the commit step, so that the Device Wi-Fi leg is excluded. For every asset record commit time and the time its second Replica is verified. | At least 10 bursts. The p99 uses all assets of all bursts. | p95 of the lag at most 5 min and p99 at most 15 min for the Critical and Important tier alike. |
| B-06 | PM with RD-M in a local repository, an empty target volume. | Run the restore steps of Requirement 12.19 on the full library. Throughput is the bytes restored divided by the elapsed time of the whole procedure. Drop caches between runs. | 5 runs | Median at least 35 MB/s and slowest run at least 24.5 MB/s (70%). |

### 6.4 Calibration benchmarks

| Id | Method | Output |
|---|---|---|
| B-07 | On each tier available to the tester, run a sequential read and a sequential write of at least 10 GB (larger than RAM) on the data volume. Repeat while a second stream reads the same volume. Report MB/s, and the ratio to the nominal rate of the Capacity_Model tier table. Also hash the same data with SHA-256 to check A-134. | A measured `eta_disk` per tier, the scrub rate cap check, and the A-134 check |
| B-08 | Measure TCP throughput between two nodes on a wired link at each available NIC speed, Wi-Fi throughput from a phone to the Hub at three locations, and WAN up and down throughput to a test endpoint on three days. | Measured `eta_net`, `wifi_mbps`, `wan_*_mbps` with their spread |
| B-09 | Run the chosen on-device or on-Hub model over 1,000 mixed images. Count key frames chosen per video. Record the share of wall-clock time that the scheduler allows AI work on the tier. | Measured `ai_speed`, `video_frames`, `ai_duty` |
| B-10 | Scan at least 5 consenting personal libraries (no media leaves the owner's device). Record counts, mean and distribution of photo and video sizes, tier shares as the owner classifies them, and growth per year from file dates. | Measured `photo_mb`, `video_mb`, `share_*` and a growth rate |
| B-11 | Repeat B-01 to B-03 while one background activity runs (scrub at its cap, a repair, a backup). Report the ratio to the idle result. | The cost of background work, and a check of A-135 |

### 6.5 Rules for every run

1. Record the hardware tier, the exact model of the machine, disk, memory, NIC and operating system, and the software version.
2. Run each benchmark on the reference profile of its SLO. A run on other hardware is M-off-profile (S5).
3. Use the dataset manifest of section 5.1. Record the manifest hash.
4. Discard one warm-up run unless the benchmark states cold.
5. Do not tune the system for the benchmark more than a user could. State every non-default setting.
6. Report p50, p95, p99 and the sample count for latency, and median, slowest run and run count for throughput.
7. Keep raw samples with the results.
8. A failed run is reported, not dropped.

### 6.6 Benchmark results register

Results are recorded in a register, a document named `benchmark-results.md` in this directory, created when the first measurement exists. It does not exist yet. Each row has the fields below, and the register keeps estimated and measured values in separate columns (S1).

| Field | Content |
|---|---|
| Benchmark id | B-01 to B-11 |
| Date and tester | Run date, the person or agent |
| Profile and actual hardware | Section 6.5 rule 1 |
| Dataset id and manifest hash | RD-S, RD-M or RD-L |
| E value | The estimate or target from this document or the Capacity_Model, with its Assumption identifier |
| M value | The measured figure with percentile and sample count |
| Ratio M to E | Measured divided by estimated |
| Verdict | Met, Missed, or Off-profile |
| Assumptions affected | Identifiers whose confidence or value changes |

### 6.7 How measurements change the Blueprint

| Result | Action |
|---|---|
| An SLO is met on the reference profile with at least 3 runs on one machine | The SLO target stays. The Assumption (A-SB01 to A-SB08) rises to Medium. |
| An SLO is met on two independent machines of the tier | The Assumption rises to High. |
| An SLO is missed | The Author decides between three actions, and records the decision in the [amendment log](./amendment-log.md): revise the target, revise the profile (a stronger tier), or record a design issue for the implementation. A missed target is never hidden by changing the dataset or the method. |
| A calibration benchmark (B-07 to B-10) gives a value outside the low to high range of its input | The Capacity_Model input and its Assumption are revised, `capacity_model.py` is updated with `--update-doc`, and the sensitivity analysis of section 4 is rerun. |
| A calibration benchmark gives a value inside the range | The Assumption keeps its value, and the confidence rises as for an SLO. |
| Any measured figure contradicts an RPO or RTO | Requirement 17.10 applies. The topology or the RPO or RTO is revised and the change is recorded. |

## 7. Relationship to the Capacity_Model findings

| Capacity_Model finding | What this document adds |
|---|---|
| F1 Critical Time_At_Risk exceeds the Critical RPO | SN2: only the replacement lead time moves it. Benchmarks cannot settle it. A policy or topology choice is needed. |
| F2 Repair reserve of 5% is too small | Not affected by any single input (the share is 26.6% in every case). No benchmark needed beyond B-07 for the disk rate. |
| F3 Burst import exceeds the Critical RPO in the high case | Break-even Wi-Fi throughput is 24 Mbps (section 4.4). SLO-05 deliberately excludes the Wi-Fi leg. |
| F4 Cloud-only restore exceeds the Standard RTO for large libraries | Break-even WAN downlink is 69 Mbps for Large (section 4.4). B-08 measures the actual link. |
| F5 Initial cloud seeding takes weeks | Not covered by an SLO. Seeding method is a planning decision. |

## 8. Assumptions introduced by this document

These are proposals for registration in the [assumptions log](./assumptions-log.md). Task 13.8 consolidates them. Each identifier is used once.

| Identifier | Statement | Confidence |
|---|---|---|
| A-SB01 | The SLO targets of section 5.4 are suitable for a household library on the reference profiles. They are decisions that a measurement can confirm, not facts. | Low |
| A-SB02 | The reference datasets RD-S, RD-M and RD-L of section 5.1, built to the base inputs of the Capacity_Model, are representative of the Small, Medium and Large Library_Scenarios for performance purposes. | Low |
| A-SB03 | A throughput run set is acceptable when its slowest run is at least 70% of the target. | Low |
| A-SB04 | Ingest commit time is dominated by the disk write and the hash of the Original. A target of about 3 times the base-case write time leaves room for Catalog commit and queueing. | Low |
| A-SB05 | Browse and search latencies of 300 to 800 ms at p95 are acceptable to a user on a LAN. No model figure supports the numbers. | Low |
| A-SB06 | An incremental sync of 100 metadata changes is dominated by session set-up, not by bytes. | Low |
| A-SB07 | Replication lag after commit is bounded by the Hub-to-node copy rate. The target is about 3 times the model value to allow for verification and queueing. | Low |
| A-SB08 | A restore throughput target at or just below the high-case model value is a floor that users on the reference profile will meet. | Low |
| A-SB09 | No library growth rate is known. The growth factor of section 4.4 is the only treatment until the survey B-10 gives data. | Low |
| A-SB10 | A one-at-a-time sweep over the low to high range of each input is an adequate ranking of Assumptions for evidence gathering. | Low |

## 9. Limits

- Every figure is estimated. The analysis ranks which Assumptions to measure first. It does not predict real performance.
- SLO-02, SLO-03 and SLO-04 have no model basis. Their targets are judgment and carry the lowest weight.
- The sweep omits corruption rate (section 4.5) and interactions beyond one combined case.
- The benchmarks need an implementation or hardware that this Blueprint does not provide. Their methods may need adjustment when the real interfaces exist. Such a change is a version change of this document.
- Targets apply to the reference profiles. Results on HT-1 or on mixed-tier topologies are not claimed.

## 10. Related documents

- [Capacity and performance model](./capacity-performance-model.md)
- [Capacity model script](./capacity_model.py)
- [Assumptions log](./assumptions-log.md)
- [Unverified-claims index](./unverified-claims-index.md)
- [Amendment log](./amendment-log.md)
- [Validation policy](../07-backup-recovery/validation-policy.md)
- [Replication, integrity and health](../06-storage/replication-integrity-health.md)
- [Documentation conventions](../CONVENTIONS.md)
