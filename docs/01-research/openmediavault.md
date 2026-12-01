# OpenMediaVault Research

| Field | Value |
|---|---|
| Title | OpenMediaVault Research |
| Status | Draft |
| Version | 0.1.0 |
| Last updated | 2026-11-30 |
| Linked requirements | [R4](../../.kiro/specs/personal-media-ecosystem/requirements.md) (4.1, 4.2, 4.7, 4.9) |

This document is the research entry for OpenMediaVault (OMV), a network-attached storage solution. It covers the dimensions of requirement 4.2 and ends with adopted lessons, rejected lessons and the reason for each (4.9). Claim labels, the source format and the unavailable-source rule follow [research-conventions.md](./research-conventions.md). Headers and links follow [CONVENTIONS.md](../CONVENTIONS.md). Sources `RS-213` and `RS-214` are defined in the [source register](./research-conventions.md#6-source-register). Unverified claims are indexed in the [unverified-claims index](../10-validation/unverified-claims-index.md).

Both sources describe the openmediavault 8.x documentation and were read on 2026-11-30. Neither was unavailable. This research did not install OMV or read its source code, so no claim is Observed. The sub-pages for storage administration were not read, so statements below cover only what the documentation home page and the features page say.

## 1. Dimension table

| Dimension | Findings |
|---|---|
| Architecture | OMV is a NAS solution based on Debian Linux, available for x86-64 and ARM, with a web administration interface and optional SSH control. [Documented: RS-213] It has a modular design that is extended by plugins, with third-party plugins available from the OMV-Extras repository. [Documented: RS-213] Notifications, scheduled tasks, service monitoring and S.M.A.R.T. are integrated, and third-party notification sinks can be added by script. [Documented: RS-214, General settings] |
| Data model | OMV's unit of administration is the shared folder on a mounted file system, with access rights for users and groups. [Documented: RS-214, Shared Folders and Users] The documentation describes no object, asset or metadata model for the files that are stored. [Inferred: from RS-213 and RS-214, which describe volumes, shared folders and services and contain no content model.] |
| Storage | RAID management is based on Linux RAID and offers the levels linear, 0, 1, 10, 5 and 6, with removal and expansion of disks through the web interface. [Documented: RS-214, Storage] Disks can be formatted and mounted as file systems, and the LVM2 plugin adds volume groups and logical partitions. [Documented: RS-214, Storage] |
| Replication | An rsync server daemon can expose shared folders as modules, and scheduled tasks can run the rsync client as a push or pull job. [Documented: RS-214, Services] No multi-site replica management, placement or health model is described. [Inferred: from RS-214, where replication appears only as rsync jobs configured by schedule.] |
| Backup | Snapshots can be taken manually or on a schedule for shared folders located on Btrfs file systems. [Documented: RS-214, Shared Folders] The scheduled rsync jobs described under Replication can copy data to another location. [Documented: RS-214, Services] The documentation read describes no backup repository, retention policy or restore verification. [Inferred: from RS-213 and RS-214, which list no such feature.] A Btrfs snapshot on the same file system shares that file system's failure domain. [Inferred: from RS-224, where a snapshot does not make a full copy of the files.] |
| Integrity | S.M.A.R.T. values are shown in the interface, health tests can be scheduled, and notifications are sent when attributes change. [Documented: RS-214, Storage] Scheduled scrub tasks for Btrfs file systems check for errors and send notifications by email. [Documented: RS-214, Shared Folders] The features page describes no data-checksum verification for the RAID layer or for other file systems. [Inferred: from RS-214, where only Btrfs scrubbing and S.M.A.R.T. are listed as integrity checks.] |
| Security | The web interface can use SSL and force SSL, and certificates can be created or imported for the web interface and SSH. [Documented: RS-214, General settings and Certificates] Privileges restrict access to shares for network services without changing Unix permissions. [Documented: RS-214, Users] A scheduled task checks for locked or banned users. [Documented: RS-214, Users] Security updates are installed unattended by the update manager. [Documented: RS-214, Update Manager] A firewall panel is part of the network configuration. [Documented: RS-214, Network configuration] Encryption of stored data is not described in the pages read. [Unverified: UC-209] |
| Limitations | The documentation says OMV is primarily designed for home environments and small home offices and is not limited to them. [Documented: RS-213] FTP was removed from the core in version 6 and TFTP in version 4, and both are now plugins. [Documented: RS-214, Services] Of the listed RAID levels, none is described as protecting against corruption that is not a device failure. [Inferred: from RS-214, which lists RAID levels and S.M.A.R.T. and no data checksums.] Wi-Fi configuration supports only WPA and WPA2. [Documented: RS-214, Network configuration] |

## 2. Adopted lessons

| Lesson | Reason |
|---|---|
| A NAS can be assembled from standard Linux parts (software RAID, a file system, rsync, Samba, NFS) behind one management interface. | It shows that a Hub can run on commodity Linux without proprietary storage. It supports the deployment-topology work and the platform matrix for NAS (task 3.7). |
| Notifications integrated into scheduled tasks, S.M.A.R.T. and scrubs, with a script interface for custom sinks. | The Ecosystem needs storage health reported through its own notification path (ADR-025 on disaster recovery and storage health). A pluggable sink is a pattern to reuse. |
| Scheduled scrub and S.M.A.R.T. tests as default administrative tasks. | They support the integrity-scrubbing policy (R10, ADR-020). |
| A plugin boundary between the base system and optional services. | It matches the modular-monolith decision with explicit module boundaries (design, Architecture). |

## 3. Rejected lessons

| Lesson | Reason |
|---|---|
| Scheduled rsync and same-file-system snapshots as the backup mechanism. | A snapshot on the same Btrfs file system shares its failure domain, and a mirror that propagates deletions is not an independent copy (3.3, 26.12). The documentation shows no retention, validation or restore step, which the Ecosystem requires for every Recovery_Point (12.8, 12.12). |
| RAID level choice as the main data-protection control. | Disk_Redundancy is not a backup (3.3, 3.4). The RAID levels listed show no corruption detection. [Inferred: see the Integrity row.] |
| A shared-folder model with no content or asset model. | The Ecosystem needs Media_Asset identity, pairing and provenance above the file level (R9). OMV leaves that to applications on top. |
| Email as the only described alert path for scrub and S.M.A.R.T. results. | The Ecosystem needs a recorded health state per Replica and Storage_Node (10.6), not only a notification. [Inferred: from RS-214, where results are sent by email and no stored health model is described.] |
