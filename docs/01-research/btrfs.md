# Btrfs Research

| Field | Value |
|---|---|
| Title | Btrfs Research |
| Status | Draft |
| Version | 0.1.0 |
| Last updated | 2026-11-30 |
| Linked requirements | [R4](../../.kiro/specs/personal-media-ecosystem/requirements.md) (4.1, 4.2, 4.7, 4.9) |

This document is the research entry for Btrfs, a copy-on-write file system for Linux. It covers the dimensions of requirement 4.2 and ends with adopted lessons, rejected lessons and the reason for each (4.9). Claim labels, the source format and the unavailable-source rule follow [research-conventions.md](./research-conventions.md). Headers and links follow [CONVENTIONS.md](../CONVENTIONS.md). Sources `RS-224` and `RS-225` are defined in the [source register](./research-conventions.md#6-source-register). Unverified claims are indexed in the [unverified-claims index](../10-validation/unverified-claims-index.md). Profile-level comparison with RAID, ZFS and Storage Spaces is in the [storage-protection comparison](./storage-protection-comparison.md), which this document does not repeat.

Both sources were read on 2026-11-30 and neither was unavailable. The status page states that it is based on Linux kernel 7.3. This research did not run Btrfs, so no claim is Observed. The sub-pages linked from the sources (scrub, send/receive, volume management, `btrfs(5)`) were not read, so the details of those mechanisms are limited to what the two pages state.

## 1. Dimension table

| Dimension | Findings |
|---|---|
| Architecture | Btrfs is a copy-on-write (COW) file system for Linux that focuses on fault tolerance, repair and easy administration. [Documented: RS-224] It has built-in volume management and software RAID 0, RAID 1, RAID 10 and other profiles. [Documented: RS-224] The on-disk format is described as stable: it is not expected to change without very strong reasons, and old file systems stay mountable by newer kernels. [Documented: RS-225, On-disk format] The COW mechanism is based on the shadowing B-tree design of Ohad Rodeh. [Documented: RS-225, On-disk format] |
| Data model | A file system contains subvolumes, which are separate internal file-system roots, and writable or read-only snapshots of them. [Documented: RS-224, Feature overview] Files are extent based, with reflinks for efficient copies and out-of-band deduplication that works through reflinks. [Documented: RS-224, RS-225] Quota groups (qgroups) are subvolume-aware. [Documented: RS-224] |
| Storage | The default after `mkfs.btrfs` on a single device is the `single` profile for data (no redundant copies) and `DUP` for metadata (each block duplicated). [Documented: RS-224, Quick start] Profiles are single, DUP, RAID0, RAID1, RAID1C3, RAID1C4, RAID10 and RAID56. [Documented: RS-225, Block group profiles] Supported checksum algorithms are crc32c, xxhash, sha256 and blake2b. [Documented: RS-224, Feature overview] Compression with ZLIB, LZO and ZSTD is available. [Documented: RS-224] |
| Replication | Send and receive of subvolume changes provides "efficient incremental filesystem mirroring and backup". [Documented: RS-224, Feature overview] The status table rates both send and receive as OK for stability and performance. [Documented: RS-225] RAID1 and related profiles keep several copies on different devices within one file system. [Documented: RS-224, RS-225] |
| Backup | Snapshots do not make a full copy of the files. [Documented: RS-224] A snapshot therefore shares data with its source subvolume and its file system. [Inferred: from RS-224, where snapshots avoid a full copy.] Send and receive can move changes to another file system. [Documented: RS-224] The retention, scheduling and verification of such copies are not part of the file system's documented features. [Inferred: from RS-224 and RS-225, which list no scheduler or retention policy.] |
| Integrity | Data and metadata are checksummed, and the documentation describes "self-healing" with automatic detection of silent data corruption. [Documented: RS-224] A background scrub finds and repairs errors in files that have redundant copies. [Documented: RS-224] Auto-repair uses a correct spare copy when possible, with DUP, RAID1, RAID10 and RAID56. [Documented: RS-225, Auto-repair] A tree-checker verifies metadata after reading and before writing. [Documented: RS-224] Device replace and device delete need to read or reconstruct all data, and abort if any read fails with an I/O error. The administrator must remove or replace the damaged data first. [Documented: RS-225, Device replace] A file on the single profile has no redundant copy for scrub to repair from. [Inferred: from RS-224 (scrub repairs files that have redundant copies) and RS-224 (data default of `single` is "no redundant copies").] |
| Security | Btrfs integrates with fs-verity file authentication, which the status table rates OK. [Documented: RS-225, Interoperability] Native encryption of file contents is not among the listed features. [Inferred: from RS-224 and RS-225, which list checksums, compression and fs-verity and no encryption feature.] Confidentiality at rest therefore depends on a layer below the file system or on the application. [Inferred: from the same premises.] |
| Limitations | The RAID56 profiles are rated "unstable" on the status page, and the experimental RAID stripe tree has no RAID56 implementation, with an on-disk format that is not final. [Documented: RS-225, Block group profiles and Experimental features] Scrub on RAID56 is "mostly OK". [Documented: RS-225] The RAID1 family reads mirrors in a way that does not reach maximum performance. [Documented: RS-225, RAID1, RAID10] Defragmentation unshares extents, so space use grows. [Documented: RS-225, Defrag] Balance with qgroups can be slow when there are many snapshots. [Documented: RS-225] Device replace is rated "mostly OK". [Documented: RS-225] |

## 2. Adopted lessons

| Lesson | Reason |
|---|---|
| Checksums on data and metadata, with a choice of algorithm, as a base feature. | It supports the placement and checksum-algorithm decision (ADR-019) and the Replica verification rule (10.6). Making the algorithm a named field allows migration later. |
| Scrub repairs only when a good spare copy exists, and the design says so. | It matches the rule that a corrupt copy is repaired only from a verified source whose revision matches (10.8). The Ecosystem must report a corrupt Stored_Object with no verified source as unrepairable and not as healthy. |
| A published stability table that rates each feature separately (OK, mostly OK, unstable). | It is the model for the Blueprint's own capability and risk claims. The Blueprint should rate each feature separately and not state one overall maturity. |
| Treating device replace as an operation that fails closed when a read fails. | It matches the rule that repair, tier change or node removal must not remove the last verified Replica (10.9). |
| Send/receive of incremental subvolume changes as a transport for mirrored copies. | It shows an incremental, snapshot-based replication path that the Storage_Node model can use when a node runs Btrfs. |

## 3. Rejected lessons

| Lesson | Reason |
|---|---|
| RAID56 profiles for Replicas or Hub storage. | The vendor rates them unstable (RS-225). The Blueprint does not rely on a feature its source rates as unstable. The storage-protection comparison covers the profile detail. |
| Snapshots on the same file system as the data as a protection level. | Snapshots share data with the source and share the file system's failure domain (see the Backup row). They are not independent Replicas and never count toward a Protection_Tier minimum (3.3, 26.12). |
| A single-device default of `single` data and `DUP` metadata as adequate protection. | Metadata duplication helps file-system survival, but data has no redundant copy, so scrub cannot repair a damaged file (see the Integrity row). Disk_Redundancy is not a backup (3.3, 3.4). |
| File-system-level confidentiality as a given. | No native encryption feature is listed. The Ecosystem needs its own key management for Vault data (15.9) and does not assume the file system provides it. [Inferred: see the Security row.] |
| Btrfs as a required substrate. | The Storage_Target model must work on passive endpoints and cloud object stores (ADR-024). Btrfs is one allowed substrate. |
