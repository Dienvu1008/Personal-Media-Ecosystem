# Threat Model

| Field | Value |
|---|---|
| Title | Threat Model |
| Status | Draft |
| Version | 0.1.1 |
| Last updated | 2026-11-30 |
| Linked requirements | [R15](../../.kiro/specs/personal-media-ecosystem/requirements.md) (15.1; supports 15.2, 15.3, 15.5, 15.6, 15.9, 15.11, 15.12) |

## 1. Purpose and scope

This document is the threat model for the Personal Media Ecosystem Blueprint. It names the assets worth protecting, the actors who can harm them, the trust boundaries where control changes hands, the threats at each boundary, the mitigations the design provides and the risks that remain.

The document sits in `03-governance` because Requirement 15.1 and [CONVENTIONS.md](../CONVENTIONS.md) place the threat model there. The detailed security designs live in `08-security`. They are planned and are named here without links until their paths are final:

- node trust and data protection (`docs/08-security`, R15.3, R15.12),
- Privacy_Class and Vault (R15.4 to R15.8),
- key management (R15.9, R15.10),
- Device identity, pairing and revocation (R15.2, R15.11).

This model states the threats those documents must answer. It does not repeat their designs.

Scope: the documentation-phase design. No implementation exists, so every mitigation is a design commitment, not a tested control. Statements about effectiveness are Assumptions until a Fitness_Function or test shows otherwise (see [engineering rule ER-25](../02-architecture/engineering-rules.md)).

Out of scope: nation-state adversaries, hardware side channels, compromise of the user's operating system vendor, and a user who deliberately destroys their own data. Section 8 lists these as accepted residual risks.

Related documents:

- [System context](../02-architecture/context.md)
- [Operating modes and role assignment](../02-architecture/operating-modes.md)
- [Subsystem separation and boundary contracts](../02-architecture/subsystem-separation.md)
- [Domain model](../02-architecture/domain-model.md)
- [Governance Kernel and Commit Gates](./governance-kernel.md)
- [Engineering rules](../02-architecture/engineering-rules.md)

## 2. Assets

Each asset has an identifier used in later sections. "Property" is the security property that matters most: C is confidentiality, I is integrity, A is availability.

| ID | Asset | Description | Property | Why it matters |
|---|---|---|---|---|
| A1 | Originals | The unmodified media files (photos, videos, RAW, sidecars) as ingested | I, A, C | Irreplaceable. Loss or silent change cannot be undone (INV-001, ER-09). |
| A2 | Vault and Hidden media | Originals and derived data in the Hidden and Vault Privacy_Classes | C, I | Exposure is the main privacy harm. Vault has its own key custody. |
| A3 | Catalog | Authoritative metadata: Media_Asset, Media_Revision, Replica records, Tombstones, user-confirmed metadata | I, A | Without it, media cannot be interpreted or restored. Corruption can hide or delete data. |
| A4 | Keys | Encryption keys, Vault keys, backup keys and their recovery material | C, A | Loss makes Vault and encrypted backups unrecoverable. Theft defeats encryption. |
| A5 | Credentials | Device credentials, session tokens, pairing secrets, Storage_Target credentials, cloud credentials | C, I | Give access to every other asset. |
| A6 | Backup repositories and Recovery_Points | Independent backup data, manifests and Protection_Receipts | I, A | The last line of defence. They must survive compromise of the live system (INV-007, INV-027). |
| A7 | Governance state | Policy, Authority_Epoch, authority leases, Invariants_Spec, audit log | I | Controls who may write and delete. Tampering changes every decision. |
| A8 | Derived data | Thumbnails, embeddings, face and contact data, AI results, Read_Models | C, I | Can leak private content even when Originals are protected. Rebuildable, but sensitive. |
| A9 | Location and personal metadata | EXIF location, timestamps, people and contact links | C | Reveals home address, routines and relationships. |

## 3. Actors

| ID | Actor | Capability | Intent | Starting trust |
|---|---|---|---|---|
| T1 | Legitimate user | Full control of own Devices and nodes | Benign. Makes mistakes (wrong delete, lost keys, wrong Policy). | Trusted, but fallible |
| T2 | Malicious Device holder | Physical possession of a lost, stolen or borrowed Device. May hold an unlocked session. | Read private media, reach the Hub, replay stored credentials. | Untrusted once reported lost |
| T3 | Ransomware | Code running as the user or as a node service. Encrypts or deletes everything it can write to. | Destroy or hold data to ransom. | Untrusted |
| T4 | Compromised Hub | Attacker with code execution on the Hub, or a Hub with a software defect | Read the Catalog, push false state, delete replicas, steal credentials. | Untrusted after compromise |
| T5 | Network attacker | Observes, injects or replays traffic on the LAN, remote path or path to cloud | Eavesdrop, impersonate a node, downgrade protection, replay a sync session. | Untrusted |
| T6 | Insider with physical access to a node | Household member, visitor or repair person with hands on a Storage_Node or Storage_Target | Copy disks, plug in media, reset a NAS, read unencrypted data at rest. | Untrusted for data, trusted for presence |
| T7 | Malicious or faulty cloud provider | Operator of the cloud target, or a breach of it | Read stored objects, delete or alter them, withhold them. | Untrusted for confidentiality, partly trusted for availability |
| T8 | Faulty or adversarial AI component | Model or runtime that produces wrong, stale or manipulated output | Overwrite user metadata, leak Vault content, produce poisoned results from crafted media. | Untrusted. It has no authority (ER-07). |
| T9 | Malicious media file | A crafted image or video that attacks a parser | Code execution or resource exhaustion in a decoder or indexer. | Untrusted input |

## 4. Trust boundaries

A trust boundary is a place where data or control crosses between components that do not trust each other equally. The four boundaries from the design are B1 to B4. B5 to B8 are added because the design places data and control across them as well.

| ID | Boundary | What crosses it | Trust change |
|---|---|---|---|
| B1 | Device <-> Hub | Sync manifests, media chunks, Ingest_Receipts, Protection_Receipts, pairing and session messages | A Device may be lost or compromised. The Hub must authenticate every Device and verify every transfer. |
| B2 | Hub <-> Storage_Node | Replica writes, verification requests, authority leases, Authority_Epoch | A node may be stale, faulty or compromised. Writes are accepted only under a current epoch (INV-021, INV-022). |
| B3 | Node <-> Storage_Target | Object bytes, manifests, target credentials | A passive Storage_Target runs no Ecosystem software. It cannot enforce policy and must be treated as holding only ciphertext or low-sensitivity data where possible. |
| B4 | Local <-> cloud | Encrypted backup objects, cloud credentials, restore reads | The provider is outside user control. Only encrypted data crosses for Vault and encrypted backups. |
| B5 | Backup domain <-> live domain | Backup writes, restore requests, backup credentials | A compromised live system must not be able to delete or rewrite backups (INV-007, INV-015, INV-027). |
| B6 | Deterministic core <-> AI runtime | Proposals in, provenance-tagged results out | AI output is untrusted input. The Governance_Kernel decides (ER-07, INV-003, INV-009). |
| B7 | Application <-> media parsers | Original bytes into decoders, indexers and thumbnailers | File content is untrusted input (T9). |
| B8 | User <-> Vault | Unlock action, secondary credential | Crossing it exposes Vault material to ordinary components for the unlocked period. |

```mermaid
flowchart LR
    subgraph User domain
        DEV[Device]
        USER[User]
    end
    subgraph Live domain
        HUB[Hub]
        NODE[Storage_Node]
        TGT[Passive Storage_Target]
        AI[AI runtime]
        PARSE[Media parsers]
    end
    subgraph Backup domain
        BK[Backup node / repository]
    end
    CLOUD[(Cloud target)]

    DEV -- B1 --> HUB
    HUB -- B2 --> NODE
    NODE -- B3 --> TGT
    HUB -- B6 --> AI
    HUB -- B7 --> PARSE
    HUB -- B5 --> BK
    BK -- B4 --> CLOUD
    USER -- B8 --> HUB
```

## 5. Threats

Threats use the STRIDE categories: S spoofing, T tampering, R repudiation, I information disclosure, D denial of service, E elevation of privilege. "Data loss" is added as a category because the Blueprint's main promise is preservation. The threats are grouped by boundary. Each row names the actor, the assets at risk and the mitigation identifiers from section 6.

Likelihood and impact are Assumptions. They use Low, Medium and High and come from reasoning about a household deployment. No measurement supports them (see [assumptions log](../10-validation/assumptions-log.md)).

| ID | Boundary | STRIDE | Threat | Actor | Assets | Likelihood | Impact | Mitigations |
|---|---|---|---|---|---|---|---|---|
| TH-01 | B1 | S | An unpaired or fake Device pretends to be a known Device and uploads or downloads media | T2, T5 | A1, A5 | Medium | High | M01, M02 |
| TH-02 | B1 | I | A lost or stolen Device with a live session reads media or reaches the Hub | T2 | A1, A2, A5 | High | High | M03, M04, M05 |
| TH-03 | B1 | E | A revoked Device that was offline at revocation reconnects and starts a session | T2 | A1, A5 | Medium | High | M03, M06 |
| TH-04 | B1 | T | A network attacker replays or alters a sync session so a replica is committed from partial or forged data | T5 | A1, A3 | Medium | High | M07, M08 |
| TH-05 | B1 | D, data loss | A Device deletes its local copy before the Hub holds a verified copy, then the upload fails | T1 | A1 | Medium | High | M09 |
| TH-06 | B1 | I | Traffic on a LAN or remote path is read in transit | T5 | A1, A2, A9 | Medium | Medium | M07 |
| TH-07 | B2 | E, T | A stale primary rejoins and overwrites newer state, or two nodes both accept writes | T1, T4 | A1, A3, A7 | Medium | High | M10, M11 |
| TH-08 | B2 | T, data loss | A failing node, or repair from a corrupt source, causes deletion or spread of bad replicas | T1, T4 | A1 | Medium | High | M12, M13 |
| TH-09 | B2 | I | A Replica node or Backup node reads data its class does not need, including Vault data | T4 | A2 | Low | High | M14, M15 |
| TH-10 | B3 | I | An insider or thief removes a disk or NAS and reads data at rest | T6 | A1, A2, A9 | Medium | High | M16 |
| TH-11 | B3 | T | A passive Storage_Target is modified out of band and the change is not detected | T6, T3 | A1, A6 | Low | High | M12, M17 |
| TH-12 | B3 | E | A NAS or Target is treated as having authority because it holds the data | T1 | A3, A7 | Medium | Medium | M10 |
| TH-13 | B4 | I | The cloud provider reads or scans backed-up media | T7 | A1, A2, A9 | Medium | High | M18, M19 |
| TH-14 | B4 | T, D | The cloud provider alters, deletes or withholds backup objects | T7 | A6 | Low | High | M12, M20 |
| TH-15 | B4 | I | Cloud or target credentials leak from a node and give access to backups | T4, T5 | A5, A6 | Medium | High | M21, M22 |
| TH-16 | B5 | D, data loss | Ransomware on the live system encrypts or deletes data, and sync or replication carries the damage into backups | T3 | A1, A3, A6 | High | High | M20, M22, M23 |
| TH-17 | B5 | T | A damaged or incomplete backup replaces the last verified Recovery_Point | T3, T4 | A6 | Medium | High | M12, M24 |
| TH-18 | B5 | R | Deletion or restore actions cannot be traced to a cause | T1, T4 | A3, A7 | Medium | Medium | M25 |
| TH-19 | B6 | T | AI output overwrites user-confirmed metadata, or a stale result overwrites a newer revision | T8 | A3 | Medium | Medium | M26 |
| TH-20 | B6 | I | Vault or Hidden media, or their derived data, enters the normal AI pipeline or an external AI service | T8, T4 | A2, A8, A9 | Medium | High | M27, M28 |
| TH-21 | B6 | I | Face and contact data is built up or shared without the user's knowledge | T8 | A8, A9 | Medium | Medium | M28 |
| TH-22 | B7 | E, D | A crafted media file exploits a decoder or exhausts resources | T9 | A1, A3 | Medium | High | M29 |
| TH-23 | B7 | T | An indexer, thumbnailer or editor rewrites an Original | T8, T9, T1 | A1 | Low | High | M30 |
| TH-24 | Hidden/Vault surfaces | I | Hidden or Vault media leaks into the gallery, search, timeline, map view, AI pipeline or an unencrypted backup | T1, T4 | A2, A9 | Medium | High | M27, M31 |
| TH-25 | B8 | I | An unlocked Vault session stays open on an unattended Device | T2 | A2 | Medium | High | M32 |
| TH-26 | Keys | data loss | The user loses all key material, so Vault and encrypted backups cannot be decrypted | T1 | A2, A4, A6 | Medium | High | M33, M34 |
| TH-27 | Keys | I | Keys are stored next to the data they protect, or leak from a Hub | T4, T6 | A4 | Medium | High | M19, M21 |
| TH-28 | Keys | T | A custom or weak cryptographic scheme fails | T5 | A2, A6 | Low | High | M35 |
| TH-29 | Governance | E | Policy is changed to assign two writers or to weaken protection, by an attacker or by mistake | T1, T4 | A7, A1 | Medium | High | M10, M25, M36 |
| TH-30 | Governance | T | The audit log or Invariants_Spec is edited to hide an action or disable a check | T4 | A7 | Low | High | M25, M37 |
| TH-31 | Governance | D | A node reports healthy capacity or a healthy replica when it is not, so protection is falsely reported | T1, T4 | A1, A6 | Medium | Medium | M12, M38 |
| TH-32 | Whole system | data loss | Disaster (fire, theft, flood) takes all local copies | T1 | A1, A3, A6 | Low | High | M18, M39 |

## 6. Mitigations

Each mitigation names the control, the enforcing component and the Invariant or rule it relies on. "Enforcing component" is a design role, not a built module. Where the detailed design is in a planned document, the row says so.

| ID | Mitigation | Enforcing component | Relies on | Threats |
|---|---|---|---|---|
| M01 | Pairing authenticates a new Device by an out-of-band step controlled by the user. The Hub grants trust only after it. | Identity and pairing (planned `08-security` document) | INV-004 | TH-01 |
| M02 | Every request carries a Device credential. The Hub refuses unauthenticated requests to protected resources. | Hub access control | INV-004 | TH-01 |
| M03 | Revocation is recorded in the Hub. From that moment the Hub refuses new sessions and drops live ones. | Governance_Kernel, Hub | INV-010, Property 19 | TH-02, TH-03 |
| M04 | Device-held credentials are bound to the Device and kept in the platform secure store where one exists. | Device client | Platform Assumption | TH-02 |
| M05 | Vault and Hidden content needs a separate unlock. A Device session alone does not expose it. | Privacy_Class enforcement | INV-005, INV-011 | TH-02 |
| M06 | Revocation is enforced at the Hub and at every node, not by the Device. An offline Device is refused when it next connects, and any change it submits is rejected. Nodes learn of revocation through authority records, and a node beyond its Maximum_Offline_Period must reconcile first. | Hub, Storage_Node | INV-010, INV-030 | TH-03 |
| M07 | All network paths use vetted, standard transport protection with mutual authentication where both ends are Ecosystem nodes. No custom protocol cryptography. | Networking layer | ER-22 | TH-04, TH-06 |
| M08 | Transfers carry stable operation identifiers and checksums. Partial transfers are never committed as valid replicas. Retries do not create duplicates. | Sync and ingest | INV-006, INV-008 | TH-04 |
| M09 | A Device deletes its local copy only after a valid Protection_Receipt for that revision. | Ingest Commit_Gate, Device client | INV-029 | TH-05 |
| M10 | Write authority comes only from an explicit authority transition. A NAS or Target holds no inherent authority. A Policy that gives one Authority_Domain two writers is rejected. | Governance_Kernel | INV-019, INV-021, [operating modes](../02-architecture/operating-modes.md) | TH-07, TH-12, TH-29 |
| M11 | Nodes reject writes whose Authority_Epoch is lower than the highest seen. A stale primary cannot overwrite a promoted node. | Storage_Node | INV-021 (receiver-side epoch check, AM-06), INV-022 | TH-07 |
| M12 | A replica is healthy only after integrity verification. A corrupted replica is never a recovery source. Repair uses a verified source. Periodic verification detects out-of-band change. | Storage and verification | INV-013, INV-018, INV-023, ER-16 | TH-08, TH-11, TH-14, TH-17, TH-31 |
| M13 | Failure of one node never triggers deletion of verified replicas on others. | Replication | INV-014 | TH-08 |
| M14 | Each node class is limited to the reads, writes and decrypts its role needs. Replica and Backup nodes decrypt Normal media only. | Node trust model (planned `08-security` document), design summary | INV-004 | TH-09 |
| M15 | Vault keys are held apart from node-class keys, so a node that can read Normal media cannot read Vault data. | Key management (planned) | INV-033 | TH-09 |
| M16 | Data at rest is protected per node class. Passive Targets and removable disks hold encrypted data where the class policy requires it. Gaps are reported, not hidden. | Node trust and data protection (planned) | R15.12 | TH-10 |
| M17 | Manifests and checksums are kept apart from the Target, so a change on the Target is detected on the next verification. | Backup and verification | INV-018 | TH-11 |
| M18 | Off-site copy exists for critical data. Cloud backup is a separate copy, not the only copy. | Backup policy | ER-15 | TH-13, TH-32 |
| M19 | Cloud and encrypted backups are encrypted on the client before upload with vetted libraries. The provider never holds plaintext keys. | Backup, key management | INV-033, ER-22 | TH-13, TH-27 |
| M20 | Backup is independent of sync. Sync deletions do not reach backup. Backups keep recoverable versions and use immutable or versioned storage where the target supports it. | Backup subsystem | INV-007, INV-015, INV-020, ER-17 | TH-14, TH-16 |
| M21 | Secrets are not stored in the Catalog or logs. Credentials use the platform secret store, are scoped to least privilege and are rotatable. | All components | Key management (planned) | TH-15, TH-27 |
| M22 | Backup credentials are separate from live-system credentials. A backup repository cannot be deleted with ordinary sync permissions. | Backup subsystem | INV-027 | TH-15, TH-16 |
| M23 | Recovery_Points are checked by restore validation. A Recovery_Point is trusted only when VALIDATED. | Recovery validation | INV-024, ER-21 | TH-16 |
| M24 | A damaged or incomplete snapshot never replaces the previous verified Recovery_Point. | Backup run state machine | INV-028 | TH-17 |
| M25 | Every Commit_Gate writes an audit entry to an append-only, tamper-evident log. Rejections are recorded as well. The MVP does not anchor the log externally, so an attacker with full control of the Hub can still rewrite it (see R4). | [Governance_Kernel](./governance-kernel.md) | R16.9, R16.10 | TH-18, TH-29, TH-30 |
| M26 | AI output is a proposal. It cannot override user-confirmed metadata, and a stale result is rejected by revision. | Governance_Kernel | INV-003, INV-009, ER-07 | TH-19 |
| M27 | Hidden and Vault media are excluded from ordinary gallery, search, timeline, map and AI. One negative test per surface is defined. | Privacy_Class enforcement | INV-005, INV-011 | TH-20, TH-24 |
| M28 | AI use of face and contact data follows the AI document's privacy rules. Vault content never goes to an unprotected AI pipeline or to an external service. | AI architecture (planned `09-ai` document) | INV-011 | TH-20, TH-21 |
| M29 | Parsers run with least privilege, with input size and time limits, and failures quarantine the file instead of crashing the service. | Media processing | Design Assumption | TH-22 |
| M30 | Originals are immutable after ingest. Indexers and editors write derived data or new Media_Revisions only. | Domain_Core | INV-001, ER-09 | TH-23 |
| M31 | No plaintext Vault backup. Vault backup happens only through an explicitly configured encrypted backup policy, and the Ecosystem reports when Vault backup is disabled or incomplete. | Backup policy, Privacy_Class enforcement | INV-033, R15.6, R15.8 | TH-24 |
| M32 | Vault unlock expires after inactivity and on Device lock. Unlock is an explicit user action. | Privacy_Class enforcement | R15.4 | TH-25 |
| M33 | Key management defines generation, storage, rotation, backup, recovery and loss. It states the outcome of total key loss to the user before they enable encryption. | Key management (planned) | R15.9 | TH-26 |
| M34 | Vault recovery keys are protected independently. A key-recovery validation procedure runs on Vault backups, and the Ecosystem does not claim recoverability when decryption material cannot be recovered. | Key management, recovery validation | R15.7, INV-034 | TH-26 |
| M35 | Only vetted, standard cryptographic libraries and protocols are used. | All components | ER-22, R15.10 | TH-28 |
| M36 | A change to Policy passes the Policy stage of the Governance_Kernel and is checked against Invariants before it takes effect. | Governance_Kernel | [pipeline](./governance-kernel.md) | TH-29 |
| M37 | Invariants_Spec changes need Reviewer approval and an amendment-log entry. | Review process | [amendment log](../10-validation/amendment-log.md) | TH-30 |
| M38 | A node must not advertise healthy capacity when storage health is unknown or critical. Protection is reported as full only when the policy is met. | Storage health, reporting | INV-025, INV-026 | TH-31 |
| M39 | Disaster-recovery scenarios and restore tests show that data returns from the off-site copy. | Recovery test plan (planned) | ER-21, ER-25 | TH-32 |

## 7. Threat coverage by trust boundary

Every boundary has at least one threat, and every threat has at least one mitigation. This table makes gaps visible.

| Boundary | Threats | Main mitigations | Residual risks |
|---|---|---|---|
| B1 Device <-> Hub | TH-01 to TH-06 | M01 to M09 | R1, R2, R5 |
| B2 Hub <-> Storage_Node | TH-07 to TH-09 | M10 to M15 | R4, R6 |
| B3 Node <-> Storage_Target | TH-10 to TH-12 | M10, M12, M16, M17 | R3, R6 |
| B4 Local <-> cloud | TH-13 to TH-15 | M12, M18 to M22 | R7 |
| B5 Backup domain <-> live domain | TH-16 to TH-18 | M20, M22 to M25 | R4, R8 |
| B6 Core <-> AI runtime | TH-19 to TH-21 | M26 to M28 | R9 |
| B7 Application <-> parsers | TH-22, TH-23 | M29, M30 | R10 |
| B8 User <-> Vault | TH-24 to TH-26 | M27, M31 to M34 | R1, R11 |
| Keys and governance | TH-27 to TH-32 | M19, M21, M25, M35 to M39 | R4, R11 |

## 8. Residual risks

A residual risk is a risk that remains after the mitigations. Each has an owner role, an acceptance condition and a way to revisit it. Ratings are Assumptions.

| ID | Residual risk | Threats | Remaining likelihood | Remaining impact | Why it remains | Accepted when | Revisit trigger |
|---|---|---|---|---|---|---|---|
| R1 | An attacker with an unlocked Device and its screen lock defeated can see what that Device shows, including an open Vault session | TH-02, TH-25 | Low | Medium | The Device is trusted while unlocked. Auto-lock reduces the window but cannot remove it. | The user is told that revocation does not remove data already copied or seen. | A platform offers a stronger Device-binding mechanism. |
| R2 | Revocation of an offline Device takes effect for that Device only when it next contacts a node. Data already on the Device stays readable there. | TH-02, TH-03 | Medium | Medium | The Ecosystem cannot reach an offline Device. It controls only what the Device can do against the Hub and nodes. | The user is told this, and local Device storage encryption is the platform's. | A remote-wipe design is added. |
| R3 | A passive Storage_Target that cannot encrypt or enforce anything may hold readable data at rest | TH-10, TH-11 | Medium | Medium | Passive Targets run no Ecosystem software. | The Blueprint reports at-rest protection per Target and the user accepts plaintext Normal media on a trusted local Target. Vault never goes there in plaintext. | A Target class gains client-side encryption. |
| R4 | An attacker with full control of the Hub can alter the audit log and Catalog, and can use credentials held by the Hub, until detected | TH-07, TH-17, TH-29, TH-30 | Low | High | The MVP audit log is tamper-evident but not anchored outside the Hub. A compromised Hub is a root of trust for live operations. | Independent backups, separate backup credentials and restore validation limit damage to the live domain. | External log anchoring is added. |
| R5 | A network attacker can block or delay sync (denial of service) | TH-04, TH-06 | Medium | Low | Availability of the network path cannot be guaranteed. Data is not lost, because the Device keeps its copy until a Protection_Receipt. | Delay is acceptable. | Sync availability targets are defined. |
| R6 | A hardware or firmware fault, or silent corruption, may exist before the next verification cycle | TH-08, TH-11 | Medium | Medium | Verification is periodic. Detection time depends on the schedule. | The verification interval and detection time are stated in the Fitness_Functions and recovery plan. | Verification schedule changes. |
| R7 | A cloud provider can see object sizes, counts, timing and access patterns, and can withhold data | TH-13, TH-14 | Medium | Low to Medium | Encryption hides content, not traffic shape. | The user accepts metadata exposure for the cloud copy. | A provider or option with better guarantees is evaluated. |
| R8 | Ransomware that stays dormant longer than backup retention may overwrite every retained version | TH-16 | Low | High | Retention is finite. Versions older than the window are gone. | Retention is set per Protection_Tier and reviewed. Restore validation detects bad Recovery_Points early. | Retention policy changes. |
| R9 | AI models can leak or infer sensitive information from Normal media, and an AI proposal can look right but be wrong | TH-19, TH-20, TH-21 | Medium | Low | AI has no authority, but the user may accept a wrong proposal. | User confirmation is required, and Vault is excluded. | Face or contact features are enabled. |
| R10 | A zero-day in a third-party decoder can run code in the parser's privilege level before an update arrives | TH-22 | Low | High | Parser libraries are third-party. Sandboxing limits but does not remove the impact. | Parsers run with least privilege and updates are applied. | A new decoder class is added. |
| R11 | Total loss of keys makes Vault and encrypted-backup data unrecoverable, by design | TH-26 | Medium | High | No escrow exists, because escrow would weaken confidentiality. | The user is told the outcome before enabling encryption, and recovery-key backup is offered and validated. | A recovery option with a better trade-off is found. |
| R12 | Natural disasters or theft that affect every copy, if the user declines an off-site copy | TH-32 | Low | High | Off-site backup is a user choice. | The Ecosystem reports the protection level honestly and does not claim disaster protection without an off-site copy (ER-15). | The user enables an off-site target. |

## 9. Assumptions and validation

| ID | Assumption | Confidence | How to verify |
|---|---|---|---|
| TM-A1 | The household threat profile is mainly lost devices, ransomware, operator error and disk loss. Targeted attacks are rare. | Medium | Review against incident reports in the research documents. |
| TM-A2 | Likelihood and impact ratings are judgments, not measurements. | Low | Revisit after the first implementation phase with real telemetry and test results. |
| TM-A3 | Platform secure stores exist on every Device platform in scope. | Medium | Platform capability matrix in `01-research`. |
| TM-A4 | Parsers can be isolated enough to limit a decoder exploit. | Low | A design spike or benchmark in a later phase. |

How to review this document:

- Each threat names at least one mitigation, and each mitigation lists at least one threat.
- Each mitigation that relies on an Invariant uses an identifier from INV-001 to INV-034 as defined in the requirements appendix. The Invariant catalog is a separate document.
- Each residual risk has an accepted-when condition and a revisit trigger.
- The planned `08-security` documents must each cover the threats and mitigations they are named for. When they are written, add links in section 1 and check that no threat is left without a design owner.

## 10. Traceability

| Requirement | Where addressed |
|---|---|
| 15.1 assets | Section 2 |
| 15.1 actors | Section 3 |
| 15.1 trust boundaries | Section 4 |
| 15.1 threats | Section 5 |
| 15.1 mitigations | Section 6 |
| 15.1 residual risks | Section 8 |
