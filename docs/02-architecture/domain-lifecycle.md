# Domain Lifecycle: Provenance, Pairing and State Machines

| Field | Value |
|---|---|
| Title | Domain Lifecycle: Provenance, Pairing and State Machines |
| Status | Draft |
| Version | 0.1.2 |
| Last updated | 2026-11-30 |
| Linked requirements | [R9](../../.kiro/specs/personal-media-ecosystem/requirements.md) (9.3, 9.4, 9.5, 9.6, 9.7, 9.8, 9.11, 9.12), [R12](../../.kiro/specs/personal-media-ecosystem/requirements.md) (12.8 to 12.17) |

This document specifies how an Original and its Provenance_Status are recorded, how files are paired into Media_Assets, and how six entities move through their lifecycles. The entities, contexts and aggregates are defined in [domain-model.md](./domain-model.md). This document does not repeat them.

Conventions used below:

- A **guard** is a condition that must be true for a transition to fire. A transition whose guard is false is rejected and the entity stays in its current state.
- Every transition in every table has a guard (Requirement 9.12). A state machine with an unguarded transition is incomplete.
- A **terminal state** has no outgoing transition.
- Transitions that change durable state outside one aggregate pass the Governance_Kernel Commit_Gates. The guard column names the evidence the gate checks.
- Diagrams show the transitions. The tables are the normative form, because they carry the guards.

## 1. Original and Provenance_Status (Requirements 9.3, 9.4)

### 1.1 Original

- The **Original** is the first Media_Revision of a Media_Asset, as ingested.
- Its bytes are preserved exactly as received and are immutable after the ingest Commit_Gate passes.
- Every later edit made inside the Ecosystem to a Media_Asset creates a new Media_Revision of the same asset. It never changes the Original. A metadata-only change is a Catalog record and creates no Media_Revision (a Media_Revision is a content version, see [domain-model.md](./domain-model.md) section 1; [media-discovery-and-management.md](../04-media/media-discovery-and-management.md) section 3.3).
- An export or re-encode that the Ecosystem writes out is not a Media_Revision. A file that arrives from outside is a new ingest. Section 1.3 states the identity rule for both.
- Every Original records at least one Media_Source (device or path, and the discovery event) and exactly one Provenance_Status.

### 1.2 Provenance_Status rules

| Value | Assigned when | Evidence required at ingest |
|---|---|---|
| `camera-original` | Ingest-time evidence establishes that the file came directly from a capture device. | At least one positive signal, recorded with the Original. Examples of signals: a capture-device source that delivered the file without an intermediate app, device and make metadata consistent with the capture format, a capture-time file structure that editors normally rewrite. Which signals count, per format, is decided in the media-handling documents in `docs/04-media`. |
| `edited-or-exported-source` | Evidence shows the file was produced by an editor, export, share or transcode step. | At least one positive signal of that kind, for example editing-software tags or a re-encoded container. |
| `unknown` | Neither of the above is established. | None. |

Rules:

1. **One status per Original.** An Original carries exactly one Provenance_Status.
2. **No default to camera-original.** If the available evidence does not establish `camera-original`, the status is `unknown` or `edited-or-exported-source`. The system never records or displays a claim of camera-original without recorded evidence.
3. **Conflicting evidence yields `unknown`.** If signals for `camera-original` and `edited-or-exported-source` both exist, the status is `unknown`, and the conflicting signals are recorded.
4. **The evidence is recorded with the status.** The Original stores the signals that justified the status, so a reviewer can check it.
5. **Status is part of the Original.** It is set at the ingest Commit_Gate. A later change of status, for example `unknown` to `camera-original` after better evidence arrives, is a governed command that records the new evidence. It does not alter the Original's bytes. Assumption: such a re-assessment is allowed only toward a status that has new evidence. Confidence: medium.
6. **Other revisions.** Revisions after the Original are not Originals. They record their own source (edit, export, restore) and do not carry a camera-original claim.

Related Invariants: INV-001 (indexing never modifies an Original).

### 1.3 Identity of an edited, exported or re-encoded file (Requirements 9.2, 9.3, 9.5, 9.6, 9.8)

The requirements define a Media_Revision as an immutable content version of a Media_Asset, including each edited variant, and an Original as the initial ingested Media_Revision. They do not prescribe one mapping (R9.2). This document and the documents that cite it use the distinction below, which follows from those definitions and from R9.5, R9.6 and R9.8.

| Case | Identity result | Basis |
|---|---|---|
| An edit made by the Ecosystem to an existing asset (for example a RAW edit, or an edit of a Live Photo) | A new Media_Revision of the same Media_Asset. The Original is unchanged. | Media_Revision includes each edited variant. The Ecosystem knows the source revision because it performed the edit. |
| A file the Ecosystem writes out (export, share, proxy or thumbnail) | No new Media_Revision and no new asset. Derived content is not a Media_Revision unless the user saves an edit as one ([media-discovery-and-management.md](../04-media/media-discovery-and-management.md) section 3.6). | The export is a copy that leaves the Catalog. |
| An edited, exported or re-encoded file produced outside the Ecosystem and found by discovery or Device_Synchronization | A new ingest. It becomes the Original of its own Media_Asset, with its own Provenance_Status (normally `edited-or-exported-source` or `unknown`). It is never added as a Media_Revision of an existing asset. | An Original is the initial ingested Media_Revision (R9.3). |
| The relationship of that new asset to an existing asset | Established only by a pairing outcome of section 2. No rule in section 3 covers an exported edit, so the outcome is 4: separate assets and a pairing proposal for review. A user may then confirm a pairing (outcome 3), in the form the user chooses under section 2. | R9.5, R9.6. |
| Equal checksum, or similar filename, timestamp, dimensions or content | Never establishes the relationship and never merges assets. | R9.6, R9.8, INV-012. |

Open design choice, **Proposed, pending Reviewer decision** (P-ID-1): whether to add a deterministic rule to section 3 under which an exported edit that the Ecosystem itself wrote, and that carries a recorded link to its source revision, is paired automatically as outcome 2 with a relationship of type `derived-from`. The requirements allow it (R9.7 requires deterministic rules where evidence is reliable) and do not require it. Until the Reviewer decides, no such rule exists and the outcome is 4. This is not an Assumption id. It is noted for task 21.12.

## 2. Pairing outcomes (Requirements 9.5, 9.6, 9.8)

A pairing decision relates files that may belong together. It has exactly one of four outcomes.

| # | Outcome | Meaning | Result in the model |
|---|---|---|---|
| 1 | **Single asset, several components** | A reliable capture relationship is established by deterministic rules (section 3). | One Media_Asset. Its revision holds several Media_Components (for example still and motion). |
| 2 | **Two assets, recorded relationship** | The files are related, and the design keeps them as separate assets (for example RAW and JPEG from the same shutter event). | Two Media_Assets plus a recorded relationship between them. Revisions and Replicas stay separate. |
| 3 | **User-confirmed pairing** | A user confirmed a pairing that was previously outcome 4. | The pairing that the user confirmed (outcome 1 or 2 form, chosen by the user), with the confirming user action recorded. |
| 4 | **Uncertain pairing awaiting review** | Evidence is weak or conflicting. This is the default. | Files stay as separate assets. A pairing proposal is recorded for review. Nothing is merged. |

Rules:

1. **Default is outcome 4.** If no deterministic rule in section 3 applies, the outcome is 4.
2. **Outcome 3 is reachable only from outcome 4.** It requires an explicit user action. The system never assigns outcome 3 by itself.
3. **Outcome 4 is also reachable from outcomes 1 and 2** only through a user-initiated split or re-pairing, recorded as a governed command. This keeps every change of pairing explainable.
4. **Pairing never alters bytes.** A pairing, split or confirmation changes Media_Asset and relationship records. It never changes an Original or any Stored_Object.
5. **A split keeps history.** Splitting an asset creates a new asset for the moved component. Both keep their revision history and Replicas.

### 2.1 Pairing outcome transitions

| From | To | Guard |
|---|---|---|
| (new files) | 1 | A deterministic rule in section 3 matches for all member files and every rule precondition is satisfied. |
| (new files) | 2 | A deterministic rule in section 3 prescribes separate assets with a recorded relationship, and its preconditions are satisfied. |
| (new files) | 4 | No deterministic rule matches, or the evidence is only filename, timestamp or dimension similarity, or evidence conflicts. |
| 4 | 3 | The user explicitly confirms the proposal, and the confirmation is recorded with the user identity and time. |
| 1 or 2 | 4 | The user explicitly requests a split or re-pairing, recorded as a command. |
| 4 | 4 (closed without pairing) | The user rejects the proposal. The files remain separate. The rejection is recorded so the same proposal is not raised again without new evidence. |

## 3. Deterministic pairing rules (Requirement 9.7)

Each rule below is deterministic. It reads recorded metadata and provenance only. Each rule is backed by one scenario in the Scenario_Catalog, which Requirement 31.2 requires and which the validation documents in `docs/10-validation` define. This document names the required scenarios and does not assign identifiers to them.

Common preconditions for every rule:

- Every member file is a verified Stored_Object (the transfer is complete and the checksum matched).
- The evidence used by the rule is recorded with the pairing decision.
- If a rule's precondition fails or the evidence is missing, the rule does not fire and the outcome is 4.
- Vendor behavior used by a rule (for example how a platform marks a Live Photo pair) is an Assumption with a confidence level until a Research_Source confirms it. See `docs/04-media` and `docs/01-research`.

### 3.1 RAW plus JPEG

| Item | Rule |
|---|---|
| Inputs | One RAW file and one JPEG file. |
| Reliable relationship | Both files have capture metadata that identifies the same capture event. Required evidence: the same device identity, the same capture timestamp with sub-second precision where the device provides it, and the same sequence or image-number fields where the device provides them. Equal timestamps alone are not sufficient. |
| Outcome when the relationship is reliable | Outcome 2: two Media_Assets (RAW asset and JPEG asset) with a recorded relationship of type `same-capture-event`. This is the design choice recorded in [domain-model.md](./domain-model.md): the two files have different content, roles and workflows. |
| Outcome when the relationship is not reliable | Outcome 4. The shared filename stem and a close timestamp are insufficient. |
| Scenarios required | RAW plus JPEG with a reliable capture relationship. RAW plus JPEG with an uncertain relationship. |

### 3.2 Live Photo

| Item | Rule |
|---|---|
| Inputs | One still image and one short video. |
| Reliable relationship | The platform's own pairing metadata links the two files, for example a shared content identifier written in both files by the capture platform. The identifier values must be equal. |
| Outcome when the relationship is reliable | Outcome 1: one Media_Asset, one revision, two Media_Components (`still`, `motion`). |
| Outcome when the identifier is absent or does not match | Outcome 4. |
| Scenario required | Live Photo. |

### 3.3 Motion Photo

| Item | Rule |
|---|---|
| Inputs | Either one container file that embeds a still and a motion segment, or a still with a separate motion file, depending on the capture platform. |
| Reliable relationship (embedded form) | The container's own metadata declares the embedded motion segment and the declared offsets or lengths are consistent with the file size. |
| Reliable relationship (separate-file form) | The platform's pairing metadata links the files, as in 3.2. |
| Outcome when the relationship is reliable | Outcome 1: one Media_Asset, one revision, Media_Components `still` and `motion`. For the embedded form, the container is stored unchanged as one Stored_Object. The motion component is a logical view of it. Extracting the motion segment never modifies the Original. |
| Outcome when the metadata is missing or inconsistent | Outcome 4. |
| Scenario required | Motion Photo. |

### 3.4 Sidecar files

| Item | Rule |
|---|---|
| Inputs | A media file and a sidecar file (for example an edit-instruction or metadata file). |
| Reliable relationship | The sidecar format defines its target by name or embedded reference, and the target named exists among the ingested files in the same import. A shared filename stem is sufficient only when the sidecar format specification defines the stem as the link, and the media file is the single candidate with that stem. |
| Outcome when the relationship is reliable | Outcome 1: the sidecar becomes a Media_Component (`sidecar`) of the media file's revision. The sidecar bytes are stored unchanged. |
| Outcome when the target is missing or ambiguous (several candidates) | Outcome 4. The sidecar is kept as an unattached file and not deleted. |
| Scenario required | Sidecar file. |

### 3.5 Rule governance

- A rule is recorded: each pairing decision stores the rule identifier, the rule version and the evidence used. A decision without a rule identifier is not outcome 1 or 2.
- A change to a rule is a governed change. It does not re-pair existing assets. Re-evaluation of existing assets creates proposals (outcome 4 style) and never an automatic merge.
- Where a rule is not deterministic for a given input (the preconditions are not all met), the outcome is 4 and a user confirmation decides.

## 4. No-merge rules (Requirements 9.6, 9.8)

| # | Rule | Effect |
|---|---|---|
| NM-1 | Similarity of filename, timestamp or dimensions, alone or combined, is never a merge reason. | The result is outcome 4. The pairing proposal records the similarity as weak evidence. |
| NM-2 | Content similarity from a perceptual hash, an embedding or any AI signal is never a merge reason. | The result is outcome 4 at most. AI output is a proposal and never a decision (INV-003). |
| NM-3 | Checksum equality between two Stored_Objects never merges two Media_Assets (INV-012). | Equal bytes are stored once as one Stored_Object, and several Media_Components may reference it. The Media_Assets stay distinct unless a recorded deterministic rule or a user confirmation says otherwise. |
| NM-4 | A duplicate ingest of the same bytes from two Devices is handled by the stable operation identifier and content hash. | The second ingest creates no second Stored_Object. It adds a Media_Source to the existing record. Whether the two ingests are one Media_Asset is decided by a recorded rule or a user confirmation. Scenario required: duplicate ingest from two Devices. |
| NM-5 | A merge needs a recorded rule or a user confirmation. | Where the rule is not deterministic, a user confirmation is required. The merge decision, the rule identifier or the user identity, and the evidence are recorded. |
| NM-6 | A merge never discards a revision, a Media_Source or a Replica. | Revision history of both assets is preserved. |

An uncertain pairing awaiting review never merges anything, and never blocks ingest or protection of the files involved. Each file is protected as its own asset while the proposal waits.

## 5. State machines (Requirement 9.11)

Six state machines follow, in this order: Media_Asset, Replica, sync session, backup run, Recovery_Point, AI job. Each lists states, guarded transitions and terminal states.

The Recovery_Point states come from Requirement 12 and are reproduced **once**, in section 5.5 (decision DD-02 in the design). Section 5.4 and every other document refer to section 5.5 and do not repeat the six states.

### 5.1 Media_Asset

States: Ingesting, Active, Trashed, Quarantined, Purged. Initial state: Ingesting. Terminal state: Purged.

```mermaid
stateDiagram-v2
    [*] --> Ingesting
    Ingesting --> Active
    Active --> Trashed
    Trashed --> Active
    Trashed --> Purged
    Active --> Quarantined
    Quarantined --> Active
    Purged --> [*]
```

| From | To | Trigger | Guard |
|---|---|---|---|
| (none) | Ingesting | Ingest offer from Sync (X1) | The device is authorized, the operation identifier is not already committed (INV-006), and the transfer is complete and checksum-verified (INV-008). |
| Ingesting | Active | Ingest command (X2) | The ingest Commit_Gate passes: a Protection_Tier is assigned (INV-016), the Original and its Provenance_Status are recorded, and a Media_Source is recorded. Audit write succeeded. |
| Active | Trashed | Delete request | The user or an authorized rule requests deletion, the command passes the deletion Commit_Gate, and a Tombstone is written with the current Authority_Epoch. Deletion never reaches an independent Backup_Repository (INV-015). |
| Trashed | Active | Restore from trash | The trash retention period has not expired, a verified Replica of every Stored_Object of the asset still exists, and the Tombstone is superseded by a restore command. |
| Trashed | Purged | Purge command | Either the user issues an explicit purge command, or the trash retention period has expired and the purge policy allows it. The purge Commit_Gate passes. Purge of the last verified Replica is allowed only through the explicit user purge command (Requirement 27.6). Versions in independent Backup_Repositories follow their own retention (INV-007, INV-020). |
| Active | Quarantined | Orphan or mismatch detected | Integrity or reconciliation found media without a matching Catalog entry, or a Catalog entry whose media cannot be matched. The asset is quarantined and not deleted automatically (INV-014, Requirement 28.4). |
| Quarantined | Active | Reconciliation or repair resolves | A verified source or a user decision resolves the mismatch, a verified Replica exists, and the reconciliation command passes its Commit_Gate. |

Notes:

- There is no transition from Ingesting to Purged or Trashed. An asset that fails ingest verification stays in Ingesting and the staged bytes are discarded under the sync session rules (section 5.3). The device copy is untouched (INV-029, adopted by AM-08).
- A Media_Asset in Quarantined is excluded from protection claims until it returns to Active.
- Pairing outcomes (sections 2 and 3) are attributes of the asset. They are not lifecycle states.

### 5.2 Replica

States: MISSING, PENDING, TRANSFERRING, VERIFYING, HEALTHY, STALE, SUSPECT, CORRUPTED, REPAIRING. Initial state: MISSING. Terminal state: none. A Replica record is retired only when its node or target is decommissioned (section 5.2 note) or by an explicit purge command. Retirement removes the record and is not a state.

```mermaid
stateDiagram-v2
    [*] --> MISSING
    MISSING --> PENDING
    PENDING --> TRANSFERRING
    TRANSFERRING --> VERIFYING
    VERIFYING --> HEALTHY
    VERIFYING --> MISSING
    HEALTHY --> STALE
    HEALTHY --> SUSPECT
    SUSPECT --> CORRUPTED
    SUSPECT --> HEALTHY
    CORRUPTED --> REPAIRING
    REPAIRING --> HEALTHY
    STALE --> TRANSFERRING
```

| From | To | Trigger | Guard |
|---|---|---|---|
| (none) | MISSING | Placement is needed for a Stored_Object on a node | The placement policy for the object's Protection_Tier selects this node or target. Replica identity is (object, node), so a retry does not create a duplicate (INV-006). |
| MISSING | PENDING | Placement decision | The Governance_Kernel placement decision exists, the node's advertised capacity is not unknown or critical (INV-026), and the write carries the current Authority_Epoch where epoch fencing applies. |
| PENDING | TRANSFERRING | Transfer begins | A verified source exists (a HEALTHY Replica or the verified staged object), and the node accepts the epoch. |
| TRANSFERRING | VERIFYING | Transfer complete | All bytes are received and the transfer is complete, not partial (INV-008). |
| VERIFYING | HEALTHY | Verification passes | The content checksum of the stored bytes equals the Stored_Object's content hash. A Replica is never HEALTHY before this check (INV-013). |
| VERIFYING | MISSING | Verification fails | The checksum does not match. The failed bytes are discarded or kept in quarantine and are never a source. The placement restarts. |
| HEALTHY | STALE | Newer revision exists elsewhere | A newer Media_Revision of the asset is committed and this Replica holds an older one. |
| HEALTHY | SUSPECT | Scrub anomaly | A scrub or read detected an error, a mismatch or an unreadable block. |
| SUSPECT | CORRUPTED | Corruption confirmed | A second verification read confirms the mismatch. The Replica is excluded as a repair source (INV-018). |
| SUSPECT | HEALTHY | False positive cleared | A second verification read matches the content hash and the anomaly cause is recorded as transient. |
| CORRUPTED | REPAIRING | Verified matching source found | A source Replica or backup copy is verified, its revision matches, and the repair command passes the Commit_Gate (INV-023). The corrupt copy is retained until a verified replacement exists. |
| REPAIRING | HEALTHY | Repair verified | The repaired bytes pass the checksum verification. The repair did not remove the last verified Replica of the object. |
| STALE | TRANSFERRING | Resync to current revision | A verified source of the current revision exists and the node accepts the epoch. |

Notes:

- A transition that would remove the last verified Replica of a Stored_Object is rejected, except through an explicit user purge (Requirement 10.9, 27.6).
- Node decommission and the Draining state belong to the node lifecycle in the design, and are specified with the storage documents in `docs/06-storage`.

### 5.3 Sync session

States: Idle, Negotiating, Transferring, Reconciling. Initial state: Idle. Terminal state: none for the machine. A session ends by returning to Idle, and the session record is then closed. Session state is operational and its loss costs time, not data.

```mermaid
stateDiagram-v2
    [*] --> Idle
    Idle --> Negotiating
    Negotiating --> Transferring
    Transferring --> Transferring
    Transferring --> Reconciling
    Reconciling --> Idle
    Transferring --> Idle
```

| From | To | Trigger | Guard |
|---|---|---|---|
| Idle | Negotiating | Session start, manifest exchange | The device identity is valid and not revoked (INV-004, INV-010), and the Hub is reachable on an authorized channel. |
| Negotiating | Transferring | Checkpoint agreed | The manifests are exchanged, the device's current Tombstone cursor is known, and a checkpoint is agreed. Operations to send carry stable identifiers (INV-006). |
| Negotiating | Idle | Negotiation fails | The device is rejected, the manifest is invalid, or the channel is lost. No data was staged. This is an abort without partial commit. |
| Transferring | Transferring | Chunk transfer | Each chunk matches its per-chunk checksum and extends the checkpoint. A failed chunk is retried and does not advance the checkpoint. |
| Transferring | Reconciling | Transfer complete, or Maximum_Offline_Period exceeded | Either all manifest items are transferred and verified, or the device's offline time exceeds the Maximum_Offline_Period and a full reconciliation is required. |
| Reconciling | Idle | Reconciled | The session was reconciled against the current Tombstones and the authority state before any ingest offer was submitted (INV-030, adopted by AM-08). Ingest offers were submitted for verified transfers only (INV-008). |
| Transferring | Idle | Session aborted | The user cancels, the device is revoked, the channel fails past the retry limit, or the authority changes. Staged partial transfers are not offered for commit and are discarded or kept for resume under the checkpoint. No partial commit occurs. |

Notes:

- An asset deleted by a Tombstone is not re-ingested silently from a returning offline device. The reconciliation step catches it and handles it as a conflict for review (Requirement 26.7).
- A device deletes its local copy only after it holds a valid Protection_Receipt for that revision (INV-029, adopted by AM-08). The sync session does not grant this on its own.

### 5.4 Backup run

A backup run produces exactly one Recovery_Point, and the run's states are the Recovery_Point states. The six states are defined once, in section 5.5. This section adds only the run-level data that the Recovery_Point machine does not carry, and it adds no states and no transitions.

| Item | Rule |
|---|---|
| Identity | One run identifier. The Recovery_Point carries it as `run_id`. |
| State | The state of the run equals the state of its Recovery_Point at every moment. There is no separate run state variable. |
| Initial state | The initial state of the Recovery_Point machine, entered when the run starts. |
| Terminal states | The terminal states of the Recovery_Point machine. |
| Transition guards | The guards of section 5.5. A run has no transition that the Recovery_Point does not have. |
| Run start guard | See the first row of the table in section 5.5. |
| Run outcome | Derived from the final Recovery_Point state, as in the table below. |

| Run outcome | Derived from | Meaning for protection reporting |
|---|---|---|
| In progress | Any non-terminal state | No asset is reported backed up because of this run (INV-002). Only COMMITTED or later states can support a "backed up" report, and only VALIDATED supports a "validated recovery source" report. |
| Completed and validated | The validated terminal state | The run's Recovery_Point is a validated recovery source. |
| Failed | The invalid terminal state | The run's Recovery_Point is not a recovery source. The latest earlier validated Recovery_Point remains the validated source and is not pruned or replaced (INV-028). |

A run that is interrupted before COMMITTED leaves no committed Recovery_Point. It never replaces a verified Recovery_Point (INV-028). A repeated run creates a new run identifier and a new Recovery_Point. It never reuses the earlier record.

### 5.5 Recovery_Point

This section reproduces the six states of Requirement 12 once (DD-02). Other documents refer to this section.

States: RUNNING, TRANSFERRED, VERIFIED, COMMITTED, VALIDATED, INVALID. Initial state: RUNNING. Terminal states: VALIDATED, INVALID.

```mermaid
stateDiagram-v2
    [*] --> RUNNING
    RUNNING --> TRANSFERRED
    TRANSFERRED --> VERIFIED
    VERIFIED --> COMMITTED
    COMMITTED --> VALIDATED
    COMMITTED --> INVALID
    VERIFIED --> INVALID
    VALIDATED --> [*]
    INVALID --> [*]
```

| From | To | Trigger | Guard |
|---|---|---|---|
| (none) | RUNNING | Backup run starts | The Backup_Repository writer lineage accepts this writer (one writer lineage per repository). Backup eligibility (X5) is granted for the scope. The run reads source objects only from verified Replicas. The Backup_Repository credentials are isolated from sync credentials (INV-027). A Vault asset enters the run only in encrypted form (INV-033, adopted by AM-08). |
| RUNNING | TRANSFERRED | All data written | Every object in the scope and the catalog snapshot is written to the Backup_Repository. A TRANSFERRED point is never counted as a backup of any asset. |
| TRANSFERRED | VERIFIED | Verification passes | Every manifest object was re-read from the repository and its checksum matched, and the manifest and the catalog snapshot form a Consistent_Cut: the same catalog revision, and every referenced object present (INV-017). |
| VERIFIED | COMMITTED | Manifest written | The manifest is written durably as the final atomic step of the run, and the audit entry for the state change succeeded. The point is reported as "backed up, not yet validated" and never as "recoverable". |
| COMMITTED | VALIDATED | Validation succeeds | The tier's validation procedure succeeds before its deadline. The procedure restores the catalog snapshot to an isolated location and passes the integrity and referential checks against the manifest. It restores a stratified sample through the production restore path with a checksum match. Every referenced object has a verify-read result younger than the tier's maximum verification age. A verify-read result may be reused by content identity from an earlier VALIDATED point (INV-024). |
| COMMITTED | INVALID | Validation fails or deadline missed | The validation procedure fails, or the validation deadline passes without success. The most recent VALIDATED point is not replaced or pruned because of this (INV-028). |
| VERIFIED | INVALID | Manifest write fails | The manifest could not be written durably, so the point cannot reach COMMITTED. The point is never reported as backed up (INV-028). |

Rules:

- **Reporting.** Only a VALIDATED point is advertised as a validated recovery source (INV-024, INV-034, adopted by AM-08). A COMMITTED point that is not yet VALIDATED may be used for a best-effort emergency restore. That restore is labeled unvalidated, is audited, and never replaces the latest VALIDATED point (Requirement 12.16). Scenario required: emergency restore from a COMMITTED but not VALIDATED Recovery_Point.
- **State changes are Commit_Gates.** Every transition passes the Recovery_Point state-change Commit_Gate. A transition without its recorded evidence is rejected.
- **No skipping.** There is no transition from RUNNING or TRANSFERRED to COMMITTED, from COMMITTED to VERIFIED, or from any terminal state to another state. Evidence is ordered: written, verified, committed, validated.
- **Failures before VERIFIED.** The design defines no INVALID transition from RUNNING or TRANSFERRED. A run that cannot complete (for example, the process ends or a write fails) leaves its Recovery_Point in that state. The Backup context treats an incomplete point whose run has ended as abandoned and never counts it. Assumption: a later cleanup retires abandoned points under the retention rules. Confidence: medium. This gap is recorded as an open point (section 6).
- **Terminal states.** VALIDATED and INVALID have no outgoing transition. Later retention or pruning follows the repository retention policy, which is independent of sync (INV-020). It is not a state of this machine.

### 5.6 AI job

States: Queued, Assigned, Running, Completed, Failed, Proposed, Accepted, Rejected, Stale. Initial state: Queued. Terminal states: Failed, Accepted, Rejected.

```mermaid
stateDiagram-v2
    [*] --> Queued
    Queued --> Assigned
    Assigned --> Running
    Running --> Completed
    Running --> Failed
    Completed --> Proposed
    Proposed --> Accepted
    Proposed --> Rejected
    Completed --> Stale
    Stale --> Queued
    Failed --> [*]
    Accepted --> [*]
    Rejected --> [*]
```

| From | To | Trigger | Guard |
|---|---|---|---|
| (none) | Queued | Job scheduled | The input revision exists. If the input asset is Vault class, the pipeline is protected and the keys are available, otherwise the job is refused and is not created (INV-011). |
| Queued | Assigned | Scheduler assignment | A Device or Hub is selected by capability, power and thermal state, and Policy. The assignee is authorized for the input's Privacy_Class. |
| Assigned | Running | Execution starts | The assignee confirms the start and the input revision is still the current revision. |
| Running | Completed | Result ready | The result and AI_Provenance (model, version, input revision, time) are recorded. |
| Running | Failed | Execution error | The job reports an error, the retry or time budget is exhausted, or the assignee is lost. The failed job produces no proposal. A new attempt is a new job. |
| Completed | Proposed | Submitted | The result is submitted as a Governance command (X13), and the input revision is still current. |
| Completed | Stale | Model version changed | The model version that produced the result is no longer the current version for this task, or the input revision changed (INV-009). |
| Stale | Queued | Recomputation scheduled | Policy allows recomputation and a current input revision exists. |
| Proposed | Accepted | Commit_Gate passes | The Commit_Gate passes, the proposal does not target user-confirmed metadata (INV-003), and the input revision is current (INV-009). |
| Proposed | Rejected | Commit_Gate refuses | The proposal targets user-confirmed metadata, or it references a stale revision. The result is discarded. |

Notes:

- The AI context has no write path into the Catalog. Accepted is the outcome of a Governance_Kernel decision. It is not an action by the AI job.
- Assumption: a Failed job is not retried inside the same job record, and a retry is a new Queued job. The design shows no Failed outgoing transition. Confidence: medium.

## 6. Completeness check (Requirement 9.12)

| State machine | Transitions listed | Transitions without a guard | Terminal states |
|---|---|---|---|
| Media_Asset | 7 | 0 | Purged |
| Replica | 13 | 0 | None (record retired by decommission or purge) |
| Sync session | 7 | 0 | None (session closes at Idle) |
| Backup run | Same as Recovery_Point | 0 | Same as Recovery_Point |
| Recovery_Point | 7 | 0 | VALIDATED, INVALID |
| AI job | 10 | 0 | Failed, Accepted, Rejected |

Counts include the initial transition into the first state. The Reviewer records any state machine that gains an unguarded transition as incomplete.

### Open points

- The design defines no transition from RUNNING or TRANSFERRED to INVALID. Section 5.5 treats an ended run as abandoned. Adding an explicit guarded transition to INVALID for failed runs is a candidate amendment for the Reviewer. It would not change the six states.
- The set of capture signals that justify `camera-original` per format is to be defined in `docs/04-media`.
- Scenario_Catalog identifiers for the pairing scenarios are assigned when the catalog is written in `docs/10-validation`.
- Node and Device lifecycle (Enrolling, Active, Draining, Decommissioned, Revoked) is outside the six machines of Requirement 9.11 and is specified with the storage and security documents.
- Identity of an externally produced edited or exported file: no deterministic rule exists, so it is outcome 4. Adding a `derived-from` rule (P-ID-1, section 1.3) is **Proposed, pending Reviewer decision**.
