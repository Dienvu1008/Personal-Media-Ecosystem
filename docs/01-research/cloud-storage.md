# Cloud Storage Research: S3, GCS and Azure Blob

| Field | Value |
|---|---|
| Title | Cloud Storage Research: S3, GCS and Azure Blob |
| Status | Draft |
| Version | 0.1.0 |
| Last updated | 2026-11-30 |
| Linked requirements | [R4](../../.kiro/specs/personal-media-ecosystem/requirements.md) (4.5, 4.8), [R10](../../.kiro/specs/personal-media-ecosystem/requirements.md) (10.1), [R11](../../.kiro/specs/personal-media-ecosystem/requirements.md) (11.8) |

This document researches three cloud object stores as candidate Storage_Targets: Amazon S3, Google Cloud Storage (GCS) and Azure Blob Storage. It follows [CONVENTIONS.md](../CONVENTIONS.md) and the claim labels and source format in [research-conventions.md](./research-conventions.md). Source identifiers `RS-500` to `RS-516` are defined in the register in section 6 of that file. Unverified claims carry identifiers in the range `UC-500` to `UC-599` and are listed in the [unverified-claims index](../10-validation/unverified-claims-index.md).

All three products are closed-source services. This document describes only their documented external behavior. Statements about internals appear only as provider claims or as Inferred claims (research-conventions, sections 4 and 5).

## 1. Scope, method and reading rules

- Every claim carries exactly one label: Documented, Observed, Inferred or Unverified.
- No claim in this document is Observed. The author ran no requests against any provider. All Documented claims come from vendor documentation read on 2026-11-30.
- Durability and availability figures are provider claims. The provider states them as design targets. They are not measured values, and they must not be used as measured inputs to the Capacity_Model or counted as a verified Replica toward a Protection_Tier minimum (research-conventions, section 5).
- A provider capability is "confirmed" in this document only when a Research_Source states it. A confirmed capability is still not verified for the Ecosystem's write protocol. Where Requirement 11.8 applies (a cloud Storage_Target proposed as a sole authoritative write destination), the capability stays Unverified until it is checked against the intended write protocol.
- Prices change often. This document records the structure of each cost model and not currency amounts. Amounts must be taken from the provider's calculator at design time.
- Two provider pricing pages could not be read (RS-515 for GCS, RS-516 for Azure Blob). The claims that depend on them are Unverified.

## 2. Provider claims: durability and availability (4.8)

### 2.1 Amazon S3

- The provider states that S3 Standard is designed for 99.999999999% durability and 99.99% availability of objects over a year. [Documented: RS-500, as a provider claim]
- The provider states that S3 Standard, Intelligent-Tiering, Standard-IA and the three Glacier classes store objects across at least three Availability Zones in a Region, and that S3 One Zone-IA stores objects on multiple devices in one Availability Zone. [Documented: RS-500, as a provider claim]
- The provider states that S3 verifies stored data with checksums and repairs lost redundancy. [Documented: RS-500, as a provider claim]
- The provider states that the availability figure is backed by a Service Level Agreement. The SLA page itself was not read, so the SLA credit terms and measurement conditions are not recorded here. [Unverified: UC-502]

### 2.2 Google Cloud Storage

- The provider states a durability of at least 99.999999999% per year, for every storage class and location type. [Documented: RS-505, as a provider claim]
- The provider states that GCS uses erasure coding, confirms a write only after redundant storage, and revalidates stored checksums. [Documented: RS-505, as a provider claim]
- The provider states that regional buckets store data redundantly in at least two zones of one region. [Documented: RS-505, as a provider claim]
- The provider states that dual-region and multi-region buckets replicate asynchronously across regions. The target is redundancy across regions for 99.9% of new objects within one hour and for 100% within 12 hours. Data that has not finished replicating is unavailable if its region goes down, and may be lost if the region is destroyed. [Documented: RS-505, as a provider claim]
- The provider states that a zonal (locally redundant) bucket has the same durability figure against hardware failures but may lose data or access in a zone failure. [Documented: RS-505, as a provider claim]
- Per-class and per-location availability figures and the SLA terms were not read. [Unverified: UC-502]

### 2.3 Azure Blob Storage

- The provider states these annual durability figures by redundancy option: LRS at least 99.999999999% (11 nines), ZRS at least 99.9999999999% (12 nines), GRS and GZRS at least 99.99999999999999% (16 nines). [Documented: RS-510, as a provider claim]
- The provider states these availability figures for access tiers other than cool, cold and archive: reads at least 99.9% for LRS, ZRS, GRS and GZRS, at least 99.99% for RA-GRS and RA-GZRS, and writes at least 99.9%. Cool, cold and archive tiers have lower figures, such as 99% for LRS. [Documented: RS-510, as a provider claim]
- The provider states that geo-replication to the secondary region is asynchronous, so a primary-region failure can lose recent writes. The provider also offers geo priority replication with a stated RPO of at most 15 minutes for block blobs. [Documented: RS-510, as a provider claim]
- The provider states that LRS keeps all replicas in a single datacenter and that a disaster such as fire or flood there may lose all replicas. [Documented: RS-510, as a provider claim]

### 2.4 Comparison and use in the Blueprint

| Dimension | S3 Standard | GCS (any class) | Azure Blob |
|---|---|---|---|
| Stated annual durability | 11 nines (RS-500) | at least 11 nines (RS-505) | 11 nines (LRS) to 16 nines (GRS, GZRS) (RS-510) |
| Stated availability | 99.99% design target (RS-500) | not recorded (UC-502) | at least 99.9% read and write, except cool, cold and archive tiers (RS-510) |
| Cross-region copy | Not part of the base class. Replication is a separate feature that the author did not read. | Asynchronous in dual-region and multi-region buckets (RS-505) | Asynchronous in GRS and GZRS (RS-510) |

- Each durability number in the table is a provider claim, so the Ecosystem treats a cloud object as at most one declared Replica in a separate Failure_Domain (provider account and site). The count is a verified Replica only after the Ecosystem's own integrity verification succeeds (Requirement 10.6). [Inferred: from RS-500, RS-505, RS-510 (figures are design statements) and Requirement 10.6, 10.15 (only verified Replicas count)]
- Provider redundancy is not a backup. The Azure documentation states that redundancy applies deletions and overwrites to all copies and protects against hardware failure, not against data-modifying operations. [Documented: RS-510]
- A provider-account compromise or deletion by an administrative credential removes all replicas inside that provider's redundancy. [Inferred: from RS-510 (deletions and overwrites apply to all copies) and Requirement 10.14 (provider account is a Failure_Domain)]
- The statement that these figures hold for the configurations the Ecosystem would use is not supported by any source. [Unverified: UC-008]

## 3. Consistency

- S3 provides strong read-after-write consistency for PUT and DELETE of objects in all Regions, for new objects and for overwrites. S3 object metadata reads, such as HEAD, are also strongly consistent. [Documented: RS-502]
- GCS provides strong global consistency for object read-after-write, read-after-metadata-update, read-after-delete and object listing, including dual-region and multi-region buckets. [Documented: RS-506]
- GCS grants and revocations of access, and recreation of a deleted bucket, are eventually consistent. Propagation typically takes about a minute and sometimes longer. [Documented: RS-506]
- GCS publicly cacheable objects may be served stale until the cache lifetime ends. [Documented: RS-506]
- GCS single-object operations are atomic: an interrupted upload leaves no partial object. Batch requests are not atomic. [Documented: RS-506]
- Azure Storage documentation read for this task states strong consistency only in its description of Azure Data Lake Storage on top of Blob Storage. A statement of read-after-write consistency for plain Blob operations was not found in the pages read. [Unverified: UC-501]
- The Ecosystem must not infer cross-provider equivalence. Each provider's consistency statement covers its own operations only. [Inferred: from RS-502 and RS-506 (each page describes only its own service) and Requirement 11.8]
- Consistency of S3-compatible third-party services is out of scope of the sources read. [Unverified: UC-503]

## 4. Cost model, egress and API compatibility

### 4.1 Amazon S3

- The provider lists these cost components: storage by class and size and duration, requests and data retrieval, data transfer and acceleration, management and insights features, replication, and transform and query features. [Documented: RS-504]
- PUT, COPY and lifecycle transitions into a class have per-request charges. DELETE and CANCEL requests are free. LIST is charged at the PUT rate. [Documented: RS-504]
- Minimum storage durations apply: 30 days for Standard-IA and One Zone-IA, 90 days for Glacier Instant Retrieval and Flexible Retrieval, 180 days for Glacier Deep Archive. Early deletion, overwrite or transition is charged for the remainder of the period. [Documented: RS-504]
- Standard-IA, One Zone-IA and Glacier Instant Retrieval have a minimum billable object size of 128 KB. Glacier Flexible Retrieval and Deep Archive add 40 KB of metadata per object. [Documented: RS-504]
- Egress: data in from the internet is free. Data out to the internet is free for the first 100 GB per month, aggregated across AWS services and Regions, and charged above that. Transfer between buckets in one Region, and from a bucket to an AWS service in the same Region, is free. [Documented: RS-504]
- Restoring from Glacier Flexible Retrieval or Deep Archive incurs retrieval charges and a temporary Standard-rate copy. [Documented: RS-504]
- Consequence for scrub and restore drills: reading every object for a full integrity scrub or restore drill incurs request, retrieval and egress charges, so scrub cadence is a cost input. [Inferred: from RS-504 (charges for GET, retrieval and egress) and Requirement 10.7 (scrub schedule)]

### 4.2 Google Cloud Storage

- Storage classes, location types and request, retrieval and network egress prices could not be read, because the pricing page returned no content (RS-515). [Unverified: UC-504]
- GCS states that the availability of data depends on storage class and location type. The class table was not read. [Unverified: UC-502]

### 4.3 Azure Blob Storage

- Azure Blob storage, operation, retrieval and early-deletion prices could not be read, because the Blob pricing page returned no content (RS-516). [Unverified: UC-505]
- Azure bandwidth: data transfer in is free, transfer within one availability zone is free, and transfer out to the internet is charged by geographic zone after a free monthly allowance. [Documented: RS-514]
- Azure states that the first 100 GB per month of egress is free in every region, and that customers who leave Azure can claim a credit for egress of their data. [Documented: RS-514]
- Azure charges inter-region transfer per GB. The figures were not recorded because prices change. [Documented: RS-514]

### 4.4 API compatibility

- S3 uses its own REST API and AWS Signature Version 4. Conditional writes require Signature Version 4. [Documented: RS-501]
- GCS offers an XML API that works with some tools and libraries built for S3 when the endpoint is changed to `storage.googleapis.com` and HMAC keys are used. The page states interoperability with "some" tools. It does not state a list of supported S3 operations. [Documented: RS-509]
- GCS also has a JSON API and its own `gcloud` CLI, which can read S3 buckets with HMAC credentials. [Documented: RS-509]
- Azure Blob is reached through the Azure Storage REST API, PowerShell, the Azure CLI and client libraries. It also offers SFTP and NFS 3.0 access. [Documented: RS-513]
- Whether Azure Blob exposes an S3-compatible endpoint is not stated in the pages read. [Unverified: UC-507]
- A storage abstraction in the Domain_Core must therefore treat three provider APIs as distinct and must not assume that "S3-compatible" means the same semantics. [Inferred: from RS-501, RS-509, RS-513 (three different request models, signing methods and precondition headers) and Requirement 11.8]
- The set of S3-compatible third-party services and their conditional-write behavior is not covered by any source read. [Unverified: UC-503]

## 5. Immutability and conditional writes

### 5.1 Immutability

- S3 Object Lock provides write-once-read-many protection with retention periods and legal holds. A retention period can be fixed or variable (event hold plus duration). A legal hold has no expiry and is removed explicitly. [Documented: RS-503]
- S3 Object Lock works only in buckets with versioning enabled. A lock protects only the specified object version. It does not stop a new version or a delete marker from being added on top. [Documented: RS-503]
- S3 Object Lock has GOVERNANCE and COMPLIANCE modes, and the `BypassGovernanceRetention` permission exists. The semantics of each mode and how to enable Object Lock on an existing bucket were not read. [Unverified: UC-506]
- GCS offers a bucket retention policy. While it applies, objects cannot be deleted or replaced until they reach the retention age. Failed attempts return `403 retentionPolicyNotMet`. [Documented: RS-508]
- A GCS retention policy can be locked. A locked policy cannot be removed or shortened, but it can be extended. Locking is irreversible, and locking adds a project lien. [Documented: RS-508]
- GCS also has per-object Object Retention Lock and object holds. They are referenced on the bucket-lock page, and their own pages were not read. [Unverified: UC-506]
- GCS metadata that is editable is not subject to the bucket retention policy. [Documented: RS-508]
- Azure Blob immutable storage supports time-based retention policies and legal holds. Container-level WORM applies to a container. Version-level WORM applies at account, container or version scope and requires versioning. [Documented: RS-512]
- An Azure time-based policy is created unlocked, and an unlocked policy can be shortened, extended or deleted. A locked policy cannot be deleted or shortened. The documented retention range is 1 day to 146,000 days. [Documented: RS-512]
- Azure states that immutable data cannot be modified or deleted by any user, including users with account administrative privileges. [Documented: RS-512, as a provider claim]
- All three providers document a WORM feature. Whether each is usable to protect a Backup_Repository from a compromised credential depends on details not covered here: who can unlock or disable the feature, how it interacts with lifecycle rules, and the key-management effect. [Unverified: UC-007]
- A WORM feature that is locked cannot be undone by the Ecosystem if the retention is set wrongly. Retention length must be a Policy decision made before locking. [Inferred: from RS-503, RS-508, RS-512 (locks are irreversible or restricted to extension)]

### 5.2 Conditional writes

Epoch fencing needs an atomic compare-and-set on a remote object that a stale writer cannot bypass. The sections below record what each provider documents.

**Amazon S3**

- `PutObject`, `CopyObject` and `CompleteMultipartUpload` accept `If-None-Match: *` (write only if no object with that key exists) and `If-Match` with an ETag (write only if the ETag matches). [Documented: RS-501]
- If a conditional write fails, S3 returns `412 Precondition Failed`. With several concurrent conditional writes to one key, the first to finish succeeds and the others get 412. [Documented: RS-501]
- A concurrent delete that finishes first can cause `409 Conflict` (for `If-None-Match`) or `404 Not Found` (for `If-Match`). [Documented: RS-501]
- In a versioned bucket, `If-None-Match` checks the current version only. A delete marker as the current version counts as no object. [Documented: RS-501]
- Conditional writes do not consider multipart uploads still in progress. [Documented: RS-501]
- A bucket owner can enforce conditional writes with a bucket policy. The enforcement page was named and not read. [Unverified: UC-506]

**Google Cloud Storage**

- GCS supports generation and metageneration preconditions on writes (`ifGenerationMatch` and `ifMetagenerationMatch` in the JSON API, `x-goog-if-generation-match` and `x-goog-if-metageneration-match` in the XML API). A failed condition returns `412 Precondition Failed`. [Documented: RS-507]
- A generation-match value of `0` lets the request proceed only if no live object with that name exists. [Documented: RS-507]
- The documentation recommends generation and metageneration preconditions over ETag preconditions. It states that generation numbers are consistent across APIs and ETags are not. [Documented: RS-507]
- Preconditions cannot be used in XML API multipart uploads and return `400 NotImplemented`. [Documented: RS-507]
- The `If-Match` and `If-None-Match` ETag headers are described as applying to requests that retrieve data. [Documented: RS-507]

**Azure Blob Storage**

- The Blob service documents the conditional headers `If-Match`, `If-None-Match`, `If-Modified-Since` and `If-Unmodified-Since`. `If-None-Match: *` is documented as performing the operation only if the resource does not exist. [Documented: RS-511]
- The page states that "several" Blob operations support conditional headers. The list of operations was not read, so support on `Put Blob`, `Put Block List` and lease-related operations is not confirmed. [Unverified: UC-500]

**Cross-provider assessment**

- S3 and GCS each document a create-if-absent write and a replace-if-unchanged write on a single object. These primitives are compare-and-set operations on one object key. [Inferred: from RS-501 and RS-507]
- None of these primitives compares an Authority_Epoch. A provider compares an ETag or generation only. A fencing protocol would have to encode the epoch in the key name or in a conditionally updated object, and every writer would have to follow that protocol. [Inferred: from RS-501, RS-507, RS-511 (preconditions cover ETag, generation and time values) and Requirement 11.4]
- A passive object store does not reject a writer that ignores the protocol and holds valid credentials. So a cloud Storage_Target stays non-fenceable by default, as Requirement 11.5 states. [Inferred: from RS-501 and RS-507 (conditions are optional request headers) and Requirement 11.5]
- The same behavior must not be assumed across providers. The three providers differ in condition headers, in version identifiers (ETag versus generation), in multipart handling and in error codes. [Inferred: from RS-501, RS-507, RS-511 and Requirement 11.8]
- Conditional-write support sufficient for epoch fencing on each provider, with the Ecosystem's intended write protocol, has not been verified. Verification needs a protocol design and a test against each provider, as Requirement 11.8 requires. [Unverified: UC-006]
- Equivalence of conditional-write semantics on S3-compatible third-party providers is not assumed and is not covered by any source read. [Unverified: UC-503]

## 6. Capability summary for Capability_Descriptors (10.1)

"Confirmed" means a Research_Source states the capability. It does not mean verified for the Ecosystem's use. The last column shows the status the Capability_Descriptor must carry until the cited item is resolved.

| Capability | S3 | GCS | Azure Blob | Descriptor status |
|---|---|---|---|---|
| Stated durability | Provider claim (RS-500) | Provider claim (RS-505) | Provider claim (RS-510) | Unverified (UC-008) |
| Stated availability | Provider claim (RS-500) | Not recorded | Provider claim (RS-510) | Unverified (UC-008, UC-502) |
| Strong read-after-write for objects | Confirmed (RS-502) | Confirmed (RS-506) | Not found for plain Blob | S3 and GCS confirmed. Azure Unverified (UC-501) |
| Create-if-absent write | Confirmed (RS-501) | Confirmed (RS-507) | Header documented, per-operation support not read (RS-511) | S3 and GCS confirmed. Azure Unverified (UC-500) |
| Replace-if-unchanged write | Confirmed (RS-501) | Confirmed (RS-507) | Header documented, per-operation support not read (RS-511) | S3 and GCS confirmed. Azure Unverified (UC-500) |
| Epoch fencing sufficient for sole authoritative write | Not confirmed | Not confirmed | Not confirmed | Unverified for all (UC-006) |
| Object immutability (retention, hold) | Confirmed (RS-503) | Confirmed (RS-508) | Confirmed (RS-512) | Feature confirmed. Backup_Repository suitability Unverified (UC-007) |
| S3 API compatible | Native | Partial, XML API (RS-509) | Not stated | GCS partial confirmed. Azure Unverified (UC-507) |
| Pricing structure | Confirmed (RS-504) | Source unavailable (RS-515) | Bandwidth only (RS-514), storage unavailable (RS-516) | GCS and Azure storage Unverified (UC-504, UC-505) |

## 7. Implications for the design

These conclusions depend on the Documented and Inferred claims above and on no Unverified claim, unless a dependence is stated.

- A cloud object Storage_Target is suitable as a passive replica or a Backup_Repository target. It is not accepted as a sole authoritative write destination, and fencing there depends on UC-006 and UC-503 until they are resolved. [Inferred: from section 5.2 and Requirements 11.5, 11.6, 11.8]
- Cloud Replicas count at most as one declared independent Replica per provider account, and only after verification by the Ecosystem. The independence of the provider account and the site is a declaration until verified (Requirement 10.14, 10.15). [Inferred: from section 2.4]
- Immutability is the feature with the clearest documented support on all three providers. Its use for Backup_Repository protection depends on UC-007, and on a decision about retention length that cannot be reversed once locked. [Inferred: from section 5.1]
- The Capacity_Model must treat egress, request and early-deletion charges for scrub and restore drills as cost inputs, and must label provider prices as Assumptions until read from a current price source. [Inferred: from section 4]

## 8. Lessons

### 8.1 Adopted

- Record durability and availability as provider claims, and count only verified Replicas, because every provider presents the figures as design targets. [Inferred: from section 2]
- Use object-level preconditions (create-if-absent and replace-if-unchanged) for safe concurrent updates of repository metadata objects, where a single writer lineage is also enforced elsewhere. [Inferred: from section 5.2 and Requirement 11.14]
- Use provider immutability features as a second layer of protection against deletion and ransomware, after the policy decision on retention length. [Inferred: from section 5.1]

### 8.2 Rejected

- Reject relying on provider redundancy as a backup, because the Azure documentation states that redundancy applies deletions and overwrites to all copies. [Documented: RS-510]
- Reject assuming that S3-compatible means identical conditional-write behavior, because the three providers document different headers, identifiers and error codes, and Requirement 11.8 forbids the assumption. [Inferred: from section 5.2]
- Reject treating a passive cloud bucket as a fenced authoritative writer, because the preconditions compare provider identifiers and not the Authority_Epoch. [Inferred: from section 5.2]

## 9. Unverified claims

Each identifier below is listed in the [unverified-claims index](../10-validation/unverified-claims-index.md). UC-006, UC-007 and UC-008 were seeded by task 3.1 and are updated there with the research outcome.

| Identifier | Short statement | Location in this document |
|---|---|---|
| UC-006 | Conditional writes on each provider suffice for epoch fencing. | Section 5.2 |
| UC-007 | Each provider's immutability feature suits Backup_Repository protection. | Section 5.1 |
| UC-008 | Provider durability and availability figures hold for the Ecosystem's configurations. | Section 2.4 |
| UC-500 | Azure Blob write operations (`Put Blob`, `Put Block List`) honor `If-Match` and `If-None-Match: *`. | Section 5.2 |
| UC-501 | Azure Blob provides strong read-after-write consistency for blob operations. | Section 3 |
| UC-502 | S3 SLA terms and GCS per-class availability figures. | Sections 2.1, 2.2, 4.2 |
| UC-503 | S3-compatible third-party providers match AWS or GCS conditional-write and consistency behavior. | Sections 3, 4.4, 5.2 |
| UC-504 | GCS storage, operation, retrieval and egress price structure. | Section 4.2 |
| UC-505 | Azure Blob storage, operation, retrieval and early-deletion price structure. | Section 4.3 |
| UC-506 | S3 Object Lock mode semantics, GCS per-object retention and holds, S3 conditional-write enforcement by bucket policy. | Sections 5.1, 5.2 |
| UC-507 | Azure Blob exposes an S3-compatible API. | Section 4.4 |
