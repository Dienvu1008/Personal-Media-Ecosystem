# Product Vision

| Field | Value |
|---|---|
| Title | Product Vision |
| Status | Draft |
| Version | 0.1.0 |
| Last updated | 2025-01-01 |
| Linked requirements | [R1](../../.kiro/specs/personal-media-ecosystem/requirements.md) (1.1, 1.2, 1.3, 1.4, 1.5) |

## 1. Vision

The Personal Media Ecosystem lets a person keep their photos and videos under their own control, on their own hardware, for decades. It starts on a single phone or PC and grows into a multi-device, multi-node setup that includes a NAS, with optional cloud storage. The product is defined as two separate capabilities. Each one can be specified, built and judged on its own, and the second builds on the first.

## 2. Product capabilities

### 2.1 Universal Photo and Video Manager

The Universal Photo and Video Manager is the capability a user sees every day. It ingests photos and videos from Devices, identifies and organizes them, and lets the user browse, search, group and review them across platforms. It owns the library's metadata, albums, edits and AI-proposed organization, and it works with one Device and no network.

### 2.2 Distributed Personal Media Storage

Distributed Personal Media Storage is the capability that keeps media safe and available. It places copies of media on multiple storage nodes (Devices, a NAS, optional cloud), verifies their integrity, backs them up, and recovers them after loss. It decides where copies live according to Policy, not according to the hardware's type. It can be used by the Manager and, in principle, by other clients.

### 2.3 How the two relate

| Aspect | Universal Photo and Video Manager | Distributed Personal Media Storage |
|---|---|---|
| Main question | What media does the user have and how do they use it? | Where is each copy, and is it safe and recoverable? |
| Works without the other | Yes, on a single Device (local storage only) | Specified so that it does not depend on the Manager's user interface |
| Primary user value | Find, organize and enjoy media | Never lose media, keep control of it |

## 3. Principles

Each principle below is a rule that later Blueprint documents are checked against.

### 3.1 Local-first

The user's library works fully on the Device that holds it, with no account and no network. Network access, other nodes and cloud services add capability but are never needed for core use. The rationale is that media outlives services, and a person must be able to open their own photos when a vendor, a connection or a subscription is gone. Local-first also gives fast, predictable behavior because reads and writes do not wait on a remote system.

### 3.2 Privacy-by-design

Privacy is built into the structure of the system and is not added later as a setting. Media and metadata stay under the user's control by default, data leaves a Device only through an explicit Policy, and sensitive content is protected by encryption and least-privilege access. The rationale is that personal photos and videos reveal faces, locations and relationships, and a privacy failure cannot be undone after the fact.

### 3.3 Deterministic Domain_Core

The Domain_Core, which holds the rules for identity, state transitions and data ownership, behaves the same way for the same inputs. It uses no randomness, no hidden clock or network dependence and no model output in its decisions. The rationale is that a deterministic core can be tested, replayed and audited, and a user can trust that a given action leads to the same result on every Device.

### 3.4 Optional cloud

Cloud storage and cloud services are an optional destination and never a required dependency or a source of authority. The system must keep working, and keep every guarantee that does not depend on the cloud, when the cloud is absent, unreachable or turned off. The rationale is that cloud availability, pricing, terms and capabilities change outside the user's control, so the design treats them as a replaceable option.

### 3.5 Multi-device

A user may have several Devices, such as phones, tablets and PCs, each with different platform limits and connectivity. The system treats them as peers that contribute media and may hold copies, and it reconciles their changes without silent data loss. The rationale is that people's photos are spread across the devices they own, and a single-device design would fail the first time a user changes phones.

### 3.6 Multi-node storage

Storage is not tied to one machine. Copies can be placed on several nodes, and a node's role (for example, primary hub, replica or backup target) is assigned by Policy and configuration, not by its hardware type. A NAS has no inherent authority and receives authority only through Policy. The rationale is that one copy on one disk is one failure from loss, and role-by-policy lets a household use the hardware it has.

### 3.7 Integrity and recoverability by design

Every stored object is identified so that corruption can be detected, and every protection claim is backed by a way to verify it and a tested way to recover. A copy counts as protection only after verification, and Disk_Redundancy is not treated as a backup. The rationale is that silent corruption and unrecoverable backups are the most damaging failures in a media archive, and they are only found when it is too late unless verification and recovery are designed in from the start.

### 3.8 AI proposes; deterministic systems decide and enforce

AI components may suggest tags, groupings, duplicates or clean-up actions. They never change state, delete data or grant authority on their own. Every proposal passes through deterministic rules and, where the Policy requires it, user confirmation before anything is changed. The rationale is that model output is probabilistic and can be wrong, and a wrong suggestion must cost the user a dismissed proposal and never lost media.

### 3.9 Modularity

The system is divided into modules with explicit responsibilities and allowed dependencies, and replaceable components such as storage back ends, AI runtimes and transports sit behind stable interfaces. The rationale is that the research cannot settle every technology choice now, and clear boundaries let a choice be changed later without rewriting the rest. Modularity here means clear boundaries inside one deployable unit first, not a distributed set of services.

### 3.10 Docs-first

Architecture, rules and decisions are written, reviewed and made traceable before implementation starts. Requirements, designs, ADRs and the Traceability_Matrix are the source of truth, and code follows them. The rationale is that a long-lived storage system is expensive to correct after data exists, and written decisions let a reviewer find a flaw while it is still cheap to fix.

### 3.11 Incremental delivery

The system is delivered in ordered Roadmap_Phases, each producing a usable, verifiable result, starting with a single Device and adding capability afterward. Protection capabilities such as backup and Protection_Receipt gating come before any capability that deletes or cleans up data. The rationale is that each phase can be validated against real use before the next depends on it, and an early phase delivers value without waiting for the whole design.

### 3.12 Avoidance of overengineering

Every mechanism must be justified by a requirement or a demonstrated need, and the simplest design that meets the requirement is preferred. Features that serve only a hypothetical future, such as Erasure_Coding in the MVP, require an ADR to justify them. The rationale is that complexity adds failure modes, delays delivery and raises the cost of review, and a home-scale system gains little from machinery built for data-center scale.

## 4. Non-goals for the current phase

The current phase is Architecture Research and Engineering Planning. These are explicitly out of scope:

- No application code is written. Only documentation, research, models and validation artifacts are produced.
- No database migrations are created and no dependencies are installed.
- No technology choice is final until an ADR approves it. Recommendations in Evaluation_Tables are provisional.
- No vendor or platform capability is asserted as verified without a Research_Source.
- No implementation of the user interface, synchronization, storage nodes, backup, AI or cloud integration.
- No claim of production readiness, performance or durability numbers beyond what the Capacity_Model and benchmark plan define as targets.

## 5. Target user personas

| Persona | Description | Main needs | Typical setup |
|---|---|---|---|
| Single-device user | Keeps photos and videos on one phone and has little technical interest. | Easy organization, search, and a simple way to avoid losing photos. | One phone, no NAS (Mode A) |
| Household organizer | Manages media for a family with several phones and a shared PC. | Combine libraries from several Devices, remove duplicates, share safely. | Several Devices and one primary hub (Mode B) |
| Home-lab enthusiast | Runs a NAS or small server and wants control over placement and redundancy. | Multi-node copies, Policy-driven roles, integrity checks, restore tests. | Devices plus one or more NAS or PC nodes (Modes C and D) |
| Privacy-conscious user | Avoids third-party cloud services and wants to control who can see data. | Local-only operation, encryption, optional and controlled cloud use. | Any mode, cloud disabled or tightly scoped |
| Photographer or archivist | Holds large, high-value libraries and cares about originals and metadata. | Original preservation, verified backups, tested recovery, long-term retention. | NAS or multi-node setup with a backup target |
| Reviewer | Evaluates the Blueprint during this phase (not an end user). | Traceable decisions, stated assumptions, checkable principles. | Reads the Blueprint documents |

## 6. Target platforms

The system targets these platforms. The platform capability matrix in `docs/01-research` records what each platform can do and which fallbacks apply, with sources. Until that research is complete, no platform capability stated here is verified.

| Platform | Role in the product |
|---|---|
| Android | Device: media source and client. Background and storage access limits are researched, not assumed. |
| iOS | Device: media source and client. Background execution limits are researched, not assumed. |
| Windows | Device and possible node: client, ingestion source, possible storage node. |
| macOS | Device and possible node: client, ingestion source, possible storage node. |
| Linux | Device and possible node: client, ingestion source, possible storage node. |
| NAS | Storage node with no inherent authority. Any authority comes from Policy. |

## 7. Principle conflict rule

A later Blueprint document that proposes a design conflicting with a principle in Section 3 must not silently override it. The rule is:

1. The document records the conflict and the justification in an ADR (Requirement 1.5).
2. The ADR lists every affected principle by name, using the names in Section 3.
3. The ADR states the alternatives considered, the trade-offs, the consequences, and a status.
4. The conflicting document links to the ADR using a relative link, for example `[ADR-001](../11-decisions/ADR-001.md)`, and is not marked `Approved` until the ADR is accepted.

ADRs are stored in `docs/11-decisions`. An ADR for an accepted conflict does not change this vision. If the principle itself should change, this document is revised through the normal version process in [CONVENTIONS.md](../CONVENTIONS.md).
