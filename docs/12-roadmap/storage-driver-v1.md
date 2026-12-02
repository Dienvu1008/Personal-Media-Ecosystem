# Local storage driver (Phase 01, task 25.G)

| Field | Value |
|---|---|
| Title | Local storage driver (Phase 01, task 25.G) |
| Status | Draft |
| Version | 0.1.0 |
| Last updated | 2026-12-02 |
| Linked requirements | [R10](../../.kiro/specs/personal-media-ecosystem/requirements.md) (10.12), [R7](../../.kiro/specs/personal-media-ecosystem/requirements.md) (7.4), [R9](../../.kiro/specs/personal-media-ecosystem/requirements.md) (9.3, 9.4), [R25](../../.kiro/specs/personal-media-ecosystem/requirements.md) (25.2, 25.4) |
| ADR status | [ADR-024](../11-decisions/ADR-024.md) Accepted (storage port). [ADR-008](../11-decisions/ADR-008.md) Proposed, used as a working-model constraint. ADR-002 Proposed (Rust provisional) |
| Scope | Windows desktop, one local NTFS volume, single Device, Mode A. Code in `core/pme_storage` |
| Related | [catalog-schema-v1.md](./catalog-schema-v1.md), [phase-01-design.md](./phase-01-design.md) sections 4 and 6, [storage-architecture.md](../06-storage/storage-architecture.md) section 5 |

## 1. Design decisions (written before the implementation was finished)

| # | Decision | Reason | Alternative not taken |
|---|---|---|---|
| S1 | Two separate stores with two separate types and two separate directory roots: `OriginalStore` (content-addressed, write-once) and `DerivedStore` (cache, replaceable). Neither type can be given the other's path. Construction refuses roots that are the same or nested | ADR-008 item 4: derived data lives apart. Separate types make the separation a compile-time fact, and the root check makes it a runtime fact | One store with a "kind" prefix: a bug or a name collision could then reach an Original |
| S2 | The Original address is `originals/sha256/<h[0..2]>/<h[2..4]>/<hash>` where `<hash>` is the 64-character lowercase hex SHA-256. No extension, no file name, no date | Identity is content. File names are never identity (phase-01-design.md section 4). Two levels of fan-out keep directories small for the RD-S dataset | Names or dates in the path (collisions, leaks of display data into identity) |
| S3 | **Put protocol:** copy the input to a unique file in `staging/` on the same volume while hashing; flush to disk; read the staged file back and hash it again; compare with the streamed hash and with the caller's expected hash if given; then publish with `hard_link(staged, final)`; remove the staging name; set the read-only attribute on the final file | Nothing becomes visible at the final address unless its bytes were verified. `hard_link` fails if the target exists, so publishing can never overwrite. `rename` is not used because `std::fs::rename` replaces an existing file on Windows | `rename` into place (overwrites); writing directly at the final path (partial files become visible, INV-008) |
| S4 | The store **requires a volume with hard links** (NTFS). `open` runs a probe and refuses a volume without them (for example exFAT or FAT32) with `UnsupportedVolume` | An atomic, non-overwriting publish needs it. Failing early is safer than a weaker fallback. This is a Phase 01 limit and is reported to the user | A copy fallback with a visible partial file |
| S5 | A second Put of existing content returns `AlreadyPresent` and does not touch the existing file. If the existing file has a different size, Put returns `StoredObjectDamaged` and changes nothing | Write-once. A damaged object is never overwritten or deleted by the driver; repair is a separate, governed action (INV-018, INV-023) | Silent overwrite "to heal" |
| S6 | The port has no overwrite, append or remove operation. `Remove` of ADR-024 is **not implemented in Phase 01** | ADR-008 item 2 (no write path for a committed object). Phase 01 has no trash or purge path, so no caller exists. Adding it later is a governed command | Implement `Remove` now (an unused destructive path) |
| S7 | `Get` returns a read-only file handle. `Verify` re-reads the whole file and compares the hash to the address. `Stat` reports existence and size. `Enumerate` lists the hashes present and separately lists foreign entries it does not recognise. `Describe` reports fixed capabilities | These are the ADR-024 operations Phase 01 needs: reading, scrub, orphan detection and the posture display | The full eight operations (Health needs free-space FFI with `unsafe`, and no consumer exists in 25.H or 25.I) |
| S8 | The driver never touches the Catalog. The importer (25.H) calls Put, then commits the asset, then creates the Replica record `local-primary` and moves it MISSING, PENDING, TRANSFERRING, VERIFYING, HEALTHY with the verification time. Orphan detection (objects without a Catalog row) compares `Enumerate` with the Catalog and belongs to 25.H | Single writer owns the Catalog. Storage has no Catalog handle | Storage writing Catalog rows (two writers) |
| S9 | A trait `OriginalObjects` is the port, with one adapter `OriginalStore`. A contract-test function is generic over the trait so a later adapter reuses it. **No fake adapter and no second adapter are written** | ADR-024 is Accepted and owns the port. ER-03 and the Reviewer's instruction forbid unneeded abstraction, so the trait stays at the six operations in use | A larger port with every ADR-024 operation and a fake adapter |
| S10 | **Authority_Epoch is not part of Put in Phase 01.** `Describe` reports epoch enforcement as Not supported | Phase 01 has no Hub, no epochs and no fencing. The epoch is introduced with the Hub phase as a port change | Carry a dummy epoch |
| S11 | Staging files are the only thing the driver deletes: its own temporary file after a failed or finished Put, and `sweep_staging` for crash leftovers older than a given age. It never deletes anything under `originals/` | A crash can leave staging files. They are not objects and are not addressed by content | Leave junk forever, or let the driver delete objects |
| S12 | `DerivedStore` key is (kind, source content hash, variant). Kind and variant must match `[a-z0-9_]{1,32}`. Writes replace atomically (temp file and replace). `evict` removes an entry. Entries are valid only for the same source hash, so a changed Original never reuses a stale entry | Domain model: derived cache is valid only for the same content hash | Keys built from file names or free text (path traversal) |
| S13 | `ContentHash` is reused from `pme_catalog`, so `pme_storage` depends on `pme_catalog` | One definition of the hash format. The cost is that storage builds with SQLite. Acceptable in Phase 01; revisit if the types move to a shared crate | A duplicate type |
| S14 | Read-only attribute on every Original after publish, as defence in depth only. The owner can clear it. The guarantee rests on the missing write path plus `Verify` | Windows spike finding (phase-01-design.md section 7). ADR-008 item 6 | Rely on the flag |

## 2. Status

Decisions S1 to S14 are written. Implementation, tests and results follow in section 3 once complete.
