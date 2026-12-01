# Storage-Protection Comparison

| Field | Value |
|---|---|
| Title | Storage-Protection Comparison |
| Status | Draft |
| Version | 0.1.0 |
| Last updated | 2026-11-30 |
| Linked requirements | [R4](../../.kiro/specs/personal-media-ecosystem/requirements.md) (4.4, 4.6, 4.7, 4.8), [R3](../../.kiro/specs/personal-media-ecosystem/requirements.md) (3.3, 3.4) |

This document compares disk-level and filesystem-level protection profiles (RAID 1, 5, 6 and 10, ZFS, Storage Spaces, Btrfs), including rebuild risk, and compares Erasure_Coding with full copies. Claims follow the labels in [research-conventions.md](./research-conventions.md). Sources are RS-400 to RS-406 in the register of that document. Unverified claims are indexed as UC-400 and later in the [unverified-claims index](../10-validation/unverified-claims-index.md).

## 1. Scope and position

Disk_Redundancy (RAID or equivalent disk-level redundancy inside one Storage_Node) is one of the five subsystems separated by Requirement 3. This comparison supports the choice of what to run inside one node. It does not replace Storage_Replication across nodes or the Backup_Subsystem.

- **Disk_Redundancy is not a backup (3.3).** It keeps a node available after a disk failure. It does not provide a separate, versioned, independently restorable copy. See section 6.
- **Erasure_Coding is excluded from the MVP unless an ADR justifies it (3.4).** The ADR must document the justification, the cost and the measured benefit. See section 7. The ADR is planned in task 14.5 (Erasure_Coding decision or recorded exclusion).

## 2. Sources

| Identifier | Short name | Used for |
|---|---|---|
| RS-400 | Btrfs status page | Profile stability, device replace and scrub behavior |
| RS-401 | Btrfs man page section 5, RAID56 status | RAID56 production warning, write hole, metadata advice |
| RS-402 | OpenZFS zpoolconcepts | raidz and dRAID behavior, write hole, resilver notes |
| RS-403 | Microsoft fault tolerance and storage efficiency | Mirror and parity tolerance, efficiency, minimum fault domains |
| RS-404 | Linux kernel RAID 4/5/6 cache | Write hole in md RAID 5 and 6 and the journal fix |
| RS-405 | Ceph erasure code | Erasure code definition, k and m, overhead against replication |
| RS-406 | Wikipedia, Standard RAID levels | RAID level definitions and failure-rate formulas (third-party analysis) |

## 3. Profile comparison

Capacity is for n identical disks. Tolerated failures are the number of arbitrary disk failures the profile survives with no data loss.

| Profile | Minimum disks | Usable capacity | Tolerated disk failures | Main risk |
|---|---|---|---|---|
| RAID 1 | 2 | 1/n (n-way mirror) | n-1 | Capacity cost. Silent corruption is not detected unless a checksumming layer sits above or below. |
| RAID 5 | 3 | (n-1)/n | 1 | Second failure or unreadable sector during rebuild. Write hole. |
| RAID 6 | 4 | (n-2)/n | 2 | Long rebuild. Write hole. Higher write cost. |
| RAID 10 | 4 | 1/2 | 1 guaranteed, up to n/2 if each failure hits a different mirror pair | The second failure in the same pair loses data. |
| ZFS mirror | 2 | 1/n | n-1 | Same as RAID 1, but checksums let ZFS detect and repair bad blocks from a good copy. |
| ZFS raidz1, raidz2, raidz3 | parity + 1 | (N-P)/N | P (1, 2, 3) | Resilver time on large disks. |
| ZFS dRAID | see RS-402 | (N-S)(D/(D+P))/N | P | Fixed stripe width reduces capacity and small-block efficiency. |
| Storage Spaces two-way mirror | 2 fault domains | 50% | 1 | One failure at a time only. |
| Storage Spaces three-way mirror | 3 fault domains | 33.3% | 2 | Capacity cost. |
| Storage Spaces single parity | 3 fault domains | not stated for this profile | 1 | Documentation discourages it. |
| Storage Spaces dual parity | 4 fault domains | 50% to 80% | 2 | Performance, per vendor recommendation of mirroring for performance-sensitive loads. |
| Btrfs single, DUP | 1 | 1 for single, 1/2 for DUP | 0 for single. DUP is not disk-failure protection. | DUP stores two copies on one device, so a device failure loses both. |
| Btrfs RAID1, RAID1C3, RAID1C4, RAID10 | 2, 3, 4, 4 | 1/2, 1/3, 1/4, 1/2 | 1, 2, 3 for the RAID1 family; as RAID 10 above | Mirror-read performance is "mostly OK" only. |
| Btrfs RAID5, RAID6 | 3, 4 | as RAID 5, RAID 6 | 1, 2 | Unstable: documentation says not for production. |

### 3.1 Evidence by profile

**RAID 1, 5, 6, 10 (generic).**

- RAID 5 uses block striping with distributed parity, needs at least three drives, and tolerates one drive failure. RAID 6 uses double distributed parity, needs at least four drives, and tolerates two. [Documented: RS-406]
- A mirror of n copies survives n-1 disk failures, because each copy holds all data. [Inferred: from the definition of mirroring in RS-406, which stores the same data on each member]
- RAID 10 stripes across mirror pairs. It survives any single failure. A second failure is survivable only if it hits a different pair, so the guaranteed tolerance is one. [Inferred: from the RAID 1 definition above and striping across pairs in RS-406]
- Linux md RAID 4, 5 and 6 can expose a write hole after an unclean shutdown. Stripe data and parity may not match, and a crash before resync completes can corrupt data. [Documented: RS-404]
- A write-journal cache disk closes the md write hole. If the cache disk fails in write-through mode the array is exposed to the write hole again. [Documented: RS-404]

**ZFS.**

- raidz is a distributed-parity layout similar to RAID 5 and 6 that does not suffer from the write hole. It offers single, double or triple parity and withstands that many device failures. [Documented: RS-402]
- A raidz group of N disks of size X with P parity disks holds about (N-P)*X bytes. [Documented: RS-402]
- dRAID adds distributed hot spares for faster resilvering and uses a fixed stripe width. With the default D=8 and 4 KiB sectors the minimum allocation is 32 KiB, which can reduce the effective compression ratio. [Documented: RS-402]
- ZFS mirror behavior (checksum-based repair from a good copy) is not stated in the fetched pages of RS-402. [Unverified: UC-400]

**Storage Spaces.**

- Two-way mirror tolerates 1 failure at 50.0% efficiency. Three-way mirror tolerates 2 at 33.3%. Dual parity tolerates 2 at 50.0% to 80.0%. [Documented: RS-403, section Summary]
- Minimum fault domains are 2 for two-way mirror, 3 for three-way mirror and 4 for dual parity. [Documented: RS-403]
- The vendor discourages single parity because it tolerates one failure only, and recommends mirroring for performance-sensitive workloads. [Documented: RS-403]
- RS-403 describes Storage Spaces Direct (clustered servers as fault domains). The same table does not apply to a single Windows machine with a standalone storage pool. The standalone profiles (simple, mirror, parity) and their rebuild behavior are not confirmed by a source read for this document. [Unverified: UC-401]

**Btrfs.**

- RAID1, RAID1C3, RAID1C4 and RAID10 are rated OK for stability. RAID56 is rated unstable. [Documented: RS-400, block group profiles table]
- The man page says RAID56 should not be used in production, only for evaluation or testing, and that its power-failure safety for metadata is not 100%. [Documented: RS-401]
- The man page says raid5 and raid6 must not hold metadata, and recommends raid1 and raid1c3 respectively. [Documented: RS-401]
- The write hole exists in RAID56 because the filesystem does not track which stripe parts are old or new after an unclean shutdown, and no write journal is implemented. [Documented: RS-401]
- Auto-repair from a correct spare copy covers DUP, RAID1, RAID10 and RAID56. [Documented: RS-400]
- Scrub is rated OK. Scrub on RAID56 is rated mostly OK. [Documented: RS-400]
- Device replace is rated mostly OK. It and device delete need to read or reconstruct all data. If a read fails with an I/O error, the operation aborts and the administrator must remove or replace the damaged data before retrying. [Documented: RS-400]

## 4. Rebuild risk

Rebuild risk is the chance of losing data while a failed disk is being replaced. The array runs with reduced redundancy for the whole rebuild time, so the exposure grows with disk size and falls with more parity.

### 4.1 Mechanisms

| Mechanism | Applies to | Effect |
|---|---|---|
| Rebuild window | All redundant profiles | Redundancy is reduced from the failure until the rebuild ends. Another failure in this window can cause loss for RAID 5 and for RAID 1 with two members. [Inferred: from tolerated failure counts in section 3 and RS-406] |
| Unreadable sector during rebuild | RAID 5, RAID 6 (after one failure), RAID 1 (two members), btrfs RAID1 | Reconstruction must read every surviving member. A read error on a member with no remaining redundancy cannot be repaired. Btrfs documents the abort of replace on an I/O error. [Documented: RS-400; Inferred for the other profiles from the reconstruction rule in RS-406] |
| Reconstruction read load | Parity profiles | A parity rebuild reads all surviving members, so the load is high and the surviving disks of the same age are stressed. Mirror rebuild reads one partner. [Inferred: from the parity definition in RS-406] |
| Write hole | md RAID 5 and 6, btrfs RAID56 | An unclean shutdown can leave stripes inconsistent. [Documented: RS-404, RS-401] |
| Correlated failure | All profiles | Disks bought together, from the same lot and with the same wear can fail close in time. [Unverified: UC-402] |
| Resilver speed | ZFS raidz, dRAID | dRAID distributed spares speed resilvering and shorten the time at reduced redundancy. [Documented: RS-402] |

### 4.2 Worked example (illustrative, not a measurement)

Inputs are Assumptions for illustration only. They are not Capacity_Model inputs and the assumed rates are Unverified.

- Four 16 TB disks in RAID 5. A rebuild reads the three surviving disks: 48 TB, which is 3.84 x 10^14 bits. [Inferred: 3 x 16 TB x 8 bits per byte]
- Assumed unrecoverable read error rate of 1 per 10^14 bits for the lower bound and 1 per 10^15 bits for the upper bound. [Unverified: UC-403]
- Expected read errors during the rebuild: 3.84 at 10^-14 and 0.384 at 10^-15. [Inferred: bits read x error rate, from the inputs above]
- Chance of at least one read error, assuming independent errors: 1 - e^-3.84 = 97.9% at 10^-14, and 1 - e^-0.384 = 31.9% at 10^-15. [Inferred: Poisson model on the expected counts above]
- Rebuild duration at an assumed sustained 150 MB/s for one 16 TB disk: 16 x 10^12 / 150 x 10^6 = about 106,700 s, or about 29.6 hours, before foreground load. [Inferred: size divided by assumed rate; the rate is Unverified: UC-403]

Reading the example: with these assumed inputs, a single-parity rebuild on large disks has a material chance of hitting a read error with no parity left. Dual parity (RAID 6, raidz2) keeps one parity during a single-disk rebuild, so one read error can be repaired. [Inferred: from tolerated failure counts in section 3] The Capacity_Model (task 13.1) replaces these Assumptions with recorded inputs.

### 4.3 Rebuild-risk summary

| Profile | Redundancy during a single-disk rebuild | Rebuild risk for large disks | Notes |
|---|---|---|---|
| RAID 1 (2 members) | None | High | A read error on the partner cannot be repaired. [Inferred: from section 3] |
| RAID 1 (3 or more members) | n-2 copies | Low | |
| RAID 5, raidz1, Storage Spaces single parity, btrfs RAID5 | None | High | Btrfs RAID56 is also unstable. [Documented: RS-401] |
| RAID 6, raidz2, Storage Spaces dual parity | 1 parity | Medium | |
| raidz3 | 2 parity | Low | |
| RAID 10, btrfs RAID10 | Partner mirror of the failed disk has no spare copy | Medium | Only the partner disk is read. Risk is that disk failing or having a read error. [Inferred: from the RAID 10 structure in section 3.1] |
| Storage Spaces three-way mirror, btrfs RAID1C3 | 1 copy | Low | |

## 5. Profile suitability for Library_Scenarios

This is guidance for the Disk_Redundancy choice inside one Storage_Node. It does not change the Protection_Tier minimums, which count verified Replicas and are defined in the storage architecture document (task 8.1).

| Concern | Recommendation | Basis |
|---|---|---|
| Two-disk Hub | Mirror (RAID 1, ZFS mirror, btrfs RAID1) | Simplest profile, no parity, no write hole. [Inferred: from section 3] |
| Four or more large disks | Dual parity (RAID 6, raidz2) or RAID 10 | Single parity has no redundancy during rebuild. [Inferred: from section 4.3] |
| Btrfs | Do not use RAID5 or RAID6 for any data. Use RAID1, RAID1C3 or RAID10. | [Documented: RS-401, RS-400] |
| md RAID 5 or 6 | Use a write journal, or avoid | [Documented: RS-404] |
| Windows | Mirror in Storage Spaces. Treat standalone parity behavior as unconfirmed. | [Documented: RS-403 for Storage Spaces Direct; standalone behavior Unverified: UC-401] |
| Checksumming | Prefer a layer that detects silent corruption (ZFS, btrfs) | Both document checksums and scrub. [Documented: RS-400 for btrfs; ZFS checksum behavior Unverified: UC-400] |

These are research recommendations. The final choice is a design decision recorded elsewhere. Confidence: Medium, because several figures are Unverified.

## 6. Disk_Redundancy is not a backup

Disk_Redundancy is not a backup (3.3). A redundant array is one Failure_Domain. Every disk in it shares the same controller, filesystem, host, power, location and operator.

| Failure | Disk_Redundancy protects | Reason |
|---|---|---|
| One disk failure (within tolerance) | Yes | Redundant data on other disks. [Inferred: from section 3] |
| More disk failures than the profile tolerates | No | See tolerated counts in section 3. |
| Unreadable sector with no redundancy left during rebuild | No | Section 4. |
| Accidental deletion by the user or by software | No | The deletion is applied to all members. [Inferred: redundancy copies current state, not history] |
| Ransomware or malicious overwrite | No | The overwrite is written to all members. [Inferred: same reason] |
| Filesystem or software bug, corruption written as valid data | No | The bad data is mirrored or protected by parity as written. [Inferred: same reason] |
| Controller, host, power surge, fire, theft, flood | No | One site and one host. [Inferred: from the single-node definition of Disk_Redundancy in the requirements Glossary] |
| Write hole after an unclean shutdown (md RAID 5 or 6, btrfs RAID56) | No | [Documented: RS-404, RS-401] |
| Human error that destroys the array (wrong disk removed, wrong command) | No | Not a disk fault. [Inferred] |

Consequence: a Media_Asset whose only copies sit on one redundant array is not protected against loss of that node. It counts as one Replica for Protection_Tier minimums, and it does not count as a Recovery_Point. The Backup_Subsystem and Storage_Replication remain required. The full five-subsystem protection table is defined in task 5.8.

## 7. Erasure_Coding versus full copies

Erasure_Coding stores data as k data chunks and m parity (coding) chunks spread across nodes. Any k of the k+m chunks recover the data. [Documented: RS-405 for the data and coding chunk model; the "any k recover" rule is Inferred: from the Reed-Solomon description in RS-403 and the k and m parameters in RS-405]

### 7.1 Comparison

| Aspect | Full copies (N Replicas) | Erasure_Coding (k+m) |
|---|---|---|
| Storage overhead | N times the data. Three copies cost 3 TB for 1 TB. [Inferred: arithmetic] | (k+m)/k. The Ceph k=2, m=2 default needs 2 TB for 1 TB. [Documented: RS-405] |
| Failures tolerated | N-1 nodes | m nodes. The Ceph default sustains the overlapping loss of two OSDs and is described as equivalent to a replicated pool of size three. [Documented: RS-405] |
| Minimum failure domains | N, usually 2 or 3 | k+m. The simplest Ceph erasure-coded pool needs at least three hosts. [Documented: RS-405] |
| Repair read traffic | Read one surviving copy | Read k chunks to rebuild one lost chunk. [Inferred: from the rule that parity is used to rebuild data in RS-405] |
| Read of a single object | One node, no decoding | Reads from k nodes or decoding if a chunk is missing. [Inferred: from the chunk model in RS-405] |
| Readable without Ecosystem software | A full copy is a plain file on a plain store | Chunks need the same codec and layout to reassemble. [Inferred: from the chunk model in RS-405] |
| Verification per Replica | Each Replica is a complete, checksummable file | A Replica is a chunk. Verification needs chunk checksums plus reconstruction checks. [Inferred: from the chunk model] |
| Changing the scheme | Add or remove copies | The Ceph profile cannot be modified after pool creation. Objects must move to a new pool. [Documented: RS-405] |
| Partial node loss with small clusters | Works with 2 or 3 nodes | Needs k+m failure domains, which a household rarely has. [Inferred: from the minimum domains row and Library_Scenarios with few nodes] |
| Failure behavior with low scale | Simple | Savings appear at scale. RS-405 states that erasure coding saves space relative to replication at scale. [Documented: RS-405] |

### 7.2 Worked example

For 10 TB of Originals:

- Three full copies: 30 TB raw. [Inferred: 3 x 10 TB]
- Erasure coding with k=4, m=2: 15 TB raw, needs six failure domains, tolerates two. [Inferred: 10 TB x (4+2)/4; the minimum domains follow from one chunk per domain]
- Erasure coding with k=2, m=2: 20 TB raw, needs four failure domains, tolerates two. [Documented: RS-405 for the 2 TB per 1 TB figure, scaled by 10]

The saving of 15 TB for k=4, m=2 requires six independent Failure_Domains. A household with a Hub, one other node and a cloud target has three. For those cases the saving is not available. [Inferred: from the minimum failure-domain rule above]

### 7.3 Exclusion from the MVP (3.4)

Erasure_Coding is excluded from the MVP unless an ADR justifies it. The reasons recorded here are inputs to that ADR, not the decision:

1. The failure-domain minimum (k+m) exceeds the number of nodes in most Library_Scenarios. [Inferred: section 7.1]
2. Full copies are plain files, which keeps export and manual recovery simple (30.5 requires an export layout readable without the Ecosystem software). [Inferred: section 7.1]
3. Verified-Replica counting (10.9) is simpler with whole-object Replicas. [Inferred: section 7.1]
4. The gain depends on scale that is not shown to exist for the target libraries. [Documented: RS-405 states savings occur at scale]

To include Erasure_Coding, an ADR must document the justification, the cost and the measured benefit. A measured benefit needs a Capacity_Model result or a benchmark. A figure from RS-405 is a vendor documentation figure for a different system and is not a measurement of the Ecosystem. The ADR is part of task 14.5.

Confidence in the exclusion: Medium. Revisit if a Library_Scenario reaches six or more independent Storage_Nodes and raw capacity cost dominates.

## 8. Adopted and rejected lessons

| Lesson | Decision | Reason |
|---|---|---|
| Treat Disk_Redundancy as availability, never as protection against deletion or site loss. | Adopted | Section 6. |
| Prefer double parity or mirrors with three or more members for large disks. | Adopted as research guidance | Section 4.3. |
| Avoid parity profiles on filesystems that document an unclosed write hole (btrfs RAID56, md without journal). | Adopted | RS-401, RS-404. |
| Use checksum-aware layers for silent-corruption detection and repair. | Adopted as research guidance | RS-400. ZFS part Unverified (UC-400). |
| Use erasure-coded pools to cut raw capacity. | Rejected for the MVP | Section 7.3. |
| Use btrfs RAID56 for data. | Rejected | RS-401. |
| Use Storage Spaces single parity. | Rejected | RS-403 discourages it. |
| Count a RAID array as more than one Replica. | Rejected | One Failure_Domain, section 6. |

## 9. Limitations

- RS-403 describes Storage Spaces Direct, not a single-machine storage pool (UC-401).
- Error rates, rebuild speeds and correlated-failure behavior are Assumptions or Unverified (UC-402, UC-403).
- RS-406 is a third-party source. It supports definitions only.
- No hardware was run. Nothing in this document is Observed.
