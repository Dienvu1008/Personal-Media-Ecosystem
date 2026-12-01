# Operating Modes and Role Assignment

| Field | Value |
|---|---|
| Title | Operating Modes and Role Assignment |
| Status | Draft |
| Version | 0.1.0 |
| Last updated | 2025-01-01 |
| Linked requirements | [R2](../../.kiro/specs/personal-media-ecosystem/requirements.md) (2.1, 2.2, 2.3, 2.4, 2.5), [R29](../../.kiro/specs/personal-media-ecosystem/requirements.md) (29.4) |

Terms are defined in the [glossary](./glossary.md).

## 1. Purpose

The Ecosystem grows from one device to a distributed storage setup. This document defines the four Operating_Modes, the roles a Policy can assign, the transitions between modes and what each transition preserves.

## 2. Roles and capabilities come from Policy (Requirement 2.2)

No role or capability is built into a device class. A Policy assigns every role and capability to a Device or Storage_Node, and the Governance_Kernel enforces the assignment. A device keeps a role only for as long as the current Policy assigns it.

### 2.1 Roles a Policy can assign

| Role | Assigned to | Meaning |
|---|---|---|
| Device | Phone, tablet, PC | Client that captures, views and syncs media. A Device is never an authority (see section 6). |
| Hub | Storage_Node | Coordinates indexing and synchronization for other Devices. |
| Catalog authority | Storage_Node | Sole writer for the Catalog Authority_Domain at the current Authority_Epoch. |
| Catalog standby | Storage_Node | Receives consistent Catalog revisions. Cannot write until promoted. |
| Media object authority | Storage_Node | Sole writer for the media-objects Authority_Domain. |
| Replica holder | Storage_Node or Storage_Target | Holds Replicas of Stored_Objects for a Protection_Tier. |
| Backup_Repository | Storage_Node or Storage_Target | Holds Recovery_Points under its own credentials. One writer lineage per repository. |
| Ingest node | Storage_Node | Accepts Device uploads and commits ingest. |
| Verification node | Storage_Node | Runs scrubs and integrity verification. |
| AI worker | Storage_Node or Device | Runs AI jobs and produces AI results with AI_Provenance. |
| Witness | Storage_Node or Storage_Target | Votes in quorum for authority decisions. Holds no media. |
| Read_Model host | Any node | Hosts rebuildable projections, caches and indexes. Never an authoritative writer. |

A Policy may assign several roles to one node, with two limits. A node holds write authority for a given Authority_Domain only once (section 7). A Backup_Repository role should not share administrative credentials with the data it protects (see the Failure_Domain definition in the glossary).

## 3. Operating modes (Requirement 2.1)

### 3.1 Mode A: Standalone Device

| Aspect | Definition |
|---|---|
| Participants | One Device. No Hub, no Storage_Node. |
| Data flow | Capture and import write to local storage on the Device. Viewing and search read the local Catalog. |
| Authority | The Device holds the Catalog and media authority by Policy because no other node exists. |
| Capabilities | Capture, import, browse, local search, local integrity verification, export to external media, optional Backup to an external disk or cloud Storage_Target. |
| Limitations | A single Failure_Domain unless a backup exists. No Replica on another node. No failover. Limited by device storage. Without network, only local features work. |

### 3.2 Mode B: Primary Media Hub

| Aspect | Definition |
|---|---|
| Participants | One Hub (a Storage_Node) and one or more Devices. |
| Data flow | Devices upload originals and metadata to the Hub by sync sessions. The Hub commits ingest, owns the Catalog and serves other Devices. |
| Authority | The Hub holds Catalog and media authority by Policy. Devices are clients. |
| Capabilities | Central Catalog, ingest from many Devices, a Backup_Repository on the Hub or an attached Storage_Target, shared browse and search. |
| Limitations | The Hub is a single point of failure for authority. Without the Hub, Devices work from local data and queue changes. Replica count above one needs a second Failure_Domain from a Storage_Target or backup. |

### 3.3 Mode C: Multi-Node Storage

| Aspect | Definition |
|---|---|
| Participants | A Hub, two or more Storage_Nodes, optional Storage_Targets, Devices. |
| Data flow | Devices sync to the Hub. The Hub's Replica placement sends objects to other Storage_Nodes by asynchronous, content-addressed replication. The Catalog replicates to a standby as consistent revisions. |
| Authority | One node per Authority_Domain, assigned by Policy. A standby can be promoted by the failover rules in the authority and failover document. |
| Capabilities | Multiple Replicas across Failure_Domains, Protection_Tier enforcement, scrub and repair from verified Replicas, failover for the Catalog. |
| Limitations | More nodes to enrol, patch and monitor. Failover needs quorum, a Witness or a manual promotion. Passive Storage_Targets cannot enforce an Authority_Epoch unless a node or gateway enforces it ahead of them. |

### 3.4 Mode D: NAS/Distributed Storage Ecosystem

| Aspect | Definition |
|---|---|
| Participants | Hub, Storage_Nodes (PCs and NAS units), Storage_Targets, cloud Storage_Targets, Devices, a Witness. |
| Data flow | As in Mode C. NAS units and cloud targets also serve as Replica holders and Backup_Repositories. Cloud targets receive writes through a node or gateway that enforces the Authority_Epoch. |
| Authority | By Policy only. A NAS in this mode has the roles the Policy gives it and no others (section 6). |
| Capabilities | Replicas across several sites and providers, independent Backup_Repositories with separate credentials, Disk_Redundancy inside NAS units for availability, automatic or manual failover per topology. |
| Limitations | Highest operating effort. Provider capabilities (immutability, conditional writes) stay unverified until a Research_Source confirms them. Disk_Redundancy is not a backup. |

### 3.5 Mode comparison

| Mode | Nodes with Ecosystem agent | Authority holder | Typical Replica count | Failover |
|---|---|---|---|---|
| A | 0 (Device only) | The Device | 1 plus any backup | None |
| B | 1 Hub | The Hub | 1 plus Storage_Target or backup | None; manual restore |
| C | 3 or more with the Hub | Per Policy, one per domain | 2 or more | Catalog standby, manual promotion |
| D | 3 or more, plus targets | Per Policy, one per domain | 2 or more across sites | Per topology |

The Replica counts are examples. The Protection_Tier of each asset sets the minimum.

## 4. Mode transitions (Requirements 2.4, 29.4)

Each transition is a Governance_Kernel command. A transition starts only when its preconditions hold, and it never deletes the data of the source mode before the target mode verifies the copy.

### 4.1 Permitted transitions

| From | To | Direction | Permitted |
|---|---|---|---|
| A | B | Grow | Yes |
| B | C | Grow | Yes |
| C | D | Grow | Yes |
| D | C | Shrink | Yes |
| C | B | Shrink | Yes |
| B | A | Shrink | Yes |

A change that skips a mode (A to C, A to D, B to D, D to B, D to A, C to A) is permitted only as a sequence of the adjacent steps above, planned together and verified at each step. Any other change is not a transition and is rejected, for example a change that leaves an Authority_Domain without an authority.

### 4.2 Data_Preservation_Guarantee per transition

For every transition the guarantee is: no Original and no committed metadata is lost or made unreachable.

| Transition | Preconditions | Procedure | What the guarantee means here |
|---|---|---|---|
| A to B | A Hub is enrolled and authenticated. The Hub has free space for the Device's Originals. | Device uploads Originals and Catalog entries. The Hub verifies checksums. Authority moves from the Device to the Hub by a new Authority_Epoch. | The Device keeps its local copy until the Hub verifies every Original. After the move, the Device holds a cache or a Replica per Policy. |
| B to C | At least one more Storage_Node is enrolled. | The Hub replicates objects to the new nodes and ships consistent Catalog revisions to the standby. The Replica state reaches verified before the Protection_Tier counts it. | The Hub keeps all data. New nodes add Replicas. Nothing is removed. |
| C to D | NAS units, Storage_Targets or a Witness are enrolled. | Policy assigns new roles. Replicas and Backup_Repositories are filled and verified. | Existing Replicas stay in place. New roles only add copies and protection. |
| D to C | The Replica count of every asset stays at or above its Protection_Tier minimum without the nodes being removed. | Nodes are drained. Roles are removed by Policy. Authority held by a leaving node is handed over first. | A drain that would drop the verified Replica count below the minimum is refused unless a recorded exception exists. |
| C to B | One node can hold all Originals with verified checksums. | Authority consolidates on the Hub. Other nodes are drained. | The Hub holds a verified copy of every Original and the Catalog before any other node leaves. |
| B to A | The Device can hold every Original it will keep, or a verified external copy exists. | The Device pulls Originals and the Catalog. The Hub's data is not deleted until the Device verifies it and the user confirms. | The Hub's copy is kept until the Device copy verifies. The user is told the Replica count falls and the Time_At_Risk grows. |

Every transition also meets these rules:

1. **Verified before removed.** The kernel deletes a source copy only after the target copy passes checksum verification.
2. **Backups stay.** A transition does not delete a Recovery_Point.
3. **Authority moves by epoch.** A change of authority increments the Authority_Epoch. The previous authority rejects writes at the old epoch after the change.
4. **Rollback.** A failed transition returns to the source mode with no data change. A partial copy in the target is marked and left for cleanup, not used as a source.
5. **Audit.** The kernel records the transition, its preconditions and its result.

Node replacement within a mode follows the same guarantee. The replacement procedure restores the Replica count from verified sources and records the new node's Failure_Domain declaration.

## 5. Mode and role selection

A user selects a mode by choosing a Policy. The Policy lists nodes, their roles and the Authority_Domain assignments. The Governance_Kernel validates the Policy before activation (section 7). The mode names describe common Policy shapes. They are not separate code paths.

## 6. A NAS has no inherent authority (Requirement 2.3)

A NAS has no inherent authority. It receives authority only through Policy.

- A NAS is a Storage_Node when it runs the Ecosystem agent, or a Storage_Target when it exposes only a share. In both cases the Policy decides its roles.
- Owning the largest disk, being always on or holding the first copy gives a NAS no write authority over the Catalog, the media objects or any Backup_Repository.
- A NAS that rejoins after an outage with an old Authority_Epoch has its post-promotion writes quarantined, as for any node.
- A NAS used as a Storage_Target is non-fenceable unless its Capability_Descriptor says otherwise. It cannot be the sole authoritative write destination without a node or gateway that enforces the epoch.
- Disk_Redundancy inside a NAS protects against a disk failure. It is not a backup and does not make the NAS an authority.

## 7. One writer per Authority_Domain (Requirement 2.5)

The Governance_Kernel treats a Policy as invalid if it assigns write authority for the same Authority_Domain to more than one node.

| Step | Behavior |
|---|---|
| Check time | At Policy submission, before activation. Also at every Policy change. |
| Check | For each Authority_Domain (Catalog, media objects, each Backup_Repository writer lineage), count the nodes the Policy marks as writer. The count must be exactly one. |
| On failure | The Policy is rejected before activation. The previous valid Policy stays in force. The rejection names the Authority_Domain and the nodes in conflict. The kernel records the rejection in the audit trail. |
| Not a failure | A standby, Replica holder or Read_Model host for the domain. These roles do not write. |
| Handover | Moving authority between nodes is a promotion that increments the Authority_Epoch. It is never expressed as two writers in one Policy. |

This check sits at the Policy stage of the Governance_Kernel pipeline, so a conflicting Decision never reaches Execution.

## 8. Open items

- The failover modes, quorum and lease rules for Modes C and D are defined in the authority, failover and split-brain document (task 8.3) in `docs/06-storage`.
- The exact Policy schema is defined with the Governance_Kernel documents in `docs/03-governance`.
