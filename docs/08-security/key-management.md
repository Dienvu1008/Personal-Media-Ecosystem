# Key Management

| Field | Value |
|---|---|
| Title | Key Management |
| Status | Draft |
| Version | 0.1.1 |
| Last updated | 2026-11-30 |
| Linked requirements | [R15](../../.kiro/specs/personal-media-ecosystem/requirements.md) (15.9, 15.10; supports 15.6, 15.7), [R19](../../.kiro/specs/personal-media-ecosystem/requirements.md) (19.5), [R27](../../.kiro/specs/personal-media-ecosystem/requirements.md) (27.8, crypto-erasure) |

## 1. Scope and reading rules

This document defines key management: how keys are generated, stored, rotated, backed up, recovered and lost, what the user experiences when keys are lost, which cryptography is used, and where the work sits in the roadmap. It answers Requirement 15.9 and 15.10 and the key-management part of Requirement 19.5.

It builds on:

- [Node trust and data protection](./node-trust.md): the key classes KI, KS, KV, KB, KT, KX, KR and CR (section 4.2), which node class holds which key, and the rotation list per revoked class (section 11). This document keeps those names and does not change who holds a key.
- [Deletion lifecycle and purge](../05-synchronization/deletion-lifecycle-and-purge.md): the crypto-erasure validity rules (section 7.2) and the retention fallback (section 7.3). Section 9 here is the Key management side of that purge.
- [Backup architecture](../07-backup-recovery/backup-architecture.md): Backup_Repository credential separation and the rule that Vault content enters a repository only in encrypted form.
- [Threat model](../03-governance/threat-model.md): TH-13, TH-15, TH-26, TH-27, TH-28 and mitigations M19, M21, M33, M34, M35.
- [Node and Device lifecycle](../06-storage/node-device-lifecycle.md): revocation and enrollment, which trigger the rotations of section 6.

Out of scope, owned by other planned `docs/08-security` documents that are named here without links until their paths are final: the Privacy_Class and Vault rules (visibility, unlock policy, gallery and search exclusion, Requirements 15.4 to 15.8), and the identity and pairing ceremony (Requirement 15.2, 15.11). This document gives the key side of the Vault unlock and of the Vault key-recovery validation (Requirement 15.7). The recovery test plan in `docs/10-validation` schedules and records the drills.

Conventions:

- A design value without a Research_Source is an **Assumption** `A-Knn` with a confidence level (section 14). A statement about third-party library, platform or provider behavior that no Research_Source confirms is **Unverified**, with a provisional identifier `UC-Knn`.
- Only vetted, standard algorithms, protocols and libraries are named (section 3). No algorithm is defined here.
- This document is design only. It states required behavior, not code.

## 2. Principles

1. **Standard cryptography only.** The Ecosystem composes vetted library primitives. It never invents an algorithm, a mode, a key-derivation function or a file format for encryption (Requirement 15.10, ER-22, M35).
2. **Random keys, wrapped by derived keys.** Content keys are random. Keys derived from a passphrase or a recovery secret only wrap other keys, so a passphrase or recovery change rewraps a few small records and never re-encrypts media.
3. **Keys are held apart from what they protect.** A key is never stored in the same place as the data it protects, in the Catalog, in a log or on a passive Storage_Target (M21, TH-27). Section 4 lists where each is kept.
4. **The live domain cannot open the backup domain.** The Hub holds neither KB nor KX (node-trust section 4.3). Recovery material is independent of every node.
5. **No hidden recovery path.** There is no vendor key, no master key and no escrow held by anyone but the user. Section 8 states what that means when keys are lost.
6. **Say what is recoverable only after proving it.** The Ecosystem claims that encrypted data is recoverable only after a key-recovery validation has passed (section 7, INV-034, R15.7).
7. **One key, one purpose.** Keys are separated by purpose and derived with a domain-separation label, so a key for one use is never accepted for another.
8. **Per-asset content keys from the first write.** Keys that protect user content are scoped so a single asset can be crypto-erased later (section 9). This cannot be added after data is written without re-encrypting it, so it is part of the first implementation.

## 3. Cryptographic choices (Requirement 15.10)

### 3.1 Rule

Every cryptographic operation calls a maintained, widely reviewed library or a platform service. The Blueprint names standards and families. The exact library per platform is an ADR decision (section 13) and is not made here. Nothing in the Ecosystem implements a cipher, a hash, a MAC, a signature scheme, a key-exchange, a random number generator or a KDF itself.

### 3.2 Standards used

| Need | Standard or family | Notes |
|---|---|---|
| Content encryption | An authenticated encryption with associated data (AEAD) cipher: AES-256-GCM, or ChaCha20-Poly1305 or XChaCha20-Poly1305 (A-K01) | Large objects use a chunked streaming AEAD construction that the chosen library provides, so a chunk is authenticated before use and truncation or reordering is detected. No unauthenticated mode (ECB, CBC or CTR alone) is allowed. Nonces are generated as the library specifies and never reused under a key. |
| Key wrapping | AEAD wrapping of a key under a key-encryption key, or NIST SP 800-38F key wrap (AES-KW or KWP) | A wrapped key record carries a key identifier, a version and the purpose label as associated data. |
| Key derivation from a high-entropy secret | HKDF (RFC 5869) with SHA-256 or stronger, with a distinct purpose label per derived key | Used for the recovery KEK and for name-derivation keys (A-N06 of node-trust). |
| Key derivation from a passphrase | Argon2id (RFC 9106), with a per-user random salt and cost parameters set from the weakest supported Device (A-K02) | The cost parameters are stored with the wrapped record so they can be raised later. |
| Random numbers | The operating-system cryptographic random source, through the library | No seeded or application-level generator. |
| Hash and MAC | SHA-256 or stronger, HMAC | Content checksums used for integrity (INV-006, INV-013) are hashes, not keys. |
| Identity and signatures | Ed25519 (RFC 8032) and X25519 (RFC 7748), or ECDSA P-256 where a platform secure store supports only that (A-K03) | For KI, the identity key pair. |
| Transport | TLS 1.3 with mutual authentication between Ecosystem nodes (A-N01 of node-trust). TLS 1.2 or later to cloud endpoints (A-N02) | Defined in node-trust section 8. |
| Platform key storage | Android Keystore, Apple Keychain and Secure Enclave, Windows DPAPI and TPM-backed storage, and the Linux Secret Service or kernel keyring (UC-K01) | Used for storing wrapped keys and credentials, section 4. |

### 3.3 What is never done

| Rule | Reason |
|---|---|
| No custom or "lightly modified" algorithm, mode or file format | TH-28. A scheme that was not reviewed by the public cryptographic community is not trusted. |
| No hard-coded key, no key in source, configuration, Catalog, log or crash report | M21, TH-27. |
| No key derived from the content hash alone (no convergent encryption) | It lets anyone who holds a known file confirm that the repository contains it, and it conflicts with per-asset erasure. |
| No reuse of one key for two purposes, or for two data classes | Principle 7. A Vault key never encrypts a backup repository, and the reverse. |
| No weaker fallback when a library call fails | A failed encryption stops the operation and reports it. The data is not written in plaintext (INV-033). |
| No algorithm choice by the peer that the local node did not allow | Prevents a downgrade, as in node-trust section 8.1 rule 4. |

### 3.4 Algorithm agility

Every wrapped key record, encrypted object header and key-store record carries an algorithm identifier and a version. A later change of algorithm is a rotation (section 6), not a format break. A deprecated algorithm is read during migration and is not used for new writes.

## 4. Key hierarchy and storage

### 4.1 Hierarchy

The key classes of node-trust section 4.2 are arranged in three roots.

```mermaid
flowchart TD
    RC["KR: recovery secret<br/>256-bit random, shown once as a Recovery_Code"]
    PW["Unlock passphrase<br/>(and optional Device secret)"]
    RKEK["Recovery KEK<br/>HKDF from KR"]
    UKEK["Unlock KEK<br/>Argon2id from passphrase"]
    KX["KX: Vault master key<br/>random 256-bit"]
    KB["KB: backup master key<br/>random 256-bit"]
    KT["KT: target key<br/>random 256-bit, one per Target"]
    DEKX["Per-asset Vault data keys<br/>random, one per Stored_Object"]
    DEKB["Per-object backup data keys<br/>random, one per Stored_Object"]
    DEKT["Per-object target data keys"]
    RC --> RKEK
    PW --> UKEK
    RKEK -- wraps --> KX
    RKEK -- wraps --> KB
    RKEK -- wraps --> KT
    UKEK -- wraps --> KX
    KX -- wraps --> DEKX
    KB -- wraps --> DEKB
    KT -- wraps --> DEKT
```

Rules:

1. Data keys (DEK) are random and unique per Stored_Object. Each is wrapped by the master key of its domain. A master key (KX, KB, KT) never encrypts content directly.
2. KX has two wrapped copies: one under the unlock KEK and one under the recovery KEK. Either alone opens it. KB and KT have a copy under the recovery KEK and a copy under the secret store of the node that uses them.
3. KR is the only secret the user must keep outside the Ecosystem. KR is generated once per library. Anything derivable from KR alone is limited to the recovery KEK and its labelled children.
4. KV (volume key) and KI (identity key) are not part of this hierarchy. KV belongs to the platform volume encryption, and KI is generated and kept by its owner (section 4.2).
5. KS (session keys) come from the TLS handshake and live in memory only.

### 4.2 Generation

| Key | Generated by | When | Generation rule |
|---|---|---|---|
| KI, identity key pair | The node or Device itself | At enrollment or pairing (lifecycle section 4.1, step 2) | Inside the platform secure store where the platform allows non-exportable keys (UC-K01). The private key never leaves the owner. The public key is confirmed by fingerprint (node-trust section 8.1). |
| KR, recovery secret | The first Device on which the user turns on encryption, never a Hub or a node | When the user first enables Vault, encrypted backup or an encrypted off-site or passive-Target copy, whichever is first | 256 bits from the OS cryptographic random source. Shown once as a Recovery_Code (section 5.1). Never sent over the network or stored by the Ecosystem. |
| KX, Vault master key | The Device that enables Vault | At Vault enablement | 256 bits random. Wrapped at once under the unlock KEK and the recovery KEK. |
| KB, backup master key | The Backup node or the backup run, in the backup domain | At Backup_Repository creation | 256 bits random, one per repository. Wrapped under the recovery KEK at once, before the first object is written. |
| KT, target key | The node that first writes to a passive Storage_Target or cloud Target | At the first write to that Target | 256 bits random, one per Target. Wrapped under the recovery KEK at once. |
| DEK, data key | The writing node or Device | Per Stored_Object, at write | 256 bits random. Recorded in the object-to-key map (section 9.2). |
| CR, target credentials | The Target or provider issues them. The user enters them. | At Target setup | Scoped per Target and per node (node-trust section 6.4). |
| Unlock KEK | Derived on the Device | At each unlock | Argon2id over the passphrase and the stored salt. Not stored. |
| Name-derivation key | HKDF from KT with the label `object-name` | With KT | Used for opaque object names (A-N06). |

The user is not asked to create a key. The Ecosystem generates it and asks the user to **keep** the Recovery_Code and to choose an unlock passphrase for Vault. Enabling encryption is blocked until the user has completed the disclosure and the Recovery_Code confirmation of section 5.

### 4.3 Storage

| Key material | Where it is kept | Where it must never be |
|---|---|---|
| KI private key | The owner's platform secure store, non-exportable where possible | Any other node, the Catalog, a backup |
| KR | Outside the Ecosystem: on paper, in a password manager the user trusts, or on offline media. Held by the user. | Any node, any Backup_Repository, the same cloud account as the backups (section 5.2), the Catalog |
| KX wrapped under unlock KEK | On each Device that the user allows to open Vault, in the platform secure store. A copy also lives in the key store (below). | A Hub or a node in unwrapped form |
| KX in plaintext | Device memory while unlocked only. Dropped on lock, on expiry (M32) and on process exit. | Disk, swap if the platform allows locking the memory, caches, logs |
| KB | The Backup node, in its platform secure store. Never on the live domain. | The Hub, Replica nodes, Devices |
| KT | Nodes that write to or read from that Target, in their secure store | The Target itself, a Gateway that is not a writer, Devices |
| DEKs, wrapped | In the **key store**: a small, versioned set of wrapped-key records per domain (Vault, backup, Target) kept with the data's own domain, and copied as section 5.3 states | Unwrapped anywhere |
| CR | The writing node's secure store, scoped per Target | Catalog, log, configuration file |

The **key store** is a record set, not a service. It holds the wrapped KX and the wrapped DEK for each Vault object, and it is protected by the same wrapping hierarchy. The key store lives beside the data it covers. For Vault and for a Backup_Repository, a current copy of the key store is included in the repository as ciphertext, so that KR and the repository are enough to recover (section 7).

A platform without a hardware-backed secure store holds keys in a software store protected by the platform. The posture record (node-trust section 7.1) shows the secret store as software-backed or none, and a node with none is refused the roles that hold KB or KT (A-K04).

## 5. Backup of keys (Requirement 15.9)

### 5.1 The Recovery_Code

KR is the user's backup of every other key. It is presented as a **Recovery_Code**: a single human-transcribable string of the 256-bit secret with a checksum, in groups, written once on paper or saved in a password manager. A word-list encoding is allowed if it uses an existing, published scheme with a checksum (A-K05). The Recovery_Code is **not** a passphrase the user picks. It is random, so it cannot be guessed, and it needs no stretching.

Enabling encryption requires the user to:

1. Read the loss disclosure of section 8.2.
2. See the Recovery_Code once.
3. Re-enter it, in full, to prove it was recorded. A mismatch repeats the step. The Ecosystem stores only a verifier that confirms an entered code is correct and cannot be used to derive KR (A-K06).

Until step 3 passes, the Ecosystem does not write any encrypted data that depends on KR. An encrypted write before that point would give the user data they might not be able to recover.

### 5.2 Independence of recovery material (R15.6)

The Recovery_Code must be recoverable even if every node, the Hub and the backup repository are lost, and must not be reachable by whoever can reach the backups.

| Rule | Why |
|---|---|
| KR is never stored on any node, Device-side Ecosystem storage or cloud Target. | A single breach would then yield both data and key. |
| The Ecosystem warns when the user saves KR in a location that depends on the same account or site as the repository (for example the same cloud account). The warning is shown at setup and at each validation (section 7). The Ecosystem cannot detect where the user keeps it, so this is guidance, not enforcement. | Protects against one account loss taking both. |
| The user is asked to keep at least two copies in separate physical places, and the posture shows how many the user confirmed. | Fire, theft and loss. |
| A copy of the key store (section 4.3) travels with each repository and with the Vault data, wrapped under the recovery KEK. | The user then needs only KR plus any surviving copy of the data. |

An optional split of KR across several holders (a threshold scheme) is deferred to Phase 08, using a published, vetted construction and library only. It is not needed for the baseline.

### 5.3 Key-store copies

| Copy | Held where | Content | Retention |
|---|---|---|---|
| Live key store | The domain's own nodes, in their secure stores | Wrapped KX, KB or KT and the DEK records | Current |
| Repository key-store copy | In each Backup_Repository, as ciphertext | The key store as of each Recovery_Point | Per its own key-store retention window (A-K07), kept separate from the Recovery_Point retention so a crypto-erasure can reach it (section 9.3) |
| Off-site key-store copy | In the off-site copy, as ciphertext | Same | Same |

The key store is small, and a copy is a few records, so its copies are cheap. Each copy is versioned and has its own manifest. A copy that cannot be read is reported at the next validation.

## 6. Rotation (Requirement 15.9)

### 6.1 Principle

Rotation replaces a key that may be exposed, aged or retired. Because content keys are random and wrapped, most rotations rewrap small records. Re-encrypting media is limited to the case in which a data key itself may be known to an attacker.

### 6.2 Rotation table

| Key | Trigger | Method | Cost | User action |
|---|---|---|---|---|
| KS | Every session | TLS handshake | None | None |
| Access token | Short lifetime (A-N08 of node-trust) and on revocation | Re-issue | None | None |
| KI | Re-enrollment, suspected exposure, platform change | Enroll the node or Device again as a new identity. The old identity is revoked and not reused (node and Device lifecycle, Device revocation rules). | Low | Confirm fingerprint |
| CR | Node revocation, a leak, a provider rotation policy, or scheduled by Policy | Issue new credential at the Target, replace in the secret store, revoke the old | Low | Possibly enter a new credential |
| Unlock passphrase | User choice, or exposure | Derive a new unlock KEK, rewrap KX, replace the key-store copy | Low | Enter old and new passphrase |
| Argon2id parameters | A stronger setting is wanted | Rewrap KX under the new parameters at next unlock | Low | None |
| KR (Recovery_Code) | User believes it was seen, a copy was lost, or on a Policy schedule the user sets | Generate new KR, derive the new recovery KEK, rewrap KX, KB and KT, replace all key-store copies, then destroy the old recovery KEK after a validation with the new code passes (section 7) | Low | Record and re-enter the new code. **The old code stops working only after the new one is validated.** |
| KX, KB, KT (master keys) | A node or Device that held it is revoked or lost, or exposure is suspected | Generate a new master key, rewrap every DEK under it, replace key-store copies, retire the old master key after the rewrap is verified | Low to medium: it touches one wrapped record per Stored_Object, and no media bytes | None, except unlock for Vault |
| DEK | Suspected exposure of a data key. Also on purge, when crypto-erasure is used (section 9). | Re-encrypt the Stored_Object under a new DEK, then destroy the old DEK | High: it rewrites bytes | None. Run as a governed, scheduled job. |
| Algorithm | A deprecated algorithm (section 3.4) | New writes use the new algorithm. Existing objects are re-encrypted on a schedule set by Policy. | High, spread over time | None |

### 6.3 Rotation after revocation (answers node-trust section 11)

| Revoked | Rotate at once | Rotate if the revoked party held it |
|---|---|---|
| Device (lost or stolen) | Its KI is revoked (INV-010). Its access tokens and sessions are invalidated. Its CR, if any. | KX master rotation if the Device was unlocked or could unwrap KX, since the Device held a copy of the KX wrapped under the unlock KEK. A passphrase change alone is not enough where the attacker holds the wrapped copy and can guess the passphrase offline. |
| Hub, Replica node | KS, CR for Targets it held, KT for any Target it wrote | KV only if the disk is lost |
| Backup node | CR for the off-site Target, KB master rotation (KB was held in its secure store) | The node's KV if the disk is lost |
| Passive Storage_Target | CR | None. It held no key. |

Rotating a master key does not make the revoked party unable to read what it already saw or copied. Content keys wrapped under the old master key stay valid for any copy of those wrapped records that the attacker kept. For that reason the DEK rotation of section 6.2 is offered for the objects the revoked party could reach, and the user is told that revocation does not remove data already copied (threat model R1, R2). The limit is stated to the user at revocation.

### 6.4 Rules

1. A rotation is a Governance_Kernel command. It is audited, with the key identifiers and versions but never the key bytes.
2. The new key is verified usable (a test unwrap and, for DEKs, a test decrypt) before the old key is retired.
3. A rotation that stops midway leaves both key versions valid and resumable. No object is left unreadable.
4. A rotation never reduces the number of verified Replicas or alters a Recovery_Point. It writes new wrapped records and new key-store copies.
5. A rotation of KR or of a master key requires the user to confirm, and, for KR, to hold the new Recovery_Code.

## 7. Recovery and key-recovery validation (Requirement 15.7, 15.9)

### 7.1 Recovery cases

| Situation | What the user has | Recovery |
|---|---|---|
| Forgot the unlock passphrase | Recovery_Code | Open the recovery copy of KX with the recovery KEK, set a new passphrase, rewrap. Vault data is unaffected. |
| Lost one Device | Another enrolled Device, or the Recovery_Code | Enroll a replacement Device. Vault access comes from the unlock passphrase or the Recovery_Code. |
| Lost the Hub or a node | Surviving nodes and the repository | No key is lost, because the Hub and Replica nodes held no KX or KB. New nodes receive KT or KB as the Backup node role requires, from the recovery KEK. |
| Lost the Backup node | Recovery_Code and a repository copy | Rebuild KB from the recovery copy of the key store, then restore. |
| Lost every node and Device, with repository and Recovery_Code | Both | Install on a new Device, enter the Recovery_Code, unwrap the key store copied in the repository, restore. This is the case that a drill must show works. |
| Lost the Recovery_Code but still has an unlocked or enrolled Device | A working Device | Generate a new KR (section 6.2). The user is warned that the old copies of the key store stay readable under the old code until they expire. |
| Lost everything, no Recovery_Code | Nothing that opens the keys | Section 8. |

### 7.2 Key-recovery validation procedure

This is the key side of the Vault key-recovery validation of Requirement 15.7. It also covers backup and Target keys. It is a drill, run on a clean environment that holds no key from the live system.

| Step | Action | Pass condition |
|---|---|---|
| 1. Clean start | Use a Device or a temporary profile that has no keys from the library. | No key of the library is present. |
| 2. Present | The user enters the Recovery_Code. | The code passes the checksum and the verifier (section 5.1). |
| 3. Locate | Read the key-store copy from the repository (and, where used, the off-site copy). | A copy is found, readable and its manifest verifies. |
| 4. Unwrap | Derive the recovery KEK, and unwrap KX, KB and KT. | Each unwraps and each key identifier matches the record. |
| 5. Sample | Decrypt a defined sample of objects: a canary object created for this purpose, and a sample of real Vault and backup objects across the oldest and the newest Recovery_Points. | Each decrypts and its plaintext checksum matches the record. |
| 6. Report | Write the result: the Recovery_Point and key-store version tested, the sample, the time, who ran it. | The result is stored in the audit log. |

States of a key recovery:

| State | Meaning | Allowed claim |
|---|---|---|
| NEVER_RUN | No drill has completed for this key-store version | "Not shown to be recoverable." |
| VALIDATED | Steps 1 to 6 passed for the current key-store version, and a drill is within the Policy interval (A-K08) | "Key material for this backup was shown to recover on that date." |
| STALE | A drill passed earlier, but the key store changed (rotation) or the interval passed | "Last shown to recover on that date. Not shown since the change." |
| FAILED | A step failed | "Not recoverable as configured." The user is told which step and what to fix. |

Rules:

1. The Ecosystem does not report a Vault backup, an encrypted Backup_Repository or an encrypted off-site copy as recoverable unless its key recovery is VALIDATED. Otherwise it reports the state in the table (R15.7, R15.8, INV-034).
2. A Recovery_Point VALIDATED for data (backup-architecture) does not by itself show key recovery. The Ecosystem reports data validation and key-recovery validation separately, and shows a Vault backup as proven recoverable only when both hold.
3. A rotation of KR or of a master key sets the key recovery to STALE until the next drill passes.
4. The drill uses the real Recovery_Code the user holds. A drill that the Ecosystem runs without the code (for example with an escrowed copy) is not a validation.

## 8. Key loss and the user outcome (Requirement 15.9)

### 8.1 Outcome by loss

| What is lost | Effect on the user | Data affected |
|---|---|---|
| One Device | None for the library, provided another Device or the Recovery_Code exists. Local not-yet-ingested content is lost if it has no Protection_Receipt. | None of the stored data |
| The unlock passphrase, Recovery_Code still held | Reset by Recovery_Code | None |
| The Recovery_Code, Devices and passphrase still work | The user can still read everything today. A new Recovery_Code must be made at once. If the Devices are later lost too, see below. | None, until a second loss |
| All Devices lost, Recovery_Code held | Recovery as in section 7.1 | None, if the repository or a Replica survives |
| **The Recovery_Code, the unlock passphrase and every enrolled Device that can unlock** | **Vault media and every encrypted backup, off-site copy and encrypted-Target copy cannot be opened. Nobody can recover them, not the Ecosystem, not a provider, not a support service.** | Vault; the Backup_Repository contents; cloud and passive-Target copies. **Not** the Normal and Hidden data still held in readable form on the user's own Hub and Replica nodes |
| The key store on every copy, with the Recovery_Code | Wrapped DEKs are gone. The objects cannot be decrypted even with KR. | Vault objects and backup objects whose wrapped DEKs existed only in the lost key store |
| Platform secure store wiped on a node (for example a reset) | That node's KB or KT copy is gone. It is rebuilt from the recovery KEK. | None if KR is held |

### 8.2 Disclosure shown before encryption is enabled (M33)

Before the user can turn on Vault, encrypted backup or an encrypted off-site copy, the Ecosystem shows the following, in plain language, and records the user's confirmation:

> Your private and backup data will be encrypted with keys that only you hold. We cannot recover them for you and neither can anyone else. If you lose your Recovery_Code **and** your unlock passphrase **and** every Device that can open the Vault, then your Vault media and all encrypted backups are permanently unreadable. Photos and videos that are kept in normal form on your own devices are not affected. Keep your Recovery_Code in two separate safe places. We will remind you to test it.

The confirmation is part of the enable command. The wording is a design statement and may be edited for clarity, but it must keep these facts: the data affected, that nobody can recover it, and that normal-form data on the user's own nodes stays readable.

### 8.3 What the Ecosystem does to reduce loss

| Measure | Effect |
|---|---|
| Recovery_Code confirmation at setup (section 5.1) | The user has recorded it before encrypted data exists. |
| Key-recovery validation (section 7.2) with reminders | A lost or mistyped code is found while other copies still work. |
| Status in the protection compliance output | "Recoverable if the Recovery_Code is held" is shown with the validation state. INV-025 applies. |
| A warning when only one Device can unlock Vault, and when the last Device that can unlock is about to be revoked | A single point of loss is shown before it occurs. |
| A refusal of the command that revokes or removes the last unlock path without a validated Recovery_Code | Prevents the user from locking themselves out (A-K09). |
| A warning when the Recovery_Code is last validated more than the Policy interval ago | Section 7.2. |

### 8.4 What the Ecosystem does not do

- It does not keep a copy of KR, a master key or an escrow for support.
- It does not offer a "forgot everything" reset that keeps the encrypted data.
- It does not downgrade a lost-key case to plaintext, or silently drop the encrypted backups.
- It does not claim that data that cannot be decrypted is protected. The posture reports it as **unrecoverable**, and a copy that can no longer be decrypted does not count toward the Replica or backup copy count of a Protection_Tier (INV-025).

## 9. Crypto-erasure support (Requirements 27.8, 27.9)

This section is the Key management side of [the purge command](../05-synchronization/deletion-lifecycle-and-purge.md) (section 7). It states what keys must make possible so that the three validity conditions of section 7.2 of that document can be demonstrated.

### 9.1 Scope

- Applies to encrypted content: Vault objects, encrypted backup objects, and encrypted off-site and Target objects.
- Normal data on a node under the volume layer only is not covered. A purge of it removes the bytes. There is no per-asset key to destroy.

### 9.2 Object-to-key map

The key store records, for every encrypted Stored_Object, the identifier of its DEK, the wrapped DEK, and the master key version. Together with the asset-to-object map in the Catalog, it supports the purge's check "the key and every object encrypted by it is referenced only by the asset being purged and its revisions" from recorded references.

| Rule | Reason |
|---|---|
| A DEK belongs to one Stored_Object. | One DEK per object means destroying it affects only that object. |
| Objects of one asset have their own DEKs. A DEK is not shared across assets or albums. | Avoids the shared-key case of purge section 7.2. |
| A Stored_Object referenced by more than one asset (deduplication or derived data) is **not** crypto-erasable. | Purge section 7.2, row 2. The purge falls back to retention (section 7.3 of that document). |
| Deduplication inside an encrypted repository uses a keyed identity (an HMAC of the content with a repository secret), not a plain content hash. | Keeps the repository from confirming the presence of a known file (section 3.3), and keeps one stored copy per distinct object. |

### 9.3 Method

1. **Determine.** The Governance_Kernel asks Key management whether crypto-erasure is possible for each Stored_Object and key of the asset. Key management answers yes only if all of the following hold:
   - The object-to-key map shows exactly one asset family referencing the DEK.
   - Every key-store copy that holds the wrapped DEK can be listed and reached: the live key store, each repository key-store copy still inside its retention window, and each off-site copy.
   - The destruction of the DEK in all of those can be carried out and verified.
2. **Destroy.** Delete the wrapped DEK record from the live key store. Write a new version of each repository and off-site key-store copy that omits the record, and expire the older versions that contain it (their own retention window, section 5.3). The ciphertext is then erased as well, where the method allows.
3. **Verify.** Re-read each key-store copy and confirm the record is absent, confirm that a test decrypt of the object fails, and write the result to the audit log. If any key-store copy that holds the wrapped DEK cannot be verified as gone, crypto-erasure is **not** valid for that object (purge section 7.2, condition 1 and the last row of its table). The purge falls back to retention and tells the user until when the content stays recoverable.
4. **Window.** The older key-store copies that still contain the wrapped DEK remain recoverable until their window ends. The purge disclosure (purge section 7.1, step 3) reports that date. Where the user wants the object unrecoverable sooner, the user may request early expiry of those key-store copies, which is a separate governed command (it affects recovery from older Recovery_Points, so the user is told that).

### 9.4 Limits

- Deleting a record from a flash storage device or a provider store does not guarantee that the bytes cannot be read by physical means (UC-K02). Crypto-erasure is stated as making the content unreadable **through the Ecosystem and through the key store copies it manages**. It is not a forensic-grade claim. The user is told this in the purge disclosure.
- A copy of a wrapped DEK that the Ecosystem does not know about (for example a copy of the key-store file the user made by hand) is outside the check. The disclosure says so.
- Re-wrapping assets that share a key under a new key (purge section 7.2, row 4) is its own governed command and is not performed silently.

## 10. Key handling rules for components

| Rule | Applies to |
|---|---|
| A key lives in memory only as long as the operation needs it, and the memory is cleared after use, as the library supports. | All components |
| A key is never written to a log, an audit entry, a trace, a crash report, the Catalog or the Read_Models. Key **identifiers** may be logged. | All components (M21) |
| A key is not passed to the AI runtime. | AI scheduler, AI runtime (INV-011) |
| A key does not leave its secure store in the clear except into process memory. | All nodes |
| A key export, if offered, is the Recovery_Code only. No other key has an export. | Key management |
| A failed decryption is reported as an integrity or key problem, never as "file not found". A failed AEAD authentication is treated as corruption (INV-013). | Storage, backup, restore |
| Time-limited use: an unlocked Vault key expires on inactivity or lock (M32). | Device |

## 11. Review checks

Negative tests a reviewer can apply to the design now, and a later phase can automate. They are not Fitness_Functions, which are defined in [the Fitness_Functions document](../03-governance/fitness-functions.md).

| ID | Check | Expected result | Links |
|---|---|---|---|
| KM-01 | Inspect the design for a custom algorithm, mode, KDF or file format. | None. Each operation names a standard and a library. | R15.10, M35, TH-28 |
| KM-02 | Search the Catalog, logs, audit entries and crash reports for key bytes. | None found. Identifiers only. | M21 |
| KM-03 | The Hub is asked for KX, KB or KR. | Refused. It holds none. | node-trust NT-01, NT-02 |
| KM-04 | A user attempts to enable Vault or encrypted backup without the loss disclosure and Recovery_Code confirmation. | The command is refused. | M33 |
| KM-05 | A Vault or backup object is written before KR is wrapped into the key store. | Not possible. The write is refused. | section 5.1 |
| KM-06 | A drill is run with the Recovery_Code on a clean Device with one repository copy. | VALIDATED, and the sample decrypts. | M34, R15.7 |
| KM-07 | A Vault backup has no completed drill. | Reported as NEVER_RUN. Not reported as recoverable. | INV-034, R15.8 |
| KM-08 | The key store of a repository is damaged on all copies. | The report says the objects cannot be decrypted. They do not count as a Replica or backup copy. | INV-025 |
| KM-09 | A Device that could unlock Vault is revoked. | Master key rotation is offered for KX, and the user is told that copied data is not withdrawn. | section 6.3, R1 |
| KM-10 | A rotation is stopped midway. | Both key versions still decrypt. No object is unreadable. | section 6.4 |
| KM-11 | A purge targets an object shared by two assets. | Crypto-erasure is not valid. The purge falls back to retention and discloses it. | purge section 7.2 |
| KM-12 | A purge targets an object whose wrapped DEK is in an older key-store copy still in retention. | The disclosure names the date. The object is not reported as unrecoverable before that. | purge section 7.3 |
| KM-13 | The user tries to remove the last unlock path with no validated Recovery_Code. | Refused. | section 8.3 |
| KM-14 | A failed AEAD authentication on read. | Reported as corruption, and a repair from a verified source follows. Not accepted as data. | INV-013, INV-023 |

## 12. Roadmap placement (Requirement 19.5)

Key management is designed in Phase 00 (this document). Foundational key management and encryption are implemented **before or within Phase 03**, and the Vault user experience and advanced security stay in Phase 08. The phase documents in `docs/12-roadmap` are planned and are named here without links until their paths are final.

| Slice | Content | Phase | Why there |
|---|---|---|---|
| Design | This document, the cryptographic choices, the ADR for the library choice | Phase 00 | Design precedes implementation. Phase 00 exit criteria include this document. |
| K1, foundation | Generation, platform secure-store use, KR and the Recovery_Code with confirmation, KB and KT with per-object DEKs from the first write, the key store and its copies, loss disclosure, no-plaintext-fallback rule, the secret handling rules of section 10 | **Before or at the start of the first encrypted copy.** The Interim_Backup of Phase 02 is a backup copy that node-trust section 6.2 requires to be encrypted, so K1 is a Phase 02 gate. If a Phase 02 scope decision defers encrypted Interim_Backup, K1 moves to Phase 03 entry and the Phase 02 Interim_Backup carries a recorded exception under node-trust section 7.3 | Encryption cannot be added to data that is already written without re-encrypting it, and per-asset keys (principle 8) cannot be retrofitted cheaply |
| K2, recovery and rotation | The key-recovery drill with reports, rotation of CR, passphrase, KR and master keys, rewrap, STALE and VALIDATED reporting, and the loss warnings of section 8.3 | Within Phase 03 | Phase 03 delivers versioned backup, restore validation and the disaster recovery baseline. An encrypted backup that cannot be shown to restore does not meet that baseline. K2 is part of the Phase 03 exit criteria for any encrypted Backup_Repository or encrypted off-site copy |
| K3, multi-node | Rotation after node revocation across several nodes, KT per Target on several writers, rewrap propagation | Phase 04 | Needs multi-node replication. It uses the K1 and K2 records |
| K4, Vault UX and advanced | Vault unlock user experience, KX unlock policy UI, optional threshold split of KR, hardware security keys, advanced revocation | Phase 08 | Requirement 19.5 keeps the Vault user experience and advanced security in Phase 08. Phase 08 depends on the Phase 03 groundwork. No Vault data is stored before Phase 08 ships the Vault experience, so K4 is not a dependency for earlier phases |
| Crypto-erasure | Per-object DEKs and the object-to-key map come with K1. The purge key-destruction step and verification come with K2 | K1 and K2 | The purge command depends on these records existing from the first encrypted write |

Dependency check (Requirement 19.4): no phase before Phase 03 needs K2 or later. Phase 02 needs only K1 for an encrypted Interim_Backup. Phase 04 and any off-site or encrypted backup rely on K1 and K2 and need nothing from Phase 04 or later. Phase 08 relies on K1 and K2 and on nothing else from later phases.

Phase exit evidence to be carried into the roadmap documents:

- Phase 00: this document is Approved. The ADR for the cryptographic library selection exists.
- Phase 02 (K1): a test shows that no encrypted object is written before the Recovery_Code is confirmed (KM-05), and that no key bytes appear in logs or the Catalog (KM-02).
- Phase 03 (K2): the drill of section 7.2 passes on a clean Device with the Recovery_Code and a repository copy (KM-06), and an encrypted Backup_Repository without a passed drill is shown as NEVER_RUN (KM-07).

## 13. Open decisions

| # | Decision | Owner | Note |
|---|---|---|---|
| 1 | Cryptographic library per platform (for example a libsodium-based or Tink-based stack, or platform services) | [ADR-026](../11-decisions/ADR-026.md), Proposed, Confidence Low | ADR-026 records research on libsodium, RustCrypto, ring, aws-lc-rs, OpenSSL, BoringSSL and the platform key stores, with criteria, weights, limits and unresolved questions. It selects no library and adopts nothing. The selection waits for a prototype spike and a Reviewer decision, and K1 (section 12) needs it settled first. Section 3.2 still fixes standards, not libraries. UC-K03 stays Unverified. |
| 2 | Whether the unlock passphrase may be replaced by a platform biometric or device-bound key | Privacy_Class document | Section 4.1 keeps a passphrase-derived KEK as the portable path. A device-bound unlock may be added as another wrapped copy of KX. |
| 3 | Whether K1 is a Phase 02 gate or Phase 03 entry | Roadmap task | Section 12. The recommendation is Phase 02, given node-trust section 6.2. |
| 4 | Key-store retention window and drill interval values | Policy defaults | A-K07 and A-K08 are starting points. |
| 5 | Optional threshold split of KR | Phase 08 | Not needed for the baseline. |

## 14. Assumptions and unverified claims

### 14.1 Assumptions

| ID | Assumption | Confidence | Used in |
|---|---|---|---|
| A-K01 | AES-256-GCM is the default AEAD where hardware AES is present, and (X)ChaCha20-Poly1305 elsewhere. Either is acceptable. The ADR picks the library and the default. | Medium | Section 3.2 |
| A-K02 | Argon2id cost parameters are set to what the weakest supported Device can complete in an acceptable unlock time, and stored with the wrapped record so they can be raised. | Low | Section 3.2 |
| A-K03 | Ed25519 and X25519 are used for KI. ECDSA P-256 is accepted where a platform secure store supports only that. | Medium | Section 3.2 |
| A-K04 | A node with no secret store at all is refused the roles that hold KB or KT. | Medium | Section 4.3 |
| A-K05 | A published Recovery_Code encoding with a checksum exists and is usable (for example grouped Base32, or a standard word list). | Medium | Section 5.1 |
| A-K06 | The verifier stored for the Recovery_Code is a value that confirms an entered code and cannot be used to derive KR (for example a hash of a labelled HKDF output). | Medium | Section 5.1 |
| A-K07 | Key-store copies have their own retention window, shorter than that of the Recovery_Points they accompany, with a starting value of 30 days. The value is not from a Research_Source. | Low | Sections 5.3, 9.3 |
| A-K08 | The drill interval is a Policy value, with a starting value of 90 days for a Vault or encrypted backup. | Low | Section 7.2 |
| A-K09 | The Ecosystem can detect the last unlock path (a count of enrolled Devices holding a wrapped KX plus a validated Recovery_Code). | Medium | Section 8.3 |

### 14.2 Unverified claims, provisional identifiers for registration

| ID | Claim | Dependent section |
|---|---|---|
| UC-K01 | Every supported platform offers a secure store that holds non-exportable keys, and the Ecosystem software can use it (relates to UC-N03 of node-trust). | Sections 3.2, 4.2 |
| UC-K02 | Deleting a record on flash storage or at a cloud provider cannot be relied on to remove all physical copies. | Section 9.4 |
| UC-K03 | A maintained library with the required standards (AEAD streaming, Argon2id, HKDF, Ed25519, X25519) exists for every target platform. | Sections 3.1, 13 |

Register A-Knn in the [assumptions log](../10-validation/assumptions-log.md) and UC-Knn in the [unverified-claims index](../10-validation/unverified-claims-index.md) when those files are next consolidated (task 13.8). This task does not edit them.

## 15. Residual risks specific to this document

- **Total key loss is permanent for encrypted data.** The design does not remove this. It shows the outcome before enabling encryption, forces a Recovery_Code confirmation and runs drills (threat model TH-26).
- **A leaked Recovery_Code opens the key store.** An attacker who holds both the Recovery_Code and a repository copy can decrypt backups and Vault. Rotation of KR (section 6.2) limits the window after the leak is known.
- **Revocation does not withdraw data already copied.** Master key rotation protects new and rewrapped records, not what an attacker already holds (R1, R2).
- **Crypto-erasure is not forensic erasure** (section 9.4).
- **Passphrase strength.** The unlock passphrase is user-chosen. A weak one is open to offline guessing by anyone who holds the wrapped KX. Argon2id raises the cost and does not remove the risk. The Ecosystem advises a strong passphrase and does not check against a breach list without the user's consent.

## 16. Traceability

| Requirement | Where addressed |
|---|---|
| 15.9 generation | Section 4.2 |
| 15.9 storage | Sections 4.3, 10 |
| 15.9 rotation | Section 6 |
| 15.9 backup | Section 5 |
| 15.9 recovery | Section 7 |
| 15.9 loss and the user outcome | Section 8 |
| 15.10 vetted standard cryptography, no custom algorithm | Section 3, principle 1, check KM-01 |
| 15.6, 15.7 independent recovery keys and key-recovery validation (key side) | Sections 5.2, 7.2 |
| 19.5 roadmap placement | Section 12 |
| 27.8, 27.9 crypto-erasure support | Section 9 |
| Threat model M19, M21, M33, M34, M35; TH-26, TH-27, TH-28 | Sections 3, 4, 7, 8 |
| Node trust items pending key management | Section 6.3 |
