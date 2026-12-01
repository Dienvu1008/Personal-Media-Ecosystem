# Node Trust and Data Protection

| Field | Value |
|---|---|
| Title | Node Trust and Data Protection |
| Status | Draft |
| Version | 0.1.1 |
| Last updated | 2026-11-30 |
| Linked requirements | [R15](../../.kiro/specs/personal-media-ecosystem/requirements.md) (15.3, 15.12; supports 15.2, 15.6, 15.10, 15.11) |

## 1. Scope and reading rules

This document is the node trust model. For each node class it states what the class may read, write and decrypt (Requirement 15.3), and it defines data-at-rest and data-in-transit protection for every node class and every network path (Requirement 15.12).

It builds on:

- [Threat model](../03-governance/threat-model.md): assets A1 to A9, actors T1 to T9, boundaries B1 to B8, threats TH-xx and mitigations M14, M15, M16, M07, M19, M21 and M22, which this document makes concrete.
- [Node and Device lifecycle](../06-storage/node-device-lifecycle.md): enrollment steps and the items it marks **Pending node trust model**. Section 11 answers each of them.
- [Storage architecture](../06-storage/storage-architecture.md): node roles (section 2), Capability_Descriptor (section 3), the Protection_Tier table rows 10 and 14 (section 6.2) and recorded exceptions (section 7.4).
- [Operating modes](../02-architecture/operating-modes.md), [failover](../06-storage/failover.md) and [device synchronization and ingestion](../05-synchronization/device-sync-and-ingestion.md).

Out of scope here, and owned by planned documents in `docs/08-security` that are named without links until their paths are final:

- Privacy_Class and Vault rules (Requirement 15.4 to 15.8): visibility, unlock policy and the exact encryption scope of Hidden and Vault.
- Key management (Requirement 15.9, 15.10): generation, rotation, backup, recovery and loss. This document only says which node class holds which key class.
- Device identity, pairing and revocation (Requirement 15.2, 15.11): the authentication ceremony and the revocation protocol.

Conventions:

- Every value that is a design choice without a Research_Source is an **Assumption** `A-Nnn` with a confidence level (section 12). Statements about third-party protocol or product behavior that no Research_Source confirms are **Unverified** with a provisional identifier `UC-Nnn` (section 12).
- Only vetted, standard cryptographic protocols and libraries are named. No custom algorithm is defined (Requirement 15.10, ER-22). Algorithm and parameter choices belong to the key management document.
- This document is design only. It states required behavior, not code.

## 2. Principles

1. **Deny by default.** A node holds only the scopes its Policy roles need. A scope that is not granted is refused (INV-004).
2. **Role, not device type.** Trust follows the node class and the Policy roles of the node. A NAS or a Storage_Target gains no read, write, decrypt or authority scope from what it is (operating-modes, storage-architecture section 2).
3. **Every receiver enforces.** A node checks the scope of each incoming request against its own record of the caller. It does not rely on the caller to stay in scope.
4. **Keys follow the least-trusted copy.** The more copies of data a class holds, or the less the class can enforce, the less it may decrypt. Ciphertext replication is preferred over trusting a node with a key (M14, M15).
5. **Protect before leaving.** Data is protected when it leaves a trust boundary, not at the receiver. Cloud and passive-target copies are encrypted by the writing node before transfer.
6. **Gaps are reported.** A node that does not meet its at-rest requirement is shown as such in the protection posture (section 7). It is never reported as protected.
7. **Co-location merges trust.** One host that serves several classes holds the union of their scopes and is treated as the weakest of them for the compromise analysis (section 9).

## 3. Node classes

Requirement 15.3 names five classes. Two further roles from storage architecture, Gateway and Witness, and the AI runtime are not classes. They are role overlays on a node (section 4.6).

| Class | Definition | Runs Ecosystem software | Typical hardware |
|---|---|---|---|
| Hub | Coordinates indexing and synchronization for Devices, stages ingest, issues Ingest_Receipt and Protection_Receipt. Authority only if Policy also makes it an authority holder. | Yes | PC, NAS, server |
| Replica node | A Storage_Node that holds verified Replicas, verifies and scrubs them, and reports health. | Yes | PC, NAS, server |
| Backup node | A Storage_Node that hosts a Backup_Repository under its own credentials (Backup_Repository host role). | Yes | PC, NAS, server, external-disk host |
| Passive Storage_Target | An endpoint without Ecosystem software: network share, object-store bucket, external disk. Non-fenceable unless stated otherwise and verified. | No | NAS share, S3-compatible bucket, USB disk |
| Device | A client of the Hub or authority node: phone, tablet, laptop, desktop. Never a Storage_Node, a lease holder or an authority (failover section 12). | Yes | Android, iOS, Windows, macOS, Linux |

Mode A has one Device and no network node. The Device then also holds the library locally, and its at-rest rules in section 6.5 apply to all of it.

## 4. What each class may read, write and decrypt (Requirement 15.3)

### 4.1 Vocabulary

Data classes that scopes refer to:

| Code | Data class | Notes |
|---|---|---|
| N | Normal and Hidden media Originals and Media_Revisions | Hidden follows Normal for node-level scopes. Its visibility rules are in the Privacy_Class document. |
| V | Vault media and Vault-derived data | Held as ciphertext outside an unlocked Device (A-N04). |
| C | Catalog, including EXIF location and people links (A9) | Vault assets appear in the Catalog with the minimum plaintext fields only (A-N05). |
| D | Derived data: thumbnails, embeddings, AI results, Read_Models | Derived from V is itself V. |
| B | Backup data: Recovery_Points, manifests, Protection_Receipts | Always held encrypted (section 6). |
| G | Governance state: Policy, Authority_Epoch, leases, audit log | |
| K | Key material and credentials (A4, A5) | See the key classes in section 4.2. |

Operations:

- **Read**: obtain the bytes or records of the data class in readable form for the node's own processing or to serve a request.
- **Write**: create or change stored data of the class on the node, within an Authority_Domain the node holds or as a Replica copy it was assigned.
- **Decrypt**: hold a key that turns ciphertext of the class into plaintext. A node can hold and move ciphertext without decrypting it. Moving ciphertext is not decryption, and a node that only moves ciphertext is not given the key.

### 4.2 Key classes

Key lifecycle is defined by key management. This table only fixes the classes so the matrices below can name them.

| Key class | Protects | Held in plaintext by |
|---|---|---|
| KI, identity key pair | Authenticates one node or Device. The private key never leaves the owner (lifecycle section 4.1, step 2). | The owner only |
| KS, session keys | One transport session. Derived per session. | The two endpoints, in memory |
| KV, volume key | The node's own disk or volume at rest (platform full-volume encryption). | The node's operating system, sealed to the node's secure store where one exists |
| KB, backup key | A Backup_Repository's contents, encrypted before they reach the repository host or an off-site copy. | The backup domain (Backup node and backup run), never the live domain (INV-027, M22) |
| KT, target key | Object-level encryption of Normal data and Catalog copies written to a passive Storage_Target or cloud. | The nodes that write to or read from that Target |
| KX, Vault key | Vault media and Vault-derived data. | An unlocked Device only (A-N04) |
| KR, recovery material | Rebuilds KX and KB after loss. | Offline or user-held, independent of every node (R15.6, R15.7) |
| CR, target credentials | Access to a share, bucket or cloud account. This is access, not decryption. | The nodes that write to that Target, scoped per Target |

### 4.3 Matrix of read, write and decrypt scopes

R is read, W is write, D is decrypt. "-" means no scope. "ct" means ciphertext only: the class may store, move, checksum and serve it, and may not decrypt it.

| Class | N Normal | V Vault | C Catalog | D Derived | B Backup | G Governance | K Keys held |
|---|---|---|---|---|---|---|---|
| **Hub** | R, W (staging and ingest commit; Replica copies as assigned). D with KV and KT. | R, W ct. No D. | R. W only as Catalog authority holder. | R, W for Normal-derived. Vault-derived ct only. | R request status and Protection_Receipts. No W or delete to any repository. No D. | R. W only as authority holder under Kernel commands. | KI, KS, KV, KT, CR for live-domain Targets. Never KB, KX or KR. |
| **Replica node** | R, W for assigned Replicas only. D with KV and, for Targets it writes, KT. | R, W ct for assigned Replicas. No D. | R, W for Catalog copies it is assigned (catalog replication). Not authoritative unless Policy says so. | R, W for assigned copies. | - | R lease and epoch records. W only its own health reports, unless authority holder. | KI, KS, KV, KT, CR for its Targets. Never KB, KX or KR. |
| **Backup node** | Reads only through the backup read credential, within the backup policy scope. No W. | R ct through the same credential. No D. | R through the same credential. No W to the live Catalog. | R only if the backup policy includes it. | R, W, and retention delete for the repositories it hosts, under their credentials. D with KB, for validation and restore. | R the Policy and retention rules it enforces. W its own run records. | KI, KS, KV, KB, CR for its off-site Target. Never KX, never a live-domain write credential. |
| **Passive Storage_Target** | Holds bytes written by a node. Reads and writes only what the CR it was given allows. No D. | Holds ct only. | Holds Catalog snapshots only as KT-encrypted objects. | Holds only if written by a node. | Holds ct only. | None. It enforces nothing and holds no Policy. | None. It holds no key. It issues CR to its users. |
| **Device** | R, W of its own captures and of the content the user permits. Uploads through ingest. D with KV, the platform store. | R, W ct. D with KX only while unlocked (section 4.5). | R a projection for its scopes. W only proposals and operations that the Hub commits. | R, W caches and projections (device-sync section 7). | None. | R its own Policy and session state. No W. Holds no lease. | KI, KS, KV, the platform store. KX only while unlocked. Never KB or KT. |

### 4.4 What each class must not do

These refusals are the negative checks of section 10.

| Class | Must refuse |
|---|---|
| Hub | Hold or request KX or KB. Write, rewrite or delete in any Backup_Repository. Present Vault plaintext to ordinary components, the AI pipeline or an external service (INV-005, INV-011). |
| Replica node | Decrypt V. Read B. Accept a write below the highest Authority_Epoch it has seen (INV-021). Delete a verified Replica on another node (INV-014). Gain authority without an explicit transition (INV-019). |
| Backup node | Accept any write, delete or retention change over a credential from the live domain (INV-027, INV-015). Hold KX. Return Vault plaintext. |
| Passive Storage_Target | Nothing is enforced here. The writing node must not rely on the Target for any refusal, and must not hand it a key (section 6.4). |
| Device | Hold a lease or authority. Hold KB or KT. Open a session after revocation (INV-010). Keep Vault plaintext after lock or after the unlock expires. |

### 4.5 Device and Vault

- A Device encrypts Vault media with KX before upload. The Hub and every node store and replicate only ciphertext (A-N04). The ingest Commit_Gate verifies the checksum of the ciphertext object. The plaintext checksum is recorded in the encrypted Vault metadata and verified by the Device when it decrypts. A Vault Protection_Receipt therefore proves that the ciphertext is stored and verified, and does not prove that the key material can still decrypt it. The key-recovery validation of Requirement 15.7 covers the second part.
- KX exists only on a Device after an explicit unlock. Unlock expires on inactivity and on Device lock (M32). Decrypted Vault bytes live in memory, or in a cache encrypted under a key that is dropped on lock. They are not written to a plain Device-local cache (device-sync section 7).
- A desktop that is both a Device and a Hub host runs the Device role in a separate user process. The Hub role on the same host does not receive KX. The combination is shown in the posture record (section 7) as a co-located host.

### 4.6 Role overlays

| Overlay | Read | Write | Decrypt | Rule |
|---|---|---|---|---|
| Gateway | Sees what it fronts. Because nodes encrypt before writing to a Target (section 6.4), it sees ciphertext. | Writes to the Target with CR. Rejects stale-epoch writes (storage architecture section 3.1). | None. It holds no content key. | A Gateway placed in front of plaintext Normal data on a trusted LAN is a declared exception under section 7.3. It is not placed in front of Vault plaintext. |
| Witness | None. It stores no media and no Catalog content. | Its own vote and lease records. | None | Holds KI and the epoch and lease state only. Compromise of a Witness cannot expose media. |
| AI runtime | Reads Normal Originals and derived input that the AI document allows, read-only. | Writes proposals only. The Kernel decides (ER-07). | KV of its host only. Never KX. | An external AI service is never given V (INV-011). Other limits are in the AI document. |

## 5. Network paths and boundaries

Every path crosses one of the boundaries B1 to B8 of the threat model. Path identifiers `P1` to `P10` are used in the rest of the document.

```mermaid
flowchart LR
    DEV[Device]
    HUB[Hub]
    REP[Replica node]
    BK[Backup node]
    GW[Gateway]
    TGT[Passive Target]
    CLOUD[(Cloud target)]
    WIT[Witness]
    AI[AI runtime]
    DEV -- "P1 LAN / P2 remote" --> HUB
    HUB -- P3 --> REP
    HUB -- "P4 read-only" --> BK
    HUB -- P5 --> GW
    REP -- P5 --> TGT
    GW -- P5 --> TGT
    BK -- P6 --> CLOUD
    HUB -- P7 --> WIT
    HUB -- P8 --> AI
    DEV -. "P9 out-of-band pairing" .-> HUB
    TGT -. "P10 physical transport" .-> BK
```

| Path | Boundary | Description | Ends |
|---|---|---|---|
| P1 | B1 | Device to Hub on the local network | Both Ecosystem software |
| P2 | B1 | Device to Hub from outside the local network | Both Ecosystem software, possibly through an overlay network or relay |
| P3 | B2 | Hub to Replica node, and node to node: replication, repair, verification, lease and epoch messages | Both Ecosystem software |
| P4 | B5 | Backup run: read of live data by the Backup node, status and receipts back | Both Ecosystem software, separate credentials |
| P5 | B3 | Node or Gateway to a passive Storage_Target on the local network (SMB, NFS, S3-compatible) | One end third-party |
| P6 | B4 | Local node to cloud Storage_Target | One end third-party, over the internet |
| P7 | B2 | Voting and lease traffic to a Witness | Both Ecosystem software, possibly on another site |
| P8 | B6 | Core to AI runtime, local process or separate node | Both Ecosystem software, or a local process boundary |
| P9 | B1 | Pairing and enrollment confirmation: one-time token and key fingerprint, compared by the user | User-mediated |
| P10 | B3, B5 | Physical movement of a disk or other media | None. At-rest rules only |

## 6. Data at rest (Requirement 15.12)

### 6.1 Two layers

| Layer | What it is | Used on |
|---|---|---|
| Volume layer | Platform full-volume or file-system encryption of the node's own storage (KV): BitLocker, FileVault, LUKS or an equivalent, and on mobile the platform's file protection. | Every node and Device that runs on an operating system with the feature. |
| Object layer | Encryption of Ecosystem objects by the writing node before they are stored (KT, KB, KX). | Backup repositories, off-site and cloud copies, copies on passive Storage_Targets, and all Vault data. |

The volume layer protects a powered-off or removed disk (T6, TH-10). It does not protect against code running on the live host. The object layer protects data on a host or provider that the writer does not trust to hold plaintext. The two layers are not alternatives for a Target that is outside the writer's control: there the object layer is required whenever protection is required.

### 6.2 Requirement per Protection_Tier

Row 10 of the tier table sets the requirement per Protection_Tier. This table states how each requirement is met per place data is held. A requirement applies to a node by the highest tier of any asset it holds.

| Place | Standard | Important | Critical |
|---|---|---|---|
| Node disk, node can be removed from the site | Volume layer recommended | Volume layer required | Volume layer required |
| Node disk, declared physically fixed and secured | Recommended | Recommended | Required |
| Backup_Repository, including Interim_Backup | Object layer (KB) required | Required | Required |
| Off-site or cloud copy | Object layer required, before upload | Required | Required, before the data reaches any cloud Storage_Target |
| Copy on a passive Storage_Target (local) | Object layer recommended. Plaintext Normal data may be accepted by declared exception (section 7.3). | Object layer required | Object layer required |
| Vault data, any place | Object layer (KX) required, independent of tier | Same | Same |
| Keys and credentials | Platform secret store, any tier (section 6.3) | Same | Same |

Interpretation notes:

- Row 10 does not say whether an Interim_Backup is a Backup_Repository. This document treats every backup copy, including an unversioned external-disk Interim_Backup, as one, because the copy leaves the live host's physical control. If the Reviewer reads row 10 more narrowly, the Standard cell for Interim_Backup becomes "recommended".
- A node is treated as removable from the site unless the user declares it physically fixed and secured (A-N03). The default is the stricter reading, because a household NAS or desktop can be carried away.
- Vault encryption is a Privacy_Class rule and does not depend on tier (storage architecture section 6.3, rule 3).

### 6.3 Per node class

| Class | Data held at rest | Protection | Notes |
|---|---|---|---|
| Hub | N, C, D, G, ingest staging, caches, logs | Volume layer per section 6.2. Vault staging holds ciphertext only. Staging is removed after commit and verification. | The audit log is tamper-evident (R16.9). It holds no media bytes and no secrets. It is protected like C, because it reveals activity. |
| Replica node | Replica copies of N, V ct, C copies | Volume layer per section 6.2. V ct is already protected by KX. | A Catalog copy is held at the highest class of the data it describes (A9). |
| Backup node | B in repositories, hosted off-site copies | Object layer (KB) always. Volume layer per section 6.2 on top. | Vault objects in B are KX ciphertext inside the KB layer. The repository host holds no KX. Details are in the backup architecture document. |
| Passive Storage_Target | Whatever nodes write | Object layer applied by the writer where section 6.2 requires it. The Target is not trusted to protect anything. | Object names on a Target or cloud are derived with a key so that the provider cannot test whether two names refer to equal files (A-N06). |
| Device | Local library or cache, pending-edit buffer, credentials, KX only while unlocked | Platform file protection and the secret store (A-N07). Credentials and KI in the platform secure store, hardware-backed where available (TM-A3). | Device storage encryption is the platform's. The Ecosystem reports its absence when the platform exposes it (R2, threat model). |

Rules for all classes:

1. A key or credential is never written to the Catalog, a log, a crash report or an unprotected configuration file (M21).
2. Caches, staging areas, thumbnails of Vault content, swap and temporary exports follow the rule of the data class they were made from. A derived copy of V is V.
3. The export layout readable without the Ecosystem software (R30.5) is written under a user-chosen protection. The Ecosystem states whether an export is encrypted and does not claim an unencrypted export protects Vault data.

### 6.4 Passive Storage_Targets and removable media

1. The writing node encrypts at the object layer, then writes. The Target never receives KT, KB or KX. Its credential CR gives access to bytes only.
2. A CR is scoped per Target and per node, to the least privilege the Target supports. A Backup CR is held only in the backup domain, and it is not the credential the live domain uses (M22). Whether a given share or provider can issue a write-only or append-only credential is **Unverified** (UC-N04).
3. The writer keeps its own manifests and checksums apart from the Target, so a change on the Target is detected at the next verification (M17).
4. A disk that is unplugged and carried (P10) is protected only by section 6.2. A removable disk with a Backup_Repository or Interim_Backup is encrypted at the object layer, so the disk is not a plaintext copy of the library.
5. A non-fenceable Target is never the sole authoritative destination. Protection of the data on it does not change that rule.

### 6.5 Mode A

With one Device and no node, the Device holds the library. The volume layer of the platform and the secret store apply. Vault data is KX ciphertext on the Device. If the user adds a Backup_Repository or an Interim_Backup, section 6.2 applies to it at once. The protection posture shows the library as single-copy and unreplicated, as the tier table requires.

## 7. Protection posture and reporting gaps

### 7.1 The record

Each node and Device keeps a protection posture record. It extends the failure-domain declaration of storage architecture section 7 and uses the same Declared and Verified claim states. Only Verified claims count toward a protection decision, as for failure-domain claims.

| Field | Values |
|---|---|
| Class | Hub, Replica node, Backup node, Passive Storage_Target, Device, with overlays |
| Co-located classes | Other classes on the same host, if any |
| Removable from the site | Yes (default) or Declared fixed and secured |
| Volume layer | On, Off, Unknown, with status Declared or Verified and the evidence |
| Object layer in use | Which of KT, KB, KX apply, per place |
| Secret store | Hardware-backed, software, none, Unknown |
| Channels | Per path: encrypted and mutually authenticated, encrypted only, or not encrypted |
| Highest tier held | Standard, Important or Critical |
| Result | Meets requirement, Below requirement, Excepted, Unknown |

### 7.2 Rules

1. A node reports its volume-layer status. Where the platform does not expose it, the claim is Declared and the result is Unknown. Unknown is not Meets.
2. A node whose result is Below requirement is reported as such in the protection compliance output. It is not reported as fully protected (INV-025).
3. A node that uses an unencrypted channel for any path in section 5 is refused. This is not configurable off (tier-table row 14).
4. Posture is re-evaluated at enrollment, when the declaration changes, and at the scrub cadence of row 12.

### 7.3 Exceptions

An at-rest exception uses the record of storage architecture section 7.4 and the limits of tier-table row 18:

| Tier | Exception allowed for the at-rest requirement |
|---|---|
| Standard | Yes, expiring within 90 days or at review. |
| Important | Yes for the row 10 requirement, expiring within 60 days. |
| Critical | No for the node-disk requirement. The row 10 requirement is not an excepted row. |

An exception never applies to Vault data, to keys and credentials, or to an off-site or cloud copy. These stay required. While an exception is active, the report names the node, the data and the residual risk.

## 8. Data in transit (Requirement 15.12)

### 8.1 Requirements for every path

1. **Encrypted and authenticated.** Every network path in section 5 is encrypted. Both ends authenticate where both are Ecosystem software (P1 to P4, P7, P8). There is no plaintext fallback and no setting that turns it off (tier-table row 14).
2. **Standard protocols only.** Transport uses TLS 1.3 with mutual authentication between Ecosystem nodes (A-N01). Identity keys KI recorded and fingerprint-confirmed at enrollment are the trust anchors. No public certificate authority decides who may join. The certificate format and revocation propagation are defined in the identity document.
3. **Authenticate, then authorize.** A connection that authenticates still needs a scope for each request (principle 3). Authentication of the channel does not grant data access.
4. **No downgrade.** A node rejects a peer that offers a weaker protocol, an older version or no authentication. A rejected attempt is logged with the peer identity.
5. **Replay and partial data.** Transfers carry stable operation identifiers and checksums, and a partial transfer is never committed (M08, INV-006, INV-008). Transport security is not relied on for this.
6. **Revocation applies to the channel.** A revoked identity (INV-010) is refused at the handshake by the Hub and by every node once the revocation reaches it (A-L02 of the lifecycle document).
7. **Traffic shape is not hidden.** Sizes, timing and endpoints remain visible to an observer of a path. This is accepted residual risk R7 for the cloud and R5 for the network.

### 8.2 Protection per path

| Path | Channel protection | Authentication | Content protection beyond the channel | Notes |
|---|---|---|---|---|
| P1 Device to Hub, LAN | TLS 1.3 (A-N01) | Mutual. Device credential bound to KI. Short-lived access tokens (A-N08). | Vault bytes are KX ciphertext before they enter the channel. | A Device that cannot present a valid KI is refused (INV-004). |
| P2 Device to Hub, remote | Same as P1, always end to end between Device and Hub | Same as P1 | Same as P1 | See section 8.3. |
| P3 Hub and nodes | TLS 1.3 | Mutual between nodes, by pinned KI | Vault is ciphertext. Epoch and lease messages carry the Authority_Epoch. | A node rejects a stale-epoch write (INV-021). |
| P4 Backup read and receipts | TLS 1.3 | Mutual. The Backup node uses a read-only credential for the live domain. The live domain holds no credential that writes to the repository. | Data enters the repository already encrypted under KB. | The two credentials differ (M22, INV-027). |
| P5 Node or Gateway to a local passive Target | SMB 3 with encryption, NFS with Kerberos privacy, or HTTPS for S3-compatible services, where the Target supports it (UC-N01, UC-N02). Where it does not, the object layer carries all protection and the posture shows the channel as encrypted only at the object layer. | CR scoped per Target. The Target does not authenticate the writer's identity beyond CR. | Object layer (KT, KB, KX) as required by section 6.2. | A plain NFS or SMB path without channel encryption is used only for ciphertext and only on a path that the user declares physically controlled. |
| P6 Local to cloud | HTTPS with TLS 1.2 or later (A-N02) | Provider credentials CR, scoped to the bucket and to the least privilege the provider offers (UC-N04). Never the account root credential. | Client-side object-layer encryption before upload, always, at every tier. The provider never holds a key (M19). | A leak of CR gives access to ciphertext only. |
| P7 Witness | TLS 1.3 | Mutual | None. A Witness holds no content. | Messages carry epoch and lease data only. |
| P8 Core to AI runtime | Local process: OS isolation and permissions. Separate node: P3 rules. | Mutual if a separate node | Vault is not sent (INV-011). | An external AI service is a different trust zone and is not covered here. |
| P9 Pairing | The token and fingerprint travel over the P1 channel. The user compares the fingerprint on both screens. | User confirmation | Not applicable | Lifecycle section 4.1, steps 1 to 4. |
| P10 Physical transport | Not applicable | Not applicable | Section 6.2. The disk holds ciphertext for backup and Vault. | Loss of the disk is a data-at-rest event. |

### 8.3 Remote access (P2)

A Hub reachable from outside the home or office is the largest exposure of the live domain (T5). The Blueprint does not pick a product. It states constraints that any option must meet.

| Option | Reach | Constraint |
|---|---|---|
| Overlay network or VPN | Device reaches the Hub as if on the LAN | The channel of P1 still applies inside it. A VPN does not replace mutual authentication at the application layer. |
| Direct exposure of the Hub port | Device reaches the Hub over the internet | Allowed only with the P1 channel, mutual authentication, request rate limits and no unauthenticated endpoint. The user is told this widens the attack surface. |
| Relay by a third party | Device and Hub connect to a relay | The relay forwards the end-to-end TLS stream and cannot terminate it. If a relay terminates the stream, it counts as a node of unknown class and is refused. |

The default is no inbound exposure. Remote access is off until the user enables one of the options (A-N09). All options are Assumptions about choice, and a deployment records which one it uses. No option changes the scopes of the Device.

### 8.4 Co-located classes and loopback

1. Two classes on one host talk over a local interface using the same authentication as a network path, or over operating-system IPC restricted to the service account. The scope rules of section 4.3 apply to each class separately.
2. A host that serves the Hub and a Backup node and shares administrative credentials is labelled not ransomware-resilient (Requirement 12.4, storage architecture section 2, rule 2).

## 9. Compromise analysis and blast radius

This section shows what an attacker obtains from one compromised class. It tests the matrix of section 4.3 against the threats of the threat model.

### 9.1 Single class

| Compromised | Readable by the attacker | Writable | Decryptable | What stays protected | Threats |
|---|---|---|---|---|---|
| Hub, live | N, C, D, V ciphertext, live-domain CR | Staging, Catalog if authority holder, Replicas through P3 | N through KV and KT. Not V, not B. | Vault plaintext, all backups, the history in the repository | TH-07, TH-09, TH-15, TH-20 |
| Replica node | Its copies of N, C and V ciphertext, its CR | Its copies and its health reports | Its N copies | Vault plaintext, backups, copies on other nodes | TH-08, TH-09 |
| Backup node | B ciphertext and KB, read access to live data through its read credential | The repositories it hosts | B | Vault plaintext, live-domain data beyond the read scope, KX | TH-16, TH-17 |
| Passive Target | Whatever it holds | Whatever the CR allows | Nothing, because it holds no key | Content that was object-layer encrypted | TH-10, TH-11, TH-13, TH-14 |
| Device | What its scopes expose, and Vault plaintext while unlocked | Proposals and its own captures | N through the platform store, V while unlocked | The rest of the library. Other Devices. Backups. | TH-02, TH-03, TH-25 |

### 9.2 What an attacker with full control of the Hub cannot obtain

The live Hub holds neither KX nor KB, so it cannot decrypt Vault data or any backup. It holds no credential that can delete or rewrite a Backup_Repository. This limits damage from the Hub compromise of residual risk R4 to the live domain. It does not remove R4: the Hub can still alter the Catalog and audit log, and see Normal data.

### 9.3 Combined classes

A host that holds several classes gives the attacker the union of the rows above. A single machine acting as Hub, Replica node and Backup node holds KB with a live write path, so the backup is no longer independent of the Hub. The posture record flags this (section 7.1), and the protection compliance output counts the backup copy as non-independent for the 3-2-1-1-0 elements where independence matters.

## 10. Review checks

Each check is a negative test that a reviewer can apply to the design now and that a later phase can automate. They are not Fitness_Functions, which are defined in [the Fitness_Functions document](../03-governance/fitness-functions.md).

| ID | Check | Expected result | Links |
|---|---|---|---|
| NT-01 | A Replica node is asked to supply a Vault key or to decrypt a V object. | Refused. It holds no KX. | INV-011, M15 |
| NT-02 | The Hub is asked to write, delete or change retention in a Backup_Repository. | Refused. It holds no write credential for it. | INV-027, M22 |
| NT-03 | A Backup node receives a delete request using a live-domain credential. | Refused and audited. | INV-015, INV-007 |
| NT-04 | A passive Storage_Target is inspected for keys. | None found. It holds only ciphertext and the manifests are elsewhere. | M17 |
| NT-05 | A node enrolls and presents no valid KI, or one that the user did not confirm by fingerprint. | Rejected before any scope is granted. | INV-004, lifecycle section 4.1 |
| NT-06 | A peer offers a connection without encryption, with one-way authentication or with a weaker version. | Refused and logged. | tier-table row 14 |
| NT-07 | A Device presents a revoked KI. | Handshake refused by the Hub and by each node that has the revocation. | INV-010 |
| NT-08 | A Device is locked, or the Vault unlock expires. | KX is dropped and no Vault plaintext remains in a Device cache. | M32 |
| NT-09 | A cloud copy is read with the provider's own tools. | Only ciphertext and opaque object names are visible. | M19, A-N06 |
| NT-10 | A node that holds Important data has its volume layer off and no exception. | Posture Below requirement. The node is not reported as fully protected. | INV-025 |
| NT-11 | A node writes a Catalog copy, key or credential to a log or the Catalog. | Not found. | M21 |
| NT-12 | A host holds Hub and Backup node roles with shared credentials. | Labelled not ransomware-resilient. | Requirement 12.4 |

## 11. Answers to items pending this document

The lifecycle document marks these items as **Pending node trust model**. This is where each is settled.

| Lifecycle item | Answer here |
|---|---|
| Node classes and trust scopes (section 1, section 4) | Sections 3 and 4.3. |
| Authentication method for a new node (section 4) | Mutual TLS 1.3 with pinned identity keys and a fingerprint confirmed by the user (section 8.1). The ceremony details are in the identity document. |
| Scope granted at enrollment, step 8 (section 4.1) | The cells of section 4.3 for the node's class, limited to the assigned roles. A scope outside the class is not granted. |
| Device scope, no Vault decrypt by default (section 6.1) | Section 4.3 and 4.5. A Device decrypts V only after an explicit unlock. |
| Keys to rotate on node or Device revocation (sections 3.4 and 6.2) | Section 4.3 gives the keys each class holds. The revocation of a class lists those key classes for rotation: KS and CR in every case, KV only if the disk is lost, KT for a Replica node or Hub that held it, KB for a Backup node, and KX for a Device that held it unlocked. The rotation procedure is in key management. |
| Whether data on a stolen node stays protected (section 3.4, point 5) | Yes where the volume layer was on and the node was powered off, and for V and B in all cases. Normal data on a node without the volume layer is exposed, and the posture record shows that before the loss. |

## 12. Assumptions and unverified claims

### 12.1 Assumptions

| ID | Assumption | Confidence | Used in |
|---|---|---|---|
| A-N01 | Ecosystem-to-Ecosystem channels use TLS 1.3 with mutual authentication, anchored on pinned identity keys. | Medium | Sections 8.1, 8.2 |
| A-N02 | Cloud endpoints are reached over HTTPS with TLS 1.2 or later. | Medium | Section 8.2 |
| A-N03 | A node is treated as removable from the site unless the user declares it physically fixed and secured. | Medium | Sections 6.2, 7.1 |
| A-N04 | Vault data is encrypted on the Device with KX before upload. No node holds KX. To be confirmed by the Privacy_Class document. | Medium | Sections 4.3, 4.5 |
| A-N05 | A Vault asset's Catalog entry holds only the minimum plaintext fields: identifier, ciphertext checksum, size, Protection_Tier and class marker. Other metadata is inside the encrypted Vault record. To be confirmed by the Privacy_Class document. | Low | Section 4.1 |
| A-N06 | Object names on passive Targets and cloud are derived with a key, not from the plain content hash. | Low | Sections 6.3, 8.2 |
| A-N07 | Android, iOS, Windows, macOS and Linux each offer platform file protection and a secret store, and Ecosystem software can read their status. | Medium (TM-A3) | Sections 6.3, 7.2 |
| A-N08 | Device access tokens are short-lived (1 hour) and bound to the Device's KI. The value is a starting point. | Low | Section 8.2 |
| A-N09 | Remote access to the Hub is off by default. | Medium | Section 8.3 |

### 12.2 Unverified claims, provisional identifiers for registration

| ID | Claim | Dependent section |
|---|---|---|
| UC-N01 | A NAS or share used as a Storage_Target supports SMB 3 encryption. | Section 8.2, P5 |
| UC-N02 | A NAS or share used as a Storage_Target supports NFS with Kerberos privacy. | Section 8.2, P5 |
| UC-N03 | Each Device platform exposes hardware-backed secret storage to the Ecosystem software. | Sections 6.3, 7 |
| UC-N04 | A share or cloud provider can issue write-only or append-only credentials scoped to one bucket or path. | Section 6.4 |

Register A-Nnn in the [assumptions log](../10-validation/assumptions-log.md) and UC-Nnn in the [unverified-claims index](../10-validation/unverified-claims-index.md) when those files are next consolidated (task 13.8). This task does not edit them.

## 13. Residual risks specific to this document

- A Replica node or Hub that has the volume layer off holds plaintext Normal data. This is accepted for Standard data by a recorded exception and is reported (threat model R3).
- A passive Target on an unencrypted channel carries only ciphertext, so an eavesdropper learns object sizes and timing, not content (R7).
- A Hub compromise exposes Normal data and the Catalog (R4).
- A Device compromised while Vault is unlocked exposes the Vault data that it can decrypt (R1).

## 14. Traceability

| Requirement | Where addressed |
|---|---|
| 15.3 what each node class may read, write and decrypt | Sections 3, 4 and 9 |
| 15.12 data at rest for every node class | Section 6 and section 7 |
| 15.12 data in transit for every network path | Sections 5 and 8 |
| 15.10 standard cryptography only | Sections 1, 8.1 |
| Threat model M07, M14, M15, M16, M19, M21, M22 | Sections 4, 6, 8 |

