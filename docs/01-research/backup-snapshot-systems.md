# Backup and Snapshot Systems Research

| Field | Value |
|---|---|
| Title | Backup and Snapshot Systems Research |
| Status | Draft |
| Version | 0.1.0 |
| Last updated | 2026-11-30 |
| Linked requirements | [R4](../../.kiro/specs/personal-media-ecosystem/requirements.md) (4.3, 4.7, 4.9) |

This document researches three existing backup systems: restic, BorgBackup and Kopia. It applies the dimensions of requirement 4.2 (architecture, data model, storage, replication, backup, integrity, security, limitations) and ends each entry with adopted lessons, rejected lessons and the reason for each (4.9). Claim labels, the source format and the unavailable-source rule follow [research-conventions.md](./research-conventions.md). Headers and links follow [CONVENTIONS.md](../CONVENTIONS.md). Source identifiers `RS-300` to `RS-309` are defined in the [source register](./research-conventions.md#6-source-register). Unverified claims `UC-300` to `UC-303` are in the [unverified-claims index](../10-validation/unverified-claims-index.md).

No source in this document was unavailable at access time. Every source was read on 2026-11-30. No claim here is about a closed-source product, so the closed-source rules of research-conventions section 4 do not apply.

## 1. Selection and justification (4.3)

### 1.1 Selected systems

| System | Why it was selected |
|---|---|
| restic | Its repository is a set of write-once files on passive storage, which matches the Ecosystem's Storage_Target model (a passive endpoint without Ecosystem software). It has an optional append-only server and a separated structural check and data check. |
| BorgBackup | It uses a different design point: a transactional, append-style repository with a transaction log, an explicit attack model and a documented rollback after a hostile client. It is the best-documented source of threat-model reasoning among the three. |
| Kopia | It adds policy-driven retention, a single Maintenance Owner, a documented ransomware-protection design that uses object-lock retention, and a daily verify step. These map to the Ecosystem's retention, role-assignment and Recovery_Point validation concerns. |

### 1.2 Selection criteria

1. The repository format or design is described in public documentation, so claims can be Documented and not only Inferred (4.7).
2. The system targets a user-owned machine and user-chosen storage, not a vendor service, which matches local-first operation.
3. The three systems differ on where trust sits and how a repository is maintained, so the comparison gives three distinct design points and not three variants of one.
4. The system addresses at least one failure that the Ecosystem's Backup_Subsystem must address: deletion propagation, compromised client credentials, silent corruption or unverifiable restores.

### 1.3 Not selected

ZFS and Btrfs snapshots are covered as storage systems in the research for task 3.3 and in the storage-protection comparison (task 3.5). Snapshots held on the same pool as the data they protect are Disk_Redundancy-adjacent and are not independent Backup_Repositories. [Inferred: Backup_Repository is defined as a role with its own credentials and write rules (requirements glossary), and a snapshot on the same pool shares the pool's failure domain and administrative credential.] Other backup tools were not evaluated in this pass. Revisit the selection if a later ADR needs a feature that none of the three provides, for example a native catalog-aware media format.

## 2. restic

### 2.1 Dimension table

| Dimension | Findings |
|---|---|
| Architecture | The client creates snapshots and talks to a repository through a backend. A repository implementation must support operations such as listing its contents. [Documented: RS-300, Design / Terminology] The `local` and `sftp` backends use files and directories, and the same layout is used for all other remote backends. [Documented: RS-300, Repository Layout] An optional REST server implements restic's REST backend API. [Documented: RS-302] |
| Data model | A Blob is data bytes with identifying information such as the SHA-256 hash of the data and its length. A Pack combines one or more Blobs. A Snapshot is the state of a file or directory at a point in time. [Documented: RS-300, Terminology] A snapshot is a JSON document that references a tree by the SHA-256 hash of the tree's JSON representation. [Documented: RS-300, Snapshots and Trees] Each file is split into variable-sized blobs, and the ordered list of their hashes represents the file content. [Documented: RS-300, Snapshots] Index files list the packs and blobs and can be rebuilt by reading pack headers. [Documented: RS-300, Indexing and Pack Format] |
| Storage | The repository has a `config` file and the directories `data`, `index`, `keys`, `locks`, `snapshots` and `tmp`. [Documented: RS-300, Repository Layout] All files are written once and never modified. Only `prune` removes data. [Documented: RS-300, Repository Format] Repository format version 2 adds zstandard compression. [Documented: RS-300, Unpacked Data Format] |
| Replication | Not applicable as a product feature in the sources read: restic's documentation describes one repository per run and gives no multi-repository replication model. [Inferred: from RS-300 and RS-302, which describe a single repository and a single REST server and mention no replica set or quorum.] Redundancy of the repository itself is left to the storage under it. [Inferred: from RS-300, where the repository is a plain file tree with no replica-awareness fields in `config`.] |
| Backup | Each backup creates a new snapshot. Content is deduplicated by blob hash, so a blob already in the repository is not stored twice. [Inferred: from RS-300, which defines blobs by content hash and says all content is referenced by SHA-256.] Several clients can read and write the same repository in parallel because files are written once and atomically. [Documented: RS-300, Repository Format] |
| Integrity | A file's name is the SHA-256 of its content, so a plain `sha256sum` can detect accidental modification. [Documented: RS-300, Repository Format] `restic check` verifies structural consistency by default. It verifies pack file contents only with `--read-data`, which reads every pack file. [Documented: RS-301] `--read-data-subset` checks a fraction of the packs, selected as a group `n/t`, a random percentage or a random size. [Documented: RS-301] If `check` finds errors, restoring some files will fail and new snapshots are not guaranteed to be restorable. [Documented: RS-301] |
| Security | All files except those in `keys` are encrypted with AES-256 in counter mode and authenticated with Poly1305-AES. [Documented: RS-300, Repository Format] The master keys are derived from a password with scrypt, and a repository can hold several passwords, each with its own key file. [Documented: RS-300, Keys] The REST server has an append-only mode that allows creating backups and prevents deletion and modification of existing backups. [Documented: RS-302] The REST server supports `.htpasswd` authentication and optional TLS, and `--private-repos` limits each user to a repository named after the user. [Documented: RS-302] |
| Limitations | `check --read-data` downloads every pack and can raise bandwidth cost and time. [Documented: RS-301] A damaged index must be repaired before restore works for the affected data. [Documented: RS-301] The documentation reports no state that separates "written" from "proven restorable"; that distinction depends on the operator running `check`. [Inferred: from RS-301, where `check` and `--read-data` are separate optional commands and the default `check` does not read pack contents.] A password is the root of all keys; the sources read give no recovery path for a lost password. [Unverified: UC-303] |

### 2.2 Adopted lessons

| Lesson | Reason |
|---|---|
| Write-once, content-addressed objects with the checksum in the name. | Verification then needs no database. It supports the requirement that a Replica's checksum is checked against a recorded value (R10) and the VERIFIED step of a Recovery_Point (12.10). |
| Separate a cheap structural check from an expensive full-data check, with a subset option. | It supports the tier-based validation and sampling plan (12.12, 12.13). The Ecosystem keeps the sampling plan's assumptions explicit, which restic's percentage option leaves implicit. |
| Rebuildable index: the index can be reconstructed from pack headers. | It fits the Read_Model rule that derived data has a source of truth and a rebuild procedure (9.14). |
| Append-only server mode for a repository that a compromised client can reach. | It is a documented mechanism for limiting what a client credential can destroy. It supports credential isolation of the Backup_Subsystem (12.4). |
| Several passwords over one master key, so a password change does not re-encrypt data. | It informs the key-management design for rotation (15.9). |

### 2.3 Rejected lessons

| Lesson | Reason |
|---|---|
| Treat a written snapshot as a usable backup without a state model. | The Ecosystem requires six Recovery_Point states and forbids reporting a state before its evidence exists (12.8). restic's documentation does not describe such states. [Inferred: see the Limitations row above.] |
| Rely on the operator to schedule `check`. | The Ecosystem defines per-tier validation and restore-drill policies so unvalidated backups are reported as such (12.12, 12.18). |
| Append-only as the whole ransomware answer. | The REST server's append-only mode stops deletion and modification of existing backups through that server. It does not stop an attacker with access to the server's file system. [Inferred: from RS-302, which describes the restriction as a server mode, and the REST server using the same directory structure as the local backend, so the files are directly accessible on the server host.] The Backup_Repository must hold its own credentials and write rules (glossary, 12.4). |
| A repository whose catalog is only its own snapshot list. | The Ecosystem needs a Consistent_Cut of a catalog snapshot and a media manifest (glossary), which restic's file-tree snapshots do not model. [Inferred: from RS-300, where a snapshot references a tree of files and has no catalog or Replica-reference concept.] |

## 3. BorgBackup

### 3.1 Dimension table

| Dimension | Findings |
|---|---|
| Architecture | The Borg RPC protocol uses msgpack messages over an encrypted SSH channel, and Borg itself contains no networking code. [Documented: RS-303, Remote RPC protocol security] A remote repository is served by `borg serve`. [Documented: RS-304, Append-only mode] The security model treats the client environment as trusted and the repository server as untrusted. [Documented: RS-303, Attack model] |
| Data model | Borg is based on an object graph with a root object called the manifest. Each object is referenced by its parent through its object ID, which is a MAC of the object's plaintext, forming a directed acyclic graph from the manifest to the data chunks. [Documented: RS-303, Structural Authentication] Chunking is controlled by `--chunker-params`: a buzhash chunker with a default of coarse-grained deduplication, or fixed-size chunks. [Documented: RS-304, chunker-params] |
| Storage | The repository holds segment files, plus `hints`, `index` and `integrity` files that are expendable. [Documented: RS-304, Rolling back a transaction] Since Borg 1.2.0 the repository does not auto-compact at commit time, so space is not freed immediately on delete or prune. [Documented: RS-304, Separate compaction] |
| Replication | Not applicable as a product feature: the sources read describe one repository. Copying a repository with a sync tool such as rsync or rclone is mentioned as something users do. [Documented: RS-304, Separate compaction] Replication of a Borg repository is therefore an external operation. [Inferred: from RS-304, which names external sync tools and describes no built-in replication.] |
| Backup | Repositories are transactional: a command either commits completely or its changes are not committed. [Documented: RS-304, Rolling back a transaction] Since 1.2.0, old data and historic manifests may remain in segment files after a successful delete or prune until `borg compact` runs. [Documented: RS-304, Rolling back a transaction] The user chooses when to compact. [Documented: RS-304, Separate compaction] |
| Integrity | `borg check` has two steps: repository consistency (segment headers, object size and CRC) and archive consistency. [Documented: RS-305] `--verify-data` performs a full cryptographic verification by reading, decrypting and decompressing the data, is very time consuming, and detects accidental and malicious corruption. [Documented: RS-305] `--max-duration` splits a repository check across several runs, but a partial check performs only non-cryptographic checksum checks and cannot run archive checks. [Documented: RS-305] `--repair` replaces lost chunks with same-size all-zero chunks, can remove whole archives from the manifest, is described as potentially dangerous and lossy, and Borg's documentation recommends backing up the repository before using it. [Documented: RS-305, About repair mode] |
| Security | The documented guarantees under the attack model are that an attacker cannot modify an archive, rename, remove or add an archive without the client detecting it, recover plaintext or recover definite structural information. An attacker can always cause denial of service. [Documented: RS-303, Attack model] The manifest is anchored by a tertiary authentication mechanism (TAM) using an HMAC with a derived key. [Documented: RS-303, Authenticating the manifest] Encryption is AES-256 in CTR mode with HMAC-SHA-256 or keyed BLAKE2b-256, in an Encrypt-then-MAC construction. [Documented: RS-303, Encryption] Borg uses existing cryptographic libraries and does not implement primitives. [Documented: RS-303, Implementations used] With several clients updating one repository, Borg does not provide confidentiality. [Documented: RS-303, Attack model] |
| Limitations | Append-only mode concerns only the low-level segment files. `borg delete` and `borg prune` are still allowed, and a rollback requires that `borg compact` has not run since the damage. [Documented: RS-304, Append-only mode and Rolling back a transaction] A full `--verify-data` pass is slow, and partial checks lose the cryptographic check. [Documented: RS-305] The repository does not hide chunk sizes, which allows a fingerprinting attack, and the `obfuscate` pseudo-compressor mitigates this at a storage cost. [Documented: RS-303, Fingerprinting] The `--repair` mode can lose more data. [Documented: RS-305] Multi-client confidentiality is not provided. [Documented: RS-303, Attack model] |

### 3.2 Adopted lessons

| Lesson | Reason |
|---|---|
| State the attack model explicitly: which side is trusted and what the attacker can and cannot do. | The Ecosystem needs the same for the Backup_Repository against a compromised Hub or Device (R15, R12.4). The Borg list of guarantees is a model for the threat-model document (task 6.6). |
| Authenticate the structure, not only the objects (a root manifest anchored to a key). | It supports the claim that a manifest and catalog snapshot form a Consistent_Cut that cannot be silently altered, which feeds the VERIFIED and COMMITTED evidence rules (12.10, 12.11). |
| Separate compaction from deletion, with a transaction log that allows rollback until compaction runs. | It gives a delay between a delete request and loss of data. This matches the Ecosystem's deletion lifecycle in which backup retention follows trash and Tombstone steps (R27) and the rule that deletion is not propagated into the backup immediately (R12). |
| Run a partial integrity check over several runs with a time budget, and state what a partial check does not prove. | It informs the scrub schedule and the validation sampling plan (10.7, 12.13). The Ecosystem adopts the labelling of what the partial check proves. |
| Protect against destructive repair: back up before repair and mark repair as lossy. | It supports the quarantine-and-verified-source repair rule, under which repair never discards the last verified Replica (R10). |
| Use vetted cryptographic libraries and no custom primitives. | It matches 15.10. |

### 3.3 Rejected lessons

| Lesson | Reason |
|---|---|
| Treat the repository server as the only untrusted party and the client as fully trusted. | In the Ecosystem a Device or Hub can be compromised or lost (15.11), so the Backup_Repository must not trust a writer's own claim about what it deleted. |
| Rely on append-only plus operator rollback as the ransomware control. | The documented append-only mode still allows `delete` and `prune`, and rollback depends on compaction not having run. [Documented: RS-304] The Ecosystem requires retention and credential isolation as separate controls (12.4), and does not claim ransomware resilience unless retention evidence exists. |
| Zero-fill replacement of lost chunks. | A silently zero-patched Original violates the Ecosystem's rule that Originals are unmodified and that repair needs a verified source (R10, R13.4). The Ecosystem quarantines and reports instead. |
| SSH-only transport with a server process on the repository host. | The Storage_Target model includes passive endpoints without Ecosystem software (glossary). A design that needs a server process is acceptable only where the target is a Storage_Node. |

## 4. Kopia

### 4.1 Dimension table

| Dimension | Findings |
|---|---|
| Architecture | Kopia performs its operations on the user's machine and needs no dedicated server. [Documented: RS-306, Save Snapshots to Cloud, Network, or Local Storage] An optional server mode exposes an API to trigger snapshots, read client status and access snapshotted data. [Documented: RS-306, Optional Server Mode] It has a command-line and a graphical interface. [Documented: RS-306] |
| Data model | Kopia uses content-addressable storage for snapshots. Each snapshot is incremental, identical content is stored once, and large files are split with a rolling hash so only changed parts upload. [Documented: RS-306, Backup Files and Directories Using Snapshots] Policies define what to back up, when, retention and compression, and apply at global, per-user-and-host, per-host and per-path levels. [Documented: RS-306, Policies] Repository blobs include data packs (`p`) and index-related blobs (`q`, `n`, `x`). [Documented: RS-307 for `p`, `q`, `n`; RS-309 for index files starting with `x`] |
| Storage | Supported repositories include S3-compatible storage, Azure Blob Storage, Backblaze B2, Google Cloud Storage, WebDAV, SFTP, some Rclone-backed storage and a Kopia Repository Server. The Rclone support is experimental. [Documented: RS-306] Kopia requires POSIX semantics, atomic writes (native or emulated), strong read-after-write consistency and eventual list-after-write consistency from the storage. [Documented: RS-309, How Corruption Happens] |
| Replication | Not applicable as a product feature in the sources read: a repository is one storage location, and the documentation says a user can use several storage locations and back up several machines to one location. [Documented: RS-306] The sources read do not describe replication between repositories. [Unverified: UC-300] |
| Backup | Snapshots are historical point-in-time records kept according to policy. [Documented: RS-306] Quick maintenance runs about hourly. Full maintenance runs every 24 hours by default. It includes Snapshot GC, which marks contents unreachable from active snapshots for deletion, and compaction of data packs. [Documented: RS-307, Maintenance Tasks] Full maintenance effects are not immediate and may take several hours or maintenance cycles, because safety rules rely on elapsed time and on provider eventual-consistency delays. [Documented: RS-307, Maintenance Safety] |
| Integrity | `kopia snapshot verify` walks snapshots from their roots and checks that index structures are correct and every index entry is backed by an existing file. It runs during every daily full maintenance. It does not download or decrypt blobs, so by itself it does not detect bit rot. [Documented: RS-309, Verifying Validity of Snapshots] `--verify-files-percent` downloads, decrypts and decompresses the given percentage of files. [Documented: RS-309] The source states that a daily 1% run gives roughly a 98% likelihood of having tested all data over a year. [Documented: RS-309, as a statement by the Kopia project and not as a measured value] Kopia supports Reed-Solomon error correction as a feature. [Documented: RS-306, Error Correction] Index and metadata are stored redundantly, but Kopia cannot recover data whose data file is corrupt. [Documented: RS-306, Recovering Backed Up Data] |
| Security | All data and file and directory names are encrypted before leaving the machine. Kopia does not allow unencrypted repositories. The user can pick AES-256 or ChaCha20. [Documented: RS-306, User-Controlled End-to-End Encryption] A forgotten password cannot be recovered. [Documented: RS-306] A repository has one password, and there is no access control when sharing it. A second user needs the password and gets access to all data. [Documented: RS-306, Backup Files and Directories Using Snapshots] For ransomware protection Kopia supports S3 Object Lock retention (compliance mode recommended), with equivalent retention settings for Azure and Google storage. [Documented: RS-308] Kopia does not renew retention by default. Retention extension must be enabled and full maintenance must run at least one day more often than the retention period. [Documented: RS-308, How to enable Object Locks] |
| Limitations | Clock skew of more than a few minutes can cause major inconsistencies, including Kopia deleting its own data. [Documented: RS-309, How Corruption Happens] Networked or emulated file systems that are not fully POSIX can cause the file system to misrepresent its files and lead to data loss. [Documented: RS-309] Silent corruption after write on the storage leads to data loss that Kopia can do little about. [Documented: RS-309] `--safety=none` disables full-maintenance safety rules and can corrupt the repository if used with concurrent operations. [Documented: RS-307, Maintenance Safety] Object-lock retention that cannot be reduced could be abused to raise storage cost, so bucket quotas are advised. [Documented: RS-308, A caveat about ransomware protection] Object-lock support is limited to the S3 repository type in the source's text for the lock walkthrough, and point-in-time reconnect works only with an `s3` repository. [Documented: RS-308] Restoring after ransomware may find no single snapshot that is a good state of all files. [Documented: RS-308] |

### 4.2 Adopted lessons

| Lesson | Reason |
|---|---|
| Name one Maintenance Owner that holds an exclusive lock for operations that must not run twice. | It maps to the Ecosystem rule of one writer lineage per Backup_Repository (R11, role assignment) and to the rejection of a Policy that gives two writers the same Authority_Domain (2.5). |
| Run structural verification on a daily schedule and data verification on a percentage schedule, and document exactly what each proves. | It is the clearest documented split between "all blobs exist" and "blobs are not corrupt". It supports the VERIFIED versus VALIDATED separation (12.10, 12.12). |
| Make deletion effects delayed by design (time-based safety rules for garbage collection). | It matches the Ecosystem's rule that a purge needs a retention period and guarded steps, and informs the clock-skew bound (R11) and the deletion lifecycle (R27). |
| Use object-lock retention plus a retention-extension job, and tie the maintenance interval to the retention period. | It is a documented pattern for immutability on a cloud Backup_Repository. The Ecosystem records the capability as unverified until confirmed for each provider (10.1, UC-007). |
| Warn that a ransomware restore may have no single good snapshot, and size retention to the dwell time of an attack. | It supports the per-tier retention and versioning rules (12.7) and the honest "not ransomware-resilient" label (12.4). |
| State the storage consistency requirements of the repository. | It matches the Capability_Descriptor idea (10.1): a Storage_Target is usable as a Backup_Repository only when its needed properties are known. |

### 4.3 Rejected lessons

| Lesson | Reason |
|---|---|
| One shared repository password with no per-user access control. | The Ecosystem requires Device revocation and per-node trust grants (15.2, 15.11). Shared-secret sharing cannot revoke a single Device. |
| Rely on external clock synchronization to keep deletion safe. | The Ecosystem bounds clock skew explicitly for leases and defines the bound as a design parameter (R11). A deletion rule that fails unsafely under skew is not acceptable for Originals. |
| A `--safety=none` switch that removes protection by user choice. | The Governance_Kernel gates purge and deletion and allows exceptions only with a recorded justification (R16, R22). A switch with no gate is rejected. |
| Treat Reed-Solomon coding inside a backup repository as redundancy for the Ecosystem. | Erasure_Coding is excluded from the MVP unless an ADR justifies it (3.4). Kopia's stated limit also says it cannot recover data whose data file is corrupt (RS-306), so it is not a substitute for a second Replica. |
| Rely on the number of daily sampled files as proof of recoverability. | The source's "roughly 98% over a year" is the project's statement and assumes independent random sampling. The Ecosystem states the sampling assumptions and labels the figure an example (12.13). |

## 5. Cross-system comparison

| Concern | restic | BorgBackup | Kopia |
|---|---|---|---|
| Repository on passive storage without a server | Yes: local, SFTP and other backends use the same layout. [Documented: RS-300] | A server process (`borg serve`) is used for remote repositories. [Documented: RS-304] | Yes: cloud, SFTP, WebDAV and local storage. [Documented: RS-306] |
| Append-only or retention control | REST server append-only mode. [Documented: RS-302] | Repository `append_only` setting with a transaction log. [Documented: RS-304] | Object-lock retention on S3, Azure and Google storage. [Documented: RS-308] |
| Structural check | `restic check`. [Documented: RS-301] | `borg check` (repository and archive steps). [Documented: RS-305] | `kopia snapshot verify`, run daily in full maintenance. [Documented: RS-309] |
| Full data check | `--read-data`, with subset options. [Documented: RS-301] | `--verify-data`. [Documented: RS-305] | `--verify-files-percent`. [Documented: RS-309] |
| Explicit "restorable" state | None described. [Inferred: see section 2.1 Limitations] | None described. [Inferred: from RS-305, where `check` reports consistency and no state is assigned to an archive.] | None described. [Inferred: from RS-309, where verification is a command and its outcome is not stored as a snapshot state.] |
| Deletion timing | `prune` removes data. [Documented: RS-300] | Compaction is a separate step. [Documented: RS-304] | Full maintenance garbage-collects after a safety delay. [Documented: RS-307] |
| Multi-writer model | Parallel clients on one repository. [Documented: RS-300] | Confidentiality is not provided with several clients. [Documented: RS-303] | One designated Maintenance Owner. [Documented: RS-307] |

## 6. Consolidated lessons for the Backup_Subsystem

### 6.1 Adopted

1. Write-once, content-addressed repository objects with checksums that can be recomputed without a database (restic). Reason: it makes the VERIFIED step independent of the Catalog.
2. A structural check and a data check as two named operations, with a partial mode that states what it does not prove (restic, Borg, Kopia). Reason: the Ecosystem's validation procedure and sampling plan need the same split.
3. A deletion path with a delay between a delete request and the loss of data (Borg compaction, Kopia garbage collection). Reason: it gives time to detect a mistaken or malicious deletion.
4. One maintenance owner per repository (Kopia). Reason: it prevents two writers from running destructive maintenance.
5. A written attack model with named guarantees (Borg). Reason: it makes the "not ransomware-resilient" label testable.
6. Immutability from the storage provider's retention feature, extended by a scheduled job, and recorded as unverified until confirmed (Kopia). Reason: a client-side flag alone does not stop an attacker who holds the client credential.

### 6.2 Rejected

1. Reporting a backup as usable when it is written, with no state model (all three). Reason: 12.8 and 12.17.
2. A single shared secret for all users of a repository (Kopia). Reason: Device revocation (15.11).
3. Silent repair that fills lost data with placeholder bytes (Borg). Reason: Originals must stay unmodified and repair needs a verified source.
4. Treating a file-tree snapshot as a Consistent_Cut (restic, Kopia). Reason: the Ecosystem's backup unit joins a catalog snapshot and a media manifest.
5. A protection switch that disables safety checks without a gate (Kopia `--safety=none`). Reason: R16 and R22 require gated exceptions.

### 6.3 Open questions carried forward

- None of the three systems models Replica references from a catalog, so the Consistent_Cut and the Replica-reference check at VALIDATED (12.12) are designed in task 10.1 and are not borrowed. [Inferred: from the Data model rows in sections 2.1, 3.1 and 4.1, where each unit of backup is a file tree or object graph and none mentions a catalog.]
- Whether the Ecosystem reuses one of these tools as its Backup_Repository engine or defines its own format is an ADR decision (an ADR in the ADR-019 to ADR-025 range, task 14.5). This document gives no recommendation. [Unverified: UC-301]
- Behavior of each tool at the scale of the Library_Scenarios (object counts, index memory, check duration) is not measured here. [Unverified: UC-302]

## 7. Sources

Identifiers `RS-300` to `RS-309` are recorded with URL and access date in the [source register](./research-conventions.md#6-source-register).

| Identifier | Used for |
|---|---|
| RS-300 | restic repository design, pack format, keys, snapshots |
| RS-301 | restic `check`, `--read-data`, subsets |
| RS-302 | restic REST server and append-only mode |
| RS-303 | Borg security: attack model, authentication, encryption, fingerprinting |
| RS-304 | Borg usage notes: chunker parameters, compaction, append-only mode, rollback |
| RS-305 | Borg `check` and repair |
| RS-306 | Kopia feature overview |
| RS-307 | Kopia maintenance |
| RS-308 | Kopia ransomware protection and object locks |
| RS-309 | Kopia consistency, verification and corruption causes |

