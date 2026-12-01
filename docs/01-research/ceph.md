# Ceph Research

| Field | Value |
|---|---|
| Title | Ceph Research |
| Status | Draft |
| Version | 0.1.0 |
| Last updated | 2026-11-30 |
| Linked requirements | [R4](../../.kiro/specs/personal-media-ecosystem/requirements.md) (4.1, 4.2, 4.7, 4.9) |

This document is the research entry for Ceph, a distributed storage system. It covers the dimensions of requirement 4.2 and ends with adopted lessons, rejected lessons and the reason for each (4.9). Claim labels, the source format and the unavailable-source rule follow [research-conventions.md](./research-conventions.md). Headers and links follow [CONVENTIONS.md](../CONVENTIONS.md). Sources `RS-226` to `RS-228` are defined in the [source register](./research-conventions.md#6-source-register). Unverified claims `UC-210` to `UC-212` are in the [unverified-claims index](../10-validation/unverified-claims-index.md). Erasure coding as a protection technique is compared with full copies in the [storage-protection comparison](./storage-protection-comparison.md), which this document does not repeat.

All three sources were read on 2026-11-30 and none was unavailable. Each page carries a notice that it describes a development version of Ceph, so no release is identified. The dynamic-cluster-management page (`RS-227`) was read only up to the fetch limit, which ended in the middle of the placement-group calculation. Claims about peering, rebalancing and scrubbing beyond the page introduction are therefore Unverified. This research did not run Ceph or read its source code, so no claim is Observed.

## 1. Dimension table

| Dimension | Findings |
|---|---|
| Architecture | RADOS is the object store under every Ceph service. RADOS Gateway (RGW), RBD and CephFS sit above librados and give object, block and file access. [Documented: RS-226] Clients obtain a cluster map from a Monitor and compute object locations themselves with CRUSH. The documentation states that the client does not learn locations from a central lookup. [Documented: RS-227, Calculating PG IDs] Pools, placement groups, peering, rebalancing and scrubbing let the cluster place data and heal itself "without a central controller". [Documented: RS-227] Heartbeats, peering, rebalancing and recovery run on the OSD hosts, so every server needs CPU, RAM and network for them. [Documented: RS-226, Why This Matters for Sizing] |
| Data model | Objects are written into named pools, which are logical partitions. A pool's placement is set by its `size` (number of replicas), its CRUSH rule and its number of placement groups (PGs). [Documented: RS-227, About Pools] CRUSH maps each object to a PG and each PG to one or more OSDs. This indirection lets Ceph rebalance when OSDs come and go. [Documented: RS-227, Mapping PGs to OSDs] A PG ID is computed from a hash of the object ID, the PG count and the pool name. [Documented: RS-227, Calculating PG IDs] |
| Storage | An erasure-coded pool stores an object as K data chunks and M coding chunks, one per OSD in the acting set. The rank of each chunk is kept as an object attribute. [Documented: RS-228] The example in the documentation is five OSDs (K+M = 5) that survive the loss of two (M = 2). [Documented: RS-228] Data in such a pool "may be unavailable until (K+1) shards are restored". [Documented: RS-228] A read needs only K chunks, so the slowest OSD can be ignored. [Documented: RS-228, Reading and Writing Encoded Chunks] A replicated pool stores the number of copies given by `size`. [Documented: RS-227, About Pools] |
| Replication | Replication happens inside the cluster, between OSDs chosen by CRUSH rules over the cluster map. [Documented: RS-227] Placement is rule-based and can use failure-domain rules. [Inferred: from RS-227, where the CRUSH rule is a pool parameter that controls placement.] The pages read describe no replication between two separate Ceph clusters. [Inferred: from RS-226, RS-227 and RS-228, which describe one cluster.] Multi-site replication is not established. [Unverified: UC-212] |
| Backup | The pages read describe no backup, snapshot or restore function. [Inferred: from RS-226 to RS-228, which list no such feature.] Redundancy inside the cluster (replicas or erasure-coded chunks) does not protect against deletion or against a cluster-wide fault, and the pages describe nothing that does. [Inferred: from RS-227 and RS-228, where all protection described is placement of copies or chunks across OSDs of one cluster.] |
| Integrity | When a write to an erasure-coded pool is interrupted, the placement-group log decides what is authoritative. A chunk whose log entry is newer than the new authoritative log is divergent and is discarded, and the previous version is rebuilt from the remaining chunks "during scrubbing". [Documented: RS-228, Interrupted Full Writes] The page introduction lists scrubbing as one way a cluster recovers from faults. [Documented: RS-227] How a scrub detects corruption (checksums, comparison of replicas) and its schedule are not established. [Unverified: UC-210] |
| Security | The architecture documentation lists authentication under "Scalability and High Availability" together with CRUSH, the cluster map and Monitor quorum. [Documented: RS-226] The authentication protocol, the encryption of traffic and of data at rest, and the access model of the gateways are not established. [Unverified: UC-211] |
| Limitations | A cluster needs several servers with CPU, RAM and network headroom for background work. [Documented: RS-226, Why This Matters for Sizing] The documentation offers a single-host test cluster as a deployment option and treats it as a test cluster. [Documented: RS-226, Next Steps] A small number of OSDs limits the choice of erasure-coding parameters, since K+M chunks need K+M OSDs in the acting set. [Inferred: from RS-228, where each chunk is stored on a different OSD in the acting set.] Cache tiering is deprecated. [Documented: RS-226, Extending Ceph and Legacy Features] Operations and tuning effort are not quantified in the pages read. [Unverified: UC-212] |

## 2. Adopted lessons

| Lesson | Reason |
|---|---|
| Compute placement from the object ID and a map, with an indirection layer between objects and devices. | The Ecosystem's placement ADR (ADR-019) needs placement that survives a node being added or removed. A level of indirection (placement group) between Stored_Object and Storage_Node avoids a per-object relocation plan. It is a design pattern only. The Ecosystem does not need CRUSH. |
| Make the failure domain an explicit placement rule. | Replica placement must keep independent failure domains (R10). The Ecosystem states the domain as data, so it can be audited. |
| A log of versions per placement unit, so an interrupted write is rolled back to the last complete version. | It matches the rule that an incomplete transfer is never committed as a valid Replica (26.3) and the rule that a Replica becomes HEALTHY only after verification (10.6). |
| Rebuild a lost chunk from the others during scrub, with a divergent log entry discarded. | It confirms that repair uses a verified source whose revision matches (10.8). |
| A published architecture that separates the object layer (RADOS) from the access layers (object, block, file). | It supports the Storage_Target abstraction above one object-like interface (ADR-024). |

## 3. Rejected lessons

| Lesson | Reason |
|---|---|
| Ceph as the storage layer of the Ecosystem. | The documentation says every server needs CPU, RAM and network for background work and offers a single-host cluster only as a test setup (RS-226). A personal library with one to a few machines does not provide the number of failure domains that the design assumes. [Inferred: from RS-226 and RS-228, where chunks need distinct OSDs and the production design uses several servers.] |
| Erasure coding in the MVP. | Erasure_Coding is excluded from the MVP unless an ADR justifies it (3.4). Ceph's own documentation shows the cost: data in an erasure-coded pool may be unavailable until K+1 chunks are restored (RS-228), and the cluster needs K+M OSDs. |
| Intra-cluster redundancy as protection against deletion or site loss. | Replicas inside one cluster share its administrative control and site, and Disk_Redundancy is not a backup (3.3, 3.4). [Inferred: see the Backup row.] |
| Relying on automatic self-healing without a recorded Replica state. | The Ecosystem requires a Replica state machine and an audit trail of repair (10.6, 10.8), so a repair is an event, not only a background effect. |
| Relying on Ceph security or multi-site features before they are verified. | UC-211 and UC-212 are Unverified. A decision does not rely on an Unverified claim as if it were confirmed (research-conventions 1.2, rule 4). |
