# AI Architecture

| Field | Value |
|---|---|
| Title | AI Architecture |
| Status | Draft |
| Version | 0.1.1 |
| Last updated | 2026-11-30 |
| Linked requirements | [R14](../../.kiro/specs/personal-media-ecosystem/requirements.md) (14.1, 14.2, 14.3, 14.4, 14.5, 14.6, 14.7, 14.8, 14.9) |

## 1. Scope and reading rules

This document defines the AI domain: use cases, models, runtimes and per-platform execution options (14.1), the distributed job scheduler (14.2), AI_Provenance (14.3), proposal handling through the Governance_Kernel (14.4, 14.5, 14.6), face and contact-linking privacy rules (14.7), AI-disabled parity (14.8) and model-version staleness (14.9).

It builds on:

- [Technology evaluation, section 7](../01-research/technology-evaluation.md#7-ai-runtime): the AI runtime Evaluation_Table. Its recommendation (ONNX Runtime baseline, optional Tesseract) is used here as a provisional direction. Its confidence is Low and ADR-014 is not yet written.
- [Platform capability matrix](../01-research/platform-capability-matrix.md): background execution and power constraints per platform (sections 3.2 and 3.7).
- [Privacy_Class and Vault](../08-security/privacy-class-and-vault.md): Hidden and Vault never enter the AI pipeline (VT-05).
- [Domain lifecycle, section 5](../02-architecture/domain-lifecycle.md) (AI job state machine), [domain model](../02-architecture/domain-model.md) (AI context, `Annotation_Proposal`, X13), [Governance kernel](../03-governance/governance-kernel.md) (pipeline, CG-07) and the [Invariant catalog](../03-governance/invariant-catalog.md) (INV-003, INV-009, INV-011).
- [Node trust](../08-security/node-trust.md): data classes D (derived data) and V, and the rule that data derived from V is V.
- [Device synchronization and ingestion](../05-synchronization/device-sync-and-ingestion.md) and [storage architecture](../06-storage/storage-architecture.md): Capability_Descriptor and node roles.

Terms follow the [glossary](../02-architecture/glossary.md). Design choices without a Research_Source are **Assumptions** `A-Ainn` (section 13). Third-party behavior that no source confirms is **Unverified** `UC-Ainn` (section 13). Model accuracy, speed and battery cost have not been measured, and no number below is a measurement. This document is design only.

## 2. Principles

1. **AI proposes. The Governance_Kernel decides.** The AI context has no write path into the Catalog. An AI job produces a result and a proposal. Only a Governance command changes library state (14.4, INV-003, INV-009).
2. **AI is optional.** The Ecosystem works fully with every AI feature off (section 10).
3. **Local first.** Inference runs on a node the user owns. No media, thumbnail, embedding or face data leaves the user's nodes for a cloud service without explicit opt-in (section 11).
4. **Auditable.** Every result carries AI_Provenance, and every proposal outcome is audited by the kernel (sections 5 and 6).
5. **Deterministic systems never depend on AI output.** Policy, Decision and Verification use no AI output as a decision input (governance kernel section 2, rule 5).
6. **Fail closed on class.** A job for a Hidden or Vault asset is never created, and an asset that changes to those classes stops its jobs (section 9).
7. **Derived data is rebuildable.** AI results and the vector index can be deleted and recomputed from the Original. An Original is never changed by an AI job (INV-001).

## 3. AI domain, use cases and models (Requirement 14.1)

### 3.1 Use cases

The AI context (bounded context 11) owns AI job state and AI_Provenance. It reads Normal media and proposes annotations. Each use case has a task identifier that names the model family in provenance and in staleness checks.

| Task id | Use case | Input | Output (proposal payload) | Default state | Cost class |
|---|---|---|---|---|---|
| T-LABEL | Content labels (scene, object) | Normal image, or video keyframes | Tags with confidence | Off until the user turns AI on | Light |
| T-EMBED | Embeddings for semantic search | Normal image, text query | Vector, stored in the rebuildable vector index | Off | Light to medium |
| T-OCR | Text in images and documents | Normal image | Text with confidence and boxes | Off | Light to medium |
| T-FACE | Face detection and grouping | Normal image | Face regions, face embeddings, groups (section 11) | Off, and needs its own consent | Medium |
| T-PERSON | Person naming and contact linking | Face groups, user contacts | Suggested person-to-contact link | Off, and needs its own consent | Light |
| T-DUP | Near-duplicate and similarity hints | Embeddings or perceptual hashes | Candidate pairs | Off | Light |

Rules:

1. **Similarity never merges.** T-DUP proposes candidate pairs for the user to review. Equal checksums or similar content never merge assets (INV-012).
2. **Every task is a proposal producer.** A result that changes library state (tags, people, text fields, links) becomes an `AnnotationProposal`. A result that only fills a derived index (T-EMBED vectors) is derived data of class D and is recorded with provenance, but it changes no Catalog metadata and needs no proposal. An index entry is built only from a result whose revision is current.
3. **No use case changes media bytes.** AI enhancement, generative editing and content rewriting are out of scope.
4. **Out of scope.** Cloud AI services, remote model APIs, speech and audio models, and model training on user data. Training or fine-tuning on user media is not defined here. Adding any of them needs a design change and a consent design.

### 3.2 Models

The model set is a registry. Each entry has a model identity, a version, a format, a licence and the task it serves. No model is selected yet, because model availability, accuracy and licence for these tasks are not examined ([UC-004](../10-validation/unverified-claims-index.md), UC-A01).

| Task | Model class needed | Format requirement | Selection criteria | Status |
|---|---|---|---|---|
| T-LABEL | Image classification or object detection | ONNX | Licence allows redistribution and local use, size fits the mobile tier, accuracy on a household photo sample | Not selected |
| T-EMBED | Image and text encoder pair with a shared embedding space | ONNX | Same, plus fixed vector dimension | Not selected |
| T-OCR | Tesseract engine (LSTM mode) with language data, or an ONNX text model | Tesseract data, or ONNX | Languages the user sets, Apache 2.0 for Tesseract (RS-712) | Tesseract proposed |
| T-FACE | Face detector and face embedding model | ONNX | Licence that allows local use, accuracy across skin tones and ages, bias measured before release (UC-A02) | Not selected |
| T-PERSON | No model. A rules step over face groups and contacts | None | Deterministic matching on user-confirmed links | Defined here |
| T-DUP | Reuses T-EMBED and perceptual hashing | ONNX or none | None beyond T-EMBED | Not selected |

Model registry rules:

1. A model entry records: model identity, model version, task id, format, licence, source, content checksum, the quantization or precision, and the declared input size. The checksum is verified when the model file is installed on a node.
2. A model file is **data of class D from the Ecosystem, not user data**. It carries no user media. It is distributed by the Hub to nodes over the sync channel and verified by checksum. A node never runs a model whose checksum does not match the registry.
3. The registry holds one **current version** for each task. A node may hold older versions for a short time, but it takes no new job with a non-current version (section 12).
4. The registry is changed by a Governance command under Policy. Replacing a model version is the trigger of section 12.

## 4. Runtimes and per-platform execution (Requirement 14.1)

### 4.1 Runtime choice

The provisional direction from the technology evaluation is **ONNX Runtime** as the baseline for T-LABEL, T-EMBED, T-FACE and T-DUP, with **Tesseract** as an optional OCR module. ONNX Runtime selects hardware through execution providers: CPU by default, with XNNPACK, DirectML, NNAPI, CoreML and CUDA listed by the source ([RS-710](../01-research/technology-evaluation.md#74-evidence)). ML Kit offers on-device vision on Android and iOS only ([RS-711](../01-research/technology-evaluation.md#74-evidence)). Core ML capabilities are not established ([UC-700](../10-validation/unverified-claims-index.md)).

Design rules for the runtime layer:

1. **One port, several adapters.** The AI context calls a single `InferenceRuntime` port with the operations `load(model)`, `run(task, input) -> result` and `capabilities()`. Adapters implement it for ONNX Runtime, Tesseract and, where a benchmark justifies it, a platform runtime. The scheduler and the Domain_Core do not know which adapter ran.
2. **One model format first.** The baseline uses one ONNX model set on every platform so that the same input gives the same result up to numeric tolerance. A platform runtime adds a second model format and is used only for a task where the baseline fails the AI job SLO on a mobile Device (revisit condition of the evaluation).
3. **Acceleration is optional and measured.** A hardware provider is enabled for a task only after a benchmark shows a gain. Provider results may differ numerically from CPU results. The model version in provenance is therefore extended with the **runtime and provider** name (section 5), and a provider change on one node does not by itself make results stale (section 12, rule 4).
4. **No network at inference.** The runtime adapter has no network access. A model is loaded from the local model store.

### 4.2 Per-platform execution options

The table lists where each task can run and the main constraint. Background limits come from the [platform capability matrix](../01-research/platform-capability-matrix.md), sections 3.2 and 3.7. Anything the matrix marks unverified is marked here.

| Platform | Role for AI | Runtime options | Tasks that fit | Constraint and fallback |
|---|---|---|---|---|
| Hub on a PC, server or NAS (Windows, macOS, Linux, NAS) | Primary executor. Always on, mains powered. | ONNX Runtime CPU. A GPU provider (DirectML on Windows, CUDA where present) only after a benchmark. Tesseract. | All tasks. | NAS CPU may be slow. Whether a NAS can host the runtime and its packages is not confirmed (UC-608 in the matrix, UC-A03). The scheduler uses the Capability_Descriptor to decide, and a Hub that is too slow takes no job. |
| Desktop or laptop Device | Secondary executor for the user's own library when idle and on mains power. | ONNX Runtime CPU or provider. Tesseract. | All tasks. | Battery and thermal state apply on a laptop. Windows Task Scheduler, macOS `NSBackgroundActivityScheduler` and systemd timers are the background mechanisms. `NSBackgroundActivityScheduler` can ask a running activity to defer, which the job honors (matrix 3.2). |
| Android Device | Optional executor for small tasks and for the Device's own fresh captures. | ONNX Runtime with CPU or XNNPACK, NNAPI after a benchmark. ML Kit as a measured alternative for labels and faces. | T-LABEL, T-EMBED (image), T-OCR when light. T-FACE only if the model fits. | WorkManager runs persistent work and long-running work with `setForeground()`. Doze and App Standby limit background network and time (matrix 3.2, 3.4). Default Policy limits Android jobs to charging and unmetered network (A-A04). |
| iOS Device | Optional executor for small tasks. Weakest background capability. | ONNX Runtime CPU. CoreML provider (preview) after a benchmark. ML Kit or Core ML as a measured alternative. | T-LABEL, T-EMBED (image) in short batches. | BackgroundTasks processing tasks run only when the Device is idle, and are ended when the user starts using the Device. At most 10 processing tasks can be scheduled at once (matrix 3.2). A job must be resumable in small units, and it can be reassigned to the Hub at any time. |

Rules:

1. **The Hub is the default executor** for any task that needs the Original or a large model. A Device runs a job when it holds the input and the Policy allows it, which saves an upload.
2. **A Device never needs AI to function.** If no node can run a task, the job stays Queued and the feature shows "not computed" (section 10).
3. **Input location.** The assignee must be able to read the input without a new transfer that violates Policy. The Hub holds Originals and derived thumbnails. A Device holds its own captures and cache. Where the input is on a node that cannot run the job, the scheduler may ask for a **derived input** (thumbnail or downscaled copy), which is class D and follows the same Privacy_Class rules.
4. **Cloud inference is not an execution option.** No platform row sends media off the user's nodes (section 11).

## 5. AI_Provenance (Requirement 14.3)

Every AI result, and every proposal built from it, carries one AI_Provenance record. The glossary defines AI_Provenance as: model, version, parameters, inputs, confidence, timestamp, source revision, processing node and review status. This section fixes the fields.

| Field | Content | Rule |
|---|---|---|
| `model_id` | Model identity from the registry | Required |
| `model_version` | Version from the registry | Required. Used for staleness (section 12). |
| `model_checksum` | Content checksum of the model file | Required. Distinguishes two files with the same version label. |
| `task_id` | T-LABEL, T-EMBED and so on | Required |
| `runtime` | Runtime adapter, its version and the execution provider | Required. Informational for staleness (section 12, rule 4). |
| `parameters` | The task parameters: thresholds, input size, language set, top-k | Required. A change of parameters that changes results is a new `parameters_hash`. |
| `parameters_hash` | Hash of the canonical parameters | Required |
| `inputs` | Reference to the input: asset identifier, **Media_Revision** identifier, the input checksum (Original or derived) | Required. No pixel or text content is stored in provenance. |
| `confidence` | A score per output item and a note of its scale | Required. A score is not a probability unless the model's documentation says so. |
| `timestamp` | Time the result was produced, from the assignee's clock, plus the receiving Hub's time at record | Both recorded. A large difference is noted, since a Device clock can be wrong. |
| `source_revision` | The Media_Revision that the result describes | Required. This is the value that the stale-revision check compares (section 7). It is the same as the revision in `inputs`. |
| `processing_node` | Node identity (KI public identity) of the executor | Required. The Hub verifies that the node was the one assigned. |
| `job_id` and `job_key` | Job identifier and the key (asset, revision, task, model version, parameters hash) | Required. `job_key` makes job creation idempotent (section 6.3). |
| `review_status` | `unreviewed`, `user-confirmed`, `user-rejected`, `superseded` | Required. Set by the user's action through a Governance command, never by the AI. Starts `unreviewed`. |

Rules:

1. **Provenance is stored with the result and is immutable.** A later change of review status is a new audit entry that points to the same provenance. The original record is not edited.
2. **Provenance is metadata of class D.** For a Normal asset it replicates with the Catalog. It holds identifiers and hashes, not content, so it carries no more than the Catalog already holds. It never contains a face embedding.
3. **An AI result without complete provenance is refused.** The Completed transition requires the record (domain lifecycle). The kernel's Command stage rejects a proposal whose provenance is missing a required field.
4. **Audit link.** The kernel's audit entry for a proposal references the provenance record. This gives the question "which model changed this tag" an answer from the audit log (ADR-009, planned).
5. **Inference determinism is not assumed.** Two runs on different nodes may give slightly different confidences. The provenance records which run produced the stored value.

## 6. Distributed job scheduler (Requirement 14.2)

The `ai-scheduler` module runs on the Hub. It assigns jobs to Devices and Hubs. A single scheduler instance exists for each Catalog authority, and it holds no authority of its own beyond job state.

### 6.1 Inputs

| Input | Source | Used for |
|---|---|---|
| Capability | The node's Capability_Descriptor: CPU class, memory, available runtimes and providers, installed models and versions, free disk | Filters nodes that can run the task |
| Power state | Reported by the node: mains or battery, battery level, low-power mode, charging | Filter and rank |
| Thermal state | Reported by the node: nominal, elevated, serious, critical (mapped from each platform's own signal) | Filter and rank |
| Network state | Reported by the node: unmetered, metered, offline | Filter when the job needs a transfer |
| Policy | The active Policy: AI on or off per task, allowed nodes, allowed hours, power and thermal limits, retry budget, recomputation rate | Filter and limits |
| Privacy_Class and consent | Catalog class of the asset, consent record for T-FACE and T-PERSON | Hard filter (section 9, section 11) |
| Data location | Which nodes hold the input | Rank |

The node state values are **reports**. The scheduler trusts them only for scheduling and never for security. A node that misreports can waste its own job, and the result still goes through the kernel (section 7).

### 6.2 Assignment algorithm

The scheduler filters first and ranks second. The filters are hard rules and the rank is a preference.

1. **Hard filters.** A node is a candidate only if all of these hold:
   - Policy has the task enabled and allows this node and this time.
   - The node is Active and holds a valid identity (not Draining for jobs, not Revoked).
   - The asset's Privacy_Class is Normal. The node is authorized for Normal media (node-trust matrix). A Hidden or Vault asset has no candidates.
   - For T-FACE and T-PERSON, a consent record in force covers the task and the library (section 11).
   - The node reports the task's runtime and the **current** model version installed and checksum-verified.
   - Power and thermal state meet the Policy limits for the node class (section 6.4).
   - The node can reach the input without breaking a Policy limit on transfer.
2. **Rank.** Among candidates, prefer in order: a node that already holds the input, a node on mains power over one on battery, a lower thermal state, a node with a lighter queue, and a Hub over a Device when the other factors tie.
3. **No candidate.** The job stays Queued. The scheduler re-evaluates when a node report changes and at a fixed interval. A job is never forced onto a node that fails a hard filter.
4. **Assign.** The job moves to Assigned and the scheduler records the node and a **lease** with an expiry (A-A05). The node confirms the start, then the job is Running. The Running guard rechecks that the input revision is still current (domain lifecycle).
5. **Heartbeat and loss.** A Running node reports progress at an interval. When the lease expires without a heartbeat, the job becomes Failed with reason "assignee lost". A retry is a new job (domain lifecycle note).
6. **Reassign when conditions change.** If a node reports that power, thermal or the user's activity now breaks a limit, it stops the job. The job ends Failed with reason "conditions" and a new Queued job takes its place, with the progress checkpoint kept when the task supports it. The retry count is kept on the `job_key`.

### 6.3 Job creation, idempotence and limits

1. **Job key.** A job is identified by `job_key`: asset, source revision, task id, current model version and `parameters_hash`. A second request with the same key returns the existing job. This prevents duplicate work after a retry or a replay.
2. **Triggers.** A job is created on ingest of a Normal asset, on a Media_Revision change, on a model version change (section 12), and on a user request. Triggers pass through Policy. Ingest is never blocked by AI. The asset commits first and the job is queued after commit.
3. **Priority.** Jobs for new assets have priority over recomputation. User-requested jobs have priority over both. Recomputation runs under a rate limit set by Policy (A-A06).
4. **Retry budget.** Policy sets a maximum number of attempts for each `job_key` and a time budget for each job. After the budget the job stays Failed and a health note is raised. The scheduler does not retry forever.
5. **Bounded queues.** Each node has a maximum number of assigned jobs. The Hub's queue is persistent, so a Hub restart loses no queued job. A job that was Running at restart is treated as assignee lost.
6. **Cancellation.** A class change to Hidden or Vault, a delete command, or a consent revocation cancels the affected jobs (sections 9 and 11). A cancelled job ends Failed with the reason, and its late result is discarded.

### 6.4 Default power and thermal limits

These are starting values. They live in Policy and are not fixed by the design (A-A04). They are not measured, and they are to be calibrated against the benchmark plan.

| Node class | Power condition | Thermal condition | Other |
|---|---|---|---|
| Hub on mains | Any | Below serious | Hours window set by Policy (default: any time) |
| Desktop or laptop Device | Mains, or battery at or above 50 percent when the user allows | Below elevated | Idle for the Device user's session, and not in a user-set "do not disturb" period |
| Android Device | Charging, and battery at or above 30 percent | Below elevated | Unmetered network if the job transfers data, and not in power-saver mode |
| iOS Device | Charging, or system-granted processing time | Below elevated | Only inside a BackgroundTasks processing window, in resumable batches |

A node that cannot report a state is treated as failing the limit for that state.

### 6.5 What the scheduler does not do

- It does not read or decide on media content.
- It does not commit anything to the Catalog. It writes job state only.
- It does not run when AI is disabled by Policy, which returns the module to idle (section 10).
- It does not move Vault or Hidden input anywhere.

## 7. Proposal handling through the Governance_Kernel (Requirements 14.4, 14.5, 14.6)

### 7.1 Path of a result

```mermaid
flowchart LR
    RUN[Assignee runs the task] --> RES[Result + AI_Provenance]
    RES --> CMP[Job Completed]
    CMP --> SUB[AnnotationProposal command, X13]
    SUB --> POL[Policy]
    POL --> DEC[Decision: expects source revision]
    DEC --> EXE[Execution]
    EXE --> VER[Verification: Commit_Gate]
    VER --> COM[Commit]
    COM --> AUD[Audit]
    POL -->|reject| REJ[Rejected, kept as proposal]
    DEC -->|reject| REJ
    VER -->|fail| REJ
```

An `AnnotationProposal` is an ordinary command. It uses the same seven stages as every other command (governance kernel section 2): Command, Policy, Decision, Execution, Verification, Commit, Audit. The AI context never reaches a later stage by itself.

### 7.2 Command content

| Part | Content |
|---|---|
| Operation ID | Stable ID from the `job_key` and proposal index, so a retry returns the earlier outcome (kernel rule on idempotence) |
| Actor | The AI context, with the processing node identity as the origin. The actor is never the user. |
| Target | Asset identifier, the **field set** to change, and for each field the proposed value |
| Expected state | The source Media_Revision, and the version of each targeted field as read when the job started |
| Provenance | The AI_Provenance record of section 5 |
| Authority_Epoch | The current epoch of the target Authority_Domain, as for any command |

### 7.3 Checks by stage

| Stage | AI-specific check | Failure outcome |
|---|---|---|
| Command | Envelope valid, provenance complete (section 5, rule 3), `processing_node` matches the assignment and is Active. | Rejected, audited, no state change. |
| Policy | AI is enabled for the task. The asset's Privacy_Class is Normal (INV-011, CG-07). For T-FACE and T-PERSON, a consent in force covers the library. The model version in provenance is the current version, or Policy allows older results. | Rejected, audited. |
| Decision | **User-confirmed check:** no targeted field is user-confirmed (INV-003, section 7.4). **Stale-revision check:** `source_revision` equals the asset's current Media_Revision (INV-009, section 7.5). The planned change expects those values. | Rejected, audited, proposal kept as described in 7.6. |
| Execution | The change is applied as an annotation with `author = ai` and the provenance reference. It does not touch the Original (INV-001). | Rolled back, audited as failed. |
| Verification | The Commit_Gate for annotation changes (CG-09) passes: the field belongs to the annotation set the task may write, the value is within the field's type and length limits, and the field version still matches. | Rolled back, audited as failed. |
| Commit | Atomic. The result becomes a Catalog annotation of origin AI and review status `unreviewed`. | Rolled back if the write fails. |
| Audit | An entry records the proposal, the outcome and the provenance reference. | An audit failure blocks the commit (fail-closed). |

The kernel owns the gate. The Commit_Gate named in the Verification row is **CG-09 Annotation governance** ([governance kernel](../03-governance/governance-kernel.md), section 3.9, adopted by AM-15). This document names the AI conditions that CG-09 enforces and the existing invariants they come from. CG-09 reads the Privacy_Class and does not change it (CG-07 owns that change). Open item OI-A01 is closed.

### 7.4 User-confirmed metadata (Requirement 14.5)

A field is **user-confirmed** when a user created or accepted its value through a Governance command with actor type user. Examples are a title the user typed, a tag the user added or accepted, a person name the user assigned, a date the user corrected and a link to a contact the user approved.

Rules:

1. **Each field has an origin.** A field value records `origin` as `user`, `ai` or `import`, and the Catalog keeps it per field, not per asset. The origin changes only through a Governance command.
2. **Acceptance makes AI metadata user-confirmed.** When the user accepts an AI proposal or an AI annotation, a user command sets the field origin to `user` and the review status to `user-confirmed`. Provenance stays attached as history.
3. **Overwrite is rejected.** A proposal that targets a user-confirmed field is rejected at Decision. The confirmed value is unchanged.
4. **No silent merge.** The kernel does not merge an AI value into a confirmed field, does not append to it and does not replace it in part.
5. **Deleting is a change.** A user who clears a field has confirmed an empty value. The AI cannot refill it. The user can remove the confirmation through a user command.
6. **Import origin.** Metadata imported from a file (EXIF, sidecar) is `import`. The AI may propose a different value for an `import` field. The proposal is accepted only if Policy allows AI to replace imported values for that field, and the default is not to replace (A-A07). This keeps the capture facts of an Original from being overwritten by a guess.
7. **Conflict with sync.** The same rule applies when a user confirms a value on one Device while a proposal is in flight. The kernel compares at Decision against the committed state, so the confirmation that commits first wins and the proposal is rejected (conflict-class rule in the sync metadata resolution).

### 7.5 Stale revision (Requirement 14.6)

1. **Check.** The Decision stage compares `source_revision` with the asset's current Media_Revision. If the result's revision is older, the command is rejected. This is the check of INV-009.
2. **Earlier checks.** The same comparison runs when a job moves to Running, and when it moves from Completed to Proposed, so most stale results never reach the kernel. The kernel check is the one that counts, since a revision can change between those points.
3. **A new revision creates new jobs.** A Media_Revision change creates new jobs through the trigger of section 6.3. The old result is not carried to the new revision.
4. **Revision equality is exact.** There is no "close enough" comparison, and a similar-looking image is not an equivalent revision.
5. **Equal revision, different checksum is impossible.** A revision has one immutable checksum, so the identifier check is enough.

### 7.6 What happens to a rejected proposal

The AI job state machine ends a rejected job in Rejected. The domain lifecycle says the result is discarded on rejection. Requirement 14.5 and INV-003's negative test say a result that targets confirmed metadata is **kept as a proposal**. This document resolves the two as follows (assumption A-A08):

| Rejection reason | Result kept? | Where | Visible to the user |
|---|---|---|---|
| Targets user-confirmed metadata (14.5) | Yes | As a **suggestion record** in the AI context, with provenance and review status `unreviewed`. It is never applied. | Yes, as a suggestion that the user can accept (through a user command, which then overwrites by the user's own decision) or dismiss. |
| Stale source revision (14.6) | No | The result is discarded. The audit entry records the rejection and provenance identifiers. | Not shown, because it describes content that no longer exists. |
| Policy, privacy or consent failure | No | Discarded. The audit entry records the reason. | No |
| Verification failure | No | Discarded and reported in health notes. | No |

The suggestion record is bounded. Policy sets a limit on how many kept suggestions each asset holds and how long they live (A-A08). The suggestion record is derived data of class D and is deleted with the asset.

### 7.7 Accepting and dismissing

- **Accept.** A user command applies the suggestion. The actor is the user, the origin becomes `user`, the review status becomes `user-confirmed`, and the provenance is linked as history. The kernel runs the normal checks, including that the field's version and the revision are current. If the revision moved on, the user is told the suggestion no longer applies.
- **Dismiss.** The suggestion's review status becomes `user-rejected`. The AI does not propose the same value for the same field and revision again (the `job_key` plus value hash is remembered).
- **Bulk accept.** Allowed only as an explicit user action over a visible set. It produces one command per asset, so each is checked on its own.

### 7.8 AI and the fixed write rules

| Rule | Where the AI path meets it |
|---|---|
| AI never writes to the Catalog | The only write is the kernel's commit of an annotation (7.3). |
| AI never changes an Original or a Media_Revision | Annotation writes touch annotation fields only (INV-001). |
| AI never changes a Privacy_Class, a tier or a Policy | These are not annotation fields, and their commands accept only a user or system actor (CG-02, CG-07). |
| AI never deletes | There is no AI delete command. The AI can propose a "possible duplicate" suggestion only. |
| AI never promotes or alters authority | Out of the annotation set. |

## 8. Job state machine, restated for the AI context

The authoritative state machine is in the [domain lifecycle](../02-architecture/domain-lifecycle.md#5-state-machines-requirement-911) document, taken from the design. It is not redefined here. The table below shows which section of this document owns each transition's logic.

| Transition | Owner section |
|---|---|
| (none) to Queued | 6.3 (job creation), 9 (class guard) |
| Queued to Assigned | 6.2 (assignment) |
| Assigned to Running | 6.2 (start and revision recheck) |
| Running to Completed | 5 (provenance) |
| Running to Failed | 6.2 (lease loss), 6.3 (retry budget, cancellation) |
| Completed to Proposed | 7.1 to 7.3 |
| Completed to Stale | 12 |
| Stale to Queued | 12 (recomputation) |
| Proposed to Accepted | 7.3 (all stages pass) |
| Proposed to Rejected | 7.4, 7.5, 7.6 |

Terminal states are Failed, Accepted and Rejected. A Stale result that is never recomputed stays Stale. Stale is not terminal, because it can return to Queued.

## 9. Privacy_Class rules for the AI pipeline

This section applies [Privacy_Class and Vault](../08-security/privacy-class-and-vault.md) section 4 (VT-05) and CG-07 to AI.

1. **Only Normal assets enter the AI pipeline.** The job guard refuses to create a job for a Hidden or Vault asset (domain lifecycle, first transition). Hidden assets never get embeddings, faces or labels. Vault assets cannot be read by any AI runtime because no node other than an unlocked Device holds KX.
2. **No AI over Vault on a Device either.** The AI context does not process Vault plaintext, even on an unlocked Device. This avoids derived Vault data, which the node-trust model would have to treat as Vault (derived from V is V). Vault search is by decrypted metadata on the Device (privacy document, A-V03).
3. **Class change cancels.** On a change to Hidden or Vault, queued jobs for the asset are cancelled, running jobs are told to stop, and any late result is discarded and never stored (CG-07 condition 4, INV-011).
4. **Existing AI data hides.** On a change to Hidden or Vault, derived data (embeddings, labels, faces, suggestions) is excluded from every surface. A change back to Normal does not show it again until the user confirms (CG-07 condition 6). For Vault, derived plaintext is removed by the purge process during conversion (privacy document, section 3.3).
5. **Class is read at the source of truth.** The scheduler and the kernel read the class from the Catalog, never from a cached copy. An unknown class is treated as Hidden, so no job is created.
6. **Check at three points.** The class is checked at job creation, at assignment and at result commit.
7. **Derived inputs follow the class.** A thumbnail sent to a node for a job is class D of a Normal asset and is deleted from the executing node when the job ends, unless the node is a Hub that already holds it.
8. **Executors do not keep inputs.** A Device or Hub that runs a job for input it does not own deletes the transferred input when the job ends. Model outputs are returned as a result and not cached beyond the job.

## 10. AI-disabled parity (Requirement 14.8)

### 10.1 Requirement

Where a user disables AI features, the Ecosystem produces the same results in the non-AI test suite as with AI features enabled.

### 10.2 Design rules that produce parity

1. **AI is a leaf context.** Nothing in the Domain_Core, the Governance_Kernel, Sync, Storage, Backup, Integrity or Security depends on an AI result. The dependency direction is one way: AI reads Media and proposes to Governance (X13). No module calls back into AI for a decision.
2. **Annotations are optional data.** Every Catalog function works with an empty AI annotation set. Browse, timeline, map, ingest, sync, tiering, replication, backup, restore, purge and repair read no AI field.
3. **Manual equivalents exist.** Every AI output has a manual or deterministic path: the user can add tags and names by hand, search runs on filename, date, place and user metadata without vectors, and OCR text is optional.
4. **Switch granularity.** AI can be turned off for the library, for each task, and for each node. Turning it off stops the scheduler for that scope, cancels queued jobs, and keeps already stored results unless the user also chooses to delete them.
5. **Disabling does not delete user-confirmed data.** User-confirmed annotations stay, because they are user data. AI-origin, unreviewed annotations stay hidden or are removed by the user's choice (A-A09).
6. **No AI in the commit path.** A commit never waits for a job. A node with no runtime, no model or no capacity behaves as AI-disabled for that node.
7. **Same code path.** AI-disabled is a Policy setting, and not a separate build. The same binaries run both ways, so the test result is meaningful.

### 10.3 Parity test

The parity check is a test-suite property, and it is part of the fitness set for the AI context.

| Check | Method | Pass condition |
|---|---|---|
| Parity run | Run the whole non-AI test suite twice: once with the AI scheduler enabled and a stub runtime that returns deterministic results, and once with AI disabled by Policy. | The two result sets match for every test, including state, audit outcome and checksums. |
| Isolation | Run the suite with the AI module's package removed or replaced by a no-op adapter. | The suite passes unchanged. A test that needs AI is outside the non-AI suite and is tagged `ai`. |
| Dependency | A static check on module dependencies. | No module outside the AI context imports an AI type, other than the X13 command type and the annotation read model. |
| Failure | Run the suite with the AI scheduler enabled and every job failing. | Same results as AI disabled. |

The AI-specific tests (scheduler filters, provenance completeness, proposal rejection) are a separate suite. They run with AI enabled and are not part of the parity comparison.

### 10.4 Limits of the claim

Parity covers the **non-AI suite**. It does not say the user's view is identical. With AI on, a user sees suggestions, semantic search and people groups that do not exist with AI off. Parity says that nothing else changes.

## 11. Face recognition and contact-linking privacy (Requirement 14.7)

Face and contact data is the most sensitive derived data in the AI domain. The rules are stricter than for other tasks and apply to T-FACE and T-PERSON.

### 11.1 Data covered

| Data | Class | Notes |
|---|---|---|
| Face region (box) on an image | Derived (D) | Stored in the Catalog annotation set |
| Face embedding | Derived (D), biometric-like | Stored in a separate **face store**, never in the general vector index and never in provenance |
| Face group (cluster of embeddings) | Derived (D) | Linked to a person record |
| Person record (name chosen by the user) | Catalog (C) | User-confirmed by definition |
| Contact link | Catalog (C) | A link between a person record and a platform contact reference |
| Contact data read from the platform | Not stored beyond the reference | Name and a stable reference only. Phone numbers, emails and photos of contacts are not read. |

Face embeddings are treated as biometric data, which is regulated in many jurisdictions. The Blueprint does not give legal advice, and legal review is an open item (OI-A02).

### 11.2 Local-only by default

1. T-FACE and T-PERSON run only on nodes of the user's own Ecosystem, and the inference runtime has no network access (section 4.1, rule 4).
2. Face embeddings, face groups and contact links are **not** replicated to any cloud Storage_Target, not included in any cloud transfer, and not sent to any external service. This holds for sync, replication, backup to a cloud target, export and diagnostics.
3. Face data **is** included in the user's own encrypted Backup_Repository on the user's own backup nodes, because losing it would lose the user's confirmed names. The repository is object-layer encrypted (KB). If the user chooses, face data can be excluded from backup, and the user is told that recomputation is then needed and user-confirmed person names would be lost unless kept as plain metadata (A-A10).
4. A cloud Storage_Target never receives face data. The replication and backup exclusion filter treats the face store and contact links as a data class that a cloud destination refuses unless the explicit opt-in of 11.4 exists.
5. Logs, crash reports, audit entries and health reports carry identifiers only, never a face embedding, a person name or a contact name.

### 11.3 Consent mechanism

1. **Separate consent per capability.** T-FACE and T-PERSON each need their own consent. Turning on general AI does not turn them on. They are Off by default.
2. **Consent record.** A consent is a Governance command by the owner, with step-up authentication (as for a Privacy_Class change to Vault), and it creates a record: capability, **scope**, text version shown, time, the Device used and the actor.
3. **Informed.** Before consent the user sees: what is computed, that face data stays local, that it is stored as a face store, how to revoke it, and what revocation deletes.
4. **Scope.** A consent names its scope: the whole library, or chosen albums or folders, and an optional list of excluded assets. Hidden and Vault assets are never in scope. A consent for a library does not extend to a library or user added later.
5. **People who are not the user.** The people in photos did not consent, and the Blueprint cannot obtain it. The design limits harm in this way: processing is local, nothing is shared, no face data leaves the user's nodes without separate opt-in, and a user can delete any person group. A shared or family library (several users) needs each owner's consent for their own media, and a user cannot enable face processing on another user's assets (A-A11).
6. **Contact linking reads the platform contact list only through a platform permission** the user grants to the Device. Denying the permission disables T-PERSON on that Device and nothing else.
7. **No inference of sensitive traits.** The AI domain does not infer age, ethnicity, health, orientation or similar traits from faces. A model with such an output is not registered.

### 11.4 Cloud transfer opt-in

A cloud transfer of face data is not offered in the baseline design. If a later design adds it, these rules are the minimum:

1. A separate opt-in for each destination, with an explicit statement of what is sent, naming the destination.
2. Object-layer encryption of the data under a key the destination does not hold (KT), and no key of KB or KX is shared.
3. A record of the opt-in with scope and time, and a way to see what was sent.
4. Revocation removes the data from the destination as far as the destination allows, and reports what it could not delete.

Without a recorded opt-in, the exclusion in 11.2 holds.

### 11.5 Revocation and deletion

| Event | Effect |
|---|---|
| User revokes T-FACE consent | The scheduler cancels queued face jobs and stops running ones. Late results are discarded. New jobs are refused by the Policy stage. |
| Revocation deletes face data | Within the deletion deadline (A-A12), the face store, all face embeddings, face regions and face groups of the scope are deleted on every node that holds them, through the [purge process](../05-synchronization/deletion-lifecycle-and-purge.md). The user is told what was deleted and what remains in backups. |
| User revokes T-PERSON consent | Contact links are deleted. Person records the user named remain unless the user also deletes them, since they are user-confirmed names. The user chooses at revocation. |
| User deletes a person group | The group, its embeddings and its links are deleted, and the faces are not re-grouped without a new request. |
| User deletes an asset | Face regions and embeddings for that asset are deleted with the asset's derived data. |
| Asset changes to Hidden or Vault | Face data for that asset is excluded at once and deleted on the same schedule as a derived-data purge (section 9). |
| Consent scope narrows | Data outside the new scope is deleted as for revocation. |

Rules:

1. **Backups.** Deletion in the live domain does not rewrite existing Recovery_Points, which are immutable (INV-007, INV-015 and INV-020 keep backups independent of sync deletion). Face data in older Recovery_Points stays until the Recovery_Point's retention ends. The user is told this at consent and again at revocation. After a restore from such a point, the restore reconcile step must reapply the revocation: it deletes face data that the consent record no longer allows before the library opens to AI (A-A13). This is an interpretation of the restore gate and is recorded as an open item (OI-A03).
2. **Verification.** After deletion, a check searches every node that held the face store and reports any remainder. The deletion is reported complete only when the check finds none, and otherwise it is reported incomplete with the locations, like an incomplete purge.
3. **Revocation is final for the data.** Revoking and re-consenting recomputes from the Originals, and the old face data is not restored.
4. **Audit.** The consent, scope change and revocation are audit entries. The deletion is an audit entry with counts and identifiers, not names.

### 11.6 Negative tests

| ID | Check | Expected result |
|---|---|---|
| AI-FT-01 | Enable general AI without face consent and ingest photos with faces. | No face job is created. No face region or embedding exists. |
| AI-FT-02 | Run T-FACE with a cloud Storage_Target configured, then inspect the target after a replication and a backup run. | The target holds no face store object, no face embedding and no contact link. |
| AI-FT-03 | Revoke consent while a face job is running. | The job stops. The late result is discarded. After the deletion deadline no node holds a face embedding of the scope. |
| AI-FT-04 | Set a photo with a face to Hidden and to Vault. | No face job runs. Existing face data for the asset is excluded and then deleted. |
| AI-FT-05 | Deny the contact permission on a Device. | T-PERSON is off on that Device. Other tasks work. No contact data is read. |
| AI-FT-06 | Inspect logs, audit entries, health reports and crash output after a face run. | Identifiers only. No embedding, person name or contact name. |
| AI-FT-07 | Restore a Recovery_Point made before revocation. | Face data outside the current consent is removed before AI is allowed on the restored library. |
| AI-FT-08 | Look for a network call from the inference runtime during a face job. | None. |

## 12. Model-version staleness (Requirement 14.9)

### 12.1 Rule

When a model version changes for a task, every result produced by an earlier version of that model is marked **stale**, and recomputation is scheduled under Policy.

### 12.2 Procedure

1. **Trigger.** A Governance command changes the current version for a task in the model registry (section 3.2). The registry increments a **task epoch** for that task.
2. **Mark.** The AI context marks each result whose provenance `model_version` (or `model_checksum`, or `parameters_hash` where the change alters outputs) differs from the current one as Completed to **Stale**, in one pass. The pass is idempotent and can resume after a crash.
3. **Keep or hide.** A stale result stays in the Catalog and stays visible but is labelled with its model version, unless Policy hides stale results for that task (A-A14). It is never silently deleted. A stale result that the user has confirmed is user data and remains confirmed. Only its AI provenance is marked as from an older model.
4. **Schedule.** For each stale result, the scheduler creates a new job with the new model version, under Policy: the recomputation rate limit, the hours window, the power and thermal limits of section 6.4, and a priority below new-asset jobs (section 6.3). The Stale to Queued guard requires that Policy allows recomputation and that the input revision is current (domain lifecycle).
5. **Replace.** A new result goes through the proposal path again (section 7). It does not overwrite a user-confirmed field. For a field the AI itself wrote earlier and the user has not confirmed, the new proposal may replace it, and the earlier annotation gets review status `superseded`.
6. **Vector index.** For T-EMBED, vectors from different model versions are **not mixed** in one index. The index is built per task epoch. A new epoch builds in the background, and search uses the old index until the new one covers the policy-set share of the library, then it switches. Search with a partial index is stated in the interface. The index is rebuildable, so an old epoch is deleted after the switch.
7. **Failure.** If recomputation fails for an asset, the stale result stays labelled stale and the job follows the retry budget.

### 12.3 What does not count as a version change

1. A change of execution provider on one node, with the same model file checksum, does not mark results stale (section 4.1, rule 3). Numeric differences are within tolerance and are recorded in `runtime`.
2. A change of the user's thresholds or display settings does not change stored results.
3. A model file with the same version label but a different checksum is a version change. The checksum is the identity.

### 12.4 Interaction with other rules

- **Class.** A stale result for an asset that is now Hidden or Vault is not recomputed (section 9).
- **Revision.** A stale result for an older revision is not recomputed, because a job on the current revision exists or is queued (section 7.5).
- **AI-disabled.** With AI disabled by Policy, the marking pass still runs, and recomputation does not. Results stay stale and labelled, and they are queued when AI is enabled again.
- **Consent.** Recomputation for T-FACE runs only inside a consent in force.

## 13. Assumptions and unverified claims

### 13.1 Assumptions

| ID | Assumption | Confidence | Used in |
|---|---|---|---|
| A-A01 | The ONNX Runtime baseline with one model set is adequate for T-LABEL, T-EMBED, T-FACE and T-DUP, and Tesseract for T-OCR. This follows the provisional recommendation of the technology evaluation. | Low | Sections 3.2, 4 |
| A-A02 | One scheduler instance per Catalog authority runs on the Hub. | Medium | Section 6 |
| A-A03 | A node's reports of power, thermal and network state are good enough for scheduling and are not used for security. | Medium | Section 6.1 |
| A-A04 | The default power and thermal limits in 6.4 are starting values, set in Policy. | Low | Section 6.4, 4.2 |
| A-A05 | A job lease lasts a multiple of the heartbeat interval. The values are set in Policy. | Low | Section 6.2 |
| A-A06 | Recomputation is rate limited by Policy so that a model change does not saturate a Hub or drain a Device. | Medium | Sections 6.3, 12 |
| A-A07 | AI proposals do not replace `import` origin fields unless Policy allows it. | Medium | Section 7.4 |
| A-A08 | A proposal rejected for targeting confirmed metadata is kept as a bounded suggestion record. Other rejections discard the result. This reconciles the "discarded" wording of the AI job state machine with 14.5. | Medium | Section 7.6 |
| A-A09 | Disabling AI keeps stored user-confirmed data and lets the user choose what to do with AI-origin data. | Medium | Section 10.2 |
| A-A10 | Face data is backed up to the user's own encrypted repository by default, and the user may exclude it. | Low | Section 11.2 |
| A-A11 | Each owner consents for their own media only. A multi-user library design must keep this rule. | Low | Section 11.3 |
| A-A12 | The deletion deadline for face data after revocation is set in Policy, with a default of 7 days across all reachable nodes. A node that is offline deletes on its next contact. | Low | Section 11.5 |
| A-A13 | Restore reconcile reapplies consent revocations to restored AI data. | Low | Section 11.5 |
| A-A14 | Stale results stay visible and labelled by default. | Medium | Section 12.2 |

### 13.2 Unverified claims, provisional identifiers for registration

| ID | Claim | Dependent section |
|---|---|---|
| UC-A01 | Models for the six tasks exist in ONNX format under a licence that allows local use and redistribution with the Ecosystem. Related to UC-004 and UC-706. | Section 3.2 |
| UC-A02 | The chosen face detector and embedding model perform acceptably across ages and skin tones. Bias is not measured. | Sections 3.2, 11 |
| UC-A03 | A NAS can host the ONNX Runtime or Tesseract with acceptable speed. Related to UC-608 of the platform matrix. | Section 4.2 |
| UC-A04 | A Device platform reports a thermal state that can be mapped to the four levels of section 6.1. Android and Apple platforms expose a thermal API, and Windows and Linux do not necessarily. | Section 6.1 |
| UC-A05 | ONNX Runtime and a resumable batch can finish useful work inside an iOS BackgroundTasks processing window. | Section 4.2 |
| UC-A06 | The AI job SLO can be met on the mobile hardware tier. No SLO value is defined yet, and the capacity and performance documents in `docs/10-validation` set it. | Sections 4, 6.4 |

Register A-Ainn in the [assumptions log](../10-validation/assumptions-log.md) and UC-Ainn in the [unverified-claims index](../10-validation/unverified-claims-index.md) when those files are next consolidated (task 13.8). This task does not edit them.

## 14. Open items, residual risks and traceability

### 14.1 Open items

| ID | Item | Owner |
|---|---|---|
| OI-A01 | **Closed (2026-11-30).** The Governance kernel document now lists the annotation gate CG-09 for `AnnotationProposal` (X13), section 3.9. Section 7.3 cites it. | Governance kernel document |
| OI-A02 | Legal review of face embeddings as biometric data, per jurisdiction. | Product and legal |
| OI-A03 | Restore reconcile (CG-05) does not yet name the reapplication of consent revocations (A-A13). | Governance kernel and backup documents |
| OI-A04 | ADR-009 (AI provenance schema) and ADR-014 (AI runtime) are planned. This document gives the inputs. | Task 14 |
| OI-A05 | The AI job SLO and the mobile hardware tier are not defined. | Validation documents |

### 14.2 Residual risks

- A model may produce a wrong label or a wrong face match. The kernel prevents silent overwrite of confirmed data, and the user still sees wrong suggestions. Confidence is shown with each item.
- A compromised Device could submit a forged result. The kernel treats the proposal like any command: it checks the node's identity and the Policy, and a forged proposal for an unconfirmed field is a proposal that still needs user review of its `unreviewed` status. A forged result cannot change confirmed data, an Original or a Privacy_Class.
- Face embeddings in older Recovery_Points outlive a revocation until retention ends (section 11.5).
- Power and thermal reports from a node can be wrong (A-A03).

### 14.3 Requirement traceability

| Requirement | Where covered |
|---|---|
| 14.1 | Sections 3, 4 |
| 14.2 | Section 6 |
| 14.3 | Section 5 |
| 14.4 | Sections 7.1 to 7.3, 7.8 |
| 14.5 | Sections 7.4, 7.6, 7.7 |
| 14.6 | Section 7.5 |
| 14.7 | Section 11 |
| 14.8 | Section 10 |
| 14.9 | Section 12 |

Invariants applied: INV-001, INV-003, INV-009, INV-011, INV-012 (and INV-005 for exclusion from surfaces).
