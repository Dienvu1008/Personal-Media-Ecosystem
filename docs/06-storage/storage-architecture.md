# Storage Architecture

| Field | Value |
|---|---|
| Title | Storage Architecture |
| Status | Draft |
| Version | 0.1.0 |
| Last updated | 2026-11-30 |
| Linked requirements | [R10](../../.kiro/specs/personal-media-ecosystem/requirements.md) (10.1, 10.2, 10.3, 10.4, 10.12, 10.14, 10.15), [R12](../../.kiro/specs/personal-media-ecosystem/requirements.md) (12.21, 12.22, 12.23) |

## 1. Scope and reading rules

This document defines the structural part of the storage design: who can hold data (section 2), what a passive endpoint can do (section 3), the six storage topologies (section 4), the storage abstraction boundary (section 5), the Protection_Tier table (section 6), the failure-domain declaration (section 7) and the open items (section 8).

Replication modes, the Replica state machine, scrubbing, repair, failure scenarios and the storage health model (Requirement 10.5 to 10.11, 10.13) are written by later tasks and are not defined here. Authority, failover and fencing (Requirement 11) are in `docs/06-storage/failover.md`, which is planned and not yet linked. This document states only the facts of Requirement 11 that the topologies depend on.

Conventions used below:

- Every numeric tier value is an **Assumption** with an identifier (`A-1nn`) and a confidence level (High, Medium or Low). Section 6.5 lists them. None is derived from a measurement yet. Each is to be revised when the Capacity_Model and the benchmark plan provide data (Requirement 12.18).
- Every provider capability is **Unverified** until a Research_Source confirms it for the Ecosystem's use. Unverified items carry a `UC-nnn` identifier from the [unverified-claims index](../10-validation/unverified-claims-index.md). Items that the index does not yet hold carry a provisional `UC-Snn` identifier, listed in section 8.2 for registration.
- DD-01 is approved by the Reviewer (AM-09). See the [reviewer decisions](../10-validation/reviewer-decisions.md).

## 2. Storage_Node roles

A Storage_Node runs Ecosystem software. It can verify and scrub locally, can hold an Authority_Epoch or lease, and can reject a write that carries a stale Authority_Epoch. A Device is a client and is not a Storage_Node.

Every role below is assigned by Policy. No role follows from a device type. A NAS has no inherent authority and receives authority only through Policy (Requirement 2.3). A Policy that assigns write authority for one Authority_Domain to more than one node is rejected before activation (Requirement 2.5).

| Role | What it does | Holds authority | Notes |
|---|---|---|---|
| Authority holder | Commits writes for one Authority_Domain under the current Authority_Epoch. | Yes, for the domains the Policy names. Exactly one holder per domain at a time. | Different domains (Catalog, media objects, a Backup_Repository) may have different holders. |
| Replica node | Holds verified Replicas of Stored_Objects, verifies and scrubs them, reports Replica health. | No | The normal secondary in topologies B to E. |
| Hub | Coordinates indexing and synchronization for Devices, stages ingest, issues the Ingest_Receipt and Protection_Receipt. | Only if the Policy also makes it an authority holder. | The Hub role does not by itself grant authority. |
| Backup_Repository host | Hosts a Backup_Repository under its own credentials and write rules. | Governed by the writer-lineage rule of Requirement 11.14, not by an Authority_Epoch. | A role, not a device class. May sit on a Storage_Node or a Storage_Target. Credential isolation is defined in the backup design. |
| Gateway | Fronts one or more Storage_Targets and enforces the Authority_Epoch before a write reaches them. | No. It enforces the epoch it is given. | Makes a non-fenceable Storage_Target usable as an authoritative destination (Requirement 11.5 to 11.7). |
| Witness | Takes part in quorum for promotion decisions and stores no media. | No | Needed only where three or more voters exist. Two-node topologies disable automatic promotion (Requirement 11.11). |

Rules:

1. A node may hold several roles. Each role is a separate Policy entry.
2. A Backup_Repository host does not share administrative credentials with the Hub or with any replication component (Requirement 12.3). If it does, the health model labels it not ransomware-resilient (Requirement 12.4).
3. Every Storage_Node has a Capability_Descriptor (section 3.1) and a failure-domain declaration (section 7).

## 3. Storage_Target types and Capability_Descriptors

A Storage_Target is a passive endpoint without Ecosystem software. It is **non-fenceable** unless its Capability_Descriptor states otherwise and that statement is verified (Requirement 10.1 and the Glossary).

### 3.1 Capability_Descriptor

A Capability_Descriptor is one record per Storage_Node or Storage_Target. It has these fields.

| Field | Values | Meaning |
|---|---|---|
| Server-side verification | Supported / Not supported | The endpoint can compute or check a checksum without transferring the object. |
| Authority_Epoch enforcement | Supported / Not supported | The endpoint can reject a write that carries an outdated Authority_Epoch. This is what makes it Fenceable. |
| Immutability | Supported / Not supported | Retention, object lock or an equivalent that stops deletion or overwrite for a period. |
| Versioning | Supported / Not supported | The endpoint keeps prior versions after overwrite or deletion. |
| Status (one per capability) | Declared / Unverified / Verified | See the rules below. |
| Evidence (one per capability) | Research_Source ID, test record ID, or none | The reason for the status. |
| Date recorded | Date | Date of the status. |

Rules:

1. A capability is **Unverified** until a Research_Source or a recorded test confirms it. The default for a provider capability is Unverified.
2. A capability that a Research_Source states but that no test has confirmed for the Ecosystem's use stays Unverified in the Ecosystem's descriptor. A source states the feature exists. It does not show the feature is sufficient for the Ecosystem (for example, a conditional write does not compare an Authority_Epoch).
3. The Governance_Kernel uses a capability for a protection decision only when its status is Verified. An Unverified capability is treated as Not supported for that decision.
4. A Storage_Target is never the sole authoritative write destination for an Authority_Domain unless a Storage_Node or Gateway enforces the epoch ahead of it (Requirement 11.5 to 11.7).

### 3.2 Storage_Target types

| Type | Examples | Typical use | Default descriptor |
|---|---|---|---|
| Object-store bucket | S3, GCS, Azure Blob, self-hosted S3-compatible service such as MinIO | Off-site Replica or Backup_Repository (topology F) | All four capabilities Unverified. Non-fenceable. |
| Network file share | SMB or NFS share on a NAS or PC | Secondary Replica location, local Backup_Repository | All four Unverified. Non-fenceable. |
| External or removable disk | USB or eSATA disk | Interim_Backup, offline or rotated copy | Server-side verification Not supported. Epoch enforcement Not supported. Immutability Unverified (offline rotation is a procedure, not a feature). Versioning Not supported unless a Storage_Node writes versions. Non-fenceable. |
| Gateway-fronted target | Any type above behind a Gateway | Authoritative or backup writes that need epoch enforcement | Epoch enforcement is a property of the Gateway, recorded in the Gateway's descriptor. The target keeps its own descriptor. |

A NAS that runs the Ecosystem agent is a Storage_Node. The same NAS used only through a share is a Storage_Target. The descriptor follows the way it is used, not the hardware.

### 3.3 Provider capability status

The values below come from the [cloud storage research](../01-research/cloud-storage.md#6-capability-summary-for-capability_descriptors-101). "Documented" means a source states the feature. It is not a verified capability for the Ecosystem. Descriptor status is what the Ecosystem records.

| Capability | S3 | GCS | Azure Blob | Descriptor status | Index entries |
|---|---|---|---|---|---|
| Durability and availability figures | Provider claim | Provider claim | Provider claim | Unverified. Never counted toward a Replica count. | UC-008, UC-502 |
| Strong read-after-write | Documented | Documented | Not found for plain Blob | S3 and GCS: Unverified for Ecosystem use. Azure: Unverified. | UC-501, UC-503 |
| Create-if-absent and replace-if-unchanged writes | Documented | Documented | Headers documented, per-operation support not read | Unverified for all. | UC-500, UC-503 |
| Authority_Epoch enforcement | Not confirmed | Not confirmed | Not confirmed | Unverified for all. Treated as Not supported. | UC-006 |
| Immutability (retention, hold) | Documented | Documented | Documented | Feature documented. Suitability for a Backup_Repository Unverified. | UC-007, UC-506 |
| Versioning | Not read for this document | Not read | Not read | Unverified for all. | UC-S01 |
| Server-side verification | Not read | Not read | Not read | Unverified for all. | UC-S02 |
| S3-compatible third-party service | Behavior not read | Not read | Not read | Unverified for all. | UC-503, UC-214, UC-215, UC-216 |
| SMB or NFS share (any NAS) | Not applicable | Not applicable | Not applicable | Epoch enforcement, immutability, versioning and server-side verification Unverified. Sharing protocol availability Unverified. | UC-S03, UC-615 |

The consequence for the design: every cloud and share Storage_Target starts as non-fenceable and without a trusted immutability or verification capability. Topology F and any Backup_Repository on a passive target therefore need a Gateway or a Storage_Node in front, and the tier tables in section 6 count such a target only after the relevant capability is Verified.

## 4. Storage topologies A to F

The six topologies are the Normative_Baseline of Appendix B. The Library_Scenarios are Small (10k photos, 500 videos), Medium (50k, 2k), Large (200k, 10k) and Very Large (1M, 50k). Suitability here follows the mapping fixed in the design and is qualitative until the Capacity_Model supplies sizes and times. The deployment topologies in `docs/02-architecture` map onto these storage topologies (Requirement 8.2).

Failure_Domain coverage assumes the declared independence claims are verified (section 7). A claim that stays declared does not count.

### 4.1 Overview

| ID | Topology | Failure_Domains covered | Suitable Library_Scenarios |
|---|---|---|---|
| A | Single Primary | None beyond Disk_Redundancy | Small, as an entry point only |
| B | Primary + One Secondary | Disk, host (if on separate hardware) | Small, Medium |
| C | Primary + Multiple Replicas | Disk, host, partial power and site | Medium, Large |
| D | Primary + Replicas + Independent Backup | Disk, host, power and site, administrative credential (through isolation) | Medium, Large, Very Large |
| E | Multi-site | Site | Large, Very Large |
| F | Optional Cloud | Provider account (if credentials are independent) | Any, as an addition |

### 4.2 Topology A: Single Primary

- **Participants:** one Storage_Node (the primary, also the Hub in Mode B). Devices as clients. An Interim_Backup target (external disk or share) is required by the roadmap before the full Backup_Subsystem exists.
- **Failure_Domains:** one disk set, one host, one power circuit, one site, one administrative credential. Disk_Redundancy inside the node covers a disk failure only, and Disk_Redundancy is not a backup.
- **Advantages:** simplest to run. No authority transfer, no replication traffic, no split-brain risk.
- **Limitations:**
  - The node is a single point of failure for host, power, site and credential faults.
  - No second verified Replica exists, so a corrupted object has no replication source for repair.
  - Without an Interim_Backup or Recovery_Point the Ecosystem reports every asset as below minimum.
- **Suitable Library_Scenarios:** Small. Larger libraries need more than an entry point.

### 4.3 Topology B: Primary + One Secondary

- **Participants:** two Storage_Nodes on two PCs (PC A primary, PC B secondary Replica node). Optional witness is not defined, so automatic promotion is disabled and failover is manual or semi-automatic (Requirement 11.11).
- **Failure_Domains:** two disk sets and two hosts. Power, site and credential are shared unless the PCs are on separate circuits, in different places or under different administrative credentials, and each claim is verified.
- **Advantages:** two independent verified Replicas. A corrupted object on one node has a repair source on the other. Low cost.
- **Limitations:**
  - Replication is not backup. A deletion or ransomware change on the primary propagates.
  - A two-node topology cannot use quorum, so authority transfer needs an operator and fencing evidence.
  - Both nodes usually share a site, so a site loss removes both.
- **Suitable Library_Scenarios:** Small, Medium.

### 4.4 Topology C: Primary + Multiple Replicas

- **Participants:** one primary and two or more Replica nodes. A witness or a third voter makes quorum possible.
- **Failure_Domains:** disk and host per node. Power and site are partly covered, depending on how the nodes are placed.
- **Advantages:**
  - More than one repair source, so a single node loss leaves two or more verified Replicas.
  - Three or more voters allow quorum-based promotion.
  - Replica placement can spread over several domains.
- **Limitations:**
  - Still no independent backup, so deletion and ransomware propagate to every Replica.
  - More nodes raise operating effort and replication traffic.
  - Nodes at one site share the site failure.
- **Suitable Library_Scenarios:** Medium, Large.

### 4.5 Topology D: Primary + Replicas + Independent Backup

- **Participants:** topology C plus a Backup_Repository on a separate Storage_Node or Storage_Target with isolated credentials.
- **Failure_Domains:** disk, host, power and site (to the extent the repository is placed apart), and administrative credential through isolation.
- **Advantages:**
  - Survives deletion, ransomware and credential theft that defeat replication (Requirement 12.2, 12.3).
  - Restorable history through Recovery_Points.
  - Reaches the highest tier values when combined with E or F.
- **Limitations:**
  - Highest operating effort and storage cost of the single-site topologies.
  - A repository that shares credentials with the Hub is labelled not ransomware-resilient (Requirement 12.4).
  - A repository at the same site does not cover site loss.
- **Suitable Library_Scenarios:** Medium, Large, Very Large.

### 4.6 Topology E: Multi-site

- **Participants:** Storage_Nodes in more than one site, typically topology C or D at each of two or more sites. Quorum or a witness at a third location where automatic promotion is wanted.
- **Failure_Domains:** site, plus disk, host and power at each site.
- **Advantages:** survives the loss of a site. Gives a genuine off-site Replica without a provider.
- **Limitations:**
  - WAN bandwidth and latency bound replication time and Time_At_Risk. The Capacity_Model supplies the figures.
  - Network partition between sites is the main split-brain risk, and clock skew between sites affects leases (Requirement 11.12).
  - Each additional site adds hardware and administration.
- **Suitable Library_Scenarios:** Large, Very Large.

### 4.7 Topology F: Optional Cloud

- **Participants:** any of A to E plus one or more cloud Storage_Targets, usually behind a Gateway or a Storage_Node. The cloud component is enabled only under the conditions of the deployment-topology document, and the data classes that may leave the local network are listed there (Requirement 8.5).
- **Failure_Domains:** provider account (only if credentials are independent of the local administrative credentials) and the provider's site, which the Ecosystem treats as a single domain unless verified otherwise.
- **Advantages:** off-site copy without owning a second site. Provider immutability features can add a second layer of protection after a retention-length decision.
- **Limitations:**
  - All provider capabilities are Unverified (section 3.3). The target is non-fenceable by default.
  - Scrub, restore drills and restore incur request, retrieval and egress cost, so scrub cadence is a cost input (cloud storage research, section 4).
  - Provider durability figures are provider claims and never count as Replicas.
  - Retention locks may be irreversible, so retention length is a Policy decision before locking.
- **Suitable Library_Scenarios:** any, as an addition. It does not replace a local topology and does not make the Ecosystem depend on the cloud.

### 4.8 Highest Protection_Tier reachable (design intent)

This table states what each topology can reach when all its spread claims are verified and the matching backup elements exist. It follows from the tier values in section 6 and is approved under DD-01 (AM-09).

| Topology | Highest tier minimum reachable | Highest tier target reachable | Missing elements for the next level |
|---|---|---|---|
| A with Interim_Backup | Standard | None | Second Replica, off-site copy, immutable copy |
| B with Interim_Backup | Standard | None | Off-site copy, immutable copy |
| C with Interim_Backup | Standard | Standard if one backup copy is off-site and immutable | Off-site element for Important |
| D (backup at the same site) | Standard | Standard target needs off-site and immutable copies | Off-site element |
| D plus E or F | Important | Important | Third Replica and second off-site or immutable copy for Critical |
| E with D at each site, or D plus F with a verified immutable copy | Critical | Critical | Verified spread claims and immutability |

## 5. Storage abstraction boundary

The Domain_Core never sees a disk path, a share name, a bucket name or a provider error. It talks to a **storage port** that it owns. Adapters outside the Domain_Core implement the port for local disk, a NAS share and an object store. This applies dependency inversion to the Storage Abstraction layer (Requirement 7.4) and isolates the Domain_Core from local disk, NAS share and cloud object-store details (Requirement 10.12).

### 5.1 Boundary rules

1. The port is defined by the Domain_Core side. Adapters depend on the port. The port does not depend on any adapter.
2. Objects are addressed only by content identity (Stored_Object identifier). Adapters map the identifier to a path, key or blob name. No adapter-specific location leaks upward, including in Catalog records. A Replica record names a Storage_Node or Storage_Target by its identifier, not by path or URL.
3. Every write operation carries the Authority_Epoch. An adapter, Storage_Node or Gateway that can enforce it does so. An adapter that cannot enforce it reports that in its Capability_Descriptor, and the Governance_Kernel does not use it as a sole authoritative destination.
4. The port reports a normalized result: success with a verified checksum, retryable failure, permanent failure, stale-epoch rejection, or capability not supported. Provider status codes and error texts stay inside the adapter.
5. The port exposes capabilities from the Capability_Descriptor. The Domain_Core does not infer a capability from the adapter type.
6. An operation that removes data is exposed only through a Governance_Kernel command. An adapter never deletes on its own initiative, and the port has no "delete if idle" behavior.
7. A Read_Model (for example a cache of adapter status) does not enforce an Invariant independently of its source of truth (Requirement 9.14).

### 5.2 Port operations (conceptual)

These are behavioral contracts, not code.

| Operation | Input | Result | Notes |
|---|---|---|---|
| Put | Content identity, bytes or chunk stream, Authority_Epoch | Stored with checksum read-back, or a normalized failure | A Replica becomes HEALTHY only after verification (Requirement 10.6), so Put alone never marks a Replica healthy. |
| Get | Content identity, optional byte range | Bytes or a normalized failure | |
| Verify | Content identity, expected checksum | Match, mismatch, missing, or capability not supported | Uses server-side verification when the descriptor says Verified, otherwise reads the bytes. |
| Stat | Content identity | Exists or missing, size | |
| Enumerate | Optional prefix or cursor | Content identities present | Used for orphan detection and scrub planning. |
| Remove | Content identity, Governance_Kernel command identifier, Authority_Epoch | Removed or refused | Executed only after the command's gates pass. Refused if it would remove the last verified Replica (Requirement 10.9). |
| Describe | None | Capability_Descriptor with statuses | |
| Health | None | Free space, reachability, error counts | Feeds the storage health model. |

### 5.3 Adapter classes

| Adapter | Backs | Typical descriptor |
|---|---|---|
| Local disk | Storage_Node's own volume | Versioning and immutability depend on the file system and are Unverified until tested. Epoch enforcement is done by the node itself. |
| Network share | SMB or NFS share used as a Storage_Target | All four capabilities Unverified. Non-fenceable. |
| Object store | S3, GCS, Azure Blob, S3-compatible | See section 3.3. Non-fenceable unless behind a Gateway. |

## 6. Protection_Tier table

### 6.1 How this table is built (DD-01 resolution, approved)

Requirement 10.3 lists the attributes that each Protection_Tier has. Requirement 12.21 to 12.23 sets, for each tier, a target value and a minimum value for each element of the 3-2-1-1-0 model. Neither requirement says which one wins when a value appears in both, for example the number of copies.

This document applies the resolution proposed in the design under DD-01:

- Requirement 10.3 supplies the **attribute list**: which attributes each tier has.
- Requirement 12.21 to 12.23 supplies the **value-setting rule** for every element of the 3-2-1-1-0 model: a target and a minimum per tier, with the reason and residual risk where the minimum is below the full model.
- The table in section 6.2 is **one artifact** that carries both. Where an attribute and a 3-2-1-1-0 element describe the same quantity, the table has one row and one value. No second copy of the value exists elsewhere.

Status: **Approved** by the Reviewer on DD-01, 2026-12-01 (AM-09; see the [reviewer decisions](../10-validation/reviewer-decisions.md)).

Terms used in the table:

- **Verified Replica:** a Replica that reached HEALTHY after integrity verification. Backup copies (Recovery_Points, Interim_Backup) are counted separately and are not Replicas.
- **Spread:** counted over the independence claims of section 7. Only Verified claims count unless a recorded exception exists (section 7.4).
- **Target and minimum:** a target is the value at which an asset is reported fully protected. A minimum is the lowest value at which the asset is reported protected at a lower level. Compliance states are meets target, meets minimum and below minimum (Requirement 12.23). The Ecosystem never reports an asset as fully protected unless it meets its target.
- All values are Assumptions (section 6.5). The illustrative figures of review material are non-binding examples and are not used as authority (Requirement 12.21).

### 6.2 The tier table

Format: **target / minimum** where a row has both. A single value applies to both.

| # | Attribute (Req. 10.3 and 12.21) | Standard | Important | Critical | Assumption |
|---|---|---|---|---|---|
| 1 | Verified Replica count, target / minimum | 2 / 1 | 3 / 2 | 3 / 3 | A-101 |
| 2 | Failure_Domain spread of Replicas and backup (verified claims only) | Target: Replicas on 2 hosts and 2 disk sets. Minimum: Replica and backup copy on different disks and different hosts. | Target: Replicas on 2 hosts and 2 power circuits, backup under separate credentials. Minimum: Replicas on 2 hosts, backup under separate credentials. | Target: 3 Replicas across at least 2 sites, backup under separate credentials and, where cloud is used, a separate provider account. Minimum: 2 sites among Replicas and backup, backup under separate credentials. | A-102 |
| 3 | Backup requirement | One independent, non-deletion-propagating copy: Interim_Backup before the Backup_Subsystem exists, then a VALIDATED Recovery_Point chain. | Same as Standard, plus the chain must reach VALIDATED within the validation deadline (row 11). | Same as Important. | A-103 |
| 4 | 3-2-1-1-0 copies (all copies including backup), target / minimum | 3 / 2 | 4 / 3 | 5 / 4 | A-104 |
| 5 | 3-2-1-1-0 media types, target / minimum | 2 / 1 | 2 / 2 | 2 / 2 | A-105 |
| 6 | 3-2-1-1-0 off-site copy, target / minimum | 1 / 0 | 1 / 1 | 2 / 1 | A-106 |
| 7 | 3-2-1-1-0 immutable or offline copy, target / minimum | 1 / 0 | 1 / 0 | 1 / 1 | A-107 |
| 8 | 3-2-1-1-0 verification of errors (zero unresolved errors after verification), target / minimum | 0 / 0, checked at row 12 cadence | 0 / 0, checked at row 12 cadence | 0 / 0, checked at row 12 cadence | A-108 |
| 9 | Retention of deleted content and prior versions in backup history | 30 days. Versions: daily for 7 days, then weekly for 4 weeks. | 180 days. Versions: daily for 14 days, weekly for 12 weeks, monthly for 12 months. | 365 days. Versions: daily for 30 days, weekly for 26 weeks, monthly for 24 months. | A-109 |
| 10 | Encryption at rest | Required for every Backup_Repository and every off-site or cloud copy. Node disks follow device-level encryption and are recommended, not enforced. | Required for every Backup_Repository and every off-site or cloud copy. Required on Storage_Nodes that can be removed from the site. | Required on every node, Backup_Repository and target. Client-side encryption before data reaches any cloud Storage_Target. | A-110 |
| 11 | Validation policy (level, deadline, sampling parameters). Sample size n = ln(1 - c) / ln(1 - p) objects (illustrative method of Requirement 12.13). | Level 1: catalog snapshot check and checksum verification of all manifest objects, plus an end-to-end restore sample. c = 90%, p = 2%, n = 114. Deadline 14 days. Maximum verification age of a referenced object: 180 days. | Level 2: Level 1 plus restore of a stratified sample. c = 95%, p = 1%, n = 299. Deadline 7 days. Maximum verification age: 60 days. | Level 3: Level 2 plus a rehearsed restore of the Catalog in an isolated location. c = 99%, p = 0.5%, n = 919. Deadline 72 hours. Maximum verification age: 30 days. | A-111 |
| 12 | Scrub cadence (full checksum read of every Replica) | Every 90 days. Existence and size check every 7 days. | Every 30 days. Existence and size check every 7 days. | Every 14 days. Existence and size check daily. | A-112 |
| 13 | Restore-drill cadence (scope, target environment, pass criteria) | Once a year. Scope: file and asset sample. Target: isolated location. Pass: every restored object matches its checksum. | Every 6 months. Scope: asset, album and Catalog. Target: isolated location. Pass: checksums match and the Catalog passes integrity and referential checks. | Every 3 months. Scope: library and Catalog, once a year also a node rebuild. Target: isolated location or spare hardware. Pass: same as Important, and the drill finishes within the RTO. | A-113 |
| 14 | Encryption between nodes | Required. Mutually authenticated, encrypted channel between all nodes and gateways. Not configurable off. | Same | Same | A-114 |
| 15 | RPO target | 24 hours | 4 hours | 1 hour | A-115 |
| 16 | RTO target | 7 days | 48 hours | 24 hours | A-116 |
| 17 | Default assignment | Default for all Originals at ingest and for assets whose tier was never set. A library-wide Policy may raise the default to Important. | Assigned by user choice, by album or by a library-wide Policy. | Never a default. Assigned only by an explicit user command, per asset, album or library. | A-117 |
| 18 | Exceptions allowed | Recorded exception for any attribute, expiring within 90 days or at review. | Recorded exception for rows 2, 4 to 7 and 10 only, expiring within 60 days. Replica count may not fall below 2 by exception. | Recorded exception for rows 2, 6 and 7 only, expiring within 30 days. Replica count and backup requirement may not be excepted. | A-118 |

Reasons and residual risk for minimums below the full 3-2-1-1-0 model (Requirement 12.22):

| Tier | Element below the full model | Reason | Residual risk |
|---|---|---|---|
| Standard | Off-site copy minimum 0, immutable copy minimum 0, copies minimum 2 | Matches a single-site, single-hub setup in MVP_A, where an independent local backup is the realistic minimum. | A fire, theft or site flood loses every copy. A ransomware attack on the Hub can reach the local backup if it is not isolated or not immutable. |
| Standard | Media types minimum 1 | A Replica and a backup copy may sit on the same medium type in a home setup. | A fault common to the medium type affects both. |
| Important | Immutable copy minimum 0 | Provider and file-system immutability capabilities are Unverified (section 3.3), so the minimum cannot depend on them yet. | A credential theft that deletes the backup history is not blocked by an immutable copy. Credential isolation (section 7) is the only barrier. |
| Critical | Off-site copy minimum 1 against target 2 | A second off-site copy needs a second provider account or site. | A single off-site location is a single point of failure for the off-site element. |

### 6.3 Tier changes and Privacy_Class

**Tier assignment and tier change are Governance_Kernel commands** (Requirement 10.4). Each command is decided, executed, verified, committed and audited like any cross-aggregate change. After a commit, the Governance_Kernel triggers a **protection compliance re-evaluation** of the affected assets and derives the compliance state of each (meets target, meets minimum or below minimum).

| Command | Effect on tier | Effect on Privacy_Class | Re-evaluation |
|---|---|---|---|
| Assign Protection_Tier | Sets the tier of an asset, album or library. | None | Yes |
| Change Protection_Tier | Replaces the tier. A lower tier never removes a Replica or backup that the new tier still counts, and never removes the last verified Replica (Requirement 10.9). | None | Yes |
| Change Privacy_Class | None | Sets Normal, Hidden or Vault under its own command and rules. | Yes, only to check that encryption rules of both settings hold. The tier value is unchanged. |

**Privacy_Class is separate from Protection_Tier.** The two are independent dimensions of one asset.

| Aspect | Protection_Tier | Privacy_Class |
|---|---|---|
| Values | Standard, Important, Critical | Normal, Hidden, Vault |
| Controls | Replica count, spread, backup, retention, verification, drills, RPO and RTO | Visibility, access rules and, for Vault, its own encryption and access rules |
| Changed by | Assign or Change Protection_Tier | Change Privacy_Class |
| Meaning of a value | A protection level against loss | An exposure and access level |

Rules:

1. Every combination of Privacy_Class and Protection_Tier is valid. A Vault asset satisfies the rules of both: the Vault encryption and access rules and the replica, backup and verification rules of its tier.
2. Hidden is not Vault, and neither implies a tier. Setting an asset Vault does not raise or lower its tier.
3. Where the two sets of rules meet (for example, a Vault asset replicated to a node), the stricter encryption rule applies, and key custody follows the Vault rules, not the tier rules. Key management is defined in the security documents.
4. Neither dimension is derived from the other, and no document or Read_Model may encode one in the value of the other.

### 6.4 Tier attainability and compliance

Whether an asset can meet its tier depends on the topology (section 4.8) and on verified spread claims (section 7). An asset on a topology that cannot reach its tier is reported below minimum or meets minimum, as derived. The Protection_Receipt (Requirement 26) states that the tier minimum is met for an asset revision, and it counts only Verified Replicas and a backup copy that satisfies row 3.

### 6.5 Assumption register for tier values

Each identifier below is a proposal for registration in the [assumptions log](../10-validation/assumptions-log.md). The provisional identifiers are held here so that parallel tasks do not collide. They are to be registered in identifier order by the task that owns the log.

| ID | Statement | Confidence | Basis and revisit condition |
|---|---|---|---|
| A-101 | Verified Replica counts are 2 / 1, 3 / 2 and 3 / 3 (target / minimum) for Standard, Important and Critical. | Medium | Matches the common 2-node and 3-node home deployments. Revisit when the Capacity_Model gives capacity cost per Replica. |
| A-102 | The spread rules of row 2 are workable on home hardware. | Low | No data on how many users have two power circuits or two sites. Revisit after the first user topologies are described. |
| A-103 | One independent backup copy is the backup requirement at every tier. | Medium | Follows Requirement 3.3 (replication is not backup) and Requirement 12.24. |
| A-104 | Copy counts are 3 / 2, 4 / 3 and 5 / 4. | Medium | Follow from rows 1 and 3 and one backup copy, plus an extra copy at Critical. Revisit with storage cost data. |
| A-105 | Media types are 2 / 1, 2 / 2 and 2 / 2. | Low | Home media types (internal disk, external disk, cloud) are few. |
| A-106 | Off-site copies are 1 / 0, 1 / 1 and 2 / 1. | Low | Depends on provider cost and on how many users own a second site. |
| A-107 | Immutable or offline copies are 1 / 0, 1 / 0 and 1 / 1. | Low | Depends on UC-007 and on rotation practice. |
| A-108 | Zero unresolved verification errors is the target and minimum at every tier. | High | A known-corrupt copy cannot count as protection (Requirement 10.8). |
| A-109 | Retention is 30, 180 and 365 days for deleted content, with the version schedules of row 9. | Low | Chosen to exceed typical detection delay for accidental deletion. Revisit with backup cost data. |
| A-110 | Encryption at rest scopes follow row 10. | Medium | Follows credential and theft risks of removable media. Final scope depends on the key-management design. |
| A-111 | Validation parameters are c and p of row 11, with the n values computed by the formula of Requirement 12.13. Deadlines and maximum verification ages follow row 11. | Low | The figures are illustrative. n = ln(1 - c) / ln(1 - p), rounded up. Revisit with benchmark results and library size. |
| A-112 | Scrub cadence is 90, 30 and 14 days for the full checksum read. | Low | Depends on disk read rate, library size and, for cloud, egress cost. Revisit with the Capacity_Model. |
| A-113 | Restore-drill cadence is annual, 6-monthly and quarterly with the scopes of row 13. | Low | Depends on available hardware and on the time a drill takes. |
| A-114 | A mutually authenticated encrypted channel is required between all nodes at every tier. | High | No tier benefits from an unencrypted channel and the cost is low. |
| A-115 | RPO targets are 24 hours, 4 hours and 1 hour. | Low | Depends on ingest rate and replication lag. Revisit with benchmark results. |
| A-116 | RTO targets are 7 days, 48 hours and 24 hours. | Low | Depends on library size and restore throughput. Revisit with the Capacity_Model. |
| A-117 | Standard is the default tier. Critical is never a default. | Medium | Keeps cost and effort predictable for new users. |
| A-118 | Exception limits are 90, 60 and 30 days, with the permitted rows of row 18. | Low | Chosen so that exceptions expire rather than become the rule. |
| A-119 | A Verified failure-domain claim must be re-verified every 90 days or on component change (section 7.2). | Low | Chosen to match the Standard scrub cadence. Revisit when the cost of verification is known. |

## 7. Failure-domain declaration

### 7.1 What must be declared

Every Storage_Node and every Storage_Target carries a failure-domain declaration (Requirement 10.14). The declaration covers six dimensions.

| Dimension | A domain is a set of components that share... | Example value |
|---|---|---|
| Disk | The same physical disk or disk set. | Volume identity, device serials |
| Host | The same machine or operating system instance. | Machine identity |
| Power | The same power circuit or power supply path. | Named circuit or UPS |
| Site | The same physical location. | Named site |
| Administrative credential | The same administrative identity that can alter or delete data. | Credential or account set identifier |
| Provider account | The same cloud or hosting account. | Account identifier. Not applicable to a local node. |

Two components are independent in a dimension when their values for the dimension differ. The declaration states the value for each dimension. It states "not applicable" only where the dimension does not exist for that component (for example, provider account for a local disk). It never leaves a dimension blank.

### 7.2 Declared versus verified claims

Every independence claim carries a status, one of two (Requirement 10.14).

| Status | Meaning | Evidence |
|---|---|---|
| Declared | The user or Policy states the value. Nothing in the Ecosystem has checked it. | None, or a user attestation. |
| Verified | The Ecosystem has recorded evidence that the value is correct and that the claim still holds. | System-observed or probe-tested evidence (table below). |

Evidence recorded for a Verified claim:

| Dimension | Accepted evidence for Verified | Evidence that leaves a claim Declared |
|---|---|---|
| Disk | System-observed: distinct volume and device identities reported by the node. | A user statement. |
| Host | System-observed: distinct node identity keys and machine identifiers. | A user statement. |
| Power | Probe-tested or observed through a monitored UPS or power-state report where a node reports it. | A user statement of separate circuits. |
| Site | Probe-tested: network position or measured latency that differs, plus a recorded site assignment. | A user statement of location. |
| Administrative credential | System-observed: the credentials used by each component are distinct, and the credential held by the Hub and by replication components has no delete or retention-change right on the Backup_Repository (Requirement 12.3). | A user statement of separation. |
| Provider account | System-observed: the account identifiers returned by the provider differ. | A user statement. |

Rules for the evidence:

1. Each Verified claim records the evidence identifier, the method and the date. A claim without a record is Declared.
2. A Verified claim expires when its re-verification age is reached or when the component changes (for example a disk replaced or a node moved). An expired claim reverts to Declared. The re-verification age is an Assumption, A-119, Low confidence, 90 days.
3. Power and site are the dimensions for which the Ecosystem has the weakest observation means. A claim for them often stays Declared. That is accepted. It affects tier minimums that depend on power or site spread (rows 2 and 6 of the tier table), and the user may then record an exception (section 7.4).

### 7.3 The counting rule

> **An unverified claim does not count toward a Protection_Tier minimum.** The Storage_Replication design does not count a declared but unverified independence claim toward a minimum unless a recorded exception exists (Requirement 10.15).

Consequences:

1. When the Governance_Kernel counts Replicas by spread (row 2 of the tier table) or checks the copy, off-site and immutable elements (rows 4, 6, 7), it uses only Verified claims.
2. Two Replicas on two nodes whose host independence is only Declared count as one Replica for host-spread purposes. They may still count as two Replicas toward row 1 if each Replica is verified, because row 1 counts verified Replicas and row 2 counts verified spread. The compliance state is the lower of the two results.
3. A Capability_Descriptor capability that is Unverified counts as Not supported (section 3.1, rule 3). A Storage_Target counted as the immutable copy (row 7) needs a Verified immutability capability.
4. A claim that is Declared may still be shown to the user as a Declared claim, never as protection. The health model labels it as unverified.
5. A compliance report states, for each asset, which claims were counted and which were not.

Example. A Standard asset has a Replica on PC A and a Replica on PC B. The declaration says the two PCs have different hosts, different power circuits and different sites. Only the host claim is Verified. For the tier minimum, host spread holds. The power and site claims are Declared and are not counted. The asset meets the Standard minimum, which needs host and disk spread, and does not meet the Important minimum, which needs verified credential separation and, through row 6, an off-site copy.

### 7.4 Recorded exceptions

An exception is the only way a Declared claim counts toward a minimum (Requirement 10.15). An exception is a Governance_Kernel command and is audited. It has these fields.

| Field | Content |
|---|---|
| Identifier | Unique, never reused |
| Scope | The asset, album, library, node or Storage_Target it covers |
| Claim | The dimension and the Declared value being counted |
| Reason | Why verification is not possible now |
| Residual risk | What the exception leaves unprotected |
| Approved by | The user or administrator who issued the command |
| Expiry | A date within the limit of row 18 of the tier table |
| Review action | What happens at expiry: verify the claim, renew or remove the exception |

Rules:

1. An exception is not granted for an attribute that row 18 forbids for the tier.
2. While an exception is active, the compliance report marks the asset as counted by exception and shows the residual risk. The asset is never reported as fully protected through an exception alone.
3. At expiry the claim reverts to not counted, and the compliance re-evaluation of section 6.3 runs.

### 7.5 Declaration record

| Field | Content |
|---|---|
| Component | Storage_Node or Storage_Target identifier |
| Dimension | Disk, host, power, site, administrative credential or provider account |
| Value | The identifier, name or "not applicable" |
| Status | Declared or Verified |
| Evidence | Evidence identifier and method, or none |
| Date and expiry | Date recorded and re-verification date |
| Exception | Exception identifier if one applies, otherwise none |

## 8. Open items

### 8.1 Items pending a decision or a later document

| Item | Owner | Reason |
|---|---|---|
| Assumption values A-101 to A-119 | Capacity_Model and benchmark tasks | Section 6.5. |
| Replication modes, Replica state machine, scrubbing, repair, failure scenarios, health model | Later storage tasks | Requirement 10.5 to 10.11, 10.13. |
| Authority, failover, fencing | `docs/06-storage/failover.md`, planned | Requirement 11. |
| Deployment topology mapping | `docs/02-architecture`, planned | Requirement 8.2. |

### 8.2 Unverified claims to register

The index holds UC-006, UC-007, UC-008, UC-214, UC-215, UC-216, UC-500, UC-501, UC-502, UC-503, UC-506 and UC-615. This document adds these claims. Each is Unverified and proposed for registration in the [unverified-claims index](../10-validation/unverified-claims-index.md).

| Provisional ID | Statement | Confidence | Where used |
|---|---|---|---|
| UC-S01 | S3, GCS and Azure Blob versioning behaves as the Backup_Repository design needs (retention of prior versions after overwrite and delete). | Low | Section 3.3 |
| UC-S02 | S3, GCS and Azure Blob offer server-side checksum verification usable for scrub without full egress. | Low | Section 3.3 |
| UC-S03 | An SMB or NFS share on a typical NAS provides no epoch enforcement, immutability or versioning usable by the Ecosystem. | Low | Section 3.3 |
| UC-S04 | System-observed or probe-tested evidence can be produced for host, disk and administrative credential independence on all target platforms. | Low | Section 7.2 |
| UC-S05 | Power and site independence can be probe-tested without user attestation. | Low | Section 7.2 |

### 8.3 Sources

External sources are recorded in the [cloud storage research](../01-research/cloud-storage.md) with URL and access date. This document cites no further external source.
