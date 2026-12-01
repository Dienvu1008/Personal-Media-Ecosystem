# Date Audit

| Field | Value |
|---|---|
| Title | Date Audit |
| Status | Draft |
| Version | 0.2.2 |
| Last updated | 2026-11-30 |
| Linked requirements | [R21](../../.kiro/specs/personal-media-ecosystem/requirements.md) (21.5, 21.6), [R25](../../.kiro/specs/personal-media-ecosystem/requirements.md) (25.2) |

## 1. Purpose and method

This audit classifies the Last updated header value of every Markdown document under docs/ using the four date kinds in [CONVENTIONS section 5](../CONVENTIONS.md#5-date-conventions-rd-04-d-04a-d-08a): actual date, placeholder, unknown historical date (date not recorded) and unverified future date. Approval dates in the amendment log are covered in section 5.

Method (task 19.4, 2026-11-30):

- The verified clock date is 2026-11-30 (system clock, UTC+7 local time).
- The header date comes from the Last updated row in the first 25 lines of each file. The file modification time comes from the file system. A script recounted the documents.
- Execution timestamps come from .kiro/specs/personal-media-ecosystem/tasks.meta.json (epoch milliseconds). All 230 timestamps fall on 2026-11-30 between 04:55:28 and 09:08:21 UTC (11:55 to 16:08 local). Tasks 19.1 to 19.6 ran between 15:33 and 16:08 local.
- A header counts as an actual date only when it equals the modification date and the verified clock date. No header date was edited by this task except CONVENTIONS.md, requirements-review.md (header added) and the amendment log table cells listed in section 5. The audit file itself is not listed in the table (its header is an actual date, 2026-11-30).

## 2. Summary

| Class | Documents |
|---|---|
| actual date | 69 |
| placeholder | 17 |
| unverified future date | 30 (2026-12-01: 10, 2026-12-02: 3, 2026-12-03: 8, 2026-12-04: 9) |
| template token (not a date) | 1 |
| no header | 0 |
| Total listed | 117 (plus this file, actual date) |

## 3. Documents dated 2026-12-01 to 2026-12-04

The task text expected 19 documents. A script count finds 30. The earlier tasks 19.1 to 19.5 reset some headers to 2026-11-30, which are now classed as actual dates and appear in section 4. The 30 documents below still carry a later date.

Source analysis:

- Every modification time of these files is 2026-11-30, between 13:48 and 16:06 local (06:48 to 09:06 UTC). The headers claim dates 1 to 4 days after the modification date, so the files were not edited on the dates they state.
- No timestamp in tasks.meta.json is later than 2026-11-30 09:08 UTC, so no task execution happened on 2026-12-01 to 2026-12-04.
- The file system and task metadata give no evidence of a real 2026-12-0x event. The dates most likely come from an earlier task writing a date that was not taken from the clock. The amendment log records the same issue for 2026-12-01 (N-01 in [reviewer-remediation-plan](./reviewer-remediation-plan.md)). This is an inference. The true author of each date is not established.
- Class: **unverified future date** for all of them. The headers are not edited and not replaced by 2026-11-30. The Reviewer decides the correct value.

## 4. Classification of every document

| Document | Header date | File modification time | Class | Evidence / source |
|---|---|---|---|---|
| [docs/00-product/index.md](../00-product/index.md) | 2026-12-04 | 2026-11-30 16:06 (UTC+7) | unverified future date | Header is later than the verified clock 2026-11-30. File modified 2026-11-30, so the file was not edited on 2026-12-04. No source found: no execution in tasks.meta.json is later than 2026-11-30 09:08 UTC. |
| [docs/00-product/vision.md](../00-product/vision.md) | 2025-01-01 | 2026-11-30 14:14 (UTC+7) | placeholder | Value 2025-01-01 is the placeholder. File modified 2026-11-30, so the header does not record the edit date. Not used for ordering. |
| [docs/01-research/apple-photos.md](../01-research/apple-photos.md) | 2026-11-30 | 2026-11-30 12:08 (UTC+7) | actual date | Header equals the modification date 2026-11-30 and the verified clock date. |
| [docs/01-research/backup-snapshot-systems.md](../01-research/backup-snapshot-systems.md) | 2026-11-30 | 2026-11-30 12:05 (UTC+7) | actual date | Header equals the modification date 2026-11-30 and the verified clock date. |
| [docs/01-research/btrfs.md](../01-research/btrfs.md) | 2026-11-30 | 2026-11-30 12:09 (UTC+7) | actual date | Header equals the modification date 2026-11-30 and the verified clock date. |
| [docs/01-research/ceph.md](../01-research/ceph.md) | 2026-11-30 | 2026-11-30 12:09 (UTC+7) | actual date | Header equals the modification date 2026-11-30 and the verified clock date. |
| [docs/01-research/cloud-storage.md](../01-research/cloud-storage.md) | 2026-11-30 | 2026-11-30 12:05 (UTC+7) | actual date | Header equals the modification date 2026-11-30 and the verified clock date. |
| [docs/01-research/digikam.md](../01-research/digikam.md) | 2026-11-30 | 2026-11-30 12:07 (UTC+7) | actual date | Header equals the modification date 2026-11-30 and the verified clock date. |
| [docs/01-research/google-photos.md](../01-research/google-photos.md) | 2026-11-30 | 2026-11-30 12:09 (UTC+7) | actual date | Header equals the modification date 2026-11-30 and the verified clock date. |
| [docs/01-research/immich.md](../01-research/immich.md) | 2026-11-30 | 2026-11-30 12:06 (UTC+7) | actual date | Header equals the modification date 2026-11-30 and the verified clock date. |
| [docs/01-research/librephotos.md](../01-research/librephotos.md) | 2026-11-30 | 2026-11-30 12:07 (UTC+7) | actual date | Header equals the modification date 2026-11-30 and the verified clock date. |
| [docs/01-research/minio.md](../01-research/minio.md) | 2026-11-30 | 2026-11-30 12:10 (UTC+7) | actual date | Header equals the modification date 2026-11-30 and the verified clock date. |
| [docs/01-research/nextcloud-photos.md](../01-research/nextcloud-photos.md) | 2026-11-30 | 2026-11-30 12:07 (UTC+7) | actual date | Header equals the modification date 2026-11-30 and the verified clock date. |
| [docs/01-research/openmediavault.md](../01-research/openmediavault.md) | 2026-11-30 | 2026-11-30 12:07 (UTC+7) | actual date | Header equals the modification date 2026-11-30 and the verified clock date. |
| [docs/01-research/photoprism.md](../01-research/photoprism.md) | 2026-11-30 | 2026-11-30 12:06 (UTC+7) | actual date | Header equals the modification date 2026-11-30 and the verified clock date. |
| [docs/01-research/platform-capability-matrix.md](../01-research/platform-capability-matrix.md) | 2026-11-30 | 2026-11-30 12:21 (UTC+7) | actual date | Header equals the modification date 2026-11-30 and the verified clock date. |
| [docs/01-research/research-conventions.md](../01-research/research-conventions.md) | 2026-11-30 | 2026-11-30 16:01 (UTC+7) | actual date | Header equals the modification date 2026-11-30 and the verified clock date. |
| [docs/01-research/storage-protection-comparison.md](../01-research/storage-protection-comparison.md) | 2026-11-30 | 2026-11-30 12:04 (UTC+7) | actual date | Header equals the modification date 2026-11-30 and the verified clock date. |
| [docs/01-research/syncthing.md](../01-research/syncthing.md) | 2026-11-30 | 2026-11-30 12:23 (UTC+7) | actual date | Header equals the modification date 2026-11-30 and the verified clock date. |
| [docs/01-research/technology-evaluation.md](../01-research/technology-evaluation.md) | 2026-12-04 | 2026-11-30 14:36 (UTC+7) | unverified future date | Header is later than the verified clock 2026-11-30. File modified 2026-11-30, so the file was not edited on 2026-12-04. No source found: no execution in tasks.meta.json is later than 2026-11-30 09:08 UTC. |
| [docs/01-research/truenas.md](../01-research/truenas.md) | 2026-11-30 | 2026-11-30 12:07 (UTC+7) | actual date | Header equals the modification date 2026-11-30 and the verified clock date. |
| [docs/01-research/unraid.md](../01-research/unraid.md) | 2026-11-30 | 2026-11-30 12:08 (UTC+7) | actual date | Header equals the modification date 2026-11-30 and the verified clock date. |
| [docs/01-research/zfs.md](../01-research/zfs.md) | 2026-11-30 | 2026-11-30 12:08 (UTC+7) | actual date | Header equals the modification date 2026-11-30 and the verified clock date. |
| [docs/02-architecture/context.md](../02-architecture/context.md) | 2025-01-01 | 2026-11-30 12:27 (UTC+7) | placeholder | Value 2025-01-01 is the placeholder. File modified 2026-11-30, so the header does not record the edit date. Not used for ordering. |
| [docs/02-architecture/deployment-topologies.md](../02-architecture/deployment-topologies.md) | 2026-12-02 | 2026-11-30 14:33 (UTC+7) | unverified future date | Header is later than the verified clock 2026-11-30. File modified 2026-11-30, so the file was not edited on 2026-12-02. No source found: no execution in tasks.meta.json is later than 2026-11-30 09:08 UTC. |
| [docs/02-architecture/domain-lifecycle.md](../02-architecture/domain-lifecycle.md) | 2026-11-30 | 2026-11-30 15:51 (UTC+7) | actual date | Header equals the modification date 2026-11-30 and the verified clock date. |
| [docs/02-architecture/domain-model.md](../02-architecture/domain-model.md) | 2026-11-30 | 2026-11-30 15:50 (UTC+7) | actual date | Header equals the modification date 2026-11-30 and the verified clock date. |
| [docs/02-architecture/engineering-rules.md](../02-architecture/engineering-rules.md) | 2025-01-01 | 2026-11-30 12:58 (UTC+7) | placeholder | Value 2025-01-01 is the placeholder. File modified 2026-11-30, so the header does not record the edit date. Not used for ordering. |
| [docs/02-architecture/glossary.md](../02-architecture/glossary.md) | 2025-01-01 | 2026-11-30 11:57 (UTC+7) | placeholder | Value 2025-01-01 is the placeholder. File modified 2026-11-30, so the header does not record the edit date. Not used for ordering. |
| [docs/02-architecture/logical-layers.md](../02-architecture/logical-layers.md) | 2025-01-01 | 2026-11-30 12:28 (UTC+7) | placeholder | Value 2025-01-01 is the placeholder. File modified 2026-11-30, so the header does not record the edit date. Not used for ordering. |
| [docs/02-architecture/modular-monolith-evaluation.md](../02-architecture/modular-monolith-evaluation.md) | 2025-01-01 | 2026-11-30 12:27 (UTC+7) | placeholder | Value 2025-01-01 is the placeholder. File modified 2026-11-30, so the header does not record the edit date. Not used for ordering. |
| [docs/02-architecture/operating-modes.md](../02-architecture/operating-modes.md) | 2025-01-01 | 2026-11-30 12:28 (UTC+7) | placeholder | Value 2025-01-01 is the placeholder. File modified 2026-11-30, so the header does not record the edit date. Not used for ordering. |
| [docs/02-architecture/subsystem-separation.md](../02-architecture/subsystem-separation.md) | 2025-01-01 | 2026-11-30 12:28 (UTC+7) | placeholder | Value 2025-01-01 is the placeholder. File modified 2026-11-30, so the header does not record the edit date. Not used for ordering. |
| [docs/03-governance/fitness-functions.md](../03-governance/fitness-functions.md) | 2026-11-30 | 2026-11-30 15:41 (UTC+7) | actual date | Header equals the modification date 2026-11-30 and the verified clock date. |
| [docs/03-governance/governance-kernel.md](../03-governance/governance-kernel.md) | 2026-11-30 | 2026-11-30 15:36 (UTC+7) | actual date | Header equals the modification date 2026-11-30 and the verified clock date. |
| [docs/03-governance/invariant-catalog.md](../03-governance/invariant-catalog.md) | 2025-01-01 | 2026-11-30 12:37 (UTC+7) | placeholder | Value 2025-01-01 is the placeholder. File modified 2026-11-30, so the header does not record the edit date. Not used for ordering. |
| [docs/03-governance/invariants-schema.md](../03-governance/invariants-schema.md) | 2025-01-01 | 2026-11-30 12:40 (UTC+7) | placeholder | Value 2025-01-01 is the placeholder. File modified 2026-11-30, so the header does not record the edit date. Not used for ordering. |
| [docs/03-governance/threat-model.md](../03-governance/threat-model.md) | 2025-01-01 | 2026-11-30 12:36 (UTC+7) | placeholder | Value 2025-01-01 is the placeholder. File modified 2026-11-30, so the header does not record the edit date. Not used for ordering. |
| [docs/04-media/media-discovery-and-management.md](../04-media/media-discovery-and-management.md) | 2026-11-30 | 2026-11-30 12:44 (UTC+7) | actual date | Header equals the modification date 2026-11-30 and the verified clock date. |
| [docs/05-synchronization/deletion-lifecycle-and-purge.md](../05-synchronization/deletion-lifecycle-and-purge.md) | 2025-01-01 | 2026-11-30 12:46 (UTC+7) | placeholder | Value 2025-01-01 is the placeholder. File modified 2026-11-30, so the header does not record the edit date. Not used for ordering. |
| [docs/05-synchronization/device-sync-and-ingestion.md](../05-synchronization/device-sync-and-ingestion.md) | 2025-01-01 | 2026-11-30 12:42 (UTC+7) | placeholder | Value 2025-01-01 is the placeholder. File modified 2026-11-30, so the header does not record the edit date. Not used for ordering. |
| [docs/05-synchronization/offline-versioning-migration.md](../05-synchronization/offline-versioning-migration.md) | 2025-01-01 | 2026-11-30 12:43 (UTC+7) | placeholder | Value 2025-01-01 is the placeholder. File modified 2026-11-30, so the header does not record the edit date. Not used for ordering. |
| [docs/06-storage/catalog-replication.md](../06-storage/catalog-replication.md) | 2026-11-30 | 2026-11-30 12:56 (UTC+7) | actual date | Header equals the modification date 2026-11-30 and the verified clock date. |
| [docs/06-storage/failover.md](../06-storage/failover.md) | 2026-11-30 | 2026-11-30 12:52 (UTC+7) | actual date | Header equals the modification date 2026-11-30 and the verified clock date. |
| [docs/06-storage/node-device-lifecycle.md](../06-storage/node-device-lifecycle.md) | 2026-11-30 | 2026-11-30 15:41 (UTC+7) | actual date | Header equals the modification date 2026-11-30 and the verified clock date. |
| [docs/06-storage/replication-integrity-health.md](../06-storage/replication-integrity-health.md) | 2026-11-30 | 2026-11-30 12:53 (UTC+7) | actual date | Header equals the modification date 2026-11-30 and the verified clock date. |
| [docs/06-storage/storage-architecture.md](../06-storage/storage-architecture.md) | 2026-11-30 | 2026-11-30 14:53 (UTC+7) | actual date | Header equals the modification date 2026-11-30 and the verified clock date. |
| [docs/07-backup-recovery/backup-architecture.md](../07-backup-recovery/backup-architecture.md) | 2025-01-01 | 2026-11-30 13:08 (UTC+7) | placeholder | Value 2025-01-01 is the placeholder. File modified 2026-11-30, so the header does not record the edit date. Not used for ordering. |
| [docs/07-backup-recovery/restore-and-protection-policy.md](../07-backup-recovery/restore-and-protection-policy.md) | 2026-11-30 | 2026-11-30 14:52 (UTC+7) | actual date | Header equals the modification date 2026-11-30 and the verified clock date. |
| [docs/07-backup-recovery/runbooks/00-overview.md](../07-backup-recovery/runbooks/00-overview.md) | 2026-12-02 | 2026-11-30 14:32 (UTC+7) | unverified future date | Header is later than the verified clock 2026-11-30. File modified 2026-11-30, so the file was not edited on 2026-12-02. No source found: no execution in tasks.meta.json is later than 2026-11-30 09:08 UTC. |
| [docs/07-backup-recovery/runbooks/01-primary-disk-failure.md](../07-backup-recovery/runbooks/01-primary-disk-failure.md) | 2026-12-04 | 2026-11-30 14:32 (UTC+7) | unverified future date | Header is later than the verified clock 2026-11-30. File modified 2026-11-30, so the file was not edited on 2026-12-04. No source found: no execution in tasks.meta.json is later than 2026-11-30 09:08 UTC. |
| [docs/07-backup-recovery/runbooks/02-primary-pc-failure.md](../07-backup-recovery/runbooks/02-primary-pc-failure.md) | 2026-12-04 | 2026-11-30 14:32 (UTC+7) | unverified future date | Header is later than the verified clock 2026-11-30. File modified 2026-11-30, so the file was not edited on 2026-12-04. No source found: no execution in tasks.meta.json is later than 2026-11-30 09:08 UTC. |
| [docs/07-backup-recovery/runbooks/03-secondary-node-failure.md](../07-backup-recovery/runbooks/03-secondary-node-failure.md) | 2026-11-30 | 2026-11-30 13:23 (UTC+7) | actual date | Header equals the modification date 2026-11-30 and the verified clock date. |
| [docs/07-backup-recovery/runbooks/04-backup-repository-failure.md](../07-backup-recovery/runbooks/04-backup-repository-failure.md) | 2026-11-30 | 2026-11-30 13:23 (UTC+7) | actual date | Header equals the modification date 2026-11-30 and the verified clock date. |
| [docs/07-backup-recovery/runbooks/05-ransomware-infection.md](../07-backup-recovery/runbooks/05-ransomware-infection.md) | 2026-11-30 | 2026-11-30 13:24 (UTC+7) | actual date | Header equals the modification date 2026-11-30 and the verified clock date. |
| [docs/07-backup-recovery/runbooks/06-accidental-deletion.md](../07-backup-recovery/runbooks/06-accidental-deletion.md) | 2026-11-30 | 2026-11-30 13:24 (UTC+7) | actual date | Header equals the modification date 2026-11-30 and the verified clock date. |
| [docs/07-backup-recovery/runbooks/07-database-corruption.md](../07-backup-recovery/runbooks/07-database-corruption.md) | 2026-12-04 | 2026-11-30 14:32 (UTC+7) | unverified future date | Header is later than the verified clock 2026-11-30. File modified 2026-11-30, so the file was not edited on 2026-12-04. No source found: no execution in tasks.meta.json is later than 2026-11-30 09:08 UTC. |
| [docs/07-backup-recovery/runbooks/08-complete-site-loss.md](../07-backup-recovery/runbooks/08-complete-site-loss.md) | 2026-11-30 | 2026-11-30 13:25 (UTC+7) | actual date | Header equals the modification date 2026-11-30 and the verified clock date. |
| [docs/07-backup-recovery/runbooks/09-lost-encryption-keys.md](../07-backup-recovery/runbooks/09-lost-encryption-keys.md) | 2026-11-30 | 2026-11-30 13:25 (UTC+7) | actual date | Header equals the modification date 2026-11-30 and the verified clock date. |
| [docs/07-backup-recovery/runbooks/10-cloud-provider-unavailable.md](../07-backup-recovery/runbooks/10-cloud-provider-unavailable.md) | 2026-11-30 | 2026-11-30 13:25 (UTC+7) | actual date | Header equals the modification date 2026-11-30 and the verified clock date. |
| [docs/07-backup-recovery/runbooks/11-lost-or-stolen-device.md](../07-backup-recovery/runbooks/11-lost-or-stolen-device.md) | 2026-11-30 | 2026-11-30 13:26 (UTC+7) | actual date | Header equals the modification date 2026-11-30 and the verified clock date. |
| [docs/07-backup-recovery/runbooks/12-silent-corruption.md](../07-backup-recovery/runbooks/12-silent-corruption.md) | 2026-11-30 | 2026-11-30 13:26 (UTC+7) | actual date | Header equals the modification date 2026-11-30 and the verified clock date. |
| [docs/07-backup-recovery/runbooks/13-nas-loss.md](../07-backup-recovery/runbooks/13-nas-loss.md) | 2026-11-30 | 2026-11-30 13:26 (UTC+7) | actual date | Header equals the modification date 2026-11-30 and the verified clock date. |
| [docs/07-backup-recovery/validation-policy.md](../07-backup-recovery/validation-policy.md) | 2025-01-01 | 2026-11-30 13:32 (UTC+7) | placeholder | Value 2025-01-01 is the placeholder. File modified 2026-11-30, so the header does not record the edit date. Not used for ordering. |
| [docs/08-security/device-identity.md](../08-security/device-identity.md) | 2026-11-30 | 2026-11-30 15:41 (UTC+7) | actual date | Header equals the modification date 2026-11-30 and the verified clock date. |
| [docs/08-security/key-management.md](../08-security/key-management.md) | 2026-11-30 | 2026-11-30 16:06 (UTC+7) | actual date | Header equals the modification date 2026-11-30 and the verified clock date. |
| [docs/08-security/node-trust.md](../08-security/node-trust.md) | 2026-11-30 | 2026-11-30 13:10 (UTC+7) | actual date | Header equals the modification date 2026-11-30 and the verified clock date. |
| [docs/08-security/privacy-class-and-vault.md](../08-security/privacy-class-and-vault.md) | 2026-11-30 | 2026-11-30 13:14 (UTC+7) | actual date | Header equals the modification date 2026-11-30 and the verified clock date. |
| [docs/09-ai/ai-architecture.md](../09-ai/ai-architecture.md) | 2026-11-30 | 2026-11-30 15:37 (UTC+7) | actual date | Header equals the modification date 2026-11-30 and the verified clock date. |
| [docs/10-validation/acceptance-groups.md](../10-validation/acceptance-groups.md) | 2026-11-30 | 2026-11-30 15:51 (UTC+7) | actual date | Header equals the modification date 2026-11-30 and the verified clock date. |
| [docs/10-validation/amendment-log.md](../10-validation/amendment-log.md) | 2026-11-30 | 2026-11-30 16:09 (UTC+7) | actual date | Header equals the modification date 2026-11-30 and the verified clock date. |
| [docs/10-validation/assumptions-log.md](../10-validation/assumptions-log.md) | 2026-12-04 | 2026-11-30 16:06 (UTC+7) | unverified future date | Header is later than the verified clock 2026-11-30. File modified 2026-11-30, so the file was not edited on 2026-12-04. No source found: no execution in tasks.meta.json is later than 2026-11-30 09:08 UTC. |
| [docs/10-validation/capacity-performance-model.md](../10-validation/capacity-performance-model.md) | 2026-12-01 | 2026-11-30 13:48 (UTC+7) | unverified future date | Header is later than the verified clock 2026-11-30. File modified 2026-11-30, so the file was not edited on 2026-12-01. No source found: no execution in tasks.meta.json is later than 2026-11-30 09:08 UTC. |
| [docs/10-validation/consistency-review.md](../10-validation/consistency-review.md) | 2026-12-04 | 2026-11-30 15:00 (UTC+7) | unverified future date | Header is later than the verified clock 2026-11-30. File modified 2026-11-30, so the file was not edited on 2026-12-04. No source found: no execution in tasks.meta.json is later than 2026-11-30 09:08 UTC. |
| [docs/10-validation/final-report.md](../10-validation/final-report.md) | 2026-12-04 | 2026-11-30 15:10 (UTC+7) | unverified future date | Header is later than the verified clock 2026-11-30. File modified 2026-11-30, so the file was not edited on 2026-12-04. No source found: no execution in tasks.meta.json is later than 2026-11-30 09:08 UTC. |
| [docs/10-validation/rd-05-deadline-proposal.md](../10-validation/rd-05-deadline-proposal.md) | 2026-11-30 | 2026-11-30 15:49 (UTC+7) | actual date | Header equals the modification date 2026-11-30 and the verified clock date. |
| [docs/10-validation/recovery-test-plan.md](../10-validation/recovery-test-plan.md) | 2026-12-01 | 2026-11-30 14:00 (UTC+7) | unverified future date | Header is later than the verified clock 2026-11-30. File modified 2026-11-30, so the file was not edited on 2026-12-01. No source found: no execution in tasks.meta.json is later than 2026-11-30 09:08 UTC. |
| [docs/10-validation/reviewer-decisions.md](../10-validation/reviewer-decisions.md) | 2026-12-01 | 2026-11-30 14:52 (UTC+7) | unverified future date | Header is later than the verified clock 2026-11-30. File modified 2026-11-30, so the file was not edited on 2026-12-01. No source found: no execution in tasks.meta.json is later than 2026-11-30 09:08 UTC. |
| [docs/10-validation/reviewer-remediation-plan.md](../10-validation/reviewer-remediation-plan.md) | 2026-11-30 | 2026-11-30 15:28 (UTC+7) | actual date | Header equals the modification date 2026-11-30 and the verified clock date. |
| [docs/10-validation/risk-register.md](../10-validation/risk-register.md) | 2026-12-03 | 2026-11-30 14:13 (UTC+7) | unverified future date | Header is later than the verified clock 2026-11-30. File modified 2026-11-30, so the file was not edited on 2026-12-03. No source found: no execution in tasks.meta.json is later than 2026-11-30 09:08 UTC. |
| [docs/10-validation/rpo-rto-matrix.md](../10-validation/rpo-rto-matrix.md) | 2026-12-02 | 2026-11-30 14:33 (UTC+7) | unverified future date | Header is later than the verified clock 2026-11-30. File modified 2026-11-30, so the file was not edited on 2026-12-02. No source found: no execution in tasks.meta.json is later than 2026-11-30 09:08 UTC. |
| [docs/10-validation/scenario-catalog.md](../10-validation/scenario-catalog.md) | 2025-01-01 | 2026-11-30 14:01 (UTC+7) | placeholder | Value 2025-01-01 is the placeholder. File modified 2026-11-30, so the header does not record the edit date. Not used for ordering. |
| [docs/10-validation/sensitivity-benchmark-slo.md](../10-validation/sensitivity-benchmark-slo.md) | 2026-12-01 | 2026-11-30 13:53 (UTC+7) | unverified future date | Header is later than the verified clock 2026-11-30. File modified 2026-11-30, so the file was not edited on 2026-12-01. No source found: no execution in tasks.meta.json is later than 2026-11-30 09:08 UTC. |
| [docs/10-validation/traceability-matrix.md](../10-validation/traceability-matrix.md) | 2026-11-30 | 2026-11-30 16:07 (UTC+7) | actual date | Header equals the modification date 2026-11-30 and the verified clock date. |
| [docs/10-validation/unverified-claims-index.md](../10-validation/unverified-claims-index.md) | 2026-12-03 | 2026-11-30 16:06 (UTC+7) | unverified future date | Header is later than the verified clock 2026-11-30. File modified 2026-11-30, so the file was not edited on 2026-12-03. No source found: no execution in tasks.meta.json is later than 2026-11-30 09:08 UTC. |
| [docs/11-decisions/ADR-001.md](../11-decisions/ADR-001.md) | 2026-11-30 | 2026-11-30 14:35 (UTC+7) | actual date | Header equals the modification date 2026-11-30 and the verified clock date. |
| [docs/11-decisions/ADR-002.md](../11-decisions/ADR-002.md) | 2026-11-30 | 2026-11-30 14:17 (UTC+7) | actual date | Header equals the modification date 2026-11-30 and the verified clock date. |
| [docs/11-decisions/ADR-003.md](../11-decisions/ADR-003.md) | 2026-11-30 | 2026-11-30 14:35 (UTC+7) | actual date | Header equals the modification date 2026-11-30 and the verified clock date. |
| [docs/11-decisions/ADR-004.md](../11-decisions/ADR-004.md) | 2026-11-30 | 2026-11-30 14:35 (UTC+7) | actual date | Header equals the modification date 2026-11-30 and the verified clock date. |
| [docs/11-decisions/ADR-005.md](../11-decisions/ADR-005.md) | 2026-11-30 | 2026-11-30 14:18 (UTC+7) | actual date | Header equals the modification date 2026-11-30 and the verified clock date. |
| [docs/11-decisions/ADR-006.md](../11-decisions/ADR-006.md) | 2026-11-30 | 2026-11-30 14:17 (UTC+7) | actual date | Header equals the modification date 2026-11-30 and the verified clock date. |
| [docs/11-decisions/ADR-007.md](../11-decisions/ADR-007.md) | 2026-12-01 | 2026-11-30 14:35 (UTC+7) | unverified future date | Header is later than the verified clock 2026-11-30. File modified 2026-11-30, so the file was not edited on 2026-12-01. No source found: no execution in tasks.meta.json is later than 2026-11-30 09:08 UTC. |
| [docs/11-decisions/ADR-008.md](../11-decisions/ADR-008.md) | 2026-12-01 | 2026-11-30 14:35 (UTC+7) | unverified future date | Header is later than the verified clock 2026-11-30. File modified 2026-11-30, so the file was not edited on 2026-12-01. No source found: no execution in tasks.meta.json is later than 2026-11-30 09:08 UTC. |
| [docs/11-decisions/ADR-009.md](../11-decisions/ADR-009.md) | 2026-12-01 | 2026-11-30 14:35 (UTC+7) | unverified future date | Header is later than the verified clock 2026-11-30. File modified 2026-11-30, so the file was not edited on 2026-12-01. No source found: no execution in tasks.meta.json is later than 2026-11-30 09:08 UTC. |
| [docs/11-decisions/ADR-010.md](../11-decisions/ADR-010.md) | 2026-12-01 | 2026-11-30 14:35 (UTC+7) | unverified future date | Header is later than the verified clock 2026-11-30. File modified 2026-11-30, so the file was not edited on 2026-12-01. No source found: no execution in tasks.meta.json is later than 2026-11-30 09:08 UTC. |
| [docs/11-decisions/ADR-011.md](../11-decisions/ADR-011.md) | 2026-12-01 | 2026-11-30 14:54 (UTC+7) | unverified future date | Header is later than the verified clock 2026-11-30. File modified 2026-11-30, so the file was not edited on 2026-12-01. No source found: no execution in tasks.meta.json is later than 2026-11-30 09:08 UTC. |
| [docs/11-decisions/ADR-012.md](../11-decisions/ADR-012.md) | 2026-12-01 | 2026-11-30 14:35 (UTC+7) | unverified future date | Header is later than the verified clock 2026-11-30. File modified 2026-11-30, so the file was not edited on 2026-12-01. No source found: no execution in tasks.meta.json is later than 2026-11-30 09:08 UTC. |
| [docs/11-decisions/ADR-013.md](../11-decisions/ADR-013.md) | 2026-12-03 | 2026-11-30 14:35 (UTC+7) | unverified future date | Header is later than the verified clock 2026-11-30. File modified 2026-11-30, so the file was not edited on 2026-12-03. No source found: no execution in tasks.meta.json is later than 2026-11-30 09:08 UTC. |
| [docs/11-decisions/ADR-014.md](../11-decisions/ADR-014.md) | 2026-12-03 | 2026-11-30 14:17 (UTC+7) | unverified future date | Header is later than the verified clock 2026-11-30. File modified 2026-11-30, so the file was not edited on 2026-12-03. No source found: no execution in tasks.meta.json is later than 2026-11-30 09:08 UTC. |
| [docs/11-decisions/ADR-015.md](../11-decisions/ADR-015.md) | 2026-12-03 | 2026-11-30 14:18 (UTC+7) | unverified future date | Header is later than the verified clock 2026-11-30. File modified 2026-11-30, so the file was not edited on 2026-12-03. No source found: no execution in tasks.meta.json is later than 2026-11-30 09:08 UTC. |
| [docs/11-decisions/ADR-016.md](../11-decisions/ADR-016.md) | 2026-12-03 | 2026-11-30 14:35 (UTC+7) | unverified future date | Header is later than the verified clock 2026-11-30. File modified 2026-11-30, so the file was not edited on 2026-12-03. No source found: no execution in tasks.meta.json is later than 2026-11-30 09:08 UTC. |
| [docs/11-decisions/ADR-017.md](../11-decisions/ADR-017.md) | 2026-12-03 | 2026-11-30 14:18 (UTC+7) | unverified future date | Header is later than the verified clock 2026-11-30. File modified 2026-11-30, so the file was not edited on 2026-12-03. No source found: no execution in tasks.meta.json is later than 2026-11-30 09:08 UTC. |
| [docs/11-decisions/ADR-018.md](../11-decisions/ADR-018.md) | 2026-12-03 | 2026-11-30 14:19 (UTC+7) | unverified future date | Header is later than the verified clock 2026-11-30. File modified 2026-11-30, so the file was not edited on 2026-12-03. No source found: no execution in tasks.meta.json is later than 2026-11-30 09:08 UTC. |
| [docs/11-decisions/ADR-019.md](../11-decisions/ADR-019.md) | 2026-11-30 | 2026-11-30 14:17 (UTC+7) | actual date | Header equals the modification date 2026-11-30 and the verified clock date. |
| [docs/11-decisions/ADR-020.md](../11-decisions/ADR-020.md) | 2026-11-30 | 2026-11-30 14:17 (UTC+7) | actual date | Header equals the modification date 2026-11-30 and the verified clock date. |
| [docs/11-decisions/ADR-021.md](../11-decisions/ADR-021.md) | 2026-11-30 | 2026-11-30 14:57 (UTC+7) | actual date | Header equals the modification date 2026-11-30 and the verified clock date. |
| [docs/11-decisions/ADR-022.md](../11-decisions/ADR-022.md) | 2026-11-30 | 2026-11-30 14:18 (UTC+7) | actual date | Header equals the modification date 2026-11-30 and the verified clock date. |
| [docs/11-decisions/ADR-023.md](../11-decisions/ADR-023.md) | 2026-11-30 | 2026-11-30 14:19 (UTC+7) | actual date | Header equals the modification date 2026-11-30 and the verified clock date. |
| [docs/11-decisions/ADR-024.md](../11-decisions/ADR-024.md) | 2026-11-30 | 2026-11-30 14:19 (UTC+7) | actual date | Header equals the modification date 2026-11-30 and the verified clock date. |
| [docs/11-decisions/ADR-025.md](../11-decisions/ADR-025.md) | 2026-11-30 | 2026-11-30 14:57 (UTC+7) | actual date | Header equals the modification date 2026-11-30 and the verified clock date. |
| [docs/11-decisions/ADR-026.md](../11-decisions/ADR-026.md) | 2026-11-30 | 2026-11-30 16:05 (UTC+7) | actual date | Header equals the modification date 2026-11-30 and the verified clock date. |
| [docs/11-decisions/ADR-TEMPLATE.md](../11-decisions/ADR-TEMPLATE.md) | <YYYY-MM-DD> | 2026-11-30 14:14 (UTC+7) | template token (not a date) | ADR template field text, to be replaced when an ADR is created from the template. |
| [docs/11-decisions/README.md](../11-decisions/README.md) | 2026-12-04 | 2026-11-30 16:05 (UTC+7) | unverified future date | Header is later than the verified clock 2026-11-30. File modified 2026-11-30, so the file was not edited on 2026-12-04. No source found: no execution in tasks.meta.json is later than 2026-11-30 09:08 UTC. |
| [docs/12-roadmap/mvp-evaluation.md](../12-roadmap/mvp-evaluation.md) | 2026-11-30 | 2026-11-30 15:35 (UTC+7) | actual date | Header equals the modification date 2026-11-30 and the verified clock date. |
| [docs/12-roadmap/roadmap.md](../12-roadmap/roadmap.md) | 2026-11-30 | 2026-11-30 16:05 (UTC+7) | actual date | Header equals the modification date 2026-11-30 and the verified clock date. |
| [docs/CONVENTIONS.md](../CONVENTIONS.md) | 2026-11-30 | 2026-11-30 16:10 (UTC+7) | actual date | Header equals the modification date 2026-11-30 and the verified clock date. |
| [docs/requirements-review.md](../requirements-review.md) | 2026-11-30 | 2026-11-30 16:09 (UTC+7) | actual date | Header added in task 19.4 on 2026-11-30 (clock day of the edit). Original review date 2026-11-30 kept in its table. |

## 5. Amendment log dates (approval dates)

Approval dates are separate from document modification dates (CONVENTIONS section 5.1). Result for [amendment-log](./amendment-log.md):

| Entries | Value in log | Class | Evidence |
|---|---|---|---|
| AM-01 to AM-05 | 2025-01-01 (placeholder) | placeholder | Date of the requirements revision that recorded them, not established. |
| AM-06 to AM-08 | date not recorded | unknown historical date | Corrected in task 19.4. They previously showed the placeholder. Appendix F of requirements.md also reads Date: not recorded. |
| AM-09 to AM-13 | 2026-12-01 | unverified future date | Later than the clock 2026-11-30. Recorded by task 17.4, which ran on 2026-11-30 (tasks.meta.json, 14:53 local last execution). Dates left unchanged. |
| AM-14, AM-15 | 2026-11-30 | actual date | Approved via chat on the clock day. |

## 6. Open items for the Reviewer

- State the correct date for the 30 documents above, and for AM-09 to AM-13, or confirm that they stay flagged as unverified.
- docs/00-product/index.md carries the unverified future date 2026-12-04 and was not changed.

## 7. Update of 2026-11-30 (task 20.12)

Sections 1 to 6 above are the audit of task 19.4 and are unchanged. This section adds the documents created after that audit, records the headers that changed since, and gives the census of the repository state at the end of task 20.12. The verified clock date is still 2026-11-30. Basis: header dates read by script from the first 25 lines of each Markdown file, and file modification times from the file system.

### 7.1 Documents missing from the table in section 4

Section 4 lists 117 documents. The files below existed or were created later (tasks 20.1 to 20.11) and were not classified. Each header date equals the file modification date and the clock date, so the class is **actual date**.

| Document | Header date | File modification time | Class | Evidence / source |
|---|---|---|---|---|
| [docs/10-validation/acceptance-assessment/group-A-B.md](./acceptance-assessment/group-A-B.md) | 2026-11-30 | 2026-11-30 16:37 (UTC+7) | actual date | Header equals the modification date and the verified clock date. |
| [docs/10-validation/acceptance-assessment/group-C-D.md](./acceptance-assessment/group-C-D.md) | 2026-11-30 | 2026-11-30 16:53 (UTC+7) | actual date | Header equals the modification date and the verified clock date. |
| [docs/10-validation/acceptance-assessment/group-E-F.md](./acceptance-assessment/group-E-F.md) | 2026-11-30 | 2026-11-30 16:32 (UTC+7) | actual date | Header equals the modification date and the verified clock date. |
| [docs/10-validation/acceptance-assessment/group-G-H.md](./acceptance-assessment/group-G-H.md) | 2026-11-30 | 2026-11-30 16:36 (UTC+7) | actual date | Header equals the modification date and the verified clock date. |
| [docs/10-validation/acceptance-assessment/group-I-J-K.md](./acceptance-assessment/group-I-J-K.md) | 2026-11-30 | 2026-11-30 17:14 (UTC+7) | actual date | Header equals the modification date and the verified clock date. |
| [docs/10-validation/rd-05-capacity-gap.md](./rd-05-capacity-gap.md) | 2026-11-30 | 2026-11-30 16:23 (UTC+7) | actual date | Header equals the modification date and the verified clock date. |
| [docs/10-validation/rd-05-guard-comparison.md](./rd-05-guard-comparison.md) | 2026-11-30 | 2026-11-30 16:21 (UTC+7) | actual date | Header equals the modification date and the verified clock date. |
| [docs/10-validation/rd-05-parameter-evaluation.md](./rd-05-parameter-evaluation.md) | 2026-11-30 | 2026-11-30 16:23 (UTC+7) | actual date | Header equals the modification date and the verified clock date. |
| [docs/10-validation/rd-05-run-liveness-proposal.md](./rd-05-run-liveness-proposal.md) | 2026-11-30 | 2026-11-30 16:23 (UTC+7) | actual date | Header equals the modification date and the verified clock date. |
| [docs/10-validation/risk-disposition.md](./risk-disposition.md) | 2026-11-30 | 2026-11-30 16:21 (UTC+7) | actual date | Header equals the modification date and the verified clock date. |
| [docs/10-validation/mechanical-validation.md](./mechanical-validation.md) | 2026-11-30 | 2026-11-30 17:33 (UTC+7) | actual date | Header equals the modification date and the verified clock date. |
| [docs/10-validation/date-audit.md](./date-audit.md) | 2026-11-30 | edited in task 20.12 | actual date | This file. The header was set to the clock date by the edit that added this section. |

### 7.2 Headers whose class changed since section 4

| Document | Section 4 class | Class now | Reason |
|---|---|---|---|
| [docs/00-product/index.md](../00-product/index.md) | unverified future date (2026-12-04) | actual date (2026-11-30) | The header was reset to the clock date by an earlier edit, and task 20.12 edited the file again (version 0.9.0). Found by mechanical validation 7. |
| [docs/10-validation/risk-register.md](./risk-register.md) | unverified future date (2026-12-03) | actual date (2026-11-30) | Edited in task 20.5 (the UC-800 to UC-816 reference of RK-L03). Found by mechanical validation 7. |
| [docs/10-validation/final-report.md](./final-report.md) | unverified future date (2026-12-04) | actual date (2026-11-30) | Rewritten in task 20.12 (version 0.2.0). The new date is the clock date of the edit. |
| [docs/10-validation/consistency-review.md](./consistency-review.md) | unverified future date (2026-12-04) | actual date (2026-11-30) | Rewritten in task 20.12 (version 0.2.0). |
| [docs/10-validation/reviewer-remediation-plan.md](./reviewer-remediation-plan.md) | actual date (2026-11-30) | actual date (2026-11-30) | Rewritten in task 20.12 (version 0.2.0). Class unchanged. |
| [docs/03-governance/invariants-schema.md](../03-governance/invariants-schema.md) | placeholder (2025-01-01) | actual date (2026-11-30) | Wording of the ADR range corrected in task 20.12 (version 0.1.1). The edit sets the actual date under CONVENTIONS section 5. |
| [docs/03-governance/invariant-catalog.md](../03-governance/invariant-catalog.md) | placeholder (2025-01-01) | actual date (2026-11-30) | Wording of the ADR range corrected in task 20.12 (version 0.1.1). |

### 7.3 Census at the end of task 20.12

| Class | Documents |
|---|---|
| actual date | 87 |
| placeholder (2025-01-01) | 15 |
| unverified future date | 26 (2026-12-01: 10, 2026-12-02: 3, 2026-12-03: 7, 2026-12-04: 6) |
| template token (not a date) | 1 (`ADR-TEMPLATE.md`) |
| Total Markdown files under `docs/` | 129 |

The 26 unverified future dates are the 28 found by mechanical validation 7 (task 20.11) less `final-report.md` and `consistency-review.md`, which task 20.12 rewrote. The 15 placeholders are the 17 of task 20.11 less `invariants-schema.md` and `invariant-catalog.md`. No header of another document was edited. The Reviewer decision on the 26 future dates (decision D-04a) is still open.

### 7.4 Damaged text in sections 1 and 5, repaired

Three places in sections 1 and 5 held a control character where a backslash path was meant: a carriage return before "requirements-review.md" (section 1, last bullet) and before "requirements.md" (section 5, AM-06 to AM-08 row), and a tab before "tasks.meta.json" (section 3). They read "equirements-review.md", "equirements.md" and "asks.meta.json". When task 20.12 edited the version row of this file, the editing tool turned each of the two carriage returns into a line break, which split a bullet and a table row. Task 20.12 then repaired the three places by restoring the file names and joining the split lines. Nothing else in sections 1 to 6 was changed. The finding is CR-20 in [consistency-review](./consistency-review.md).

## 8. Appendix: census after tasks 19 to 21 (task 21.13)

Sections 1 to 7 are unchanged. This appendix records the state read on 2026-11-30 (verified clock date) after the edits of tasks 19 to 21. Basis: the `Last updated` cell read by script from each Markdown file, 132 files under `docs/`. No header of a future-dated file was edited by this task.

| Class | Documents at the end of task 20.12 (section 7.3) | Documents now |
|---|---|---|
| actual date (2026-11-30) | 87 | 115 |
| placeholder (2025-01-01) | 15 | 7 |
| unverified future date | 26 | 8 |
| template token (not a date) | 1 | 1 (`ADR-TEMPLATE.md`) |
| no header (see below) | 0 | 1 |
| Total Markdown files | 129 | 132 |

Since section 7.3, 26 headers changed class: 8 placeholders and 18 unverified future dates were replaced by the actual date 2026-11-30 when the documents were edited (the edit sets the clock date, as in section 7.2). Each of these dates equals the file modification date. Three files were added: `change-register.md` and `rd-05-g1-clarified-guard.md` (actual date, which with the 26 headers makes the rise from 87 to 115) and one file without a header (below). `cleanup-scope-proposal.md`, created by this task after the census, is not counted.

Still future-dated (8), unchanged by design, until the Reviewer states the correct value (decision D-04a):

| Document | Header date |
|---|---|
| [docs/01-research/technology-evaluation.md](../01-research/technology-evaluation.md) | 2026-12-04 |
| [docs/10-validation/assumptions-log.md](./assumptions-log.md) | 2026-12-04 |
| [docs/11-decisions/README.md](../11-decisions/README.md) | 2026-12-04 |
| [docs/11-decisions/ADR-013.md](../11-decisions/ADR-013.md) | 2026-12-03 |
| [docs/11-decisions/ADR-014.md](../11-decisions/ADR-014.md) | 2026-12-03 |
| [docs/11-decisions/ADR-017.md](../11-decisions/ADR-017.md) | 2026-12-03 |
| [docs/10-validation/capacity-performance-model.md](./capacity-performance-model.md) | 2026-12-01 |
| [docs/10-validation/sensitivity-benchmark-slo.md](./sensitivity-benchmark-slo.md) | 2026-12-01 |

Still placeholder-dated (7, `2025-01-01`): `00-product/vision.md`, `02-architecture/context.md`, `02-architecture/logical-layers.md`, `02-architecture/operating-modes.md`, `05-synchronization/device-sync-and-ingestion.md`, `05-synchronization/offline-versioning-migration.md`, `07-backup-recovery/validation-policy.md`.

One Markdown file has no header: `docs/00-product/rd-05-run-liveness-proposal.md`. It holds the implementation plan, not a Blueprint document, and is described in [cleanup-scope-proposal](./cleanup-scope-proposal.md) section 2.3. The audit does not classify it.

The census values change whenever another task edits a header. Re-run the script before relying on them.

## 9. Census after tasks 21.14 to 21.20 (task 21.20)

This note records the header date census at the end of task 21.20 (2026-11-30). It does not rewrite the earlier sections or the section 4 table.

Tasks 21.14 to 21.20 edited the headers of four files:

| File | Action | Old date |
|---|---|---|
| `docs/10-validation/acceptance-assessment/group-A-B.md` | Last updated set to 2026-11-30 by task 21.14 | n/a (new file) |
| `docs/10-validation/acceptance-assessment/group-C-D.md` | Last updated set to 2026-11-30 by task 21.15 | n/a (new file) |
| `docs/10-validation/acceptance-assessment/group-E-F.md` | Last updated set to 2026-11-30 by task 21.16 | n/a (new file) |
| `docs/10-validation/acceptance-assessment/group-G-H.md` | Last updated set to 2026-11-30 by task 21.17 | n/a (new file) |
| `docs/10-validation/acceptance-assessment/group-I-J-K.md` | Last updated 2026-11-30 by task 21.18 and version bumped to 0.2.1 by task 21.20 (date unchanged) | n/a (new file) |
| `docs/10-validation/assumptions-log.md` | Last updated changed from 2026-12-04 (unverified future date) to 2026-11-30 by task 21.12 | 2026-12-04 |
| `docs/10-validation/reviewer-remediation-plan.md` | Version bumped; Last updated remains 2026-11-30 | 2026-11-30 (no change) |
| `docs/10-validation/consistency-review.md` | Version bumped; Last updated remains 2026-11-30 | 2026-11-30 (no change) |
| `docs/10-validation/final-report.md` | Version bumped; Last updated remains 2026-11-30 | 2026-11-30 (no change) |
| `docs/10-validation/change-register.md` | Version bumped; Last updated remains 2026-11-30 | 2026-11-30 (no change) |

Census after task 21.20 (133 Markdown files):

| Class | Count | Notes |
|---|---|---|
| Actual date (2026-11-30) | 117 | Includes the new assessment files (5) and the reports updated in this cycle. |
| Unverified future date | 7 | 2026-12-01: capacity-performance-model, sensitivity-benchmark-slo. 2026-12-03: ADR-013, ADR-014, ADR-017. 2026-12-04: technology-evaluation, ADR README. |
| Placeholder (`2025-01-01`) | 7 | vision, context, logical-layers, operating-modes, device-sync-and-ingestion, offline-versioning-migration, validation-policy. |
| Template token (`<YYYY-MM-DD>`) | 1 | ADR-TEMPLATE.md. |
| No header | 1 | `docs/00-product/rd-05-run-liveness-proposal.md` (the stray file). |
| **Total** | **133** | |

The 7 unverified future dates and 7 placeholder dates remain pending decisions D-04a and D-04b of the [reviewer-remediation-plan](./reviewer-remediation-plan.md).
