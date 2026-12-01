# Device Synchronization and Controlled Ingestion

| Field | Value |
|---|---|
| Title | Device Synchronization and Controlled Ingestion |
| Status | Draft |
| Version | 0.1.0 |
| Last updated | 2025-01-01 |
| Linked requirements | [R26](../../.kiro/specs/personal-media-ecosystem/requirements.md) (26.1 to 26.14); related R11, R16, R27 |

This document defines how a Device exchanges state with the Hub, how it moves media to the Hub, and the rules that decide when the Device may free its local copy. It is documentation only. It names no product, protocol or library. Layer 7 (Synchronization, `sync-engine`) implements transport, manifests, sessions and Ingest_Receipt issuance. Layer 5 (Governance_Kernel) runs the ingest Commit_Gate and issues the Protection_Receipt. Layer 8 (Storage_Replication) owns every Replica after the gate passes. Sync does not call layers 8 to 10 directly; it uses contracts X1, X2, X3 and X7.

## 1. Core concepts (R26.1)

### 1.1 Device state

Device state is what a Device may hold. A Device holds only the following, and each item has one defined write authority.

| Item | Content | Write authority |
|---|---|---|
| Local assets | Files created on the Device and not yet ingested | Device |
| Local metadata for not-yet-ingested assets | Device-side metadata, user edits made on the Device | Device |
| Ingest queue | Pending offers, each with its stable operation identifier | Device |
| Sync checkpoint | Last committed position per sync scope (section 1.3) | Device writes only after Hub acknowledgement |
| Held receipts | Ingest_Receipts and Protection_Receipts received | Hub issues; Device stores read-only |
| Catalog projection | Cached subset of the shared Catalog, within the scope granted to the Device | Hub; Device read-only (section 7) |
| Local caches | Thumbnails, previews, search index slices (section 7) | Device, derived data only |

A Device does not hold the canonical shared Catalog entry for any ingested asset, and it does not hold Vault or Hidden media outside the Privacy_Class scope the Hub granted it.

### 1.2 Sync manifest and revision identifier

The sync manifest is the list a Device and the Hub exchange to detect change. Each manifest entry contains:

- the asset identifier (Device-local identifier until ingest, Catalog asset_id after);
- the revision identifier, an opaque monotonically comparable value that changes whenever the entry's content or metadata changes (this is the change-detection field);
- the content checksum of the revision bytes;
- the Privacy_Class and the entry state: `local-only`, `offered`, `staged`, `ingested`, `protected`, `tombstoned`;
- the stable operation identifier of the last operation applied to it.

Change detection compares revision identifiers. Equal identifiers mean no change. A different identifier means the entry changed on one or both sides, and the conflict rules in section 5 apply. Equal checksums never merge two distinct assets (INV-012).

### 1.3 Checkpoint

A checkpoint records, for one sync scope, the manifest position up to which both sides have confirmed identical state. Rules:

- The Hub confirms a checkpoint; the Device advances its copy only after that confirmation.
- A checkpoint never moves backward and never skips an unconfirmed entry.
- A lost or corrupted checkpoint causes a full manifest comparison, not a guess.

### 1.4 Sync session

A sync session is one bounded exchange between one authenticated Device and the Hub. It has:

- a session identifier, a start time and the Device identity;
- the checkpoint at which it started;
- an ordered list of operations, each with a stable operation identifier (section 2);
- a terminal state: `completed`, `interrupted` or `rejected`.

A revoked Device cannot open a session (INV-010). A session that ends `interrupted` keeps its confirmed operations and its transfer progress (section 3). The next session resumes from the last checkpoint.

## 2. Stable operation identifiers (R26.2)

Every sync operation carries a stable operation identifier created once, by the Device, when the operation is first queued. A retry reuses the same identifier and never creates a new one.

Rules:

1. The Hub records the identifier with the operation outcome.
2. When the Hub receives an identifier it has already recorded, it returns the recorded outcome and applies nothing again.
3. Consequently a retried ingest creates no second Media_Asset and no second Replica (INV-006).
4. The identifier is bound to the content checksum. The same identifier with a different checksum is rejected as a conflict and reported, not applied.
5. The Hub keeps recorded identifiers at least as long as the longest Maximum_Offline_Period of any registered Device, so a long-delayed retry is still recognized.

## 3. Resumable chunked transfer (R26.3)

1. The Device splits the content into chunks and sends the whole-content checksum and the chunk list with a per-chunk checksum in the offer.
2. The Hub verifies each chunk against its checksum on receipt. A failed chunk is rejected and re-requested; accepted chunks are kept.
3. After an interruption the Hub reports which chunks it holds. The Device sends only the missing ones. Resumption is tied to the stable operation identifier.
4. When all chunks are present, the Hub verifies the whole-content checksum. A mismatch discards the staged data and the offer returns to `offered`.
5. An incomplete transfer is never committed as a Replica (INV-008). Missing chunks, a failed chunk checksum or a failed whole-content checksum each block commit.

## 4. Controlled ingestion flow (R26.5, R26.7, R26.8)

Authority: the Device is authoritative for its own not-yet-ingested assets. When an ingest commit succeeds, the Hub owns the canonical shared Catalog entry under the authority model of Requirement 11.

| Step | Actor | Action | Result |
|---|---|---|---|
| 1 | Device | `IngestOffer` with stable operation identifier and checksums | Offer recorded |
| 2 | Hub (Sync) | Receive chunks, stage durably, verify checksums | Staged object |
| 3 | Hub (Sync) | Issue Ingest_Receipt (section 4.1) | Device knows the Hub staged the content |
| 4 | Hub (Sync) to Governance_Kernel | `IngestCommand` | Ingest Commit_Gate runs |
| 5 | Governance_Kernel | Gate passes (section 4.2): create Media_Revision, assign Protection_Tier, record first Replica | Hub owns the canonical Catalog entry |
| 6 | Storage_Replication | Own every Replica from this point, replicate to the tier minimum, verify | `ReplicaVerified` events |
| 7 | Governance_Kernel / Hub | When the tier minimum is met by independent verified copies, issue Protection_Receipt (section 6) | Receipt delivered to Device |
| 8 | Device | Verify and store the Protection_Receipt; local cleanup is now permitted | Device may free local copy |

### 4.1 Ingest_Receipt

The Hub issues an Ingest_Receipt when it has durably staged the content and verified its checksum (R26.7).

- Content: asset identifier, stable operation identifier, content checksum, staging time, receipt identifier.
- Meaning: transport acknowledgement only. It lets the Device stop retransmitting.
- It is not evidence of protection. No component of the Ecosystem treats an Ingest_Receipt as protection, and it never permits Device cleanup.
- Issuance is idempotent on the stable operation identifier: a retried offer receives the same receipt.

### 4.2 Ingest Commit_Gate outcome

The gate belongs to the Governance_Kernel; its per-gate definition is in the Governance_Kernel documents. Its outcome as seen by synchronization:

- **Pass condition (summary):** staged content is checksum-verified, complete, the operation identifier is unique or matches a recorded outcome, the Device is authorized, and a Protection_Tier can be assigned.
- **On pass:** the Governance_Kernel creates the Media_Revision, assigns the Protection_Tier and records the first Replica. Storage_Replication owns every Replica from that point. The audit entry is written before success is reported; an audit failure blocks the report (fail-closed).
- **On reject:** nothing is created. Staged data is retained for investigation, not deleted automatically, and the Device copy stays intact.
- A passed gate does not mean the asset is protected. Protection exists only when the Protection_Receipt conditions in section 6 are met.

## 5. Metadata conflict classes (R26.4)

Metadata is classified by origin. Each class has one resolution rule. The class of a value is stored with the value.

| Class | Meaning | Resolution rule |
|---|---|---|
| User-confirmed | A value the user explicitly confirmed or accepted | Highest precedence. No other class overwrites it. Only a newer user action changes it. If two Devices hold different user-confirmed values, both are kept as a conflict and the user chooses; none is silently dropped. |
| User-edited | A value the user typed or changed but did not confirm as final | Later edit wins by edit time recorded with the revision identifier. The superseded value is retained in history. It never overrides a user-confirmed value. |
| AI-derived | A value produced by an AI process | Never overwrites a user-confirmed value (INV-003). It may replace an older AI-derived value, and only if it targets the current asset revision (INV-009). Otherwise it is stored as a suggestion. |
| System-derived | A value computed by the system, such as checksums, dimensions, capture time read from the file, and technical metadata | Recomputed from the asset bytes. The Hub's verified value wins. A difference from the Device value is logged. |

Precedence for display and merge: user-confirmed, then user-edited, then system-derived, then AI-derived. System-derived values describe bytes and are never edited by users; they are not in competition with user classes for the same field.

## 6. Protection_Receipt (R26.9 to R26.13)

### 6.1 Content

A Protection_Receipt contains:

1. asset identity and revision identity;
2. the Protection_Tier;
3. the verified independent copies (count and identifiers);
4. the storage destinations of those copies;
5. integrity evidence (checksums and the verification time for each copy);
6. the receipt revision;
7. the issue time.

### 6.2 Issuance

The Hub issues a Protection_Receipt to the Device only when it has verified that the Protection_Tier minimum is met by independent copies. A receipt is per asset revision. A new revision needs its own receipt. A receipt can be superseded by a later receipt revision; it is not edited.

### 6.3 What is not an independent copy (R26.12)

The Hub does not count any of the following toward the tier minimum:

- the Device's own local file;
- an unverified staging file;
- an incomplete transfer;
- a deletion-propagating mirror.

### 6.4 Device cleanup rule (R26.11, INV-029)

**The Device does not delete its local copy of an asset before it holds a valid Protection_Receipt for that asset revision.** An Ingest_Receipt, a passed ingest gate, or a Hub assurance of any other kind does not substitute. A receipt is valid if it names the same asset and revision, comes from the Hub, and its tier and copy counts satisfy the tier. A Device that cannot validate a receipt keeps its copy.

### 6.5 Hub storage failure (R26.13)

If a Hub storage failure occurs after the Ingest_Receipt and before the Protection_Receipt:

- no Protection_Receipt is issued;
- the Device copy remains intact and the Device performs no cleanup;
- the asset is not reported as protected, and its state stays `ingested`;
- the failure is surfaced to the user as a pending-protection condition;
- Storage_Replication retries to the tier minimum, and the receipt is issued only after verification succeeds.

## 7. Device-local caches and projections (R26.6)

A Device may keep caches and projections. Each has an explicit write authority and data scope.

| Cache or projection | Data scope | Write authority | Rules |
|---|---|---|---|
| Thumbnail and preview cache | Derived images for assets within the Device's granted scope | Device writes derived data; source is Hub or local file | Disposable. Never counted as a copy of the asset. |
| Catalog projection | Read-only subset of Catalog metadata, limited to the Device's Privacy_Class scope | Hub only | Device does not edit it directly. Edits are sent as operations with stable identifiers. |
| Search index slice | Index entries for the cached projection | Device, rebuilt from the projection | Excludes Hidden and Vault media unless the Device is authorized for them (INV-005). Rebuildable. |
| Pending-edit buffer | The Device's metadata edits not yet acknowledged | Device | Becomes a sync operation; removed only after Hub acknowledgement. |

Caches may be discarded at any time without data loss, except the pending-edit buffer and local assets that have no Protection_Receipt.

## 8. Device offline beyond Maximum_Offline_Period (R26.14, INV-030)

A Device offline longer than its Maximum_Offline_Period does not resume normal sync directly. It reconciles as required by Requirement 27:

1. It opens a session in reconciliation mode and fetches current Tombstones and the Hub manifest.
2. It submits no change before reconciliation completes.
3. Assets the Hub tombstoned are not re-ingested silently. The user is shown the conflict and decides.
4. Not-yet-ingested local assets remain Device-authoritative and are offered normally after reconciliation.
5. Ingest operations queued before the offline period keep their stable identifiers, so duplicates are still avoided (section 2, rule 5).
6. Local copies still wait for a valid Protection_Receipt before any cleanup.

## 9. Requirement coverage

| Requirement | Covered in |
|---|---|
| 26.1 | Section 1 |
| 26.2 | Section 2 |
| 26.3 | Section 3 |
| 26.4 | Section 5 |
| 26.5 | Section 4 |
| 26.6 | Section 7 |
| 26.7 | Section 4.1 |
| 26.8 | Sections 4, 4.2 |
| 26.9 | Section 6.1 |
| 26.10 | Section 6.2 |
| 26.11 | Section 6.4 |
| 26.12 | Section 6.3 |
| 26.13 | Section 6.5 |
| 26.14 | Section 8 |
