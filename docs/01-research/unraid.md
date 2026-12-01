# Unraid Research

| Field | Value |
|---|---|
| Title | Unraid Research |
| Status | Draft |
| Version | 0.1.0 |
| Last updated | 2026-11-30 |
| Linked requirements | [R4](../../.kiro/specs/personal-media-ecosystem/requirements.md) (4.1, 4.2, 4.7, 4.8, 4.9, 4.10) |

This document is the research entry for Unraid, a commercial NAS and application-server operating system. It covers the dimensions of requirement 4.2 and ends with adopted lessons, rejected lessons and the reason for each (4.9). Claim labels, the source format and the unavailable-source rule follow [research-conventions.md](./research-conventions.md). Headers and links follow [CONVENTIONS.md](../CONVENTIONS.md). Sources `RS-215` to `RS-218` are defined in the [source register](./research-conventions.md#6-source-register). Unverified claims `UC-205` to `UC-208` are in the [unverified-claims index](../10-validation/unverified-claims-index.md).

## Closed-source handling (4.8)

Unraid is treated as a closed-source product, as research-conventions section 4 lists it. This document therefore states no internal architecture, data model, storage layout or algorithm as fact. It describes behavior that the vendor documentation states, and any statement about internals is Inferred with the wording "the documented behavior is consistent with", or Unverified. Statements about the vendor's documentation are Documented as vendor statements, not as verified facts about the system. This research did not run Unraid, so no claim is Observed.

## Source availability (4.10)

The storage-management pages could not be used on 2026-11-30. `https://docs.unraid.net/unraid-os/manual/storage-management/` returned an empty body (`RS-217`) and `https://docs.unraid.net/unraid-os/overview/storage-management/` returned HTTP 404 (`RS-218`). The page "What is Unraid?" (`RS-216`) was read only up to the point where the fetch truncated it, in the middle of the explanation of parity. Claims that depend only on the unread parts are Unverified. The unread pages are to be retried at the next research pass.

## 1. Dimension table

| Dimension | Findings |
|---|---|
| Architecture | The vendor states that Unraid is an embedded operating system that installs on a USB flash drive, boots from it and loads into a root RAM file system. It uses a Linux kernel, and all operating-system configuration is stored on the boot drive. [Documented: RS-216, as a vendor statement] It acts as a NAS, an application server and a virtual-machine host, with a web interface. [Documented: RS-216, as a vendor statement] Plugins and Docker containers are installed from Community Applications. [Documented: RS-215, as a vendor statement] Internal components are not stated here. [Unverified: UC-205] |
| Data model | Not applicable as a product-level feature in the sources read: the documentation describes drives, an array and shares, and no content or asset model. [Inferred: from RS-215 and RS-216, which describe drives, parity and services and no content model.] The on-disk layout of the array's data drives is not established. [Unverified: UC-205] |
| Storage | The vendor states that the array supports drives of different sizes and connection types (IDE, SATA, SAS), and that drives can be added one at a time without reorganizing existing data. [Documented: RS-216, as a vendor statement] The array uses up to two parity drives. A parity drive must be equal to or larger than the largest data drive. [Documented: RS-216, as a vendor statement] How data is placed across the data drives and which file systems are used is not established. [Unverified: UC-205] |
| Replication | The sources read describe no replication between Unraid servers. [Inferred: from RS-215 and RS-216, which list no replication feature.] Parity is a protection mechanism within one array, and is not an additional copy of the data. [Inferred: from RS-216, where parity is computed as the even or odd sum of the bits at the same position across drives, so it holds no readable copy of a file.] |
| Backup | The vendor states that parity is a way to reconstruct a failed drive. [Documented: RS-216, as a vendor statement] This is protection against drive failure and is not a backup. [Inferred: from RS-216, where parity is updated in real time, so an accidental deletion is reflected in parity at once.] Backup features, snapshots and Unraid Connect are not described in the pages read. [Unverified: UC-207] |
| Integrity | The vendor states that parity is updated in real time and allows an exact rebuild of one failed drive onto a replacement. [Documented: RS-216, as a vendor statement] The number of failures that two parity drives tolerate is not stated in the pages read. [Unverified: UC-206] What happens when parity and data disagree, and whether file-level checksums exist, is not established. [Unverified: UC-206] |
| Security | The sources read give no statement on encryption, authentication, network exposure or update policy. [Unverified: UC-208] The vendor documentation points to a remote management dashboard (Unraid Connect). [Documented: RS-215, as a vendor statement] The security properties of that service are not established. [Unverified: UC-208] |
| Limitations | The vendor describes a single parity-protected array, so protection is bounded by the parity drives. [Inferred: from RS-216, where parity drives reconstruct data when a drive fails and at most two parity drives are allowed.] The operating system is loaded from a USB flash drive into RAM, so the boot device is a single point for configuration. [Inferred: from RS-216, which states that all configuration is on the boot drive.] Further limitations are not established. [Unverified: UC-205] |

## 2. Adopted lessons

| Lesson | Reason |
|---|---|
| Support drives of mixed size and growth by adding one drive at a time. | A personal library grows by purchase, not by planned capacity. The Capacity_Model and the Storage_Node model should not require identical devices. The lesson rests on the vendor statement in RS-216 and is a design preference, not a verified behavior. |
| Keep all operating-system configuration in one small, separately backed-up location. | RS-216 shows a single configuration location. It gives a clear object to include in a Recovery_Point (configuration and keys) so a rebuilt host can be restored. [Inferred: from RS-216, where all configuration is on the boot drive.] |
| State plainly in the documentation what parity protects. | The vendor's own description makes parity a drive-failure mechanism. The Ecosystem uses the same plain distinction between Disk_Redundancy and backup (3.3). |

## 3. Rejected lessons

| Lesson | Reason |
|---|---|
| Parity-protected array as a protection tier. | Parity is not an independent copy and reflects deletions at once (see Backup row). It never counts toward a Protection_Tier minimum (3.3, 3.4, 26.12). |
| A closed operating system as a dependency of the Hub or a Storage_Node. | Internals cannot be inspected, so integrity, security and recovery behavior would rest on vendor statements. The Ecosystem treats Unraid as a host for Docker-based services at most and avoids any reliance on its internals. [Inferred: from research-conventions section 4, rules 1 to 3.] |
| Real-time parity as an integrity check. | Parity enables reconstruction of a failed drive. The sources read describe no per-file or per-block checksum, so silent corruption detection is not established (UC-206). The Ecosystem keeps its own checksums per Replica (10.6). |
| Boot device on a USB flash drive as the single configuration location. | A single small device is a single point of failure for configuration, so the Ecosystem requires an independent copy of configuration and keys in every Recovery_Point. [Inferred: see the Limitations row.] |
