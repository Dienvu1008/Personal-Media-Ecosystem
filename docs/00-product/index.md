# Documentation Index

| Field | Value |
|---|---|
| Title | Documentation Index |
| Status | Draft |
| Version | 0.12.0 |
| Last updated | 2026-11-30 |
| Linked requirements | [R21](../../.kiro/specs/personal-media-ecosystem/requirements.md) (21.5, 21.8) |

This index lists every Blueprint document with its path, purpose, status and owner role. It follows the AM-01 directory assignment in [CONVENTIONS](../CONVENTIONS.md) and is seeded from the Documentation Index Design table of the design document. Terms follow the [domain glossary](../02-architecture/glossary.md).

Status values: `Planned`, `Draft`, `In review`, `Approved`. An ADR row shows the ADR's own status (`Proposed`, `Accepted`, `Superseded`, see [CONVENTIONS section 3.1](../CONVENTIONS.md#31-adr-status-vocabulary)). A row repeats the header Status text of its document unchanged, including a qualifier ([CONVENTIONS section 3.2](../CONVENTIONS.md#32-qualified-status)). Paths of planned documents are shown as text, not links, until the document exists (see CONVENTIONS section 4). The owner role is the Author, and the Reviewer accepts each document.

## Documents

| Path | Purpose | Status | Owner role | Linked requirements |
|---|---|---|---|---|
| [`docs/CONVENTIONS.md`](../CONVENTIONS.md) | Directory layout, header template and link rules | Draft | Author | R21 |
| [`docs/00-product/index.md`](./index.md) (this document) | Index of all Blueprint documents | Draft | Author | R21.5 |
| [`docs/00-product/vision.md`](./vision.md) | Product vision and principles | Draft | Author | R1 |
| [`docs/01-research/google-photos.md`](../01-research/google-photos.md) | Research: Google Photos | Draft | Author | R4.1 |
| [`docs/01-research/apple-photos.md`](../01-research/apple-photos.md) | Research: Apple Photos | Draft | Author | R4.1 |
| [`docs/01-research/immich.md`](../01-research/immich.md) | Research: Immich | Draft | Author | R4.1 |
| [`docs/01-research/photoprism.md`](../01-research/photoprism.md) | Research: PhotoPrism | Draft | Author | R4.1 |
| [`docs/01-research/librephotos.md`](../01-research/librephotos.md) | Research: LibrePhotos | Draft | Author | R4.1 |
| [`docs/01-research/digikam.md`](../01-research/digikam.md) | Research: digiKam | Draft | Author | R4.1 |
| [`docs/01-research/nextcloud-photos.md`](../01-research/nextcloud-photos.md) | Research: Nextcloud Photos | Draft | Author | R4.1 |
| [`docs/01-research/syncthing.md`](../01-research/syncthing.md) | Research: Syncthing | Draft | Author | R4.2 |
| [`docs/01-research/truenas.md`](../01-research/truenas.md) | Research: TrueNAS | Draft | Author | R4.2 |
| [`docs/01-research/openmediavault.md`](../01-research/openmediavault.md) | Research: OpenMediaVault | Draft | Author | R4.2 |
| [`docs/01-research/unraid.md`](../01-research/unraid.md) | Research: Unraid | Draft | Author | R4.2 |
| [`docs/01-research/zfs.md`](../01-research/zfs.md) | Research: ZFS | Draft | Author | R4.2 |
| [`docs/01-research/btrfs.md`](../01-research/btrfs.md) | Research: Btrfs | Draft | Author | R4.2 |
| [`docs/01-research/ceph.md`](../01-research/ceph.md) | Research: Ceph | Draft | Author | R4.2 |
| [`docs/01-research/minio.md`](../01-research/minio.md) | Research: MinIO | Draft | Author | R4.2 |
| [`docs/01-research/research-conventions.md`](../01-research/research-conventions.md) | Claim labels, source format, source register | Draft | Author | R4.6-R4.10 |
| [`docs/01-research/backup-snapshot-systems.md`](../01-research/backup-snapshot-systems.md) | Backup and snapshot systems research | Draft | Author | R4.3 |
| [`docs/01-research/storage-protection-comparison.md`](../01-research/storage-protection-comparison.md) | RAID, ZFS, Storage Spaces, Btrfs, Erasure_Coding comparison | Draft | Author | R4.4 |
| [`docs/01-research/platform-capability-matrix.md`](../01-research/platform-capability-matrix.md) | Platform capability matrix | Draft | Author | R5 |
| [`docs/01-research/technology-evaluation.md`](../01-research/technology-evaluation.md) | Technology Evaluation_Tables | Draft | Author | R6 |
| [`docs/01-research/cloud-storage.md`](../01-research/cloud-storage.md) | Cloud provider research | Draft | Author | R4.5 |
| [`docs/02-architecture/context.md`](../02-architecture/context.md) | System context diagram | Draft | Author | R7.1 |
| [`docs/02-architecture/logical-layers.md`](../02-architecture/logical-layers.md) | 14-layer architecture, dependency table | Draft | Author | R7.2-R7.4, R7.8 |
| [`docs/02-architecture/modular-monolith-evaluation.md`](../02-architecture/modular-monolith-evaluation.md) | Modular monolith evaluation | Draft | Author | R7.5-R7.7 |
| [`docs/02-architecture/subsystem-separation.md`](../02-architecture/subsystem-separation.md) | Separation of Backup_Subsystem, Device_Synchronization and Storage_Replication | Draft | Author | R3 |
| [`docs/02-architecture/operating-modes.md`](../02-architecture/operating-modes.md) | Operating_Modes A to D | Draft | Author | R2, R29.4 |
| [`docs/02-architecture/deployment-topologies.md`](../02-architecture/deployment-topologies.md) | Deployment topologies and RPO/RTO | Draft | Author | R8, R17.10 |
| [`docs/02-architecture/domain-model.md`](../02-architecture/domain-model.md) | Bounded contexts, aggregates | Draft | Author | R9 |
| [`docs/02-architecture/domain-lifecycle.md`](../02-architecture/domain-lifecycle.md) | State machines and transition guards | Draft | Author | R9.3-R9.12, R12.8-R12.17 |
| [`docs/02-architecture/glossary.md`](../02-architecture/glossary.md) | Domain glossary, one defined term per concept | Draft | Author | R9.1, R21.8 |
| [`docs/02-architecture/engineering-rules.md`](../02-architecture/engineering-rules.md) | ER-01..25 | Draft | Author | R22 |
| [`docs/03-governance/governance-kernel.md`](../03-governance/governance-kernel.md) | Pipeline, Commit_Gates | Draft | Author | R16.1, R16.2, R16.9, R16.10 |
| [`docs/03-governance/invariants.yaml`](../03-governance/invariants.yaml) | Invariants_Spec (INV-001..INV-034), machine-readable | Draft | Author | R16.3 |
| [`docs/03-governance/invariant-catalog.md`](../03-governance/invariant-catalog.md) | Invariant catalog narrative | Draft | Author | R16.3, R16.4, R25 |
| [`docs/03-governance/invariants-schema.md`](../03-governance/invariants-schema.md) | Schema of invariants.yaml | Draft | Author | R16.3, R16.5 |
| [`docs/03-governance/fitness-functions.md`](../03-governance/fitness-functions.md) | Fitness_Functions per invariant | Draft | Author | R16.6, R16.8 |
| [`docs/03-governance/threat-model.md`](../03-governance/threat-model.md) | Threat model | Draft | Author | R15.1 |
| [`docs/04-media/media-discovery-and-management.md`](../04-media/media-discovery-and-management.md) | Media discovery, formats, pairing | Draft | Author | R13 |
| [`docs/05-synchronization/device-sync-and-ingestion.md`](../05-synchronization/device-sync-and-ingestion.md) | Sync manifest, sessions, conflicts, ingest | Draft | Author | R26 |
| [`docs/05-synchronization/deletion-lifecycle-and-purge.md`](../05-synchronization/deletion-lifecycle-and-purge.md) | Deletion, Tombstones, purge | Draft | Author | R27 |
| [`docs/05-synchronization/offline-versioning-migration.md`](../05-synchronization/offline-versioning-migration.md) | Offline operation, versioning, migration, export | Draft | Author | R30 |
| [`docs/06-storage/storage-architecture.md`](../06-storage/storage-architecture.md) | Node/Target/Repository, topologies, tier table | Draft | Author | R10, R12.21-R12.23 |
| [`docs/06-storage/replication-integrity-health.md`](../06-storage/replication-integrity-health.md) | Replication, integrity, health | Draft | Author | R10 |
| [`docs/06-storage/node-device-lifecycle.md`](../06-storage/node-device-lifecycle.md) | Node and Device lifecycle | Draft | Author | R29 |
| [`docs/06-storage/failover.md`](../06-storage/failover.md) | Authority, epoch, split-brain, test matrix | Draft | Author | R11 |
| [`docs/06-storage/catalog-replication.md`](../06-storage/catalog-replication.md) | Catalog standby, orphan handling | Draft | Author | R28 |
| [`docs/07-backup-recovery/backup-architecture.md`](../07-backup-recovery/backup-architecture.md) | Backup_Subsystem, Recovery_Point lifecycle, retention | Draft | Author | R12 |
| [`docs/07-backup-recovery/restore-and-protection-policy.md`](../07-backup-recovery/restore-and-protection-policy.md) | Restore architecture, Interim_Backup, 3-2-1-1-0 policy | Draft | Author | R12.19-R12.24 |
| [`docs/07-backup-recovery/validation-policy.md`](../07-backup-recovery/validation-policy.md) | Validation procedure, sampling plan, restore-drill policy | Draft | Author | R12.12-R12.18 |
| [`docs/07-backup-recovery/runbooks/00-overview.md`](../07-backup-recovery/runbooks/00-overview.md) | Runbook overview, template, shared blocks CB-1 to CB-5, assumptions | Draft | Author | R12.25 |
| [`docs/07-backup-recovery/runbooks/01-primary-disk-failure.md`](../07-backup-recovery/runbooks/01-primary-disk-failure.md) | Runbook 1: primary disk failure | Draft | Author | R12.25 |
| [`docs/07-backup-recovery/runbooks/02-primary-pc-failure.md`](../07-backup-recovery/runbooks/02-primary-pc-failure.md) | Runbook 2: primary PC failure | Draft | Author | R12.25 |
| [`docs/07-backup-recovery/runbooks/03-secondary-node-failure.md`](../07-backup-recovery/runbooks/03-secondary-node-failure.md) | Runbook 3: secondary node failure | Draft | Author | R12.25 |
| [`docs/07-backup-recovery/runbooks/04-backup-repository-failure.md`](../07-backup-recovery/runbooks/04-backup-repository-failure.md) | Runbook 4: backup repository failure | Draft | Author | R12.25 |
| [`docs/07-backup-recovery/runbooks/05-ransomware-infection.md`](../07-backup-recovery/runbooks/05-ransomware-infection.md) | Runbook 5: ransomware infection | Draft | Author | R12.25 |
| [`docs/07-backup-recovery/runbooks/06-accidental-deletion.md`](../07-backup-recovery/runbooks/06-accidental-deletion.md) | Runbook 6: accidental deletion | Draft | Author | R12.25 |
| [`docs/07-backup-recovery/runbooks/07-database-corruption.md`](../07-backup-recovery/runbooks/07-database-corruption.md) | Runbook 7: database corruption | Draft | Author | R12.25, R28.2, R28.3 |
| [`docs/07-backup-recovery/runbooks/08-complete-site-loss.md`](../07-backup-recovery/runbooks/08-complete-site-loss.md) | Runbook 8: complete site loss | Draft | Author | R12.25 |
| [`docs/07-backup-recovery/runbooks/09-lost-encryption-keys.md`](../07-backup-recovery/runbooks/09-lost-encryption-keys.md) | Runbook 9: lost encryption keys | Draft | Author | R12.25, R15.6-R15.9 |
| [`docs/07-backup-recovery/runbooks/10-cloud-provider-unavailable.md`](../07-backup-recovery/runbooks/10-cloud-provider-unavailable.md) | Runbook 10: cloud provider unavailable | Draft | Author | R12.25 |
| [`docs/07-backup-recovery/runbooks/11-lost-or-stolen-device.md`](../07-backup-recovery/runbooks/11-lost-or-stolen-device.md) | Runbook 11: lost or stolen Device | Draft | Author | R12.25 |
| [`docs/07-backup-recovery/runbooks/12-silent-corruption.md`](../07-backup-recovery/runbooks/12-silent-corruption.md) | Runbook 12: silent corruption | Draft | Author | R12.25 |
| [`docs/07-backup-recovery/runbooks/13-nas-loss.md`](../07-backup-recovery/runbooks/13-nas-loss.md) | Runbook 13: NAS loss | Draft | Author | R12.25 |
| [`docs/08-security/node-trust.md`](../08-security/node-trust.md) | Node trust model, key classes, data protection | Draft | Author | R15.3, R15.12 |
| [`docs/08-security/key-management.md`](../08-security/key-management.md) | Key hierarchy, rotation, recovery, crypto-erasure | Draft | Author | R15.9, R15.10 |
| [`docs/08-security/device-identity.md`](../08-security/device-identity.md) | Device identity, pairing, revocation | Draft | Author | R15.2, R15.11, R29.1, R29.2 |
| [`docs/08-security/privacy-class-and-vault.md`](../08-security/privacy-class-and-vault.md) | Privacy_Class and Vault design | Draft | Author | R15.4-R15.8 |
| [`docs/09-ai/ai-architecture.md`](../09-ai/ai-architecture.md) | AI domain, scheduler, provenance, consent | Draft | Author | R14 |
| [`docs/10-validation/amendment-log.md`](../10-validation/amendment-log.md) | Appendix F amendment log (AM-01 onward) | Draft | Author | R25 |
| [`docs/10-validation/assumptions-log.md`](../10-validation/assumptions-log.md) | Assumptions with confidence levels | Draft | Author | R20.2 |
| [`docs/10-validation/unverified-claims-index.md`](../10-validation/unverified-claims-index.md) | Index of all Unverified claims | Draft | Author | R20.4 |
| [`docs/10-validation/reviewer-decisions.md`](../10-validation/reviewer-decisions.md) | Reviewer decision requests DD-01 to DD-05 | Draft | Author | R25 |
| [`docs/10-validation/capacity-performance-model.md`](../10-validation/capacity-performance-model.md) | Capacity_Model artifact | Draft | Author | R17 |
| [`docs/10-validation/capacity_model.py`](../10-validation/capacity_model.py) | Capacity_Model script that generates the model figures | Draft | Author | R17 |
| [`docs/10-validation/sensitivity-benchmark-slo.md`](../10-validation/sensitivity-benchmark-slo.md) | Sensitivity analysis, benchmark plan, performance SLOs | Draft | Author | R17.7-R17.9 |
| [`docs/10-validation/rpo-rto-matrix.md`](../10-validation/rpo-rto-matrix.md) | RPO and RTO per topology and scenario | Draft | Author | R12.26, R17.10 |
| [`docs/10-validation/recovery-test-plan.md`](../10-validation/recovery-test-plan.md) | Validation and drill test plan | Draft | Author | R17.11 |
| [`docs/10-validation/risk-register.md`](../10-validation/risk-register.md) | Risks and Assumptions log | Draft | Author | R20 |
| [`docs/10-validation/traceability-matrix.md`](../10-validation/traceability-matrix.md) | Requirement-Invariant-ADR-Fitness_Function-Roadmap_Phase links | Draft | Author | R16.7 |
| [`docs/10-validation/acceptance-groups.md`](../10-validation/acceptance-groups.md) | Acceptance groups A to K with checks, evidence types and results | Draft | Author | R24.1, R24.2 |
| [`docs/10-validation/consistency-review.md`](../10-validation/consistency-review.md) | Consistency review: CR-01 to CR-62, updated fix statuses (task 21), new findings from the re-assessment and second run, Reviewer decision table | Draft | Author | R24.3, R21.8 |
| [`docs/requirements-review.md`](../requirements-review.md) | Original requirements review (Reviewer input, not a Blueprint design document) | Draft | Author | R25 |
| [`docs/10-validation/reviewer-remediation-plan.md`](../10-validation/reviewer-remediation-plan.md) | Remediation plan and decision register (108 rows: D-00 to D-38, LD-1 to LD-6, O2-1 to O2-7, D-09/RK-nnn, with status) | Draft | Author | R24.3 to R24.6, R25.2 to R25.4 |
| [`docs/10-validation/rd-05-deadline-proposal.md`](../10-validation/rd-05-deadline-proposal.md) | Decision proposal for the Recovery_Point verification deadline (RD-05) | Draft, for Reviewer approval (decision D-05a) | Author | R12.8 to R12.15, R12.27 |
| [`docs/10-validation/rd-05-guard-comparison.md`](../10-validation/rd-05-guard-comparison.md) | Comparison of guard structures G1 (baseline) and G2 (not adopted) for the RD-05 transitions. Decision support only | Draft, decision support for Reviewer decision D-05a. Changes no state machine and no other document. | Author | R12.8-R12.11, R12.14, R12.15, R12.27 |
| [`docs/10-validation/rd-05-parameter-evaluation.md`](../10-validation/rd-05-parameter-evaluation.md) | Evaluation of the verification-deadline parameters k, D_min and D_cap. No value finalized | Draft, decision support for the Reviewer (decision D-05a). No set (S1 to S4) is selected and no value of k, D_min or D_cap is finalized. | Author | R12.12, R12.13, R17.1, R17.7 |
| [`docs/10-validation/rd-05-run-liveness-proposal.md`](../10-validation/rd-05-run-liveness-proposal.md) | Run-liveness and run-termination proposal (O-1). Nothing adopted | Draft proposal for Reviewer decision. **Nothing in this document is adopted.** | Author | R11.1, R11.5, R11.9, R12.8, R12.14 |
| [`docs/10-validation/rd-05-g1-clarified-guard.md`](../10-validation/rd-05-g1-clarified-guard.md) | Clarified G1 guard for incomplete re-read evidence (Q-1). Decision support, nothing adopted | Draft | Author | R12.8, R12.9, R12.14, R12.15, R12.27 |
| [`docs/10-validation/rd-05-capacity-gap.md`](../10-validation/rd-05-capacity-gap.md) | Assessment of the Critical 1-hour RPO capacity gap (O-2). Kept open | Draft, analysis for the Reviewer. The Critical 1-hour RPO concern is **OPEN** | Author | R12.12, R12.26, R17.1, R17.10 |
| [`docs/10-validation/risk-disposition.md`](../10-validation/risk-disposition.md) | Disposition report for the 26 High-exposure risks. Recommendations only, nothing accepted | Draft | Author | R20.1, R20.5, R24.6 |
| [`docs/10-validation/acceptance-assessment/group-A-B.md`](../10-validation/acceptance-assessment/group-A-B.md) | Agent inspection of acceptance groups A and B (25 checks) | Draft | Author | R24.1, R24.2, R24.4 |
| [`docs/10-validation/acceptance-assessment/group-C-D.md`](../10-validation/acceptance-assessment/group-C-D.md) | Agent inspection of acceptance groups C and D (21 checks) | Draft | Author | R24.1, R24.2, R24.4 |
| [`docs/10-validation/acceptance-assessment/group-E-F.md`](../10-validation/acceptance-assessment/group-E-F.md) | Agent inspection of acceptance groups E and F (24 checks) | Draft | Author | R24.1, R24.2, R24.4 |
| [`docs/10-validation/acceptance-assessment/group-G-H.md`](../10-validation/acceptance-assessment/group-G-H.md) | Agent inspection of acceptance groups G and H (22 checks) | Draft | Author | R24.1, R24.2, R24.4 |
| [`docs/10-validation/acceptance-assessment/group-I-J-K.md`](../10-validation/acceptance-assessment/group-I-J-K.md) | Agent inspection of acceptance groups I, J and K (36 checks) | Draft | Author | R24.1-R24.4 |
| [`docs/10-validation/mechanical-validation.md`](../10-validation/mechanical-validation.md) | Mechanical validation Run 1 (task 20.11, 10 validations) and Run 2 (task 21.19, 14 validations). Run 2: 10 PASS, 4 FAIL. | Draft | Author | R24.3, R21.7, R16.5, R17.6 |
| [`docs/10-validation/date-audit.md`](../10-validation/date-audit.md) | Classification of every document header date | Draft | Author | R21.6, R25.2 |
| [`docs/10-validation/change-register.md`](../10-validation/change-register.md) | Register of every edit made during Reviewer remediation task 21, with type, source and acceptance evidence | Draft | Author | R25.2 to R25.4, R24.3 to R24.5 |
| [`docs/10-validation/cleanup-scope-proposal.md`](../10-validation/cleanup-scope-proposal.md) | Proposal (not executed) for removing __pycache__ and normalizing byte order marks. Options, impact and recommendation, for Reviewer approval | Draft, proposal for Reviewer approval. **Nothing in this document has been done.** | Author | R21.5, R21.6, R21.7 |
| [`docs/10-validation/final-report.md`](../10-validation/final-report.md) | Final report: NOT READY for Roadmap_Phase 01. 87 PASS / 11 FAIL / 23 PENDING / 7 BLOCKED-RD-05 of 128 checks. 26 High risks Pending. RD-05 open. | Draft | Author | R24.4-R24.6 |
| [`docs/10-validation/adr-002-policy-decision.md`](../10-validation/adr-002-policy-decision.md) | ADR-002 Policy A or B decision for the Reviewer | Draft, awaiting Reviewer decision | Author | R19.2 |
| [`docs/12-roadmap/phase-01-design.md`](../12-roadmap/phase-01-design.md) | Phase 01 design constraints, parser isolation, test designs, platform spike result, entry-gate status | Draft | Author | R19, R15.1, R24.6 |
| [`docs/12-roadmap/catalog-schema-v1.md`](../12-roadmap/catalog-schema-v1.md) | Catalog schema 1.0: tables, rules, change log, tests and limits (task 25.F) | Draft | Author | R1 |
| [`docs/12-roadmap/storage-driver-v1.md`](../12-roadmap/storage-driver-v1.md) | Local storage driver design decisions S1-S14, tests and limits (task 25.G) | Draft | Author | R1 |
| [`docs/12-roadmap/import-pipeline-v1.md`](../12-roadmap/import-pipeline-v1.md) | Import pipeline design decisions H1-H14, tests, real-file run and limits (task 25.H) | Draft | Author | R1 |
| [`docs/12-roadmap/browse-read-models-v1.md`](../12-roadmap/browse-read-models-v1.md) | Browse read models and posture display: decisions I1-I12, tests, limits, open decisions (task 25.I) | Draft | Author | R1 |
| [`docs/12-roadmap/acceptance-phase-01.md`](../12-roadmap/acceptance-phase-01.md) | Phase 01 acceptance tests 01-A1 to 01-A5: method, dataset, results, diagnosis (task 25.J) | Draft | Author | R1 |
| [`docs/12-roadmap/phase-01-limitations.md`](../12-roadmap/phase-01-limitations.md) | Every remaining Phase 01 limitation with its source and kind (task 25.K.2) | Draft | Author | R1 |
| [`docs/12-roadmap/phase-01-exit-assessment.md`](../12-roadmap/phase-01-exit-assessment.md) | Phase 01 exit assessment: exit criteria, invariants, ADR-002 reassessment, risks, decisions needed (task 25.K) | Draft | Author | R1 |
| [`docs/12-roadmap/phase-02-entry-plan.md`](../12-roadmap/phase-02-entry-plan.md) | Phase 02 entry plan: increments 02.0 to 02.4 and decisions E1 to E9 (proposal) | Draft | Author | R1 |
| [`docs/12-roadmap/linux-isolation-spike.md`](../12-roadmap/linux-isolation-spike.md) | Linux parser-isolation spike: bubblewrap versus Landlock plus seccomp, IS results, recommendation for E5 (task 27.0.2) | Draft | Author | R1 |
| [`docs/12-roadmap/linux-sandbox-v1.md`](../12-roadmap/linux-sandbox-v1.md) | Linux parser sandbox (Landlock plus seccomp) and import on Linux: decisions X1-X8, tests (increment 02.0) | Draft | Author | R1 |
| [`docs/12-roadmap/revisions-v1.md`](../12-roadmap/revisions-v1.md) | Revision creation: decisions V1-V9, tests (task 26.B) | Draft | Author | R1 |
| [`docs/12-roadmap/ui-shell-v1.md`](../12-roadmap/ui-shell-v1.md) | Flutter UI shell: decisions U1-U9, dependencies, open questions (task 26.A) | Draft | Author | R1 |
| [`docs/12-roadmap/phase-02-1-hub-pairing-proposal.md`](../12-roadmap/phase-02-1-hub-pairing-proposal.md) | Increment 02.1 Hub and pairing: design N1-N9, dependencies D1-D8, questions Q1-Q5 (proposal) | Approved | Author | R1 |
| [`docs/12-roadmap/hub-pairing-v1.md`](../12-roadmap/hub-pairing-v1.md) | Increment 02.1 as built: decisions HP1-HP13, protocol, 02-A1 and 02-A6, weakening checks, limitations HL-01 to HL-12, gate decisions G1-G3 | Approved | Author | R1 |
| [`docs/12-roadmap/phase-02-2-sync-proposal.md`](../12-roadmap/phase-02-2-sync-proposal.md) | Increment 02.2 Sync and Ingest_Receipt: design S1-S17, schema 1.4, questions Q1-Q7, decisions | Approved | Author | R1 |
| [`docs/12-roadmap/sync-v1.md`](../12-roadmap/sync-v1.md) | Increment 02.2 as built: decisions SB1-SB12, protocol, 02-A2, 02-A3, 02-A5, 02-A8, weakening checks, limitations SL-01 to SL-14, ADR-012 confirmation, gate decisions G1-G3 | Approved | Author | R1 |
| [`docs/12-roadmap/phase-02-3-adr026-criteria.md`](../12-roadmap/phase-02-3-adr026-criteria.md) | Increment 02.3 start: ADR-026 criteria and weights, gates, candidates, spike plan, questions QK1-QK8, decisions | Approved | Author | R1 |
| [`docs/12-roadmap/adr026-spike-report.md`](../12-roadmap/adr026-spike-report.md) | ADR-026 spike: K-A, K-B, K-C measured (S1 to S9), scores and totals, recommendation, decisions QS1-QS2 | Approved | Author | R1 |
| [`docs/12-roadmap/phase-02-3-proposal.md`](../12-roadmap/phase-02-3-proposal.md) | Increment 02.3 K1, Interim_Backup and Protection_Receipt: design K1-1 to PR-4, MinIO replacement, dependencies, questions Q1-Q7, decisions | Approved | Author | R1 |
| [`docs/12-roadmap/k1-backup-v1.md`](../12-roadmap/k1-backup-v1.md) | Increment 02.3 as built: K1 keys, Interim_Backup, restore, Protection_Receipt, app flow; decisions KB1-KB13, 02-A9 to 02-A12, weakening checks, limitations KL-01 to KL-14, gate decisions G1-G4 | Approved | Author | R26.9 to R26.12, R27.3, R19.6 |
| [`docs/10-validation/phase-01-rust-spike.md`](../10-validation/phase-01-rust-spike.md) | Rust binding spike report (ADR-002 Policy B) with criteria, measurements, lock-in assessment | Draft | Author | R19, R6.1 |
| [`docs/10-validation/phase-01-reviewer-decision-packet.md`](../10-validation/phase-01-reviewer-decision-packet.md) | Phase 01 Reviewer Decision Packet for Stage A | Draft | Author | R24.6, R19.2, R25.4 |
| [`docs/10-validation/phase-01-pragmatic-readiness.md`](../10-validation/phase-01-pragmatic-readiness.md) | Phase 01 pragmatic readiness assessment and transition plan: blocker triage, minimum architecture, entry gate and vertical slice | Draft | Author | R19/R24 |
| [`docs/10-validation/scenario-catalog.md`](../10-validation/scenario-catalog.md) | Named testable scenarios | Draft | Author | R31 |
| [`docs/11-decisions/README.md`](../11-decisions/README.md) | ADR naming scheme, supersession rule, ADR to topic table | Draft | Author | R18.1-R18.6 |
| [`docs/11-decisions/ADR-TEMPLATE.md`](../11-decisions/ADR-TEMPLATE.md) | ADR template | `<Proposed / Accepted / Superseded>` | Author | R18.4 |
| [`docs/11-decisions/ADR-001.md`](../11-decisions/ADR-001.md) | ADR-001: UI technology | Proposed | Author | R6.3, R6.5, R6.6, R18.1, R18.2, R18.4, R18.6, R5 |
| [`docs/11-decisions/ADR-002.md`](../11-decisions/ADR-002.md) | ADR-002: Shared core technology | Proposed | Author | R6.3, R6.5, R6.6, R18.1, R18.2, R18.4, R18.6, R7 |
| [`docs/11-decisions/ADR-003.md`](../11-decisions/ADR-003.md) | ADR-003: Local-first versus cloud | Accepted | Author | R1.2, R1.5, R8.1, R8.5, R18.1, R18.2, R18.4, R18.6 |
| [`docs/11-decisions/ADR-004.md`](../11-decisions/ADR-004.md) | ADR-004: Hub versus peer-to-peer | Accepted | Author | R2.1, R2.2, R2.3, R2.5, R7.1, R18.1, R18.2, R18.4, R18.6 |
| [`docs/11-decisions/ADR-005.md`](../11-decisions/ADR-005.md) | ADR-005: Modular monolith versus microservices | Accepted | Author | R7.5, R7.6, R7.7, R18.1, R18.2, R18.4, R18.6 |
| [`docs/11-decisions/ADR-006.md`](../11-decisions/ADR-006.md) | ADR-006: Database choice | Proposed | Author | R6.3, R6.5, R6.6, R18.1, R18.2, R18.4, R18.6, R28, R30 |
| [`docs/11-decisions/ADR-007.md`](../11-decisions/ADR-007.md) | ADR-007: Asset versus Replica modeling | Proposed | Author | R9.2, R9.3, R9.4, R9.5, R9.6, R9.8 |
| [`docs/11-decisions/ADR-008.md`](../11-decisions/ADR-008.md) | ADR-008: Originals immutability mechanism | Proposed | Author | R9.3, R9.4, R13.7 |
| [`docs/11-decisions/ADR-009.md`](../11-decisions/ADR-009.md) | ADR-009: AI provenance schema | Proposed | Author | R14.3, R14.4, R14.5, R14.6, R14.9 |
| [`docs/11-decisions/ADR-010.md`](../11-decisions/ADR-010.md) | ADR-010: Vault and Privacy_Class design | Proposed | Author | R15.4, R15.5, R15.6, R15.7, R15.8, R15.9 |
| [`docs/11-decisions/ADR-011.md`](../11-decisions/ADR-011.md) | ADR-011: Backup versus sync separation | Proposed | Author | R3.5, R3.6, R3.7, R12.8 to R12.17 |
| [`docs/11-decisions/ADR-012.md`](../11-decisions/ADR-012.md) | ADR-012: Sync protocol | Accepted | Author | R26.1 to R26.14, R27, RMaximum_Offline_Period |
| [`docs/11-decisions/ADR-013.md`](../11-decisions/ADR-013.md) | ADR-013: Hub deployment model | Accepted | Author | R2.1, R2.2, R2.3, R2.5, R18.1, R18.2, R18.4, R18.6 |
| [`docs/11-decisions/ADR-014.md`](../11-decisions/ADR-014.md) | ADR-014: AI runtime | Proposed | Author | R6.1, R6.2, R6.3, R14.1, R14.2, R14.8, R18.1, R18.2, R18.4, R18.6 |
| [`docs/11-decisions/ADR-015.md`](../11-decisions/ADR-015.md) | ADR-015: Face and contact privacy | Accepted | Author | R14.7, R15.5, R18.1, R18.2, R18.4, R18.6 |
| [`docs/11-decisions/ADR-016.md`](../11-decisions/ADR-016.md) | ADR-016: Deduplication approach | Accepted | Author | R13.2, R13.5, R9.8, R18.1, R18.2, R18.4, R18.6 |
| [`docs/11-decisions/ADR-017.md`](../11-decisions/ADR-017.md) | ADR-017: Storage_Node model | Accepted | Author | R10.1, R10.14, R10.15, R11.5, R11.6, R11.7, R18.1, R18.2, R18.4, R18.6 |
| [`docs/11-decisions/ADR-018.md`](../11-decisions/ADR-018.md) | ADR-018: Replication mode | Proposed | Author | R10.5, R10.6, R10.8, R11.4, R18.1, R18.2, R18.4, R18.6 |
| [`docs/11-decisions/ADR-019.md`](../11-decisions/ADR-019.md) | ADR-019: Placement policy and checksum algorithm | Accepted | Author | R10.3, R10.7, R10.14, R10.15, R3.4, R18.1, R18.2, R18.4, R18.6 |
| [`docs/11-decisions/ADR-020.md`](../11-decisions/ADR-020.md) | ADR-020: Integrity and scrubbing | Accepted | Author | R10.6, R10.7, R10.8, R10.9, R10.10, R18.1, R18.2, R18.4, R18.6 |
| [`docs/11-decisions/ADR-021.md`](../11-decisions/ADR-021.md) | ADR-021: Backup retention | Accepted | Author | R12.2, R12.3, R12.7, R12.14, R12.15, R18.1, R18.2, R18.4, R18.6 |
| [`docs/11-decisions/ADR-022.md`](../11-decisions/ADR-022.md) | ADR-022: Failover and authority | Accepted | Author | R11.1, R11.2, R11.3, R11.4, R11.9, R11.10, R11.11, R11.12, R11.13, R11.17, R18.1, R18.2, R18.4, R18.6 |
| [`docs/11-decisions/ADR-023.md`](../11-decisions/ADR-023.md) | ADR-023: Split-brain prevention and Catalog replication mechanism | Proposed | Author | R11.4, R11.5, R11.6, R11.7, R11.11, R11.13, R28.1, R28.2, R28.3, R28.4, R28.5, R18.1, R18.2, R18.4, R18.6 |
| [`docs/11-decisions/ADR-024.md`](../11-decisions/ADR-024.md) | ADR-024: Storage abstraction | Accepted | Author | R7.4, R10.1, R10.12, R11.5, R11.6, R11.7, R11.8, R18.1, R18.2, R18.4, R18.6 |
| [`docs/11-decisions/ADR-025.md`](../11-decisions/ADR-025.md) | ADR-025: Disaster recovery and storage health | Accepted | Author | R12.8, R12.9, R12.18, R12.19, R12.20, R12.25, R12.26, R10.13, R18.1, R18.2, R18.4, R18.6 |
| [`docs/11-decisions/ADR-026.md`](../11-decisions/ADR-026.md) | ADR-026: cryptographic library selection (Proposed, Confidence Low, no library selected; added under RD-02) | Proposed | Author | R15.9, R15.10, R18.1, R18.4, R18.6, R19.5 |
| [`docs/12-roadmap/roadmap.md`](../12-roadmap/roadmap.md) | Roadmap_Phase 00 to 08 | Draft | Author | R19 |
| [`docs/12-roadmap/mvp-evaluation.md`](../12-roadmap/mvp-evaluation.md) | MVP_A and MVP_B evaluation | Draft | Author | R19.9, R19.10 |

## Maintenance

- When a document is created, change its status here, replace its path with a relative link, and keep the version and date in its own header current.
- The consistency review (Requirements 21.8 and 24.3) checks each document's terms against the glossary and each link against this index.



