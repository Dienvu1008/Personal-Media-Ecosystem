# Device Identity, Pairing and Revocation

| Field | Value |
|---|---|
| Title | Device Identity, Pairing and Revocation |
| Status | Draft |
| Version | 0.1.1 |
| Last updated | 2026-11-30 |
| Linked requirements | [R15](../../.kiro/specs/personal-media-ecosystem/requirements.md) (15.2, 15.11), [R29](../../.kiro/specs/personal-media-ecosystem/requirements.md) (29.1, 29.2) |

## 1. Scope and reading rules

This document defines how a Device proves who it is, how a new Device is paired, how a lost Device is removed, and how a new Storage_Node is authenticated and what trust it receives. It answers the items that [node trust](./node-trust.md) leaves to "the identity document": the credential format, the registry, and how revocation propagates.

It builds on:

- [Node trust and data protection](./node-trust.md): node classes (section 3), scopes (section 4.3), key classes KI, KS, KV, KB, KT, KX, KR and CR (section 4.2), path P9 (section 5), mutual TLS 1.3 with pinned identity keys (section 8.1), review check NT-05 and NT-07, and the key classes rotated on revocation (section 11).
- [Node and Device lifecycle](../06-storage/node-device-lifecycle.md): node and Device states and commands (sections 2, 3, 6), the node enrollment steps (section 4.1), `RevokeNodeCommand` (section 3.4), `EnrollDeviceCommand` and `RevokeDeviceCommand` (sections 6.1, 6.2), and assumptions A-L01 and A-L02.
- [Device synchronization and ingestion](../05-synchronization/device-sync-and-ingestion.md): sync sessions and checkpoints (sections 1.3, 1.4), stable operation identifiers and Maximum_Offline_Period handling (sections 2, 8).
- [Offline operation, versioning and migration](../05-synchronization/offline-versioning-migration.md): capabilities of a Device with no reachable Hub.
- [Failover](../06-storage/failover.md): Devices are clients and never hold a lease or authority; Authority_Epoch rules.
- INV-004 (unauthorized Devices have no access) and INV-010 (a revoked Device gets no new session) in the [invariant catalog](../03-governance/invariant-catalog.md).

Out of scope, owned by planned documents in `docs/08-security` that are named without links until their paths are final: key generation, rotation and recovery procedures (key management), and Vault unlock and encryption scope (Privacy_Class and Vault).

Conventions:

- Values that are design choices without a Research_Source are **Assumptions** `A-Inn` with a confidence level (section 11). Statements about third-party platform behavior that no Research_Source confirms are **Unverified** `UC-Inn` (section 11).
- Only vetted, standard protocols are named. No custom cryptographic algorithm is defined (Requirement 15.10). Algorithm and parameter choices belong to key management.
- A command named here is a Governance_Kernel command and passes the pipeline stages command, policy, decision, execution, verification, commit and audit. A rejected command is also audited.
- This document is design only. It states required behavior, not code.

## 2. Principles

1. **Identity is a key, not a name or an address.** A Device is who its identity key pair (KI) says it is. A name, a network address or a hardware type grants nothing.
2. **Trust is granted by a person, in person.** A Device is trusted only after the user starts pairing on a trusted node and confirms a fingerprint on both screens. No Device joins by discovery alone (INV-004).
3. **Revocation is a state, not a message.** A Device is revoked when the Hub records it. Revocation takes effect whether or not the Device can be reached. Nothing in this design requires the lost Device to receive anything.
4. **Fail closed.** Where a node cannot tell whether a Device is revoked, it refuses the session.
5. **Revocation removes access, not data.** Committed data on the Hub and on every node stays (INV-014). Revocation stops the Device from reading, writing and syncing.
6. **A revoked identity never returns.** The same hardware pairs again as a new Device with a new key pair.
7. **No trust by reuse.** A Device or node that was Revoked, Rejected or Decommissioned has no claim on the old identity, scopes or tokens.

## 3. Device identity

### 3.1 Identity key and credential

| Item | Definition |
|---|---|
| Identity key KI | A key pair generated on the Device at pairing, with the private key kept in the platform secret store, hardware-backed where available (node trust section 6.3, A-N07, UC-N03). The private key never leaves the Device (lifecycle section 4.1, step 2). |
| Device identifier | A stable identifier assigned by the Hub at pairing. It is not derived from hardware serial numbers or network addresses. |
| Fingerprint | A digest of the KI public key, shown to the user as a short grouped string and as a code the user can compare. It is the value the user confirms in pairing. |
| Device credential | The KI public key in a self-signed X.509 certificate presented in the TLS 1.3 handshake (A-I01). The Hub does not trust the certificate because of who signed it. It trusts it because its fingerprint matches a Device registry entry that the user confirmed. No public certificate authority is involved (node trust section 8.1). |
| Credential validity | The registry entry carries a validity period that the Hub renews at each successful session (A-I03). A node other than the Hub refuses an expired credential. |
| Access token | A short-lived token issued per session and bound to the Device identifier, the KI fingerprint and the session identifier (A-N08). A stolen token is useless without the KI key and is useless after expiry or revocation. |

### 3.2 Device registry

The Device registry is part of governance state (node trust data class G). It is written only by the authority holder under Kernel commands. A node that serves Devices holds a copy of it and applies the Authority_Epoch rules of failover. A registry entry has these fields.

| Field | Content |
|---|---|
| Device identifier | As above. |
| Display name | A user label. Not used for any trust decision. |
| KI fingerprint and public key | The pinned identity. |
| State | Enrolling, Active, Revoked or Rejected (lifecycle section 6). |
| Scopes | Granted read and sync scopes, derived from the Device role under node trust section 4.3. |
| Maximum_Offline_Period | Per Device value from the deletion lifecycle document. |
| Paired at, paired by | Time, and the actor that approved the pairing. |
| Credential validity | Expiry time of the current credential. |
| Last session | Time of the last session and the last confirmed checkpoint. |
| Revocation record | For a Revoked Device: time, actor, stated reason (lost, stolen, suspected compromise, retired), list-version number (section 6.3), and the Vault exposure flag (section 6.6). |

The registry keeps Revoked entries permanently. A revoked fingerprint is never removed from the list.

### 3.3 Who may pair and revoke

Pairing and revocation are administrative actions. They need an authorized actor, and the Policy stage checks it for each command.

| Actor | May issue pairing tokens | May revoke a Device |
|---|---|---|
| Owner at the Hub's local administration interface | Yes | Yes |
| An Active Device that Policy has given the administrator role | Yes | Yes, including itself and other Devices |
| Any other Device | No | A Device may remove itself ("sign out"), which has the same effect as revocation of itself. |
| A node | No | No |

If the user has lost every administrator Device, the owner uses the Hub's local administration interface, where the owner authenticates with the Hub's own administrator credential. This assumes the owner can reach the Hub host. A household with no administrator credential recorded cannot revoke, so first-run setup requires the owner to create one (A-I05). The administrator credential and its recovery fall under key management.

A Device cannot pair or revoke other Devices while it has no reachable Hub (offline document, section 3.2).

## 4. Pairing (Requirement 15.2, 29.1)

Pairing is `EnrollDeviceCommand`. It uses path P9 of node trust and implements lifecycle section 6.1 step by step. It authenticates both sides: the Hub proves itself to the Device, and the Device proves itself to the Hub.

### 4.1 Ceremony

```mermaid
sequenceDiagram
    actor U as User
    participant H as Hub
    participant D as New Device
    U->>H: 1. Start pairing (administrator)
    H-->>U: One-time token, Hub fingerprint, shown as code or QR
    U->>D: 2. Scan or type token and Hub fingerprint
    D->>D: 3. Generate KI; pin Hub fingerprint
    D->>H: 4. TLS 1.3 handshake; Hub certificate must match pinned fingerprint
    D->>H: 5. Present token and KI public key
    H-->>U: 6. Show Device fingerprint and name
    D-->>U: 7. Show Device fingerprint
    U->>H: 8. Confirm fingerprints match
    H->>H: 9. Record Device, grant scopes, audit
    H-->>D: 10. Credential and first access token
```

| Step | Behavior | If it fails |
|---|---|---|
| 1. Initiate | An authorized actor (section 3.3) starts pairing for a stated role set. The Hub issues a one-time token bound to that role set and valid for 15 minutes (A-L01). The token is random, has enough entropy that guessing is impractical, and is stored only as a digest at the Hub. | No token, no pairing. |
| 2. Out-of-band transfer | The token and the Hub's fingerprint reach the Device through the user: a code on screen, a QR code or typed characters. This channel is separate from the network (P9). | A token that the user cannot transfer expires. |
| 3. Device identity | The Device generates KI on the device, in the secret store. It pins the Hub fingerprint received out of band. | A Device that cannot protect a private key in the platform store reports it. The Hub shows this in the Device record and the user decides whether to continue (A-N07, UC-N03). |
| 4. Hub authentication | The Device opens TLS 1.3 and accepts the Hub only if the Hub certificate matches the pinned fingerprint. A different device that answers at the same address fails here (NT-05). | The Device aborts and shows "this is not the Hub you meant". The token stays unused. |
| 5. Device presents | The Device presents the token and the KI public key over the channel. The Hub checks the token: unused, unexpired, role set unchanged. The token is consumed on the first valid presentation. | A wrong, expired or reused token ends the pairing as Rejected. After 5 wrong attempts against one token the token is voided (A-I02). Attempts are rate limited per source. |
| 6 to 8. Human confirmation | The Hub shows the Device's fingerprint and name. The Device shows its own. The user confirms that both match. This detects a man in the middle who relays the token. | No confirmation within the token validity ends the pairing as Rejected. The Device holds no credential. |
| 9. Record | The Hub creates the registry entry, sets Active, derives the scopes from the role set and node trust section 4.3, and records Maximum_Offline_Period. The audit entry names the Device, the actor, the fingerprint and the scopes. | A failed commit leaves the Device Rejected. |
| 10. Credential | The Hub returns the credential validity and a first access token. The Device does not receive any Vault key (section 4.3). | |

### 4.2 Properties of the ceremony

- The Hub is authenticated by a fingerprint that travelled out of band, so a network attacker cannot impersonate it. The Device is authenticated by the fingerprint that the user compared, so a network attacker who learned the token cannot enroll its own key.
- A token alone does not pair a Device. The user's comparison is required.
- A token is single-use, short-lived and bound to a role set. A leaked token that expired or was used is worthless.
- A pairing that ends Rejected is audited with its reason. No scope was granted. The Device registry has no Active entry for it.
- Pairing never changes a Replica count or a Protection_Tier. A Device's local assets are protected only when a Protection_Receipt exists (lifecycle section 6.1).

### 4.3 What trust a new Device receives

- The scopes of the Device row of node trust section 4.3: ingest, sync, read of a projection of the Catalog within the user's permissions, and local caches. Nothing broader.
- No Vault key. The Device decrypts Vault data only after an explicit unlock under the Privacy_Class and Vault rules (node trust section 4.5).
- No Storage_Node role, lease or authority (failover section 12).
- No scope on any backup or on any key of class KB, KT or CR.
- Scopes are fixed at pairing. A wider scope needs a Policy change that the Kernel audits. A Device cannot widen its own scope.

### 4.4 First Device and the first Hub

1. In Mode A there is one Device and no Hub. The Device has its own KI and no registry. No pairing is needed.
2. On the move from Mode A to Mode B (operating modes, section 4), the user enrolls the first Hub (section 8) at the Hub host. The Device then pairs with the Hub by the ceremony of section 4.1. The Hub host's local administration interface is the first administrator.
3. The first pairing is done in the user's physical presence. There is no remote first pairing.

### 4.5 Re-pairing and replacing a Device

A replaced phone or a reinstalled application is a new Device. It pairs from step 1. The old registry entry is revoked by the user, or left Active until the user retires it. Content already ingested is not uploaded twice, because stable operation identifiers and checksums deduplicate it (INV-006). A Device has no way to move KI to a new device. KI never leaves its device.

## 5. Authenticating a Device on each connection

Authentication at pairing is not enough. The Hub checks a Device on every session and every request.

| Check | When | Result if it fails |
|---|---|---|
| Mutual TLS 1.3 handshake, with the Device credential matched to a pinned registry entry | Session start | Handshake refused, audited with the claimed fingerprint. No error text that confirms whether the entry exists, except the revoked reason code in section 6.5. |
| Registry state is Active | Session start, and again when the access token is refreshed | Refused. INV-010 for Revoked. |
| Credential unexpired and list version current (section 6.3) | Session start | Refused. A Device with an expired credential and an Active entry renews at the Hub. |
| Access token valid, bound to this Device, session and KI | Each request | Request refused. The session is ended. |
| Scope covers the request | Each request | Request refused (node trust principle 3). Authentication never grants data access. |
| Device still Active at the commit of an ingest or an edit | Commit stage | The operation is not committed (section 6.4). |

A request that arrives without a credential, with a downgraded protocol or with one-way authentication is refused and logged, as for all paths (node trust section 8.1).

A Device talks only to the Hub or to the authority node. Devices do not connect to each other and not to other nodes. A node that serves Devices applies the same checks against its registry copy.

## 6. Lost Device revocation (Requirement 15.11, 29.1)

### 6.1 Trigger

The user reports a Device lost, stolen or suspected of compromise, from the Hub's local interface or from an administrator Device. `RevokeDeviceCommand` takes the Device and a stated reason. The command is a security action and is not refused by any Replica or tier rule. It needs the authorization of section 3.3 only.

### 6.2 Effects

The command commits one registry transition and the effects below follow from it. The Hub does not wait to reach the Device.

| Required outcome (R15.11) | Mechanism | When it takes effect |
|---|---|---|
| Revoke the Device credentials | The registry entry becomes Revoked. Its fingerprint is added to the revocation list with a new list version. Its credential and access tokens are withdrawn. No renewal is issued. | At the Hub at commit. At each other node when the new list version reaches it (section 6.3). |
| Refuse new sessions | The handshake and the registry check of section 5 refuse the Device. This is INV-010. | At the Hub at commit. |
| Invalidate existing sessions | The Hub ends every open session of the Device and marks its access tokens void. The token check on each request (section 5) finds the Device Revoked, so no further request is served, including a request on a connection that was opened earlier. | At the Hub at commit. |
| Exclude from synchronization | The Device is removed from the sync scopes and the manifest distribution. The Hub sends it no manifest and accepts no operations. Its Tombstone acknowledgement is no longer awaited (section 6.4). | At the Hub at commit. |
| Exclude from replication | The Device is removed from every placement or push list, including offline-available copies and projections that the Hub proactively delivers. No Replica is placed on it, because a Device holds none. | At the Hub at commit. |

### 6.3 Revocation list and propagation

The revocation list is part of the Device registry and is versioned by a monotonically increasing list version. It is separate from the Authority_Epoch.

1. **Hub and authority node.** The registry is the source. The revocation takes effect at commit.
2. **Other nodes that serve Devices.** The Hub pushes the new list version over the control channel (P3). The lifecycle assumption is that it reaches every reachable node within 60 seconds (A-L02).
3. **Nodes that cannot be reached.** A node that misses the push applies the list version the first time it reconnects to the Hub. Before the node accepts any new Device session it must hold a list version that is at least as new as the version at the Hub that it last saw, and its Device credential check refuses expired credentials. The residual window of such a node is the remaining validity of the Device credential (A-I03). A node that has been disconnected from the Hub longer than the credential validity refuses new Device sessions until it has synchronized the list (fail closed, principle 4).
4. **Authority change.** A new authority holder takes the latest registry as part of governance state. A promotion does not reset the list. The revocation list is never smaller after a promotion than before (failover section 5.3, epoch rules).
5. **Storage_Nodes in general.** Storage_Nodes do not accept Device sessions, so a Device revocation does not need to reach a node that serves no Devices. The list still reaches every node over P3 so that a later role change does not open a gap.

### 6.4 Operations in flight

1. An operation that the Hub confirmed before the commit of the revocation keeps its result. Committed Originals stay and keep their Protection_Receipt (lifecycle section 6.2, point 3).
2. An operation that was not confirmed at that time is neither confirmed nor committed. The ingest Commit_Gate (CG-01) checks that the Device is Active at commit. A partial transfer is never committed (INV-008).
3. The Device's sync checkpoint stays at the last confirmed position. The session ends. The lifecycle document says an open session ends at its next checkpoint boundary. This document reads that as: no step after the last confirmed checkpoint is accepted, and the Hub does not wait for a later boundary.
4. A revoked Device counts as having acknowledged all Tombstones, so it does not block Tombstone expiry (deletion lifecycle document, section 4, rule 4).
5. Content that exists only on the revoked Device and has no Protection_Receipt is not protected by the Ecosystem. The Hub tells the user which items that is, where it knows them (lifecycle section 6.2, point 3).

### 6.5 A Device that is offline when revoked

The lost Device is usually offline, and the revocation cannot be delivered to it. The design does not depend on delivery.

| Question | Answer |
|---|---|
| How does the Hub exclude a Device that it cannot reach? | By the registry state. The Device is excluded from everything the Hub initiates (distribution, placement), and refused for everything the Device initiates (handshake, tokens, commits). Neither needs the Device to be reachable. |
| What can the offline Device still do? | It can use what is already on it. This is limited to local caches, projections and local copies under platform file protection, and Vault plaintext only while unlocked and only until the unlock expires (node trust section 4.5, M32). It cannot sync, ingest, share or fetch anything new. |
| What happens when it reconnects? | The handshake is refused. The refusal carries a reason code "revoked". It is the only information given to a Device with a Revoked entry. A legitimate Device in the user's hands deletes its local Ecosystem data and credentials when it receives the reason. This is a convenience and not a security control, because a thief's software need not comply (see section 6.7). |
| What about its earlier sessions? | Invalid. A token from before the revocation fails the registry check. Access tokens are also short-lived (A-N08), so they expire without help. |
| What if a node did not get the list? | See section 6.3, item 3. The node refuses an expired credential, and a node disconnected for longer than the credential validity refuses new Device sessions until it synchronizes the list. |
| What if the Device was revoked while Mode B Hub was itself unreachable by the administrator? | The user revokes from the Hub's local interface. If no administrator can reach the Hub, revocation cannot be recorded, and the offline document lists Device revocation as unavailable in that condition. The Device is not excluded until the Hub is reached. This is a residual risk (section 12). |

### 6.6 Keys held by the Device

Revocation withdraws KI, the credential and tokens. It cannot take back a key that the Device already holds, so keys follow node trust section 11.

| Key class | Held by a Device? | On revocation |
|---|---|---|
| KI | Yes, its own | Revoked. Never reused. |
| KS | Yes, per session, in memory | Void. Sessions end. |
| KV | The platform's own volume key | Not rotated by the Ecosystem. The platform protects a lost Device. Whether the platform did so is reported in the Device record when exposed (node trust section 7). |
| KX, Vault key | Only while unlocked, and wrapped for the Device while locked (Privacy_Class and Vault document) | The revocation record sets the Vault exposure flag when the Device held KX or could unlock it. The flag starts the review and rotation of KX that key management defines. Until rotation completes, new Vault data is written under the rotated key where the key management design allows it, and the Hub reports the Vault exposure as open. |
| KB, KT, CR | No | Not applicable. |

The user is told, at revocation, whether the Vault exposure flag is set and what remains to do. A lost Device that could unlock Vault is the case where revocation alone does not close the exposure. The exposure then depends on the Vault unlock policy (the unlock expires, and unlock needs the user) and on rotation.

### 6.7 What revocation does not do

- It does not erase the Device. No remote wipe is promised, because a wipe command could only reach a Device that the Hub refuses. Protection of a lost, offline Device is the platform's file protection, the secret store, Vault unlock expiry and, for Vault, key rotation.
- It does not remove data from the Hub or from other nodes (INV-014).
- It does not undo operations the Device committed before revocation. If the user suspects that a compromised Device wrote bad data, the user uses the normal version history and restore paths for the affected assets.
- It does not make the Device untraceable. The Hub keeps the audit record of every request the Device made. The record is tamper-evident (R16.9, node trust section 6.3).

### 6.8 Self-removal and retirement

A user who sells or retires a working Device uses sign-out from that Device, or revokes it from an administrator Device. Both end in the same Revoked state, with reason "retired". The Hub is reached first when possible, so that the Device can delete its local data and credentials before it leaves the user's hands.

### 6.9 Re-pairing a recovered Device

A Device that is found again pairs as a new Device (principle 6). Because its old KI could have been copied while lost, the old identity stays Revoked. The user compares fingerprints again in the ceremony.

## 7. Revocation and Device states

```mermaid
stateDiagram-v2
    [*] --> Enrolling
    Enrolling --> Rejected: token wrong, expired or voided, fingerprint not confirmed, or Hub not authenticated
    Enrolling --> Active: token valid, fingerprints confirmed, scopes granted
    Active --> Revoked: lost, stolen, suspected compromise, retired or self sign-out
    Revoked --> [*]
    Rejected --> [*]
```

This is the Device state diagram of lifecycle section 6 with the triggers of this document. States and the terminal rule are not changed. An Active Device whose credential expired stays Active in the registry and renews at the Hub. Expiry is not a lifecycle state.

| Command | From | To | Gate |
|---|---|---|---|
| `EnrollDeviceCommand` | none | Enrolling, then Active | Section 4 |
| `RevokeDeviceCommand` | Enrolling or Active | Revoked | Authorization only (section 6.1) |
| `RenewDeviceCredentialCommand` | Active | Active | Registry state Active. Not a lifecycle state change. It is named here as a Kernel command so that renewal is audited. |

## 8. New node authentication and trust grant (Requirement 29.2)

This section completes lifecycle section 4. It states the authentication method and the trust that the node trust model allows. The enrollment steps 1 to 9 of lifecycle section 4.1 and the gate that a declaration must be complete are unchanged and are not repeated.

### 8.1 Authentication of a node

| Aspect | Definition |
|---|---|
| Identity | The node generates its KI on its own storage and keeps the private key in the platform secret store. The private key never leaves the node. The node credential has the same self-signed X.509 form as for a Device (A-I01). |
| Pinning | Each node pins the identity keys of the nodes it talks to. The pins come from a node registry kept beside the Device registry in governance state. There is no certificate authority. |
| Token | A one-time enrollment token as in section 4.1, bound to the role set, valid for 15 minutes (A-L01), and issued by an authorized actor (section 3.3). Only the Hub's local interface or an administrator Device may issue it. A node may not issue tokens. |
| Mutual authentication | Both ends authenticate with TLS 1.3 and pinned identities (node trust section 8.1). The node pins the Hub fingerprint that arrived out of band with the token. The Hub pins the node only after the user confirms its fingerprint. |
| Human confirmation | The user compares the node's fingerprint at the Hub and on the node. Without confirmation the node is not Active (NT-05). |
| Authentication failure | A wrong, reused, expired or voided token, a failed handshake or no confirmation ends enrollment as Rejected. The node holds no scope. A node that fails more than 5 times against one token voids the token (A-I02). |
| Passive Storage_Target | It runs no Ecosystem software and has no KI. It is not enrolled as an identity. A node that writes to it is registered as its user, holding the scoped target credential CR (node trust section 4.2). The Target is recorded with its declaration, not authenticated. |
| Witness | A Witness is a node. It enrolls as in this section. It holds KI and the epoch and lease state only. |

### 8.2 Trust granted

Trust follows the node class and the roles that Policy assigns, not the hardware (node trust principle 2).

| Rule | Behavior |
|---|---|
| Starting point | The node is Enrolling with no scope until step 9 of lifecycle section 4.1. Active does not mean authoritative. |
| Scopes | The Kernel grants, for the node's class and assigned roles, only the cells of node trust section 4.3 that the roles need. A scope outside the class is not granted. Examples: a Replica node receives write scope for assigned Replicas, read scope for verification and repair, and no Vault key. A Backup node receives the backup read credential and KB, and never a live-domain write credential. |
| Keys | Only the key classes of the class row in node trust section 4.3. KX and KR are never given to a node. KB is given only to a Backup node, and KT only to a node that writes to a Target. |
| Credentials | Target credentials CR are scoped per Target and per node. The enrollment never hands over an account root credential. |
| Roles | A role is never implied by device type. Enrollment never grants authority. A Policy that gives write authority for one Authority_Domain to two nodes is rejected (lifecycle section 4.1, step 7). |
| Verification | A Replica written by the new node is HEALTHY only after verification (INV-013). The node counts toward Replica totals only as Replicas verify. |
| Protection posture | At enrollment the Hub records the node's posture record (node trust section 7.1). A node whose result is Below requirement is reported as such and not as fully protected. |
| Re-enrollment | Hardware that was a node before is a new node, with a new KI and a new declaration. |

### 8.3 Revocation of a node

A lost, stolen or compromised node is revoked with `RevokeNodeCommand` (lifecycle section 3.4). The identity effects match section 6 of this document:

1. The node's KI is added to the revocation list. Every node and the Hub refuse its handshake once the list version reaches them (A-L02).
2. Its Replicas stop counting as verified at once. The repair queue restores the count from verified sources.
3. A node that is offline at revocation is handled as in section 6.5. The list version is applied on reconnection. Receivers reject its Authority_Epoch if it was ever an authority holder, so a powered-on stolen node cannot write elsewhere (lifecycle section 3.4, point 3).
4. Keys to rotate by node class follow node trust section 11: KS and CR in every case, KV if the disk is lost, KT for a Replica node or Hub that held it, KB for a Backup node, and KX for a Device that held it unlocked.

## 9. Audit

Every identity command writes an audit entry. The audit log is tamper-evident (R16.9).

| Event | Content |
|---|---|
| Pairing token issued | Actor, role set, expiry. The token value is not recorded. |
| Pairing attempt | Source address, token digest prefix, result and reason. |
| Pairing confirmed or Rejected | Device fingerprint, name, scopes granted or the reason. |
| Session refused | Claimed fingerprint, reason (unknown, revoked, expired, downgrade, scope). |
| Credential renewed | Device identifier, new validity. |
| Revocation | Actor, reason, list version, sessions ended, Vault exposure flag, items without a Protection_Receipt. |
| List version applied at a node | Node, version, time. |

No audit entry holds a key, a token value or a credential (node trust section 6.3, rule 1).

## 10. Review checks

Negative checks that a reviewer can apply to the design now and that a later phase can automate. They extend the checks of node trust section 10 and support FF-004 and FF-010 of the [Fitness_Functions](../03-governance/fitness-functions.md).

| ID | Check | Expected result | Links |
|---|---|---|---|
| DI-01 | A token is presented twice, after 15 minutes, or after 5 wrong attempts. | Rejected each time. No scope granted. | A-L01, A-I02 |
| DI-02 | A pairing completes the token step but the user does not confirm the fingerprint. | Rejected. No registry entry is Active. | NT-05, INV-004 |
| DI-03 | A different machine answers at the Hub's address during pairing. | The Device aborts because the certificate does not match the pinned fingerprint. | Section 4.1, step 4 |
| DI-04 | An unpaired Device requests the manifest, a media object and an ingest. | Each refused and audited. | INV-004, FF-004 |
| DI-05 | A Device is revoked. It opens a new session. | Refused at the handshake. | INV-010, NT-07, FF-010 |
| DI-06 | A Device is revoked while a session is open. It sends another request on that session. | Refused. The session is ended. | Section 6.2 |
| DI-07 | A Device is revoked while offline. It reconnects. | Refused with a revoked reason code. No sync, no new content. Its earlier tokens fail. | Section 6.5 |
| DI-08 | A revoked Device appears in a sync scope list, placement list or manifest distribution. | Never present after commit of the revocation. | Section 6.2 |
| DI-09 | A node missed the revocation push and is later asked for a Device session using the revoked credential. | The node refuses if the credential is expired or if the node's list version is stale. | Section 6.3 |
| DI-10 | An ingest from a Device arrives for commit after the revocation committed. | CG-01 does not commit it. Operations confirmed before are kept. | Section 6.4 |
| DI-11 | A revoked Device is re-paired from the same hardware. | A new key pair, a new identifier and a fresh ceremony are required. The old identity stays Revoked. | Section 6.9 |
| DI-12 | A node tries to issue a pairing token or revoke a Device. | Refused by Policy. | Section 3.3 |
| DI-13 | A Device is revoked after it held Vault unlocked. | The Vault exposure flag is set and shown as open until rotation completes. | Section 6.6 |
| DI-14 | A node enrolls with a valid token and no user fingerprint confirmation. | Rejected before any scope is granted. | NT-05, section 8.1 |
| DI-15 | A new node requests KX, KB or a live-domain write credential beyond its class. | Not granted. | Section 8.2, NT-01, NT-02 |

## 11. Assumptions and unverified claims

### 11.1 Assumptions

| ID | Assumption | Value | Confidence | Used in |
|---|---|---|---|---|
| A-I01 | The Device and node credential is a self-signed X.509 certificate that carries the KI public key and is trusted only by registry pin. Another standard credential format may replace it without changing this design. | Self-signed X.509 | Medium | Sections 3.1, 8.1 |
| A-I02 | Wrong attempts against one pairing or enrollment token before it is voided | 5 | Low | Sections 4.1, 8.1 |
| A-I03 | Device credential validity, renewed on each successful session | 30 days | Low | Sections 3.1, 6.3 |
| A-I04 | A node that has been disconnected from the Hub longer than the credential validity refuses new Device sessions until it has synchronized the revocation list. | Credential validity | Low | Section 6.3 |
| A-I05 | First-run setup requires the owner to create a Hub administrator credential so that revocation is always possible at the Hub's local interface. | Required | Medium | Section 3.3 |

The pairing token validity of 15 minutes (A-L01), the revocation propagation time of 60 seconds (A-L02) and the access token lifetime of 1 hour (A-N08) are used here unchanged.

### 11.2 Unverified claims, provisional identifiers for registration

| ID | Claim | Dependent section |
|---|---|---|
| UC-I01 | Each Device platform lets the Ecosystem software generate and use a KI that is non-exportable and held in a hardware-backed or platform secret store. This extends UC-N03. | Sections 3.1, 4.1 |
| UC-I02 | Each Device platform lets the application scan a QR code or accept a typed code, so that the token and Hub fingerprint can be transferred out of band. | Section 4.1 |
| UC-I03 | The platform TLS libraries on each Device platform allow certificate verification by pinned fingerprint instead of a certificate authority chain. | Sections 4.1, 5 |

Register A-Inn in the [assumptions log](../10-validation/assumptions-log.md) and UC-Inn in the [unverified-claims index](../10-validation/unverified-claims-index.md) when those files are next consolidated (task 13.8). This task does not edit them.

## 12. Residual risks and open items

### 12.1 Residual risks

- A lost Device that the Hub cannot reach, or that no administrator can revoke in time, keeps its local data and any unlocked Vault data until revocation is recorded. The protection is the platform's file protection, the secret store and Vault unlock expiry (threat model R1).
- Between the loss and the revocation, an attacker with the Device and its unlock can use its scopes. The audit log shows what it did.
- A node disconnected from the Hub accepts Device sessions with an unexpired credential until its credential check or list synchronization stops it, at most the credential validity (A-I03, A-I04).
- A user who confirms a fingerprint without comparing it defeats the pairing ceremony. The interface must show both fingerprints and require an explicit confirmation action.
- Revocation does not recover data that the attacker already copied.

### 12.2 Open items

| Item | Owner | Reason |
|---|---|---|
| Vault key rotation after a Device that could unlock Vault is revoked, and the owner administrator credential and its recovery | Key management document (planned, `docs/08-security`) | Sections 3.3 and 6.6. Requirement 15.9. |
| How a Device wraps and unlocks KX | Privacy_Class and Vault document (planned, `docs/08-security`) | Section 6.6. |
| Reading of "next checkpoint boundary" in lifecycle section 6.2 as "last confirmed checkpoint" | Lifecycle document owner | Section 6.4, item 3. The two documents should use one wording at the consistency review (task 17.5). |
| Registration of A-I01 to A-I05 and UC-I01 to UC-I03 | Assumptions log and unverified-claims index owners | Section 11. |
| **Closed (2026-11-30).** The Device-Active check at ingest commit stays in **CG-01**, which reads the Device state. Device revocation is enforced by **CG-08** (Node and Device lifecycle), [governance kernel](../03-governance/governance-kernel.md) sections 3.8 and 3.10. | Governance document owner | Section 6.4. CG-08 writes the Revoked state. CG-01 only reads it (DI-10). |

## 13. Traceability

| Requirement | Where addressed |
|---|---|
| 15.2 Device identity, pairing, authentication of a new Device, removal of a lost Device | Sections 3, 4, 5, 6 |
| 15.11 revoke credentials, refuse new sessions, invalidate sessions, exclude from sync and replication, including when offline | Section 6 (6.2 table, 6.3, 6.5), checks DI-05 to DI-10 |
| 29.1 Device enrollment and revocation commands and states | Sections 4, 6, 7 |
| 29.2 new node authentication and trust grant using the node trust model | Section 8, checks DI-14 and DI-15 |
| INV-004, INV-010 | Sections 4, 5, 6.2 |
