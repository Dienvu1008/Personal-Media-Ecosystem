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

## 2. Implementation

Code: `core/pme_storage` (`OriginalStore`, `DerivedStore`, trait `OriginalObjects`). Tests: `core/pme_storage/tests/store.rs`. No `unsafe` code (workspace lint `unsafe_code = "forbid"`). Dependencies: `sha2` 0.11.3 and `pme_catalog`.

## 3. Tests and results

18 tests pass (rustc 1.98.0, Windows 11, NTFS, one machine); `cargo clippy -D warnings` and `cargo fmt --check` are clean. CI result: see section 5.

| Test | Property | Design ID |
|---|---|---|
| `known_vector_layout_and_read_back` | SHA-256 of `abc` and of the empty file match the published vectors; the object sits at the S2 address; the read-only attribute is set; stat, verify, open and enumerate agree; staging is empty | S2, S3 |
| `original_store_satisfies_the_port_contract` | Generic contract over `OriginalObjects`: put, repeat put, expected-hash mismatch, open, stat, verify, missing object, sorted enumerate, describe | ADR-024 |
| `second_put_does_not_touch_the_stored_object` | A repeated Put returns `AlreadyPresent`; size, modified time and bytes of every file in the tree are unchanged | write-once, ADR-008 |
| `originals_cannot_be_written_and_tampering_is_detected` | Write-open, overwrite and append of a stored Original are refused. After the owner clears the flag, a flipped byte, a shorter file, a longer file and a deleted file are each detected by `verify` | T-OR3 |
| `damaged_existing_object_is_reported_not_healed` | A truncated object makes a later Put return `StoredObjectDamaged`; the damaged file is not overwritten or removed | S5, INV-018 |
| `wrong_expected_hash_publishes_nothing` | A wrong expected hash leaves no object, no foreign entry and no staging file | INV-008 |
| `failing_input_publishes_nothing_and_cleans_up` | A read error after 0, 1, 4,096, 1,500,000 and 2,999,999 bytes publishes nothing and leaves no staging file; the next Put works | T-OR2 (storage part) |
| `concurrent_puts_of_the_same_content_create_one_object` | 8 threads, 4 MB each: exactly one `Created`, seven `AlreadyPresent`, one verified object | S3 |
| `concurrent_puts_of_distinct_content_all_verify` | 8 threads, 80 distinct objects, all verify | S3 |
| `enumerate_reports_foreign_entries_and_leaves_them_alone` | Strays, a bad file name and a valid hash in the wrong directory are reported as foreign and not touched | S7 |
| `put_file_never_modifies_its_source` | Source bytes, size and modified time are unchanged, and a read-only source can be imported; a missing source is an error | T-OR1 (storage part), INV-001 |
| `deep_paths_over_260_characters_work` | A store root over 300 characters with non-ASCII names works | Windows spike finding |
| `sweep_staging_removes_only_staging_files` | Too-young files are kept, old ones removed; `sha256/` is unchanged | S11 |
| `killed_put_leaves_no_partial_object` | A separate process is killed while blocked in the middle of a Put: no object and no foreign entry exist; the partial bytes are only in staging; a fresh Put works; the sweep removes the leftover | T-CR1 (storage part) |
| `derived_and_original_roots_must_be_disjoint` | The same directory, a directory inside Originals, the `sha256` directory and a parent of Originals are all refused; a sibling with a similar name is allowed; refusals create nothing | S1 |
| `derived_content_never_reaches_the_originals_tree` | 120 derived entries keyed by the hashes of 40 Originals leave the Originals tree byte-for-byte and time-for-time unchanged; replace and evict affect only derived data | T-OR4 |
| `derived_keys_cannot_escape_the_cache` | Empty, `..`, separators, upper case, dots, spaces, non-ASCII, drive-like and over-long keys are refused for kind and variant, on put, get and evict | S12 |
| `a_changed_original_never_reuses_a_stale_derived_entry` | A new hash does not find the old hash's entry | S12 |

**Test quality check.** Five deliberate weakenings were applied one at a time and each made at least one test fail: replacing `hard_link` with `rename` (16 tests failed), ignoring the expected hash, removing the root-overlap check, not setting the read-only attribute, and skipping the damaged-object check. A sixth, skipping the read-back comparison, was **not** tried, because no test injects corruption between write and read-back (see limit 3), so that check is untested.

## 4. Limits and open points

1. **Hard links required (S4).** The store refuses a volume without them (FAT32, exFAT). The refusal path (`UnsupportedVolume`) was **not tested**, because no such volume was available. A user whose library or backup disk is exFAT cannot use it as the Original store in Phase 01.
2. **Not tamper-proof.** The read-only attribute can be cleared by the owner, and a same-user process can delete a stored file. The driver has no delete operation, and `verify` detects changes and loss, but nothing prevents them (phase-01-design.md section 11).
3. **Read-back is not an uncached medium read.** The staged file is re-read right after the write and may come from the operating-system cache, so it proves the write path but not that the bytes reached the disk surface. `sync_all` is called before the read-back. Scrub-time `verify` has the same cache limit (UC-S21). No test injects a write corruption.
4. **Directory durability.** Windows offers no directory flush through `std`. After a power loss a published object could be missing while its Catalog row exists; `enumerate` and `verify` detect that. Not tested by power cut.
5. **Disk full** is simulated only through read errors, not by filling a real volume.
6. **No Authority_Epoch, no Remove, no Health** (S6, S10, S7). `Describe` returns fixed values.
7. **No performance figure.** Put reads each input once and the staged copy once more, and writes once. 01-A4 is measured at the vertical slice, so any speed claim is premature.
8. **Orphan handling** (objects without a Catalog row, rows without an object) compares `enumerate` with the Catalog and belongs to 25.H and 25.J, where T-CR2 to T-CR4 run.
9. **Staging cleanup by name only.** `sweep_staging` removes any old file in `staging/`; it assumes nothing else uses that directory.
10. **The scratch-directory tests use the system temp directory**; they assume it is on NTFS. They passed on this machine only.

## 5. Status

Milestone 25.G is implemented and tested locally. Nothing in 25.H onward has been started. Waiting for Reviewer review.