# MinIO Research

| Field | Value |
|---|---|
| Title | MinIO Research |
| Status | Draft |
| Version | 0.1.0 |
| Last updated | 2026-11-30 |
| Linked requirements | [R4](../../.kiro/specs/personal-media-ecosystem/requirements.md) (4.1, 4.2, 4.7, 4.9) |

This document is the research entry for MinIO, an S3-compatible object store. It covers the dimensions of requirement 4.2 and ends with adopted lessons, rejected lessons and the reason for each (4.9). Claim labels, the source format and the unavailable-source rule follow [research-conventions.md](./research-conventions.md). Headers and links follow [CONVENTIONS.md](../CONVENTIONS.md). Sources `RS-229` and `RS-230` are defined in the [source register](./research-conventions.md#6-source-register). Unverified claims `UC-213` to `UC-217` are in the [unverified-claims index](../10-validation/unverified-claims-index.md). Erasure coding as a protection technique is compared with full copies in the [storage-protection comparison](./storage-protection-comparison.md), which this document does not repeat.

Both sources were read on 2026-11-30 and neither was unavailable. The repository README (`RS-229`) describes the community edition and states that the repository is no longer maintained. The erasure-coding page (`RS-230`) belongs to the documentation of the commercial successor, MinIO AIStor. The page was truncated at the fetch limit, so only its first part was read. The AIStor documentation is therefore not proof of how the community edition behaves, and the behavior of a given release was not checked. [Inferred: from RS-229, which names AIStor as the alternative to the unmaintained community repository, and from RS-230, which describes AIStor Server.] This research did not run MinIO or read its source code beyond the README, so no claim is Observed.

## 1. Dimension table

| Dimension | Findings |
|---|---|
| Architecture | MinIO is described as a high-performance, S3-compatible object store released under the GNU AGPL v3.0 license. [Documented: RS-229] A server is started with `minio server PATH` on a local file-system folder, and an embedded web console is included. [Documented: RS-229, Install from Source] It can be deployed on Kubernetes through an Operator or community Helm charts. [Documented: RS-229, Install using Helm Charts] The AIStor documentation says drives of every node in a server pool are grouped into erasure sets of equal size, and one erasure set can span all nodes. [Documented: RS-230] |
| Data model | The product exposes buckets and objects through the S3 API, and the `mc` client creates buckets and copies objects. [Documented: RS-229, Test MinIO Connectivity] For each object write, the server splits the object into data shards and parity shards. `mc admin object info` shows the shards (parts) of an object on disk. [Documented: RS-230] The structure of the per-object metadata is not established. [Unverified: UC-213] |
| Storage | By default an erasure set holds 2 to 16 drives. AIStor releases from RELEASE.2026-02-02T23-40-11Z allow up to 32 through an environment variable. [Documented: RS-230] The server pool's erasure-set count and size are chosen when the pool is initialized and cannot be changed afterwards. [Documented: RS-230] The shard count follows N (erasure set size) = K (data) + M (parity), and parity can be set between 0 and half the erasure set. A 16-drive set gives 75% usable capacity at EC:4 and 50% at EC:8, according to the vendor's example. [Documented: RS-230] |
| Replication | Replication inside one pool is by erasure sets spread across nodes. [Documented: RS-230] Replication between buckets or sites, and object versioning, are not established. [Unverified: UC-216] |
| Backup | The pages read describe no backup or snapshot function. Erasure coding protects against drive and node loss and not against deletion or overwrite of an object. [Inferred: from RS-230, where all described protection is the placement of shards across drives and nodes of one pool.] Object versioning and object locking, which could provide history and immutability, are not established. [Unverified: UC-214] |
| Integrity | The pages read describe how shards are created and distributed. They do not describe how a shard is verified when it is read or how bit rot is detected. [Unverified: UC-213] |
| Security | The README states that a server started without options uses the default root credentials `minioadmin:minioadmin`, and it warns that a source build used in production is at the user's own risk. [Documented: RS-229, Install from Source] Transport encryption, identity and access management and server-side encryption are not established. [Unverified: UC-217] |
| Limitations | The vendor states that the repository of the community edition is no longer maintained. [Documented: RS-229] The community edition is distributed as source only, and legacy binary releases are no longer updated. [Documented: RS-229, Source-Only Distribution and Legacy Binary Releases] Commercial or proprietary use of the AGPLv3 software is at the user's own risk, and use in an application stack requires validation against AGPLv3 obligations. [Documented: RS-229, MinIO is Open Source Software] The AIStor documentation says production deployments must use a parity of EC:3 or higher, and lower parity values are suitable for development and testing only. [Documented: RS-230] The vendor gives the reason: with fewer than three parity shards, a drive replacement or node maintenance leaves at most one shard of remaining tolerance. [Documented: RS-230] The erasure-set layout cannot change after initialization, so a pool cannot be re-shaped. [Documented: RS-230] Support for conditional writes, which a fencing design needs, is not established. [Unverified: UC-215] |

## 2. Adopted lessons

| Lesson | Reason |
|---|---|
| An object store with a plain, widely supported S3 API as the storage interface. | It supports the storage abstraction (ADR-024), where the same interface reaches local, NAS and cloud targets. MinIO is one possible S3-compatible Storage_Target. Its use depends on the conditional-write and immutability claims being verified (UC-006, UC-007, UC-215). |
| A vendor statement of the minimum safe redundancy, with a stated reason (parity of three or more for production). | It is a model for the Blueprint's own minimums: a Protection_Tier minimum should name the maintenance event that justifies it, as RS-230 does with drive replacement and node maintenance. |
| A documented failure of a maintenance event as part of the protection argument. | During drive replacement, the remaining tolerance is lower. The Ecosystem's repair policy must account for reduced protection while a node is being repaired (10.9). |
| Capacity cost stated as a ratio next to the tolerance (75% usable for 4 failures, 50% for 8). | The Capacity_Model should state usable capacity and tolerance together. [Inferred: from RS-230, where the vendor gives both for each EC setting.] |

## 3. Rejected lessons

| Lesson | Reason |
|---|---|
| MinIO community edition as a built-in dependency. | The vendor says the community repository is no longer maintained and is distributed as source only (RS-229). The Ecosystem does not make an unmaintained component a required part of the Hub. |
| Copyleft-licensed server software bundled into a distributed product. | The vendor states that AGPLv3 obligations apply to use in an application stack (RS-229). The licensing consequence is a decision for an ADR, and the Blueprint does not assume the obligations away. |
| A fixed erasure-set layout that cannot be changed after initialization. | Personal libraries grow and nodes change (R10). A layout that cannot be re-shaped conflicts with node addition and removal. [Inferred: from RS-230, where erasure-set settings are fixed after pool initialization.] |
| Erasure coding as a protection mechanism for the MVP. | Erasure_Coding is excluded from the MVP unless an ADR justifies it (3.4). The vendor's own EC:3 minimum for production implies that small erasure sets give weak tolerance. [Inferred: from RS-230, where five or fewer drives get low default parity that is for development and testing only.] |
| Default credentials on first start. | The README shows default root credentials (RS-229). The Ecosystem requires no default credentials in any deployment. |
| Treating erasure coding or an object store as a backup. | Shard distribution does not retain deleted or overwritten objects (see the Backup row). Disk_Redundancy and similar protection are not a backup (3.3). |
