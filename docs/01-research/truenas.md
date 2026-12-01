# TrueNAS Research

| Field | Value |
|---|---|
| Title | TrueNAS Research |
| Status | Draft |
| Version | 0.1.0 |
| Last updated | 2026-11-30 |
| Linked requirements | [R4](../../.kiro/specs/personal-media-ecosystem/requirements.md) (4.1, 4.2, 4.7, 4.9, 4.10) |

This document is the research entry for TrueNAS, a network-attached storage operating system. It covers the dimensions of requirement 4.2 and ends with adopted lessons, rejected lessons and the reason for each (4.9). Claim labels, the source format and the unavailable-source rule follow [research-conventions.md](./research-conventions.md). Headers and links follow [CONVENTIONS.md](../CONVENTIONS.md). Sources `RS-205` to `RS-212` are defined in the [source register](./research-conventions.md#6-source-register). Unverified claims `UC-200` to `UC-204` are in the [unverified-claims index](../10-validation/unverified-claims-index.md).

## Source availability (4.10)

Six of the eight TrueNAS sources could not be used on 2026-11-30. The pages for storage tutorials, pools, data protection, the SCALE documentation root, the SCALE 25.04 documentation and the community-edition product page returned HTTP 504, HTTP 502 or no readable content (`RS-207` to `RS-212`). Only the documentation hub (`RS-205`) and the middleware repository README (`RS-206`) were read. Following research-conventions section 3, every claim that depends only on an unavailable source is Unverified and indexed, and no gap was filled from memory or from another product's documentation. The page set is to be retried at the next research pass. This research did not run TrueNAS or read its source code beyond the README, so no claim is Observed.

## 1. Dimension table

| Dimension | Findings |
|---|---|
| Architecture | TrueNAS has a middleware source repository that covers the CORE, Enterprise and SCALE editions. [Documented: RS-206] That repository is built from Debian packaging files. [Documented: RS-206] The documentation is open source, maintained by the TrueNAS team with community contributions, and offered per product and version, with archived and unmaintained documentation for releases that are no longer recommended. [Documented: RS-205] The role of the middleware as a management layer above the operating system's storage stack is not stated in the pages read. [Inferred: from RS-206, where the repository is named "middleware" and holds the release-level packaging, and from the absence of storage code descriptions in the README.] The operating system base and the way the middleware drives storage are not documented in the sources read. [Unverified: UC-200] |
| Data model | The pages read describe no data model. Storage objects such as pools and datasets are not defined in the available sources. [Unverified: UC-200] |
| Storage | Pool layout, file systems and share types are not described in the sources read. [Unverified: UC-200] Sharing protocols offered to clients are not described in the sources read. [Unverified: UC-204] |
| Replication | Scheduled snapshot and replication tasks are not described in the sources read. [Unverified: UC-201] |
| Backup | The data-protection documentation page was unavailable (`RS-208`). Whether and how TrueNAS offers backup to remote or cloud targets is not established. [Unverified: UC-201] |
| Integrity | Scheduled scrubbing, health alerts and disk monitoring are not described in the sources read. [Unverified: UC-202] |
| Security | The repository README gives a responsible-disclosure process for vulnerabilities and asks reporters not to use public issues. [Documented: RS-206] Encryption at rest and access-control features are not described in the sources read. [Unverified: UC-203] |
| Limitations | The documentation hub states that documentation for past versions is archived and unmaintained, and that current and future releases are those recommended by the TrueNAS software status page. [Documented: RS-205] A reader therefore cannot assume that a described capability exists in an older or newer release. [Inferred: from RS-205, where documentation is split per version and old versions are unmaintained.] All other limitations are not established. [Unverified: UC-200] |

## 2. Adopted lessons

| Lesson | Reason |
|---|---|
| Record the product version next to every claim and treat documentation as version-specific. | RS-205 states that documentation is split per version. The register already records a version field per source (research-conventions section 2), and capability claims about a NAS appliance must name the release they apply to. |
| Keep the Ecosystem's Hub and Storage_Node deployment independent of one appliance's management layer. | The only documented structure is a management middleware per edition (RS-206). [Inferred: an Ecosystem component that calls an appliance-specific middleware is bound to that appliance's release cycle, from RS-205 and RS-206.] A NAS appliance is treated as a host or a Storage_Target, and the Ecosystem does not require appliance features. |
| Publish a vulnerability-reporting process. | RS-206 shows a private disclosure route in the repository. The Blueprint's security documents should name one for the implemented system. |

## 3. Rejected lessons

| Lesson | Reason |
|---|---|
| Using TrueNAS storage, snapshot, replication or scrub features as a design input. | No usable source describes them (UC-200 to UC-204). A decision does not rely on an Unverified claim as if it were confirmed (research-conventions 1.2, rule 4). The entry is revisited when the unavailable pages are reached. |
| Assuming TrueNAS behavior from the behavior of a file system it may use. | Research-conventions section 3 forbids filling a gap from a different product. The [ZFS research](./zfs.md) covers ZFS on its own sources and does not transfer to TrueNAS. |
