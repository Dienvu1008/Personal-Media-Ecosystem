# Risk Register

| Field | Value |
|---|---|
| Title | Risk Register |
| Status | Draft |
| Version | 0.1.2 |
| Last updated | 2026-11-30 |
| Linked requirements | [R20](../../.kiro/specs/personal-media-ecosystem/requirements.md) (20.1, 20.5), [R24](../../.kiro/specs/personal-media-ecosystem/requirements.md) (24.4, 24.6) |

## 1. How to read this register

### 1.1 Fields (Requirement 20.1)

Each risk has these fields. Every table in section 2 uses them in this order.

| Column | Field | Meaning |
|---|---|---|
| ID | Identifier | `RK-<category letter><nn>`. T technical, D data-loss, S security, P platform-policy, L licensing, C scope, O operational. Identifiers are never reused. |
| Description | Description | The event and its consequence. Identifiers of Assumptions (`A-`, `MA-`, `TM-A`) and unverified claims (`UC-`) that the risk depends on are named in the text. |
| L | Likelihood | Low, Medium or High. A judgment, not a measurement (TM-A2). |
| I | Impact | Low, Medium or High: Low means an inconvenience or a rework, Medium means a loss of a capability or a missed target, High means loss of user data, loss of confidentiality or a failed phase exit. |
| D | Detectability | How likely the risk, or the start of it, is noticed before harm. High means the system or a test shows it early. Low means it can stay hidden. |
| Mitigation | Mitigation | Action that lowers likelihood or impact. |
| Contingency | Contingency | Action when the risk occurs. |
| Owner | Owner role | The role that watches the risk. Roles are listed in section 1.3. |
| Phase | Affected Roadmap_Phase | The phase where the risk first matters, or the phases that it spans. |
| Validation | Validation method | The test, drill, benchmark or review that shows whether the risk is real or mitigated. |
| Links | Linked ADRs or Invariants | ADR identifiers refer to the files in [docs/11-decisions](../11-decisions/README.md). They are named here and not linked. ADR-026 is Proposed and is not an implemented control. Invariants are defined in the [invariant catalog](../03-governance/invariant-catalog.md). |

### 1.2 Exposure and acceptance

Exposure is likelihood times impact, with Low = 1, Medium = 2 and High = 3. An exposure of 6 or 9 is a High risk, 3 or 4 is Medium and 1 or 2 is Low. A low detectability raises the attention a risk needs but does not change its exposure.

The Blueprint is ready to begin Roadmap_Phase 01 only when every acceptance group has passed and every open Critical or High risk has a recorded Reviewer acceptance (Requirement 24.6). The Reviewer acceptance column of the [summary in section 3](#3-exposure-summary-and-reviewer-acceptance) is empty until the Reviewer records a decision in the [reviewer decisions](./reviewer-decisions.md).

### 1.3 Owner roles

| Role | Responsibility |
|---|---|
| Architect | Technology choices, the Capacity_Model and the Blueprint structure. |
| Product Owner | Scope, roadmap order and user value. |
| Storage Lead | Replication, integrity, failover and authority. |
| Backup Lead | Backup, restore and disaster recovery. |
| Security Lead | Identity, keys, Vault and the threat model. |
| Media Lead | Media handling and formats. |
| AI Lead | AI tasks, models and consent. |
| Operator | The person who runs the Ecosystem at home. |
| Author | The Blueprint author. |

### 1.4 Sources of uncertainty

Likelihood and impact values depend on Assumptions in the [assumptions log](./assumptions-log.md) and on claims in the [unverified-claims index](./unverified-claims-index.md). When a measurement replaces an Assumption, review the risks that name it. Risks that name no `A-` or `UC-` identifier depend on the requirements and the design directly.

## 2. Risks

### 2.1 Technical risks

| ID | Description | L | I | D | Mitigation | Contingency | Owner | Phase | Validation | Links |
|---|---|---|---|---|---|---|---|---|---|---|
| RK-T01 | Flutter and the Rust core with UniFFI or flutter_rust_bridge do not give the media, background and native-module access the Ecosystem needs on one or more platforms (UC-001, UC-002, UC-702). | Medium | High | Medium | Keep the core behind a defined contract so the UI technology can change. Run a spike per platform before Phase 05 commits to a UI stack. | Use native UI shells on the affected platforms over the same core, or a different binding tool. | Architect | Phase 01, Phase 05 | Prototype per platform: read media library, run a background task, call the core. Technology evaluation re-run on the results. | ADR-001, ADR-002 |
| RK-T02 | SQLite with FTS5 and WAL mode does not sustain Catalog concurrency or size for the Large and Very Large Library_Scenarios, and sqlite-vec is too slow or inaccurate at the vector counts (UC-003, UC-704, UC-705). | Medium | High | Medium | Hide the store behind a repository interface. Benchmark with the reference datasets RD-S, RD-M and RD-L of the benchmark plan. | Move the Hub Catalog to PostgreSQL and keep SQLite on Devices. Replace the vector index. | Architect | Phase 01 | Catalog benchmarks at the base-case record counts of the Capacity_Model, with p95 targets from the SLO section. | ADR-006 |
| RK-T03 | Catalog replication to a standby is not fast or consistent enough, so the standby lag bound (A-C01, A-F02) is exceeded and a promotion loses committed revisions. | Medium | High | Medium | Choose the mechanism by benchmark (ADR-023). Report lag in the health model and block automatic promotion above the bound. | Promote manually after an operator checks the standby. Restore the newest Catalog snapshot from a Recovery_Point. | Storage Lead | Phase 04 | Catalog replication benchmark. Failover drill with a write load (A-F01 to A-F04). | ADR-023, ADR-022; INV-019, INV-021, INV-022 |
| RK-T04 | Split-brain or a stale primary writes after a promotion because lease timing, clock skew or the witness fails (A-F03, A-F04, A-DT08). | Low | High | Medium | Authority_Epoch fencing with lease duration L above 4E. Alert on unverified clock drift. Conditional writes at the Storage_Target where available. | Demote both holders, freeze writes and reconcile from the latest verified Catalog state before any promotion. | Storage Lead | Phase 04 | Failover test matrix with injected partition and clock skew. Provider conditional-write tests (UC-006). | ADR-022, ADR-023; INV-019, INV-021, INV-022 |
| RK-T05 | Capacity_Model inputs (A-CM01 to A-CM30) are unmeasured, so storage, time and throughput figures are far from real values and the tier RPO and RTO targets (A-115, A-116) are unreachable. | High | Medium | Medium | Show low, base and high cases. Rank inputs by sensitivity and measure the top ones first. Replace Assumptions with measurements as they arrive. | Revise tier targets and hardware tier support criteria before the affected phase starts. | Architect | Phase 00, Phase 01 | Benchmark plan runs against the one-at-a-time sensitivity ranking. Compare measured and modelled values. | ADR-021, ADR-025 |
| RK-T06 | Mobile platform limits on background execution, power and permissions stop timely Device ingestion and sync (UC-603, UC-600, UC-218, UC-611). | High | Medium | Medium | Foreground-assisted ingestion, resumable transfers, user-visible Protection_Receipt status. Never promise background sync times that the platform matrix does not support. | Prompt the user to open the app. Offer user-driven import and a Hub-side pull where the platform allows it. | Architect | Phase 02, Phase 05 | Device test per platform: overnight ingest of the base-case burst, with battery and Doze conditions. | ADR-012; INV-006, INV-008, INV-029 |
| RK-T07 | The ONNX Runtime baseline, the model set or a NAS host cannot run the six AI tasks at acceptable speed or quality (UC-A01 to UC-A06, UC-706). | Medium | Medium | Medium | AI is optional and runs as jobs with Policy limits. Keep tasks independent so one model can be replaced. | Disable the affected task. Run it on a Hub with better hardware or defer to a later release. | AI Lead | Phase 07 | Model evaluation on a labelled corpus and an AI job SLO benchmark on each hardware tier. | ADR-014, ADR-009; INV-003, INV-009 |
| RK-T08 | A decoder for a common image, video or RAW format is missing on a platform, or Live Photo and Motion Photo pairs cannot be read (MA-06, MA-07, MA-08). | Medium | Low | High | Never alter Originals. Show a placeholder and keep the file. Record the format signals at ingest. | Add a platform-specific decoder or render previews on the Hub. | Media Lead | Phase 01, Phase 06 | Implementation corpus test across platforms and codecs. | ADR-008, ADR-016; INV-001, INV-012 |

### 2.2 Data-loss risks

| ID | Description | L | I | D | Mitigation | Contingency | Owner | Phase | Validation | Links |
|---|---|---|---|---|---|---|---|---|---|---|
| RK-D01 | Valuable media accumulates on one Hub before an independent protection path exists, and a Hub failure loses it. | Medium | High | Medium | Interim_Backup is required in Phase 02. No Device cleanup ships before Protection_Receipt enforcement. The health model shows unprotected assets. | Stop ingestion into the Hub until an independent copy exists. Use the Device copies, which are kept until a receipt. | Product Owner | Phase 02 | Phase 02 exit test: a Hub-loss drill with the Interim_Backup restore. | ADR-011; INV-002, INV-016, INV-025, INV-029 |
| RK-D02 | Silent corruption on a disk or share goes undetected or is copied into other Replicas and backups (UC-S21, UC-S22, UC-402). | Medium | High | Low | Checksum on every read and on scrub, scrub cadence by tier (A-112), a corrupted Replica is never a source (INV-018), and repair uses a verified source. | Restore the object from the newest verified Recovery_Point. Quarantine the damaged bytes (A-136). | Storage Lead | Phase 04 | Corruption injection tests on each supported node platform. Scrub benchmark against A-135. | ADR-020, ADR-019; INV-013, INV-018, INV-023, INV-026 |
| RK-D03 | Ransomware or an operator error deletes or encrypts data on the Hub and the deletion or encryption reaches Replicas and the backup (UC-B01, UC-B02, UC-S03). | Medium | High | Medium | Backup credentials separate from sync credentials. Append-only or object-lock repositories. Cooling period for retention changes (A-B01). A repository that fails the isolation probe is labelled not ransomware-resilient. | Runbook 05: contain, select a clean Recovery_Point and restore. Use the offline or immutable copy at Important and Critical tiers. | Backup Lead | Phase 03 | Ransomware drill (runbook 05) and credential-isolation probes. Provider tests of retention lock (UC-007). | ADR-011, ADR-021; INV-007, INV-015, INV-020, INV-027 |
| RK-D04 | A backup exists but cannot be restored (damaged repository, missing key, missing Catalog snapshot, or an untested procedure) (UC-D01, UC-D02). | Medium | High | Low | A Recovery_Point is valid only after restore validation. Sampling levels by tier (A-111). Drills at the tier cadence (A-113). Report an unvalidated point as unvalidated. | Fall back to the previous validated point. Rebuild the chain on a new repository (runbook 04). | Backup Lead | Phase 03 | Restore drills RT-DR01 to RT-DR10 and the negative tests of the recovery test plan. | ADR-021, ADR-025; INV-017, INV-024, INV-028, INV-034 |
| RK-D05 | All key material is lost, so encrypted backups and Vault data are unrecoverable (A-K05, A-K09). | Low | High | Medium | Recovery_Code with a checksum, unlock-path count, key-recovery drill every 90 days for a Vault or encrypted backup (A-K08), and a clear statement of the outcome of total key loss. | Restore unencrypted or Standard-tier copies. State to the user which data is gone. No back door exists. | Security Lead | Phase 00, Phase 03 | Key-recovery drill (runbook 09) and recovery-code entry tests. | ADR-010, ADR-021; INV-033 |
| RK-D06 | A Device deletes its local copy before a Hub Protection_Receipt confirms the protection minimum, or a long-offline Device submits stale changes. | Medium | High | Medium | Protection_Receipt gating of cleanup. Reconciliation before a long-offline party submits. Maximum_Offline_Period limits. | Restore the asset from the Interim_Backup or a Recovery_Point. Quarantine the reconciliation conflict. | Product Owner | Phase 02 | Fault-injection sync tests: kill the Hub between ingest and receipt, and an offline period past the limit. | ADR-012; INV-029, INV-030, INV-006, INV-008 |
| RK-D07 | Replicas share a failure domain (host, disk, power or site) that the claim of independence hides (A-102, UC-S04, UC-S05). | Medium | High | Medium | Count only Verified failure-domain claims, re-verified every 90 days (A-119). Declared claims do not count towards the tier minimum. | Add a Replica in a verified separate domain. Treat the asset as under-protected until then. | Storage Lead | Phase 04 | Probe tests for host, disk and credential independence on each platform. | ADR-017, ADR-018, ADR-019; INV-013, INV-025 |
| RK-D08 | A second failure inside the rebuild window destroys remaining copies, because rebuild takes longer than the Time_At_Risk limit (UC-403, A-CM21, A-D03). | Medium | High | Medium | Escalate to Critical when Time_At_Risk exceeds the tier RPO (A-138). Repair gets bandwidth before scrub. Keep one independent backup copy at every tier. | Restore the missing Replicas from the backup. Order the copy Critical first, then Important, then Standard. | Storage Lead | Phase 04 | Rebuild benchmark at each hardware tier and the node-loss scenario in the Capacity_Model. | ADR-020, ADR-025; INV-014, INV-025 |
| RK-D09 | The Catalog is lost or corrupted, or a restore leaves media with no Catalog entry (runbook 07). | Low | High | Medium | Catalog standby, Catalog snapshots in every Recovery_Point, quarantine (never delete) of media without an entry, and orphan reconciliation (A-C04). | Restore the Catalog from the newest validated snapshot and reconcile with stored media. | Storage Lead | Phase 03, Phase 04 | Database corruption drill (runbook 07) and Level 3 Catalog rehearsal queries (A-VP04). | ADR-023, ADR-025; INV-014, INV-017 |

### 2.3 Security risks

| ID | Description | L | I | D | Mitigation | Contingency | Owner | Phase | Validation | Links |
|---|---|---|---|---|---|---|---|---|---|---|
| RK-S01 | A lost or stolen Device keeps access to the Hub or to media (A-D05, A-I03). | Medium | High | Medium | Device identity with a non-exportable key where the platform allows it, short-lived access tokens (A-N08) and revocation that reaches nodes within the bound (A-L02). | Revoke at the Hub (runbook 11). Rotate affected keys. Review the access log. | Security Lead | Phase 02, Phase 08 | Revocation drill and a test that a revoked Device receives no new session. | ADR-010; INV-004, INV-010 |
| RK-S02 | A target platform has no hardware-backed or non-exportable key store, or the Ecosystem software cannot use it (UC-N03, UC-I01, UC-K01, TM-A3). Traceability added from ADR-026: UC-800 to UC-816, of which UC-811 to UC-814 are the Android, Windows, Linux and Apple key-store claims. | Medium | High | Medium | Refuse key-holding roles to a node without a secret store (A-K04). Show platform protection status. Accept ECDSA P-256 where only it is available (A-K03). | Restrict the platform to roles that hold no long-term key, or exclude it from the supported list. | Security Lead | Phase 00, Phase 05 | Per-platform secret-store spike during Phase 00 design and Phase 05 expansion. | ADR-010, ADR-026 (Proposed, not an implemented control); INV-004 |
| RK-S03 | Decrypted Vault data reaches a platform backup, a thumbnail cache, a share sheet or an unprotected AI pipeline (UC-V01, UC-V02). | Medium | High | Low | Vault bytes are decrypted only on an unlocked Device, in memory or a cache under a droppable key. Vault never enters an unprotected AI pipeline. Vault backup is off by default (A-V07). | Rotate the KX key version and re-encrypt. Purge the leaked cache. Tell the user. | Security Lead | Phase 08 | Per-platform leak tests (VT-15) and the Vault key-version check (A-V08). | ADR-010, ADR-014; INV-005, INV-011, INV-033 |
| RK-S04 | A compromised Hub or sync credential deletes or shortens retention in a Backup_Repository, or a share cannot issue write-only credentials (UC-N04). | Medium | High | Medium | Separate backup writer credentials, no delete right on the writer, retention change by a separate administrative action, and credential-isolation probes (A-B02). | Label the repository not ransomware-resilient. Add an offline or provider-locked copy. | Backup Lead | Phase 03 | Credential-isolation probes and the negative test NT of the recovery test plan. | ADR-011, ADR-021; INV-027, INV-020 |
| RK-S05 | A decoder or parser exploit in a media file runs code in the Device or Hub process (TM-A4). | Medium | High | Low | Isolate parsers from key material. Treat media as untrusted input. Keep decoder libraries updated. | Disable the decoder, keep the file and ship a fix. Rotate keys if an exploit is confirmed. | Security Lead | Phase 01 | Fuzzing and a parser-isolation spike (threat model). | ADR-005, ADR-008; INV-001 |
| RK-S06 | A rogue Device or node enrolls by guessing or intercepting a pairing token (A-I02, A-L01). | Low | High | Medium | One-time token valid 15 minutes, voided after 5 wrong attempts, fingerprint confirmation out of band (UC-I02, UC-I03). | Revoke the unexpected node. Review enrollment logs. | Security Lead | Phase 02 | Pairing flow tests, including brute force and replay. | ADR-004, ADR-017; INV-004 |
| RK-S07 | Face data is stored or used without consent, or consent revocation does not reach restored or offline copies (A-A10 to A-A13, UC-A02). | Medium | High | Medium | Local-only face data by default, per-owner consent, deletion deadline in Policy, and reapplication of revocations on restore. | Delete the face data on the affected nodes. Disable face tasks. | AI Lead | Phase 07 | Consent revocation test across online, offline and restored nodes. | ADR-015, ADR-009; INV-003, INV-011 |

### 2.4 Platform-policy risks

| ID | Description | L | I | D | Mitigation | Contingency | Owner | Phase | Validation | Links |
|---|---|---|---|---|---|---|---|---|---|---|
| RK-P01 | App-store policy limits the media or storage permissions a full-library backup app needs (UC-610, UC-609). | Medium | High | Medium | Use the user-driven photo picker and the narrowest permission that works. Read the current policy at the start of Phase 05. | Ship through another channel on Android, or use user-driven import on the restricted platform. | Product Owner | Phase 05 | Policy review and a pre-submission test on each store. | ADR-001 |
| RK-P02 | iOS background and file-access limits make unattended ingestion impossible (UC-603, UC-609). The Syncthing project states the same limit for iOS (RS-635). | High | Medium | Medium | Document the iOS limits in the platform matrix. Design iOS ingestion as foreground-assisted. | Provide iOS as a user-driven import client only. | Product Owner | Phase 05 | iOS BGProcessingTask test with a real library. | ADR-012, ADR-001 |
| RK-P03 | A cloud provider changes price, terms or feature behavior, or published durability and availability figures do not hold (UC-008, UC-504, UC-505). | Medium | Medium | Medium | Cloud is optional and behind the storage abstraction. Provider claims stay labelled as claims. Keep an exit path with data in a documented format. | Move the Storage_Target to another provider. Restore from the local repository. | Backup Lead | Phase 03, Phase 08 | Cost model review each release. Provider feature checks (conditional writes, immutability). | ADR-003, ADR-024 |
| RK-P04 | S3, GCS, Azure Blob or an S3-compatible provider does not support the conditional writes or immutability that the design relies on (UC-006, UC-007, UC-503, UC-507). | Medium | Medium | High | Probe the provider at setup. A provider that fails is a Storage_Target without fencing or immutability, and the health model says so. | Use another provider or a local immutable repository as the immutable element. | Storage Lead | Phase 03, Phase 04 | Provider conformance test suite for conditional writes, versioning and retention. | ADR-022, ADR-021, ADR-024; INV-019, INV-021 |
| RK-P05 | Desktop and NAS operating systems block or limit the Hub through firewall defaults, sleep and suspend policies, or missing container support (UC-604, UC-607, UC-608, UC-612). | Medium | Medium | High | Document setup steps per platform. Detect an unreachable listener and report it in the health model. | Move the Hub to a supported platform. Use a wake schedule. | Operator | Phase 01, Phase 05 | Install test on each supported Hub platform. | ADR-013 |

### 2.5 Licensing risks

| ID | Description | L | I | D | Mitigation | Contingency | Owner | Phase | Validation | Links |
|---|---|---|---|---|---|---|---|---|---|---|
| RK-L01 | No ONNX model for the six AI tasks has a licence that allows local use and redistribution with the Ecosystem (UC-A01). | Medium | Medium | High | Review each model licence before selection. Allow the user to supply their own model. | Replace the model, or ship the task without bundled models. | AI Lead | Phase 07 | Licence review recorded in the ADR for each model. | ADR-014 |
| RK-L02 | A backup engine that the design would reuse (restic, BorgBackup, Kopia) has a licence or platform support that does not suit the Ecosystem (UC-301, UC-302). | Medium | Medium | High | Read the licences before Phase 03. Keep the Backup_Repository format and interface separate from the engine choice. | Build the backup engine in the Ecosystem, or choose another engine. | Backup Lead | Phase 03 | Licence and platform review. Index-memory and check-time benchmark at the object counts of the Library_Scenarios. | ADR-011, ADR-021 |
| RK-L03 | A library for the required cryptography, media or computer-vision functions has a licence that conflicts with the Ecosystem licence, or none is maintained on a platform (UC-K03, UC-701, UC-706, UC-800 to UC-816). | Medium | Medium | High | Record the licence of each dependency in its ADR. Prefer standard, vetted libraries. No custom cryptography. | Switch to another library or limit the platform. | Architect | Phase 00, Phase 05 | Dependency licence scan at each phase start. | ADR-002, ADR-014, ADR-019 |
| RK-L04 | Closed-source or provider terms limit what the research can state about competing products, so the competitive comparison is incomplete (UC-100 to UC-118, UC-200 to UC-221). | High | Low | High | Cite only read sources and keep gaps as Unverified claims. Do not copy source text beyond short quotes. | Accept the gap. Mark the comparison cell as unknown. | Author | Phase 00 | Review of the research documents against the unverified-claims index. | ADR-005 |

### 2.6 Scope risks

| ID | Description | L | I | D | Mitigation | Contingency | Owner | Phase | Validation | Links |
|---|---|---|---|---|---|---|---|---|---|---|
| RK-C01 | Teams build multi-node replication before independent backup, and treat replication as protection against deletion or corruption. | Medium | High | Medium | Roadmap ordering: backup baseline in Phase 03 before multi-node replication in Phase 04. A replica is never counted as a backup. | Pause Phase 04 work until the Phase 03 exit criteria pass. | Product Owner | Phase 03, Phase 04 | Phase dependency check in the Traceability_Matrix and the Phase 03 exit review. | ADR-011, ADR-018; INV-007, INV-015, INV-020 |
| RK-C02 | The Blueprint is larger than a household product needs, and the design of all nodes, tiers and topologies delays Phase 01 or becomes over-engineering. | Medium | Medium | Medium | Modular monolith per node. The MVP evaluation chooses the smaller step first. Standard is the default tier and Critical is never a default (A-117). | Cut optional topologies and tiers from the first release. Keep the documented ones as later phases. | Product Owner | Phase 00, Phase 01 | MVP evaluation and the roadmap review of non-goals per phase. | ADR-005, ADR-004 |
| RK-C03 | Roadmap complexity ratings and phase ordering are Assumptions, and a later measurement changes the order or the effort (Requirement 19.3). | High | Medium | Medium | Label each rating as an Assumption with a confidence level. Use no calendar dates without a basis. | Re-plan the affected phase. Record the change in the amendment log. | Product Owner | Phase 00 to Phase 08 | Review of each phase against its exit criteria and measured capacity. | None (phase order: AM-04, AM-12) |
| RK-C04 | The Blueprint is not validated by an implementation, so design errors remain until Phase 01 and later. | High | Medium | Low | Use prototypes and benchmarks for the highest-ranked Assumptions. Keep Unverified claims in one index. | Amend the Blueprint through the amendment log when a prototype disproves a claim. | Architect | Phase 00, Phase 01 | Phase 01 prototypes and the benchmark plan. | ADR-005 |
| RK-C05 | Invariants INV-029 to INV-034 (INV-029, INV-030, INV-033 and INV-034 Adopted by AM-08, INV-031 and INV-032 retired by AM-06 and AM-07, confirmed by AM-11) change, merge or are retired later, and documents that cite them drift. | Medium | Low | Medium | Cite invariants by identifier and keep the catalog as the single source. Run the consistency review. | Update the citing documents through the amendment log. | Author | Phase 00 | Cross-document identifier check in the final consistency review. | ADR-005; INV-029, INV-030, INV-033, INV-034 |

### 2.7 Operational risks

| ID | Description | L | I | D | Mitigation | Contingency | Owner | Phase | Validation | Links |
|---|---|---|---|---|---|---|---|---|---|---|
| RK-O01 | No runbook has been executed, so a real recovery meets steps that fail or are unclear (UC-D02). | High | High | Medium | Drills of runbooks per the recovery test plan. Update a runbook after each drill. | Use the runbook as a checklist and escalate to the Reviewer. Keep the unvalidated label. | Operator | Phase 03 | Group F drills of the recovery test plan. | ADR-025; INV-024, INV-034 |
| RK-O02 | The user skips scrubs, validation or restore drills, so protection claims go stale (A-113, A-RT04). | High | Medium | Medium | Reminders, a maximum verification age (A-R05) and a status that falls to unknown when evidence is stale (INV-026). | Run an on-demand scrub and validation. Downgrade the displayed protection. | Operator | Phase 03, Phase 04 | Health model tests with stale evidence. | ADR-020, ADR-025; INV-025, INV-026 |
| RK-O03 | Replacement hardware or a working network takes longer than the model assumes (A-CM22, A-D09, A-D10). | Medium | Medium | High | State that RTO figures exclude procurement. Show a spare-on-hand case in the Capacity_Model. | Use a temporary node or a cloud Storage_Target. | Operator | Phase 03, Phase 04 | Rebuild drill with a replacement stand-in (RN-1 to RN-5). | ADR-025 |
| RK-O04 | Home or WAN throughput is lower than assumed, so seeding, replication and restore take longer than the RTO and RPO (A-CM15 to A-CM18, A-DT04). | High | Medium | Medium | Show results for the low, base and high cases. Prefer a local repository for restore. Order copy work by tier. | Ship a disk for seeding (not a verified procedure, A-DT05). Reduce scope to Critical first. | Operator | Phase 02, Phase 03 | Throughput benchmark on the reference profiles in the benchmark plan. | ADR-021, ADR-025 |
| RK-O05 | Hub or node sleep, power saving or frequent restarts make nodes look offline, causing false health alerts or needless repair (A-137, A-139, UC-607). | Medium | Low | High | Offline grace of 4 hours by default and heartbeat intervals in Policy. Wake-on-LAN where supported. | Raise the grace. Disable automatic repair on that node. | Operator | Phase 04 | Health model test with sleeping nodes and alert-rate measurement. | ADR-017, ADR-020 |
| RK-O06 | Alert thresholds are chosen without field data, so alerts are either too many or too late (A-140, A-144, A-C02). | Medium | Medium | Medium | Thresholds are Policy values. Review them after the first user topologies. | Retune thresholds. Add a suppress rule with an expiry. | Operator | Phase 04 | Alert review during Phase 04 test runs. | ADR-025, ADR-020; INV-026 |

## 3. Exposure summary and Reviewer acceptance

| ID | Exposure | Band | Detectability | Owner | Reviewer acceptance |
|---|---|---|---|---|---|
| RK-T01 | 6 | High | Medium | Architect | Pending |
| RK-T02 | 6 | High | Medium | Architect | Pending |
| RK-T03 | 6 | High | Medium | Storage Lead | Pending |
| RK-T04 | 3 | Medium | Medium | Storage Lead | Not required |
| RK-T05 | 6 | High | Medium | Architect | Pending |
| RK-T06 | 6 | High | Medium | Architect | Pending |
| RK-T07 | 4 | Medium | Medium | AI Lead | Not required |
| RK-T08 | 2 | Low | High | Media Lead | Not required |
| RK-D01 | 6 | High | Medium | Product Owner | Pending |
| RK-D02 | 6 | High | Low | Storage Lead | Pending |
| RK-D03 | 6 | High | Medium | Backup Lead | Pending |
| RK-D04 | 6 | High | Low | Backup Lead | Pending |
| RK-D05 | 3 | Medium | Medium | Security Lead | Not required |
| RK-D06 | 6 | High | Medium | Product Owner | Pending |
| RK-D07 | 6 | High | Medium | Storage Lead | Pending |
| RK-D08 | 6 | High | Medium | Storage Lead | Pending |
| RK-D09 | 3 | Medium | Medium | Storage Lead | Not required |
| RK-S01 | 6 | High | Medium | Security Lead | Pending |
| RK-S02 | 6 | High | Medium | Security Lead | Pending |
| RK-S03 | 6 | High | Low | Security Lead | Pending |
| RK-S04 | 6 | High | Medium | Backup Lead | Pending |
| RK-S05 | 6 | High | Low | Security Lead | Pending |
| RK-S06 | 3 | Medium | Medium | Security Lead | Not required |
| RK-S07 | 6 | High | Medium | AI Lead | Pending |
| RK-P01 | 6 | High | Medium | Product Owner | Pending |
| RK-P02 | 6 | High | Medium | Product Owner | Pending |
| RK-P03 | 4 | Medium | Medium | Backup Lead | Not required |
| RK-P04 | 4 | Medium | High | Storage Lead | Not required |
| RK-P05 | 4 | Medium | High | Operator | Not required |
| RK-L01 | 4 | Medium | High | AI Lead | Not required |
| RK-L02 | 4 | Medium | High | Backup Lead | Not required |
| RK-L03 | 4 | Medium | High | Architect | Not required |
| RK-L04 | 3 | Medium | High | Author | Not required |
| RK-C01 | 6 | High | Medium | Product Owner | Pending |
| RK-C02 | 4 | Medium | Medium | Product Owner | Not required |
| RK-C03 | 6 | High | Medium | Product Owner | Pending |
| RK-C04 | 6 | High | Low | Architect | Pending |
| RK-C05 | 2 | Low | Medium | Author | Not required |
| RK-O01 | 9 | High | Medium | Operator | Pending |
| RK-O02 | 6 | High | Medium | Operator | Pending |
| RK-O03 | 4 | Medium | High | Operator | Not required |
| RK-O04 | 6 | High | Medium | Operator | Pending |
| RK-O05 | 2 | Low | High | Operator | Not required |
| RK-O06 | 4 | Medium | Medium | Operator | Not required |

Total: 44 risks in 7 categories. 26 have a High exposure and need a recorded Reviewer acceptance before Phase 01 begins.

## 4. Review and maintenance

- Review the register at the start and end of each Roadmap_Phase, and after each benchmark or drill that measures a named Assumption.
- A new risk gets a new identifier. A closed risk keeps its row, with the closing evidence added to the validation column and its status noted in the amendment log.
- The final report lists the open risks from this register (Requirement 24.4).
- Phase documents in `12-roadmap` list the risks that each phase carries by identifier from this register.
