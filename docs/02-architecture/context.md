# System Context

| Field | Value |
|---|---|
| Title | System Context |
| Status | Draft |
| Version | 0.1.0 |
| Last updated | 2025-01-01 |
| Linked requirements | [R7](../../.kiro/specs/personal-media-ecosystem/requirements.md) (7.1) |

## 1. Purpose

This document shows the Personal Media Ecosystem as one system and names every actor and external element it touches: users, Devices, Hubs, Storage_Nodes, Storage_Targets, Backup_Repositories, optional cloud and external services. The internal structure is in [logical-layers.md](./logical-layers.md). Term definitions are in the [glossary](./glossary.md).

## 2. Context diagram

```mermaid
C4Context
    title System Context - Personal Media Ecosystem
    Person(user, "Home User", "Owns Devices, configures Policy")
    System(device, "Device", "Phone/Tablet/PC client, Mode A/B/C/D participant")
    System(hub, "Hub", "Storage_Node coordinating sync and indexing")
    System(node, "Storage_Node", "PC/NAS running Ecosystem agent")
    System(target, "Storage_Target", "Passive endpoint: bucket, SMB share, external disk")
    System(backup, "Backup_Repository", "Role held by a Node or Target under isolated credentials")
    System_Ext(cloud, "Optional Cloud", "S3/GCS/Azure Blob, per Policy")
    System_Ext(extsvc, "External Services", "Push/notification, time sync")

    Rel(user, device, "Captures/views media, configures Policy")
    Rel(device, hub, "Sync, ingest offer")
    Rel(hub, node, "Replication, Governance commands")
    Rel(node, target, "Writes via gateway or direct, epoch-fenced where possible")
    Rel(node, backup, "Recovery_Point transfer under isolated credentials")
    Rel(backup, cloud, "Optional off-site copy")
    Rel(device, extsvc, "Push/wake")
```

## 3. Elements

| Element | Kind | Role in the context | Relationship shown |
|---|---|---|---|
| Home User | Person | Owns Devices, sets Policy | Uses a Device |
| Device | System (client) | Captures and views media, offers files for ingest | Offers ingest to a Hub; receives push or wake from External Services |
| Hub | System (Storage_Node role) | Coordinates synchronization and indexing | Receives ingest offers; sends Replication and Governance commands to Storage_Nodes |
| Storage_Node | System | PC or NAS running the Ecosystem agent | Writes to Storage_Targets; sends Recovery_Point data to Backup_Repositories |
| Storage_Target | System (passive) | Bucket, SMB share or external disk with no Ecosystem agent | Receives writes. Writes are epoch-fenced where the target supports it. A passive target is non-fenceable by default. |
| Backup_Repository | System (role) | Held by a Node or Target under credentials isolated from the writing nodes | Receives Recovery_Points; optionally copies off-site to the cloud |
| Optional Cloud | External | Object storage used only when Policy allows | Receives off-site copies from a Backup_Repository |
| External Services | External | Push or notification service, time synchronization | Wakes Devices |

## 4. Boundary notes

- A NAS has no inherent authority. It receives authority only through Policy.
- A Hub is a role on a Storage_Node, not a separate kind of machine.
- The cloud is optional. The system must work with no cloud element present.
- The diagram is a context view. Deployment topologies and their failure domains are documented in the deployment topologies document of this directory.
