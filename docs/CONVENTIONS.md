# Documentation Conventions

| Field | Value |
|---|---|
| Title | Documentation Conventions |
| Status | Draft |
| Version | 0.3.0 |
| Last updated | 2026-11-30 |
| Linked requirements | [R21](../.kiro/specs/personal-media-ecosystem/requirements.md) (21.1, 21.2, 21.3, 21.4, 21.6, 21.7) |

## 1. Directory layout (AM-01)

All Blueprint documents live under `docs/` in one of these directories. Empty directories hold a `.gitkeep` file until their first document is added.

| Directory | Contents |
|---|---|
| `00-product` | Vision, principles, personas, documentation index |
| `01-research` | Competitive, platform, technology and cloud research |
| `02-architecture` | Context, layers, domain model, deployment topologies, glossary |
| `03-governance` | Invariants_Spec (`invariants.yaml`), Governance_Kernel documents, Fitness_Functions, threat model |
| `04-media` | Media handling documents |
| `05-synchronization` | Device synchronization and ingestion documents |
| `06-storage` | Storage, authority and failover documents |
| `07-backup-recovery` | Backup, recovery and disaster recovery documents |
| `08-security` | Security and key-management documents |
| `09-ai` | AI documents |
| `10-validation` | Capacity_Model, performance targets, benchmark plan, risk register, Traceability_Matrix, recovery test plan, assumptions log, unverified-claims index, reviewer decisions |
| `11-decisions` | Architecture Decision Records |
| `12-roadmap` | Roadmap_Phases 00 to 08 |

Placement rules (Requirement 21.2, 21.3):

- `03-governance`: Invariants_Spec, Governance_Kernel documents, Fitness_Functions, threat model.
- `10-validation`: Capacity_Model, performance targets, benchmark plan, risk register, Traceability_Matrix, recovery test plan.
- `02-architecture`: domain model and deployment topologies.
- `06-storage`: authority and failover documents.

## 2. Validation directory decision (Requirement 21.4)

The Master Prompt used both `07-validation` and `10-validation` as the name of the validation directory. The chosen directory is **`10-validation`**. `07-validation` is not used. `07-backup-recovery` is the only directory with prefix 07.

## 3. Document header template (Requirement 21.6)

Every Blueprint document starts with a title heading followed by this table. Copy it and fill in each field.

```markdown
# <Title>

| Field | Value |
|---|---|
| Title | <Title, same as the heading> |
| Status | <Planned / Draft / In review / Approved> |
| Version | <MAJOR.MINOR.PATCH, starting at 0.1.0> |
| Last updated | <YYYY-MM-DD> |
| Linked requirements | <e.g. [R3](../../.kiro/specs/personal-media-ecosystem/requirements.md) (3.1, 3.2)> |
```

Rules:

- Status values: `Planned` (listed in the index, not written), `Draft`, `In review`, `Approved`. ADR documents use a different value set (section 3.1). A Status value may carry a qualifier (section 3.2).
- Version changes on every substantive edit; the last-updated date changes on every edit.
- Linked requirements list each requirement number and, where useful, the acceptance criteria.

### 3.1 ADR status vocabulary

ADR documents (`docs/11-decisions/ADR-NNN.md`) use the status values defined in the [ADR index](./11-decisions/README.md#32-status-values) in their Status field: `Proposed`, `Accepted`, `Superseded`. For an ADR these values replace the set above. An ADR does not use `Planned`, `Draft`, `In review` or `Approved`. The [documentation index](./00-product/index.md) shows an ADR's own status, copied from its header.

`ADR-TEMPLATE.md` is a template, not an ADR. Its Status, Version and Last updated cells (and the Supersedes and Superseded by cells) hold placeholders in angle brackets. A header check does not apply the status, version or date patterns to a cell that is a placeholder in angle brackets. A placeholder that shows a link form is written in a code span, so that it is not a link.

### 3.2 Qualified Status

A Status value may be followed by a comma and a qualifying phrase, for example `Draft, for Reviewer approval (decision D-05a)`. The value is the text before the first comma and must be one of the values of this section (or section 3.1 for an ADR). The qualifier states the standing of the document, for example that it is a proposal that is not adopted. It does not change the status and is not an approval. The five RD-05 documents in `10-validation` use this form. The documentation index repeats the Status text of each header unchanged.

## 4. Relative-link convention (Requirement 21.7)

- Links to other Blueprint documents use a relative path from the linking file, never an absolute path, a URL to a hosted copy, or a path from the repository root. Example, from `docs/12-roadmap/phase-03.md` to an ADR: `[ADR-001](../11-decisions/ADR-001.md)`. ADR file names are fixed by [the ADR index](./11-decisions/README.md#2-file-naming-scheme): `ADR-NNN.md` with a three-digit number.
- Links within the same directory use `./name.md`. Section links append `#anchor`.
- Every link must resolve to an existing file inside `docs/` (or, for requirements, to the spec file shown in the header example). The consistency review (task 17.5) checks this.
- Link to a planned document only when its path is final; otherwise name it in text without a link.
- External sources are cited as Research_Sources with URL and access date, not as relative links.

## 5. Date conventions (RD-04, D-04a, D-08a)

The verified clock date at the time of this section is 2026-11-30. A date in a Blueprint document is exactly one of four kinds. Only the first kind is a real, checkable date.

| Kind | Written as | Meaning | Rule |
|---|---|---|---|
| Actual date | `YYYY-MM-DD` of the real clock day on which the edit or event happened | The date is true and was taken from the system clock | Use it for every new edit. It may be used for ordering. |
| Placeholder | `2025-01-01` | A value that stands for "some date" and carries no real information | Never order, compare or infer anything from it. Label it "placeholder" wherever it appears as a value in a table that records history. Replace it only when an actual date is established. |
| Unknown historical date | `date not recorded` (exact text) | An event happened but its date was never captured and cannot be recovered | Write exactly this text. Do not write a guessed date or the placeholder. |
| Unverified future date | A header date later than the verified clock date, source not established | A date that cannot be true on the verified clock and has no supporting evidence | Do not use it for ordering. Do not silently overwrite it. It is listed in [date-audit](./10-validation/date-audit.md) until the Reviewer states the correct value. |

### 5.1 Modification dates and approval dates

- The `Last updated` header field is a **document modification date**. It records when the file was last edited and changes on every edit (section 3). It says nothing about approval.
- An **approval date** is the date on which the Reviewer or an approver accepted a decision. Approval dates live in the amendment log ([Appendix F](./10-validation/amendment-log.md)) and in the reviewer decision log. They are not copied into `Last updated`, and a document edit does not create an approval date.
- Edit a document later than its approval: `Last updated` moves, the approval date stays.
- An approval date uses the same four kinds. If the approval date is unknown, write `date not recorded`.

### 5.2 Audit

[date-audit](./10-validation/date-audit.md) classifies the `Last updated` value of every Markdown document in `docs/` into these four kinds, with the file modification time as evidence. A header date is accepted as an actual date only when it equals the file modification date or is otherwise substantiated.
