# Mechanical Validation

| Field | Value |
|---|---|
| Title | Mechanical Validation |
| Status | Draft |
| Version | 0.2.0 |
| Last updated | 2026-11-30 |
| Linked requirements | [R24](../../.kiro/specs/personal-media-ecosystem/requirements.md) (24.3), [R21](../../.kiro/specs/personal-media-ecosystem/requirements.md) (21.7), [R16](../../.kiro/specs/personal-media-ecosystem/requirements.md) (16.5), [R17](../../.kiro/specs/personal-media-ecosystem/requirements.md) (17.6) |

## 1. Purpose, method and pass condition

This document holds two runs of the mechanical validations. **Run 1 (task 20.11)** is sections 1 to 14 and records ten validations. **Run 2 (task 21.19)** is sections 15 to 19 and re-runs the ten validations and adds four, with a side-by-side comparison in section 16.2. The text of Run 1 is kept as written and describes the repository as it stood then. This section describes Run 1.

This document records the ten mechanical validations of task 20.11. Each section gives the exact command, the script it runs (full source in section 14), a summary of the raw output and the result. Results feed the checks of [acceptance-groups](./acceptance-groups.md) that depend on them (K-05, K-06, K-07, K-10, K-11, K-13, D-02, D-10, J-11 and others). This task changes nothing outside this report. Failures are reported, not fixed.

Method:

- Date and clock: 2026-11-30 (system clock). Environment: Windows, PowerShell, Python 3.14.6, PyYAML 6.0.3 (used only by validations 2 and 6 as a parser; `capacity_model.py` stays standard-library-only, see validation 3).
- Scripts were written to a temporary folder outside the repository (`%TEMP%\mv2011`), run from there with `python -B` (no bytecode written), then deleted. Section 13 records the repository state after the run. The scripts only read repository files. No script writes to the repository.
- Scan set: the 128 Markdown files and 142 files in total under `docs/` as they stood before this document was created, plus `.kiro/specs/personal-media-ecosystem/requirements.md` and `design.md`. This document is not in those counts. Section 13 re-checks it separately.
- Markdown link checks ignore fenced code blocks and inline code spans (fences of ``` or ~~~). Heading anchors use the GitHub rule: lower case, remove punctuation except hyphen and underscore, spaces become hyphens, repeated slugs get `-1`, `-2`.
- Pass condition. A validation is **PASS** when every defect count its check defines is zero. It is **FAIL** when at least one defect exists, even when the defect is expected (for example a template placeholder). Where a defect is expected or a qualifier applies, the section says so and the count stays in the result. A sub-check is reported separately when a validation has more than one.
- Counts differ slightly from earlier assessments ([group-I-J-K](./acceptance-assessment/group-I-J-K.md) K-07 counted 3,682 links) because files were added or edited between those runs and this one.

## 2. Summary of results

| # | Validation | Result | Counts |
|---|---|---|---|
| 1 | Relative links and anchors, `docs/**/*.md` and docs to spec | **FAIL** | 3,783 links checked. 2 unresolved files (both placeholders in ADR-TEMPLATE), 0 unresolved anchors, 0 absolute links. 228 links into the spec folder, 0 unresolved. |
| 2 | `invariants.yaml` against schema section 4 | **PASS** | 34 entries (28 Active, 4 Adopted, 2 Retired). 0 failed checks, 0 warnings. |
| 3 | Capacity_Model reproducibility | **PASS** | 2 runs, identical SHA-256. `--check-doc` exit 0. Imports: `re`, `sys`. |
| 4 | Traceability completeness | **PASS** | 274 of 274 criteria of R1 to R31 have a row. 0 GAP. 3 rows pending (23.2, 23.3, 24.5). |
| 5 | ADR reference and status checks | **PASS** (2 non-reference mentions listed) | 26 of 26 ADR files. 0 broken references. 26 of 26 header statuses in the ADR set and equal to the index row. 26 of 26 are outside the CONVENTIONS set (see validation 7). |
| 6 | Invariant reference checks | **FAIL** | 1,778 mentions, 0 unknown identifiers (PASS). Retired INV-031 or INV-032 used as a live rule at 10 places, with a stale label or link at 4 more places (FAIL). |
| 7 | Header checks | **FAIL** | 128 of 128 files have the five fields. 4 format defects in 2 files. 32 Status values outside the CONVENTIONS set. date-audit disagrees with the current headers (2 reclassified, 11 files not audited). 30 files start with a byte order mark. |
| 8 | Index completeness | **FAIL** | 10 Markdown files not indexed (22 files of all types). 0 indexed paths missing. 28 indexed rows whose Status differs from the file header. |
| 9 | Appendix F against the amendment log | **FAIL** | 15 of 15 identifiers, approvers agree. 2 items differ (AM-14, AM-15). 5 rows have no date in Appendix F. |
| 10 | Backup integrity and diff | **PASS** | 132 files, 0 modified after creation. requirements.md +12 and design.md +2 lines, 0 removed. |

Result tally: 4 PASS (2, 3, 4, 10), 1 PASS with a qualifier (5), 5 FAIL (1, 6, 7, 8, 9).

Failures that are expected by design (listed again in their sections): the two ADR-TEMPLATE link placeholders (1), the ADR-TEMPLATE header tokens (7). Failures that need an Author or Reviewer action: validations 6, 7 (Status set, date-audit, BOM), 8 and 9.


## 3. Validation 1: relative links and anchors

Scope: every inline link, image and reference definition in the 128 Markdown files under `docs/`, outside fenced code and inline code spans. Each target is resolved relative to the linking file. When the target is a Markdown file and has a `#fragment`, the fragment is checked against the heading slugs and explicit `<a id>` anchors of the target. Links from `docs/` to `.kiro/specs/personal-media-ecosystem/` (requirements.md, design.md) are checked the same way. External `scheme:` links would be counted but not fetched (there are none).

Command (from the temporary folder):

```powershell
python -B v1_links.py
```

Raw output:

```text
markdown files scanned: 128
relative links checked (outside fences and code spans): 3783
external links (scheme:) not checked: 0
links from docs into .kiro/specs: 228
   by spec file: {'requirements.md': 225, 'design.md': 3}
absolute-path links: 0
unresolved file targets in docs: 2
  FILE   docs/11-decisions/ADR-TEMPLATE.md:12 -> ./ADR-AAA.md
  FILE   docs/11-decisions/ADR-TEMPLATE.md:13 -> ./ADR-BBB.md
unresolved anchors in docs: 0
unresolved links into spec folder (file or anchor): 0
RESULT: FAIL (2 unresolved or absolute)
```

Result: **FAIL**. 2 unresolved file targets, 0 unresolved anchors, 0 absolute links, 0 unresolved links into the spec folder.

Findings:

- `docs/11-decisions/ADR-TEMPLATE.md` lines 12 and 13 link to `./ADR-AAA.md` and `./ADR-BBB.md`. These are placeholders of the template, not references. The count stays in the result because the pass condition has no exception.
- The first draft of the slug function removed underscores and reported one false anchor failure (`storage-architecture.md#3-storage_target-types-and-capability_descriptors`, linked from replication-integrity-health.md line 417). GitHub keeps underscores. The function was corrected and the whole run repeated. The output above is the repeat.
- Of the 228 links into the spec folder, 225 point to `requirements.md` and 3 to `design.md` ([reviewer-decisions](./reviewer-decisions.md) line 15, the [ADR index](../11-decisions/README.md) line 11, and `group-C-D.md` line 54). [CONVENTIONS section 4](../CONVENTIONS.md#4-relative-link-convention-requirement-217) names the requirements file as the allowed spec target. The `design.md` links resolve, but they go beyond that rule (already reported as F-10 in the K-07 assessment). This is an observation, not a count of the check.


## 4. Validation 2: `invariants.yaml` against the schema document

Scope: [invariants.yaml](../03-governance/invariants.yaml) against section 4 of [invariants-schema](../03-governance/invariants-schema.md). The checks follow the order of the schema: 4.1 structure (parse, top-level keys, entry kind, no field outside the kind), 4.2 field presence, non-empty strings, enumerations and patterns, 4.3 identifier uniqueness and the exact set INV-001 to INV-034, 4.4 referential integrity. Referential checks cover: requirement numbers and criterion numbers against `### Requirement N` and the numbered criteria of requirements.md; ADR identifiers in ADR-001 to ADR-026 with an existing file; `Property N` against `### Property N:` headings of design.md; ER identifiers against engineering-rules.md; `fitness_function` against the FF rows of [fitness-functions](../03-governance/fitness-functions.md) (and that the row names the same Invariant); `merged_into` targets (Active or Adopted, with an interpretation note that names the retired identifier); `amendment` identifiers against the [amendment log](./amendment-log.md), and specifically INV-031 to AM-06 and INV-032 to AM-07. Check 4.4.7 (catalog agreement) is also run, against [invariant-catalog](../03-governance/invariant-catalog.md): domain, severity, owner module and status against the summary row, and the statement text against the catalog text.

The task 6.4 script that schema section 4 mentions is not in the repository. The checks above are an independent implementation of the written procedure.

Command:

```powershell
python -B v2_yaml.py
```

Raw output:

```text
parse: OK; top-level keys: ['invariants', 'schema_version']
entries: 34
requirements parsed: 31 (headings), criteria total 274
FF rows in fitness-functions.md: 32
amendment log ids: 15 (AM-01 .. AM-15)
ADR files: 26; ER ids: 25; design Properties: 30
INV-031: merged_into=INV-021 amendment=AM-06 -> OK
INV-032: merged_into=INV-014 amendment=AM-07 -> OK
status counts: {'Active': 28, 'Adopted': 4, 'Retired': 2}
warnings: 0
failed checks: 0
RESULT: PASS
```

Result: **PASS**. 34 entries, 0 failed checks, 0 warnings. 274 criteria parsed from 31 requirements, 32 FF rows (28 Active and 4 Adopted entries, one FF each), 15 amendment identifiers, 26 ADR files, 25 ER identifiers, 30 design Properties.

Notes:

- Schema section 3 says `related_adrs` are "in the ADR plan (ADR-001 to ADR-025)". ADR-026 exists (RD-02). No entry cites ADR-026, so the text and the file do not conflict now. The schema text would need an update when an entry cites ADR-026. The check accepts ADR-001 to ADR-026 and warns on any use of ADR-026 (0 warnings).
- Every active entry has a non-null `fitness_function` (rule 4.2.4 after task 6.5).


## 5. Validation 3: Capacity_Model reproducibility

Scope: [capacity_model.py](./capacity_model.py) and [capacity-performance-model.md](./capacity-performance-model.md). The script runs twice with no arguments and the SHA-256 of standard output is compared. Each section is printed once. `--check-doc` runs with the path of the document. `ast` lists every import and compares it with `sys.stdlib_module_names`. The script is started from the temporary folder with `python -B` and `PYTHONDONTWRITEBYTECODE=1`. `--check-doc` only reads the document (see `update_doc` in the script).

Command:

```powershell
python -B v3_capacity.py
```

Equivalent direct commands (run from `docs/10-validation`):

```powershell
python -B capacity_model.py
python -B capacity_model.py --check-doc capacity-performance-model.md
```

Raw output:

```text
run 1: exit=0 bytes=28595 lines=401 sha256=e36b86d804ce9964a5bfc359f4df108261af2991f553da324537fab33b021179 stderr_bytes=0
run 2: exit=0 bytes=28595 lines=401 sha256=e36b86d804ce9964a5bfc359f4df108261af2991f553da324537fab33b021179 stderr_bytes=0
two runs identical: True
section inputs       exit=0 bytes=  7654 sha256=3643ad885fcd676f
section results      exit=0 bytes= 16562 sha256=7a19cbae64786b18
section assumptions  exit=0 bytes=  4379 sha256=83f11b4679ba552d
--check-doc docs\10-validation\capacity-performance-model.md: exit=0 stdout='document matches the model'
imports found: ['re', 'sys']
non-standard-library imports: []
builtin calls of interest (open/exec/eval): ['open']
script bytes=36055 sha256=adccdfba151ad944841d17448d8ce104813aa3ffae03bd15aa6d0b249f0cab0e
RESULT: PASS
```

Result: **PASS**. Run 1 and run 2 produce 28,595 bytes with the same SHA-256 (`e36b86d8...1179`). `--check-doc` exits 0 and prints "document matches the model". The only imports are `re` and `sys` (standard library). The script calls `open` for the document path only. It has no clock, random or network import.


## 6. Validation 4: traceability completeness

Scope: every numbered acceptance criterion under `### Requirement N:` for N = 1 to 31 in requirements.md (lines that start with a number and a period, until the next `##` or `###` heading) against the seven-cell rows of [traceability-matrix](./traceability-matrix.md) section 2. The check lists criteria without a row, rows without a criterion, duplicate rows, rows with an empty cell, rows marked GAP, and rows that still say Pending.

Command:

```powershell
python -B v4_trace.py
```

Raw output:

```text
requirements with headings: 31 (numbers 1..31)
numbered criteria in requirements.md (R1..R31): 274
duplicate criterion numbers in requirements.md: []
matrix rows (7-cell, criterion id): 274
criteria without a row: 0 []
rows without a criterion: 0 []
duplicate rows: []
rows marked GAP: 0 []
rows pending or marked (ref): 3
  23.2 (line 427): **Process criterion, Pending.** Scoped evidence: current repository contents onl
  23.3 (line 428): **Process criterion, Pending.** Cannot be established: there is no version contr
  24.5 (line 442): [final-report](./final-report.md) Process criterion. Resolved only when the Revi
rows with an empty cell: 0 []
RESULT: PASS (0 defects; 3 pending rows listed)
```

Result: **PASS**. 274 of 274 criteria have exactly one row. 0 rows are marked GAP. 0 rows are empty or duplicated.

Rows pending (listed, not a failure of the check):

| Row | Reason shown in the matrix |
|---|---|
| 23.2 | Process criterion, Pending. Evidence is limited to the current repository contents. |
| 23.3 | Process criterion, Pending. No version control exists, so "not modified" statements are self-reports. Validation 10 provides a diff against the verified backup. |
| 24.5 | Process criterion. Resolved only when the Reviewer accepts the final report. |


## 7. Validation 5: ADR reference checks

Scope: (a) every `ADR-nnn` (three digits) in the 128 Markdown files, including code spans and tables, resolves to `docs/11-decisions/ADR-nnn.md` for 001 to 026; (b) every ADR header Status is in {Proposed, Accepted, Superseded} (the set of [ADR index](../11-decisions/README.md) section 3.2); (c) every header Status equals the Status cell of its row in the ADR index section 4; (d) the ADR header values are compared with the CONVENTIONS section 3 set {Planned, Draft, In review, Approved}, to report the K-10 difference.

Command:

```powershell
python -B v5_adr.py
```

Raw output:

```text
ADR files on disk: 26 (ADR-001 .. ADR-026)
expected ADR-001..ADR-026 all present: True
ADR-nnn mentions in docs/**/*.md: 1745, distinct ids 27
mentions that do not resolve to a file: 2
  docs/10-validation/acceptance-assessment/group-I-J-K.md:132 ADR-027 | | K-06 | ADR references (ADR-nnn) resolve to a file in 11-decisions and to the ADR's stated status. | [11-deci
  docs/11-decisions/README.md:24 ADR-027 | - A new decision outside ADR-001 to ADR-026 takes the next free number (ADR-027 and above) and gets a row in s
non-numeric ADR-xxx tokens (ADR-TEMPLATE, ADR-NNN, ADR-nnn, ADR-AAA, ADR-BBB, ADR-A, ADR-B, ADR-to): placeholders and prose in 14 files, not references
ADR header Status counts: {'Proposed': 13, 'Accepted': 13}
headers outside {Proposed, Accepted, Superseded}: 0 {}
README section 4 rows: 26
header status vs README row mismatches: 0 []
README status counts: {'Proposed': 13, 'Accepted': 13}; README states: 'Status count: 26 ADRs, 13 Accepted and 13 Proposed'
CONVENTIONS section 3 Status set: ['Approved', 'Draft', 'In review', 'Planned']
ADR headers whose Status is outside the CONVENTIONS set: 26 of 26
overlap between ADR header values ['Accepted', 'Proposed'] and CONVENTIONS set: []
ADR-TEMPLATE Status row: [['Status', '<Proposed / Accepted / Superseded>']]
CONVENTIONS.md mentions 'Proposed': False, 'Accepted': False, 'ADR': True
index.md ADR row: path=[`docs/11-decisions/ADR-TEMPLATE.md`](../11-decisions/ADR-TEMPLATE.md) status=Draft
index.md ADR row: path=[`docs/11-decisions/ADR-001.md`](../11-decisions/ADR-001.md) to [`ADR-025.md`](../11-decis status=Draft
index.md ADR row: path=[`docs/11-decisions/ADR-026.md`](../11-decisions/ADR-026.md) status=Draft
ADRs with Supersedes/Superseded by other than None: {}
RESULT: FAIL
   resolve=False allowed-set=True index-agreement=True
```

Result: **PASS** with a qualifier.

| Sub-check | Result | Count |
|---|---|---|
| 26 ADR files ADR-001 to ADR-026 exist | PASS | 26 of 26 |
| Every ADR-nnn mention resolves | PASS for references. Literal count of mentions without a file: 2 | 1,743 of 1,745 mentions resolve. The 2 others are the text "ADR-027" in [ADR index](../11-decisions/README.md) line 24 (the next free number) and in the K-06 row of group-I-J-K. Neither is a reference to a decision. |
| Header Status in {Proposed, Accepted, Superseded} | PASS | 26 of 26 (13 Proposed, 13 Accepted, 0 Superseded) |
| Header Status equals ADR index row | PASS | 26 of 26. The index states 13 Accepted and 13 Proposed. The count agrees. |
| Supersession fields | PASS | All 26 headers say None in Supersedes and Superseded by. |

K-10: what actually differs for the 26 ADR header statuses.

- The 26 values are `Proposed` (13) and `Accepted` (13). The CONVENTIONS section 3 set is `Planned`, `Draft`, `In review`, `Approved`. The two sets do not overlap. All 26 ADR headers, and the ADR-TEMPLATE token `<Proposed / Accepted / Superseded>`, are outside the CONVENTIONS set (27 of 27).
- The ADR headers do not disagree with their own authority. The [ADR index](../11-decisions/README.md) section 3.2 defines the ADR value set, the ADR template uses it, and the 26 headers match the index rows. The difference is between two documents that each define a value set. CONVENTIONS section 3 says "Status values" for every Blueprint document and does not mention ADR statuses or exempt ADRs. The words `Proposed` and `Accepted` do not occur in CONVENTIONS.md.
- The [documentation index](../00-product/index.md) shows `Draft` for the ADR range row, the ADR-026 row and the template row, which matches neither value set. See validation 8.
- Nothing in the 26 ADR headers is malformed otherwise. Title, Version, Last updated and Linked requirements are present in all of them (validation 7).


## 8. Validation 6: Invariant reference checks

Scope: every `INV-nnn` in the 128 Markdown files against the 34 identifiers of invariants.yaml. Every line that names INV-031 or INV-032 (Retired, merged into INV-021 and INV-014 by AM-06 and AM-07) is listed. The script classifies a line as a retirement or merge note when it contains a keyword (retire, merge, not issued, AM-06, AM-07, formerly and similar). Lines without a keyword are candidates for live use. They were then read one by one (the full text of each line is in the files named below), and the classification of section 8.2 is the manual result.

Command:

```powershell
python -B v6_inv.py
```

Raw output (the 78 note lines are omitted; section 8.3 groups them):

```text
invariants.yaml ids: 34 ({'Active': 28, 'Adopted': 4, 'Retired': 2})
INV-nnn mentions in docs: 1778; distinct 34
mentions with no entry in invariants.yaml: 0
identifiers in yaml never mentioned outside yaml: []
mentions of INV-031 or INV-032: 94 in 25 files
keyword-classified retirement or merge notes: 78
NOT matching a retirement keyword on the same line (candidates for live use): 16
  LIVE? docs/02-architecture/engineering-rules.md:24 INV-031 | Each row has the rule identifier, the verbatim statement, the rationale and the linked Invariants or ADRs. ADR and Invariant identifiers are named without links becaus [...]
  LIVE? docs/02-architecture/engineering-rules.md:58 INV-031 | | ER-19 | A stale node must not overwrite newer state. | A node that was offline holds old state. Letting it write on rejoin loses newer changes. | ADR-022, INV-022, I [...]
  LIVE? docs/05-synchronization/deletion-lifecycle-and-purge.md:30 INV-032 | 1. Deletion is never inferred from a missing file. A missing file is a repair or orphan case, not a deletion (INV-032).
  LIVE? docs/05-synchronization/deletion-lifecycle-and-purge.md:54 INV-031 | - A Node or Device that sees a Tombstone with a lower `authority_epoch` than the highest it has seen for the Catalog Authority_Domain treats it as stale  [...]
  LIVE? docs/05-synchronization/deletion-lifecycle-and-purge.md:116 INV-031 | 5. **Storage_Node reconciliation.** A node that exceeded its period compares its Replicas with the current Tombstones and the highest Authority_Epoch. I [...]
  LIVE? docs/06-storage/replication-integrity-health.md:35 INV-031 | | **M1 Synchronous commit** | The Catalog Authority_Domain only (small metadata writes). | Total order per Authority_Domain, assigned by the current authority ho [...]
  LIVE? docs/06-storage/replication-integrity-health.md:37 INV-031 | | **M3 Gateway-fenced to a passive target** | Storage_Targets that cannot enforce an Authority_Epoch (default for cloud buckets, shares and removable disks). | E [...]
  LIVE? docs/06-storage/replication-integrity-health.md:319 INV-032 | | 8 | **Wrong-node reconnection** | A node connects that is not the node the records expect. | Three cases. (a) A node with an unknown identity key is not trust [...]
  LIVE? docs/07-backup-recovery/backup-architecture.md:21 INV-032 | - Invariants relied on: INV-002, INV-007, INV-015, INV-017, INV-020, INV-024, INV-027, INV-028, INV-032, INV-033, INV-034. They are defined in `docs/03-governance [...]
  LIVE? docs/07-backup-recovery/runbooks/00-overview.md:21 INV-032 | - **Invariants relied on:** INV-002, INV-010, INV-014, INV-015, INV-019, INV-021, INV-022, INV-024, INV-025, INV-028, INV-032, INV-033, INV-034. They are defined [...]
  LIVE? docs/08-security/node-trust.md:114 INV-031 | | Replica node | Decrypt V. Read B. Accept a write below the highest Authority_Epoch it has seen (INV-031). Delete a verified Replica on another node (INV-014). Gain authority w [...]
  LIVE? docs/08-security/node-trust.md:288 INV-031 | | P3 Hub and nodes | TLS 1.3 | Mutual between nodes, by pinned KI | Vault is ciphertext. Epoch and lease messages carry the Authority_Epoch. | A node rejects a stale-epoch write [...]
  LIVE? docs/10-validation/reviewer-decisions.md:49 INV-032 | - **Defect:** INV-032 (media without a Catalog entry is quarantined and never deleted automatically) duplicates the protection intent of INV-014 at the replica level an [...]
  LIVE? docs/10-validation/scenario-catalog.md:69 INV-032 | | SC-DEL-02 | **Orphaned media is quarantined and not deleted** (28.4, 12.6) | After a promotion or restore, a Stored_Object exists on a node, and no Catalog entry refere [...]
  LIVE? docs/11-decisions/ADR-018.md:24 INV-031 | - R11.4 and INV-031 (candidate): a write carries the Authority_Epoch and a node rejects a lower epoch.
  LIVE? docs/11-decisions/ADR-018.md:88 INV-031 | | Invariants | INV-006, INV-008, INV-013, INV-014, INV-018, INV-023, INV-031 |
--- (78 retirement-note lines omitted here; they are grouped in section 8.3) ---
per-file counts: {'docs/02-architecture/domain-model.md': 3, 'docs/02-architecture/engineering-rules.md': 2, 'docs/03-governance/fitness-functions.md': 2, 'docs/03-governance/invariant-catalog.md': 8, 'docs/03-governance/threat-mo [...]
RESULT (references resolve): PASS
RESULT (no retired id used as a live rule): FAIL (16 candidates, see review)
```

Results:

| Sub-check | Result | Count |
|---|---|---|
| Every INV-nnn mentioned exists in invariants.yaml | **PASS** | 1,778 mentions, 34 distinct, 0 unknown. Every identifier of the file is mentioned outside the file. |
| Retired INV-031 or INV-032 not used as a live rule | **FAIL** | 10 live uses, 4 stale-label or linked uses, 2 other mentions, 78 retirement notes |

### 8.1 Mentions of the two retired identifiers

94 mentions in 25 files: 78 are retirement or merge notes by keyword and 16 do not carry a keyword.

### 8.2 Places where a retired identifier is used as a live rule or label (16 lines without a retirement keyword)

Live use (the retired identifier is the rule cited, or it is listed among the Invariants relied on). The rule belongs to INV-021 (INV-031) and INV-014 (INV-032) under AM-06 and AM-07.

| # | Place | Retired id | Use |
|---|---|---|---|
| 1 | [deletion-lifecycle-and-purge](../05-synchronization/deletion-lifecycle-and-purge.md) line 30 | INV-032 | "A missing file is a repair or orphan case, not a deletion (INV-032)." |
| 2 | deletion-lifecycle-and-purge line 54 | INV-031 | A Node or Device rejects a Tombstone with a lower `authority_epoch` (INV-031). |
| 3 | deletion-lifecycle-and-purge line 116 | INV-031 | Storage_Node reconciliation step compares with the highest Authority_Epoch. |
| 4 | [replication-integrity-health](../06-storage/replication-integrity-health.md) line 35 | INV-031 | Mode M1: a write from another node is rejected at the Governance_Kernel (INV-031). |
| 5 | replication-integrity-health line 37 | INV-031 | Mode M3: the epoch check. |
| 6 | replication-integrity-health line 319 | INV-032 | Wrong-node reconnection: media without a Catalog entry is quarantined (INV-032, Requirement 28.4). |
| 7 | [backup-architecture](../07-backup-recovery/backup-architecture.md) line 21 | INV-032 | In the list "Invariants relied on". |
| 8 | [runbooks overview](../07-backup-recovery/runbooks/00-overview.md) line 21 | INV-032 | In the list "Invariants relied on". |
| 9 | [node-trust](../08-security/node-trust.md) line 114 | INV-031 | Replica node row: accept a write below the highest epoch (INV-031). |
| 10 | node-trust line 288 | INV-031 | Row P3: "A node rejects a stale-epoch write (INV-031)." |

Stale label or linked table (the identifier is still labelled "candidate" or sits in a table of linked Invariants):

| # | Place | Retired id | Use |
|---|---|---|---|
| 11 | [engineering-rules](../02-architecture/engineering-rules.md) line 24 | INV-031 | "INV-031 is a candidate Invariant, not yet adopted." (INV-031 is Retired.) |
| 12 | engineering-rules line 58 (ER-19 row) | INV-031 | Linked list "ADR-022, INV-022, INV-031 (candidate)". |
| 13 | [ADR-018](../11-decisions/ADR-018.md) line 24 | INV-031 | "R11.4 and INV-031 (candidate)". |
| 14 | ADR-018 line 88 | INV-031 | Linked Invariants table lists INV-031. |

Other mentions without a keyword (not live rules):

| # | Place | Use |
|---|---|---|
| 15 | [scenario-catalog](./scenario-catalog.md) line 69 (SC-DEL-02) | "INV-014 (with the INV-032 interpretation note)". This points to the merged note. It is a merge pointer without a keyword. |
| 16 | [reviewer-decisions](./reviewer-decisions.md) line 49 | Historical text of the DD-03 decision request. |

This list agrees with finding F-09 and check K-05 of the [group-I-J-K assessment](./acceptance-assessment/group-I-J-K.md) (rows 1 to 10 and 14) and with finding F-06 (rows 11 to 13). The text of [threat-model](../03-governance/threat-model.md) line 167 (M11) still says "INV-031 candidate (merged into INV-021)". It carries the merge note, so it is counted as a note. The word "candidate" there is stale too.

### 8.3 Retirement notes (78 mentions)

| Files | Mentions |
|---|---|
| Design and governance documents: [invariant-catalog](../03-governance/invariant-catalog.md) 8, [amendment-log](./amendment-log.md) 8, [traceability-matrix](./traceability-matrix.md) 4, [domain-model](../02-architecture/domain-model.md) 3, [fitness-functions](../03-governance/fitness-functions.md) 2, [threat-model](../03-governance/threat-model.md) 1, [failover](../06-storage/failover.md) 1 | 27 |
| Validation reports and assessments (group-C-D 14, group-I-J-K 18, group-E-F 4, group-G-H 2, acceptance-groups 2, consistency-review 2, final-report 2, reviewer-remediation-plan 2, risk-disposition 4, reviewer-decisions 1) | 51 |


## 9. Validation 7: header checks

Scope: all 128 Markdown files. Checks: (a) title heading on line 1 and the five fields Title, Status, Version, Last updated, Linked requirements in that order, in the first 25 lines; (b) Title equals the heading; (c) Version matches `MAJOR.MINOR.PATCH`; (d) Last updated is `YYYY-MM-DD` or `date not recorded`; (e) Status is in the CONVENTIONS section 3 set; (f) Linked requirements is not empty; (g) date class of each header (actual date, placeholder `2025-01-01`, unverified future date later than 2026-11-30, other), compared with the table of [date-audit](./date-audit.md) section 4; (h) actual-date headers against the file modification date; (i) files that start with a byte order mark. The reader removes a byte order mark before parsing, so the header is checked as the Markdown renderer sees it.

Command:

```powershell
python -B v7_headers.py
```

Raw output:

```text
Markdown files: 128
files with all five fields in order: 128 of 128
DEFECT Status outside CONVENTIONS set      32
      docs/11-decisions/ADR-001.md to ADR-026.md: 26 headers, 13 'Proposed' and 13 'Accepted' (one line each in the raw run, collapsed here; the value of each ADR is in the ADR index section 4)
      docs/10-validation/rd-05-capacity-gap.md ('Draft, analysis for the Reviewer. The Critical 1-hour RPO concern is **OPEN**')
      docs/10-validation/rd-05-deadline-proposal.md ('Draft, for Reviewer approval (decision D-05a)')
      docs/10-validation/rd-05-guard-comparison.md ('Draft, decision support for Reviewer decision D-05a. Changes no state machine and no other document.')
      docs/10-validation/rd-05-parameter-evaluation.md ('Draft, decision support for the Reviewer (decision D-05a). No value is finalized.')
      docs/10-validation/rd-05-run-liveness-proposal.md ('Draft proposal for Reviewer decision. **Nothing in this document is adopted.**')
      docs/11-decisions/ADR-TEMPLATE.md ('<Proposed / Accepted / Superseded>')
DEFECT Title differs from heading           2
      docs/10-validation/rd-05-run-liveness-proposal.md (field 'RD-05 Run-Liveness and Run-Termination Proposal', heading 'RD-05 Run-Liveness and Run-Termination Proposal (O-1)')
      docs/11-decisions/ADR-TEMPLATE.md (field 'ADR-NNN: <Topic, same as the heading>', heading 'ADR-NNN: <Topic>')
DEFECT version not MAJOR.MINOR.PATCH        1
      docs/11-decisions/ADR-TEMPLATE.md ('<MAJOR.MINOR.PATCH, starting at 0.1.0>')
DEFECT date not YYYY-MM-DD                  1
      docs/11-decisions/ADR-TEMPLATE.md ('<YYYY-MM-DD>')
files starting with a UTF-8 byte order mark (BOM, bytes EF BB BF): 30
      00-product/index.md; 01-research/backup-snapshot-systems.md; 01-research/technology-evaluation.md; 02-architecture/deployment-topologies.md; 07-backup-recovery/runbooks/00-overview.md; 07-backup-recovery/runbooks/01-primary- [...]
Last updated census: {'2025-01-01': 17, '2026-11-30': 82, '2026-12-01': 10, '2026-12-02': 3, '2026-12-03': 7, '2026-12-04': 8, '<YYYY-MM-DD>': 1}
class census (this run): {'actual date': 82, 'placeholder': 17, 'unverified future date': 28, 'template token / other': 1}
rows in date-audit.md section 4: 117
Markdown files not listed in date-audit: 11
   not in audit: docs/10-validation/acceptance-assessment/group-A-B.md (header 2026-11-30 -> actual date)
   not in audit: docs/10-validation/acceptance-assessment/group-C-D.md (header 2026-11-30 -> actual date)
   not in audit: docs/10-validation/acceptance-assessment/group-E-F.md (header 2026-11-30 -> actual date)
   not in audit: docs/10-validation/acceptance-assessment/group-G-H.md (header 2026-11-30 -> actual date)
   not in audit: docs/10-validation/acceptance-assessment/group-I-J-K.md (header 2026-11-30 -> actual date)
   not in audit: docs/10-validation/date-audit.md (header 2026-11-30 -> actual date)
   not in audit: docs/10-validation/rd-05-capacity-gap.md (header 2026-11-30 -> actual date)
   not in audit: docs/10-validation/rd-05-guard-comparison.md (header 2026-11-30 -> actual date)
   not in audit: docs/10-validation/rd-05-parameter-evaluation.md (header 2026-11-30 -> actual date)
   not in audit: docs/10-validation/rd-05-run-liveness-proposal.md (header 2026-11-30 -> actual date)
   not in audit: docs/10-validation/risk-disposition.md (header 2026-11-30 -> actual date)
audit rows with no file: []
audit rows whose header date or class differs now: 2
   docs/00-product/index.md | audit: 2026-12-04 / unverified future date | now: 2026-11-30 / actual date
   docs/10-validation/risk-register.md | audit: 2026-12-03 / unverified future date | now: 2026-11-30 / actual date
actual-date headers that differ from file modification date: 0
unverified future date documents: 28
   by date: {'2026-12-04': 8, '2026-12-02': 3, '2026-12-01': 10, '2026-12-03': 7}
header structure defects (excluding Status-set): 4
Status-outside-CONVENTIONS defects: 32
RESULT five fields/version/date format: FAIL
RESULT status values within CONVENTIONS set: FAIL
RESULT date classes agree with date-audit: FAIL
```

Results:

| Sub-check | Result | Count |
|---|---|---|
| Five fields present and in order | **PASS** | 128 of 128 |
| Title equals heading, Version format, date format, non-empty Linked requirements | **FAIL** | 4 defects in 2 files |
| Status in the CONVENTIONS set | **FAIL** | 32 of 128 outside the set |
| Date classes agree with date-audit | **FAIL** | 2 reclassified since the audit, 11 files not in the audit table |
| Actual-date headers equal the modification date | PASS | 82 of 82 |
| No byte order mark | **FAIL** | 30 files start with a byte order mark |

Overall result: **FAIL**.

Findings:

- Format defects. ADR-TEMPLATE has the tokens `<MAJOR.MINOR.PATCH...>`, `<YYYY-MM-DD>` and a Title field that differs from the heading. They are template values by design (the template is not an ADR), but the check fails them. [rd-05-run-liveness-proposal](./rd-05-run-liveness-proposal.md) has the heading "RD-05 Run-Liveness and Run-Termination Proposal (O-1)" and the Title field without "(O-1)". This is a real defect (also in K-10 of the assessment).
- Status values outside the set (32): the 26 ADR headers (`Proposed` 13, `Accepted` 13, see validation 5), the ADR-TEMPLATE token, and five RD-05 documents whose Status cell holds `Draft` followed by qualifying text ([rd-05-capacity-gap](./rd-05-capacity-gap.md), [rd-05-deadline-proposal](./rd-05-deadline-proposal.md), [rd-05-guard-comparison](./rd-05-guard-comparison.md), [rd-05-parameter-evaluation](./rd-05-parameter-evaluation.md), [rd-05-run-liveness-proposal](./rd-05-run-liveness-proposal.md)).
- Date census of the 128 headers: 2026-11-30 x82 (actual), 2025-01-01 x17 (placeholder), 2026-12-01 x10, 2026-12-02 x3, 2026-12-03 x7, 2026-12-04 x8 (28 unverified future dates), 1 template token. The date-audit table counts 69 actual, 17 placeholder, 30 unverified future and 1 template token (117 rows). The difference: [index](../00-product/index.md) (audit 2026-12-04) and [risk-register](./risk-register.md) (audit 2026-12-03) now have header 2026-11-30, so the unverified future count is 28, not 30. 11 files are not in the audit table: the five `acceptance-assessment` files, date-audit itself, risk-disposition and four RD-05 files. All 11 carry the actual date 2026-11-30. The audit summary (section 2 of date-audit) is therefore out of date. This report does not edit it.
- The 82 actual-date headers equal the file modification date (local time), so they meet the CONVENTIONS section 5.2 rule. The 28 future dates are not edited by this task.
- Byte order mark: 30 files start with the bytes EF BB BF. A header parser that expects `# ` at byte 0 fails on them. Rendering is unaffected. The 30 files are named in the raw output.


## 10. Validation 8: index completeness

Scope: [index](../00-product/index.md) against the files under `docs/`. Indexed paths are the backticked `docs/...` paths and link targets of the first column (the range row `ADR-001.md to ADR-025.md` is expanded). Every file under `docs/` (Markdown and non-Markdown) is compared with the indexed paths. Each indexed path is tested for existence. The Status cell of each indexed Markdown row is compared with the Status field of the file.

Command:

```powershell
python -B v8_index.py
```

Raw output:

```text
index rows with a path: 102; distinct indexed paths (ranges expanded): 120; range rows: [(111, 1, 25)]
files under docs/ (all types): 142
by type: {'.gitkeep': 11, '.md': 128, '.yaml': 1, '.pyc': 1, '.py': 1}
Markdown files not in index: 10
   MD    docs/10-validation/acceptance-assessment/group-A-B.md
   MD    docs/10-validation/acceptance-assessment/group-C-D.md
   MD    docs/10-validation/acceptance-assessment/group-E-F.md
   MD    docs/10-validation/acceptance-assessment/group-G-H.md
   MD    docs/10-validation/acceptance-assessment/group-I-J-K.md
   MD    docs/10-validation/rd-05-capacity-gap.md
   MD    docs/10-validation/rd-05-guard-comparison.md
   MD    docs/10-validation/rd-05-parameter-evaluation.md
   MD    docs/10-validation/rd-05-run-liveness-proposal.md
   MD    docs/10-validation/risk-disposition.md
non-Markdown files not in index: 12
   OTHER docs/00-product/.gitkeep
   OTHER docs/01-research/.gitkeep
   OTHER docs/02-architecture/.gitkeep
   OTHER docs/03-governance/.gitkeep
   OTHER docs/04-media/.gitkeep
   OTHER docs/05-synchronization/.gitkeep
   OTHER docs/07-backup-recovery/.gitkeep
   OTHER docs/08-security/.gitkeep
   OTHER docs/09-ai/.gitkeep
   OTHER docs/10-validation/.gitkeep
   OTHER docs/10-validation/__pycache__/capacity_model.cpython-314.pyc
   OTHER docs/12-roadmap/.gitkeep
indexed paths that do not exist: 0 (of which status Planned: 0)
indexed Markdown rows whose Status differs from the file header: 28
   STATUS docs/10-validation/rd-05-deadline-proposal.md index='Draft' header='Draft, for Reviewer approval (decision D-05a)'
   STATUS docs/11-decisions/ADR-001.md index='Draft' header='Proposed'
   STATUS docs/11-decisions/ADR-002.md index='Draft' header='Proposed'
   STATUS docs/11-decisions/ADR-003.md index='Draft' header='Accepted'
   STATUS docs/11-decisions/ADR-004.md index='Draft' header='Accepted'
   STATUS docs/11-decisions/ADR-005.md index='Draft' header='Accepted'
   STATUS docs/11-decisions/ADR-006.md index='Draft' header='Proposed'
   STATUS docs/11-decisions/ADR-007.md index='Draft' header='Proposed'
   STATUS docs/11-decisions/ADR-008.md index='Draft' header='Proposed'
   STATUS docs/11-decisions/ADR-009.md index='Draft' header='Proposed'
   STATUS docs/11-decisions/ADR-010.md index='Draft' header='Proposed'
   STATUS docs/11-decisions/ADR-011.md index='Draft' header='Proposed'
   STATUS docs/11-decisions/ADR-012.md index='Draft' header='Proposed'
   STATUS docs/11-decisions/ADR-013.md index='Draft' header='Accepted'
   STATUS docs/11-decisions/ADR-014.md index='Draft' header='Proposed'
   STATUS docs/11-decisions/ADR-015.md index='Draft' header='Accepted'
   STATUS docs/11-decisions/ADR-016.md index='Draft' header='Accepted'
   STATUS docs/11-decisions/ADR-017.md index='Draft' header='Accepted'
   STATUS docs/11-decisions/ADR-018.md index='Draft' header='Proposed'
   STATUS docs/11-decisions/ADR-019.md index='Draft' header='Accepted'
   STATUS docs/11-decisions/ADR-020.md index='Draft' header='Accepted'
   STATUS docs/11-decisions/ADR-021.md index='Draft' header='Accepted'
   STATUS docs/11-decisions/ADR-022.md index='Draft' header='Accepted'
   STATUS docs/11-decisions/ADR-023.md index='Draft' header='Proposed'
   STATUS docs/11-decisions/ADR-024.md index='Draft' header='Accepted'
   STATUS docs/11-decisions/ADR-025.md index='Draft' header='Accepted'
   STATUS docs/11-decisions/ADR-026.md index='Draft' header='Proposed'
   STATUS docs/11-decisions/ADR-TEMPLATE.md index='Draft' header='<Proposed / Accepted / Superseded>'
index.md header: {'Field': 'Value', 'Title': 'Documentation Index', 'Status': 'Draft', 'Version': '0.8.0', 'Last updated': '2026-11-30', 'Linked requirements': '[R21](../../.kiro/specs/personal-media-ecosystem/requirements.md) (21 [...]
RESULT every Markdown file indexed: FAIL (10 missing)
RESULT every file under docs/ indexed: FAIL (22 missing, 12 of them non-Markdown)
RESULT every indexed path exists: PASS (0 missing)
```

Results:

| Sub-check | Result | Count |
|---|---|---|
| Every Markdown file is in the index | **FAIL** | 10 of 128 missing |
| Every file under docs/ is in the index | **FAIL** | 22 of 142 missing (10 Markdown, 11 `.gitkeep`, 1 `.pyc`). `invariants.yaml` and `capacity_model.py` are indexed. |
| Every indexed path exists | **PASS** | 0 missing of 120 (ADR range expanded). No row has status Planned. |
| Indexed Status equals file header Status | **FAIL** | 28 rows differ: 25 ADR-001 to ADR-025 (range row shows `Draft`), ADR-026, ADR-TEMPLATE, rd-05-deadline-proposal (qualified Status text) |

Notes:

- The ten unindexed Markdown files are: five `acceptance-assessment` files, four RD-05 files (capacity-gap, guard-comparison, parameter-evaluation, run-liveness-proposal) and risk-disposition. This agrees with K-11 of the assessment. [rd-05-deadline-proposal](./rd-05-deadline-proposal.md) is indexed. `docs/requirements-review.md` is indexed.
- The 11 `.gitkeep` files are empty-directory markers (CONVENTIONS section 1). Whether they belong in the index is a Reviewer decision. They are counted because the task text says "every file".
- The `.pyc` file `docs/10-validation/__pycache__/capacity_model.cpython-314.pyc` is a generated file in the repository. It was written at 15:43 local time on 2026-11-30, before this task, by a run of `capacity_model.py` without `-B`. It is not indexed, not deleted by this task, and is reported in section 13.
- This document is also not in the index. Adding it is an Author action after this task.


## 11. Validation 9: amendment record agreement

Scope: rows AM-01 to AM-15 of Appendix F in requirements.md against section 2 of [amendment-log](./amendment-log.md). Compared per row: identifier, item, approver and date. Appendix F has no date column: the date is the prefix `Date: ...` of the Approver cell. The log has a Date column. The comparison removes the date tokens and punctuation from the approver text and then compares the text. The change and reason columns are compared as extra information.

Command:

```powershell
python -B v9_amend.py
```

Raw output:

```text
Appendix F rows: 15 (AM-01..AM-15); amendment-log rows: 15 (AM-01..AM-15)
AM-01..AM-15 present in Appendix F: True; in log: True; cell-count defects: []
only in Appendix F: []; only in log: []
AM-01 | id=EQUAL item=EQUAL approver=EQUAL date=F-HAS-NO-DATE (log: 2025-01-01 placeholder) | F-date=None log-date=2025-01-01 placeholder
AM-02 | id=EQUAL item=EQUAL approver=EQUAL date=F-HAS-NO-DATE (log: 2025-01-01 placeholder) | F-date=None log-date=2025-01-01 placeholder
AM-03 | id=EQUAL item=EQUAL approver=EQUAL date=F-HAS-NO-DATE (log: 2025-01-01 placeholder) | F-date=None log-date=2025-01-01 placeholder
AM-04 | id=EQUAL item=EQUAL approver=EQUAL date=F-HAS-NO-DATE (log: 2025-01-01 placeholder) | F-date=None log-date=2025-01-01 placeholder
AM-05 | id=EQUAL item=EQUAL approver=EQUAL date=F-HAS-NO-DATE (log: 2025-01-01 placeholder) | F-date=None log-date=2025-01-01 placeholder
AM-06 | id=EQUAL item=EQUAL approver=EQUAL date=EQUAL | F-date=not recorded log-date=not recorded | log approver embeds date 2026-12-01 that Appendix F lacks
AM-07 | id=EQUAL item=EQUAL approver=EQUAL date=EQUAL | F-date=not recorded log-date=not recorded | log approver embeds date 2026-12-01 that Appendix F lacks
AM-08 | id=EQUAL item=EQUAL approver=EQUAL date=EQUAL | F-date=not recorded log-date=not recorded | log approver embeds date 2026-12-01 that Appendix F lacks
AM-09 | id=EQUAL item=EQUAL approver=EQUAL date=EQUAL | F-date=2026-12-01 log-date=2026-12-01
AM-10 | id=EQUAL item=EQUAL approver=EQUAL date=EQUAL | F-date=2026-12-01 log-date=2026-12-01
AM-11 | id=EQUAL item=EQUAL approver=EQUAL date=EQUAL | F-date=2026-12-01 log-date=2026-12-01
AM-12 | id=EQUAL item=EQUAL approver=EQUAL date=EQUAL | F-date=2026-12-01 log-date=2026-12-01
AM-13 | id=EQUAL item=EQUAL approver=EQUAL date=EQUAL | F-date=2026-12-01 log-date=2026-12-01
AM-14 | id=EQUAL item=DIFFER approver=EQUAL date=EQUAL | F-date=2026-11-30 log-date=2026-11-30
      item F  : MVP_A definition (RD-01)
      item log: MVP_A definition (RD-01, D-01a)
AM-15 | id=EQUAL item=DIFFER approver=EQUAL date=EQUAL | F-date=2026-11-30 log-date=2026-11-30
      item F  : Commit_Gates CG-08 and CG-09 (RD-03)
      item log: Commit_Gates CG-08 and CG-09 (RD-03, D-03a)
rows of 15 with identifier equal: 15; item equal: 13; approver equal (dates removed): 15; date equal: 10; date only in log as placeholder: 5
additional columns (not required by the task): change equal 12 of 15, reason equal 14 of 15
rows with an item, approver or date difference: 2 ['AM-14', 'AM-15']
RESULT identifier/item/approver/date agree for all 15: FAIL (2 rows differ)
```

Result: **FAIL**. 15 of 15 identifiers equal, 15 of 15 approvers equal (after removing dates), 13 of 15 items equal, dates equal for 10 rows and Appendix F carries no date for 5 rows.

Differences:

| Row | Difference |
|---|---|
| AM-14 | Item: Appendix F "MVP_A definition (RD-01)". Log "MVP_A definition (RD-01, D-01a)". The change and reason cells also differ (the log adds the retained-table sentence and the Requirement 19.7 sentence). |
| AM-15 | Item: Appendix F "Commit_Gates CG-08 and CG-09 (RD-03)". Log "... (RD-03, D-03a)". |
| AM-01 to AM-05 | Appendix F records no date. The log shows the placeholder `2025-01-01 (placeholder)`. No real date exists on either side. Counted as agreement only in the sense that neither side has an actual date. The strict count is "dates equal: 10 of 15". |
| AM-06 to AM-08 | Both sides say `date not recorded`. The log approver cell adds the date 2026-12-01 (the AM-11 approval, itself an unverified future date). Appendix F has no such date. Change cell of AM-06 and AM-07 differ by a "See invariant-catalog" sentence in the log. |

The AM-09 to AM-13 dates (2026-12-01) are equal on both sides and classed as unverified future dates in date-audit. Equal does not make them verified. The result agrees with K-13 of the assessment (four rows differ in wording, two of them in the item).


## 12. Validation 10: backup integrity and diff against the backup

Scope: `d:\Workspace\Personal Media Ecosystem-backups\20261130-152429\`. The task has no earlier hash manifest for the backup, so the check cannot compare hashes with a prior record. It confirms instead that no file in the backup was modified after its creation time (LastWriteTime later than CreationTime), which is the only change signal the file system keeps. A SHA-256 manifest hash of the 132 files is recorded for later comparison. The second part is a line diff of `requirements.md` and `design.md` against their backup copies.

Commands:

```powershell
powershell -NoProfile -File v10_backup.ps1
python -B v10_diff.py
```

Raw output (backup check):

```text
backup root: d:\Workspace\Personal Media Ecosystem-backups\20261130-152429
files: 132; directories: 18; total bytes: 2565261
creation time range (UTC): 2026-11-30T08:24:29.6657349Z .. 2026-11-30T08:24:30.1852526Z
latest LastWriteTime (UTC): 2026-11-30T08:12:37.1946172Z
files with LastWriteTime later than CreationTime: 0
files whose LastWriteTime is more than 10 minutes after the earliest creation time: 0
read-only files: 0
manifest hash over per-file SHA-256 (informational, no earlier baseline exists): 3DF8C2EF2A1391417689675FB4C467B45DBEAFAD41053625430B868FA411709E
RESULT backup unchanged since creation: PASS (no file modified after its creation time)

requirements.md : backup lines=769 current lines=781; backup sha256=E152A38D1C823809 current sha256=1B3AA24A394C7272
design.md : backup lines=1065 current lines=1067; backup sha256=4DD1BD50B1E36631 current sha256=CE703CDFAAA4F2E7
```

Raw output (diff, the lines are truncated to 140 characters):

```text
== requirements.md: backup 769 lines, current 781 lines; lines added 12, removed 0; hunks 2; identical=False
  insert: backup lines 663-662 replaced by current lines 663-664 (removed 0, added 2)
      + Disposition of the proposed candidates (the table above records the proposals as made): INV-029, INV-030, INV-033 and INV-034 were adopted b
      + (blank line)
  insert: backup lines 722-721 replaced by current lines 724-733 (removed 0, added 10)
      + | AM-06 | Invariants, candidate INV-031 | Candidate INV-031 merged into INV-021 as an interpretation note: a Storage_Node rejects a write wi
      + | AM-07 | Invariants, candidate INV-032 | Candidate INV-032 merged into INV-014 as an interpretation note: media without a Catalog entry is 
      + | AM-08 | Invariants, candidates INV-029, INV-030, INV-033, INV-034 | Candidates adopted as distinct Invariants with their proposed statemen
      + | AM-09 | Requirements 10.3 and 12.21 to 12.23 (DD-01) | The tier table has one artifact. 10.3 is the attribute list. 12.21 to 12.23 set the
      + | AM-10 | Requirement 9.11 (DD-02) | The six Recovery_Point states (RUNNING, TRANSFERRED, VERIFIED, COMMITTED, VALIDATED, INVALID) are defin
      + | AM-11 | Invariants (DD-03) | Reviewer confirms the merges and adoptions recorded in AM-06, AM-07 and AM-08. | Reviewer decision on DD-03. 
      + | AM-12 | Roadmap (DD-04) | Confirms AM-04 and the Requirement 19.1 phase ordering. No change. RF-14 is closed. | Reviewer decision on DD-04
      + | AM-13 | Requirement 21.1 (DD-05) | Requirement 26 output is placed in `docs/05-synchronization`. Requirement 13 output is placed in `docs/
      + | AM-14 | MVP_A definition (RD-01) | MVP_A is Phases 00 to 03. Phases 00 to 02 are an internal cut (A-MVP01) and not a release of MVP_A. AM-
      + | AM-15 | Commit_Gates CG-08 and CG-09 (RD-03) | Adopts Commit_Gate CG-08 (Node and Device lifecycle, including Device revocation) and CG-09
== design.md: backup 1065 lines, current 1067 lines; lines added 2, removed 0; hunks 1; identical=False
  insert: backup lines 947-946 replaced by current lines 947-948 (removed 0, added 2)
      + > **Superseded entry (AM-14):** the MVP_A phase dependency "00, 01, 02" in the table below is kept as originally written. Amendment AM-14 (A
      + (blank line)
```

Result: **PASS** (backup unchanged since creation). The diff shows only additions.

- All 132 backup files were created between 08:24:29 and 08:24:30 UTC (15:24 local time) on 2026-11-30. The latest LastWriteTime is 08:12:37 UTC, before creation (Copy preserves the source write time). 0 files have a write time later than the creation time. 0 files are read-only. The backup has the `.kiro` and `docs` folders only.
- Limit of this evidence: LastWriteTime can be reset by a tool, and a file could be replaced with a copy that has an older write time. The manifest hash (`3DF8C2EF...709E`) is the baseline for the next check. It is not a proof of the past.
- requirements.md: 769 lines in the backup, 781 now. 12 lines added, 0 removed, 2 insertions: (1) the Appendix C disposition line after the table (current lines 663 and 664, with one blank line), and (2) the Appendix F rows AM-06 to AM-15 (current lines 724 to 733). Every one of these edits has a matching entry: AM-06 to AM-08 (Reviewer confirmation AM-11), AM-09 to AM-13 (task 17.4), AM-14 and AM-15 (RD-01 and RD-03, task 19.1), and the disposition line proposed in [reviewer-remediation-plan](./reviewer-remediation-plan.md) (K-13).
- design.md: 1,065 lines in the backup, 1,067 now. 2 lines added (the AM-14 "Superseded entry" note at current line 947 and a blank line), 0 removed. AM-14 records the authority for it.
- No existing line of either file changed. The diff cannot show who approved an edit or when. It shows that the changed text is limited to the entries above. The approvals themselves are recorded only in the amendment log and in the Reviewer decision records (self-reported by the Author, since no version control exists, see row 23.3 of the traceability matrix).


## 13. Repository state after the run

| Check | Result |
|---|---|
| Scripts and output files | Written to `%TEMP%\mv2011` only. The folder is deleted after this document is written. |
| Files created in the repository | One: `docs/10-validation/mechanical-validation.md`. No other file under `docs/`, `.kiro/` or the backup folder was created, modified or deleted. |
| Bytecode | All runs used `python -B`. The one `.pyc` file in `docs/10-validation/__pycache__` pre-dates this task (15:43 local) and was not touched. |

After writing this document, validations 1, 7 and 8 were run again on the 129-file set. The line "Self-check" gives the result.

Self-check (validations 1, 5, 7 and 8 re-run on the 129 files with this document present): 3,835 links, still 2 unresolved (the ADR-TEMPLATE placeholders), 0 unresolved anchors, 0 unresolved spec links. This document has the five header fields, no byte order mark, the actual date 2026-11-30 and adds no header defect (header structure defects stay 4, Status outside the set stays 32). The only changes in the counts are that this file is the 11th Markdown file missing from the index and from the date-audit table, and that its own text adds more mentions of the next-free number "ADR-027" to validation 5. The results in sections 2 to 12 are the results of the 128-file run and are not changed by this self-check.

## 14. Scripts

All scripts read the repository and write nothing to it. `common.py` is imported by the others. `ROOT` in `common.py` is the workspace root. Run each from the temporary folder with `python -B`.


#### common.py

````python
"""Shared helpers for the task 20.11 mechanical validations (read-only)."""
import os
import re

ROOT = r"d:\Workspace\Personal Media Ecosystem"
DOCS = os.path.join(ROOT, "docs")
SPEC = os.path.join(ROOT, ".kiro", "specs", "personal-media-ecosystem")


def read(path):
    with open(path, encoding="utf-8-sig", newline="") as f:
        return f.read().replace("\r\n", "\n")


def has_bom(path):
    with open(path, "rb") as f:
        return f.read(3) == b"\xef\xbb\xbf"


def md_files(base=DOCS):
    out = []
    for d, _, fs in os.walk(base):
        for n in fs:
            if n.endswith(".md"):
                out.append(os.path.join(d, n))
    return sorted(out)


def rel(p):
    return os.path.relpath(p, ROOT).replace("\\", "/")


FENCE = re.compile(r"^\s*(```|~~~)")


def prose_lines(text):
    """Yield (lineno, line) outside fenced code blocks, inline code spans blanked."""
    fence = None
    for i, line in enumerate(text.split("\n"), 1):
        m = FENCE.match(line)
        if m:
            if fence is None:
                fence = m.group(1)
            elif m.group(1) == fence:
                fence = None
            continue
        if fence:
            continue
        yield i, re.sub(r"`+[^`\n]*`+", lambda x: "C" * 3, line)


def raw_prose_lines(text):
    """Same as prose_lines but inline code spans are kept."""
    fence = None
    for i, line in enumerate(text.split("\n"), 1):
        m = FENCE.match(line)
        if m:
            if fence is None:
                fence = m.group(1)
            elif m.group(1) == fence:
                fence = None
            continue
        if not fence:
            yield i, line


def table_rows(text):
    """Return list of (lineno, [cells]) for Markdown table rows (outside fences)."""
    rows = []
    for i, line in raw_prose_lines(text):
        s = line.strip()
        if s.startswith("|") and s.endswith("|"):
            cells = [c.strip() for c in re.split(r"(?<!\\)\|", s)[1:-1]]
            if all(re.fullmatch(r":?-{3,}:?", c) for c in cells):
                continue
            rows.append((i, cells))
    return rows
````

#### v1_links.py

````python
"""V1: relative links and anchors across docs/**/*.md (and docs -> spec links)."""
import os
import re
import sys
import unicodedata
from urllib.parse import unquote

sys.path.insert(0, os.path.dirname(__file__))
from common import *

LINK = re.compile(r"!?\[(?:[^\]\n]|\[[^\]\n]*\])*\]\(\s*<?([^)\s>]+)>?(?:\s+\"[^\"]*\")?\s*\)")
REFDEF = re.compile(r"^\s{0,3}\[[^\]]+\]:\s*<?(\S+?)>?(?:\s+\".*\")?\s*$")
HEAD = re.compile(r"^(#{1,6})\s+(.*?)\s*#*\s*$")
HTMLID = re.compile(r"<a\s+[^>]*(?:id|name)=\"([^\"]+)\"", re.I)


def slug(h):
    h = re.sub(r"!?\[([^\]]*)\]\([^)]*\)", r"\1", h)
    h = h.replace("`", "")
    h = re.sub(r"[*~]{1,3}(\S.*?\S|\S)[*~]{1,3}", r"\1", h)
    h = unicodedata.normalize("NFKC", h).lower()
    h = re.sub(r"[^\w\- ]", "", h)
    return h.replace(" ", "-")


_anchor_cache = {}


def anchors(path):
    if path in _anchor_cache:
        return _anchor_cache[path]
    seen, out = {}, set()
    for _, line in raw_prose_lines(read(path)):
        m = HEAD.match(line)
        if m:
            s = slug(m.group(2))
            n = seen.get(s, 0)
            seen[s] = n + 1
            out.add(s if n == 0 else "%s-%d" % (s, n))
        for a in HTMLID.findall(line):
            out.add(a)
    _anchor_cache[path] = out
    return out


import collections
spec_targets = collections.Counter()
total = ext = absolute = to_spec = 0
unresolved_file, unresolved_anchor, abs_links = [], [], []
spec_unres = []
files = md_files()
for f in files:
    for ln, line in prose_lines(read(f)):
        targets = [m.group(1) for m in LINK.finditer(line)]
        m = REFDEF.match(line)
        if m:
            targets.append(m.group(1))
        for t in targets:
            if re.match(r"^[a-zA-Z][a-zA-Z0-9+.-]*:", t) and not re.match(r"^[A-Za-z]:[\\/]", t):
                ext += 1
                continue
            total += 1
            path_part, _, frag = t.partition("#")
            path_part = unquote(path_part)
            frag = unquote(frag)
            if path_part.startswith("/") or re.match(r"^[A-Za-z]:[\\/]", path_part):
                absolute += 1
                abs_links.append((rel(f), ln, t))
                continue
            target = os.path.normpath(os.path.join(os.path.dirname(f), path_part)) if path_part else f
            in_spec = os.path.normcase(target).startswith(os.path.normcase(SPEC))
            if in_spec:
                to_spec += 1
                spec_targets[os.path.basename(target)] += 1
            rec = (rel(f), ln, t)
            if not os.path.exists(target):
                (spec_unres if in_spec else unresolved_file).append(rec)
                continue
            if frag and target.endswith(".md") and os.path.isfile(target):
                if frag not in anchors(target):
                    (spec_unres if in_spec else unresolved_anchor).append(rec + ("anchor",))
            elif frag and os.path.isfile(target):
                pass

print("markdown files scanned: %d" % len(files))
print("relative links checked (outside fences and code spans): %d" % total)
print("external links (scheme:) not checked: %d" % ext)
print("links from docs into .kiro/specs: %d" % to_spec)
print("   by spec file: %s" % dict(spec_targets))
print("absolute-path links: %d" % absolute)
print("unresolved file targets in docs: %d" % len(unresolved_file))
for r in unresolved_file:
    print("  FILE   %s:%d -> %s" % r)
print("unresolved anchors in docs: %d" % len([r for r in unresolved_anchor]))
for r in unresolved_anchor:
    print("  ANCHOR %s:%d -> %s" % r[:3])
print("unresolved links into spec folder (file or anchor): %d" % len(spec_unres))
for r in spec_unres:
    print("  SPEC   %s:%d -> %s" % r[:3])
for r in abs_links:
    print("  ABS    %s:%d -> %s" % r)
bad = len(unresolved_file) + len(unresolved_anchor) + len(spec_unres) + absolute
print("RESULT: %s (%d unresolved or absolute)" % ("PASS" if bad == 0 else "FAIL", bad))
````

#### v2_yaml.py

````python
"""V2: invariants.yaml parse and check against invariants-schema.md section 4."""
import os
import re
import sys

import yaml  # PyYAML, validation tool only; capacity_model.py is separate (V3)

sys.path.insert(0, os.path.dirname(__file__))
from common import *

fails, warns = [], []


def fail(check, iid, field, msg):
    fails.append("%s | %s | %s | %s" % (check, iid, field, msg))


path = os.path.join(DOCS, "03-governance", "invariants.yaml")
data = yaml.safe_load(read(path))
print("parse: OK; top-level keys: %s" % sorted(data))
# 4.1 structure
if not isinstance(data, dict) or "schema_version" not in data or "invariants" not in data:
    fail("4.1.1", "-", "top", "missing schema_version or invariants")
if not re.fullmatch(r"\d+\.\d+\.\d+", str(data.get("schema_version"))):
    fail("2", "-", "schema_version", "not MAJOR.MINOR.PATCH")
entries = data["invariants"]
print("entries: %d" % len(entries))

COMMON = ["id", "name", "statement", "status"]
ACTIVE = COMMON + ["interpretation_note", "rationale", "domain", "severity", "owner_module", "enforcement_point",
                   "validation_method", "negative_test", "recovery_behavior", "related_requirements", "related_adrs",
                   "fitness_function"]
ACTIVE_OPT = ["related_properties", "related_engineering_rules"]
RETIRED = COMMON + ["merged_into", "retired_reason", "amendment"]
ENUM = {
    "domain": {"Media", "Sync", "Storage", "Backup", "Security", "AI", "Governance"},
    "severity": {"Critical", "High"},
    "owner_module": {"catalog-core", "sync-engine", "replication-engine", "backup-engine", "integrity-repair",
                     "governance-kernel", "security-kernel", "health-observability"},
    "status": {"Active", "Adopted", "Retired"},
}
STRING_FIELDS_ACTIVE = ["name", "statement", "rationale", "enforcement_point", "validation_method", "negative_test",
                        "recovery_behavior"]
req_text = read(os.path.join(SPEC, "requirements.md"))
design = read(os.path.join(SPEC, "design.md"))
ff_text = read(os.path.join(DOCS, "03-governance", "fitness-functions.md"))
er_text = read(os.path.join(DOCS, "02-architecture", "engineering-rules.md"))
am_text = read(os.path.join(DOCS, "10-validation", "amendment-log.md"))
cat_text = read(os.path.join(DOCS, "03-governance", "invariant-catalog.md"))

req_sections = {}
cur = None
for line in req_text.split("\n"):
    m = re.match(r"^### Requirement (\d+):", line)
    if m:
        cur = int(m.group(1))
        req_sections[cur] = set()
        continue
    if re.match(r"^#{1,3} ", line):
        cur = None
    if cur is not None:
        m = re.match(r"^(\d+)\. ", line)
        if m:
            req_sections[cur].add(int(m.group(1)))
print("requirements parsed: %d (headings), criteria total %d" % (len(req_sections), sum(len(v) for v in req_sections.values())))

ff_rows = {}
for _, cells in table_rows(ff_text):
    if cells and re.fullmatch(r"FF-\d{3}", cells[0]):
        ff_rows[cells[0]] = cells
print("FF rows in fitness-functions.md: %d" % len(ff_rows))
am_ids = {c[0] for _, c in table_rows(am_text) if c and re.fullmatch(r"AM-\d{2,}", c[0])}
print("amendment log ids: %d (%s .. %s)" % (len(am_ids), min(am_ids), max(am_ids)))
adr_files = {n[:-3] for n in os.listdir(os.path.join(DOCS, "11-decisions")) if re.fullmatch(r"ADR-\d{3}\.md", n)}
er_ids = set(re.findall(r"^\| (ER-\d{2}) \|", er_text, re.M))
props = set(int(x) for x in re.findall(r"^### Property (\d+):", design, re.M))
print("ADR files: %d; ER ids: %d; design Properties: %d" % (len(adr_files), len(er_ids), len(props)))

ids = []
by_id = {}
kinds = {"Active": 0, "Adopted": 0, "Retired": 0}
for idx, e in enumerate(entries):
    iid = e.get("id", "<entry %d>" % idx) if isinstance(e, dict) else "<entry %d>" % idx
    if not isinstance(e, dict) or "id" not in e or "status" not in e:
        fail("4.1.2", iid, "id/status", "entry is not a mapping with id and status")
        continue
    ids.append(iid)
    by_id[iid] = e
    st = e["status"]
    if st not in ENUM["status"]:
        fail("4.2.2", iid, "status", "value %r" % st)
        continue
    kinds[st] += 1
    retired = st == "Retired"
    req = RETIRED if retired else ACTIVE
    allowed = set(req) | (set() if retired else set(ACTIVE_OPT))
    for f in req:
        if f not in e:
            fail("4.1.3", iid, f, "required field missing")
    for f in e:
        if f not in allowed:
            fail("4.1.3", iid, f, "field not allowed for %s entry" % ("retired" if retired else "active"))
    if not re.fullmatch(r"INV-\d{3}", str(iid)):
        fail("4.2.3", iid, "id", "pattern")
    for f in (["name", "statement", "retired_reason", "merged_into", "amendment"] if retired else STRING_FIELDS_ACTIVE):
        v = e.get(f)
        if f in e and (not isinstance(v, str) or not v.strip()):
            fail("4.2.1", iid, f, "empty or not a string")
    if retired:
        if e.get("merged_into") in by_id or True:
            pass
        if not re.fullmatch(r"AM-\d{2,}", str(e.get("amendment"))):
            fail("4.2.3", iid, "amendment", "pattern")
        elif e["amendment"] not in am_ids:
            fail("4.4.6", iid, "amendment", "%s not in amendment log" % e["amendment"])
        continue
    for f in ("interpretation_note", "fitness_function"):
        v = e.get(f, "<absent>")
        if v is not None and (not isinstance(v, str) or not v.strip()):
            fail("4.2.1", iid, f, "must be null or non-empty string")
    for f, allowed_vals in ENUM.items():
        if e.get(f) not in allowed_vals:
            fail("4.2.2", iid, f, "value %r" % e.get(f))
    # requirements
    rr = e.get("related_requirements")
    if not isinstance(rr, list) or not rr:
        fail("4.2.1", iid, "related_requirements", "need at least 1 item")
        rr = []
    for item in rr:
        m = re.fullmatch(r"R(\d{1,2})(?:\.(\d{1,2}))?", str(item))
        if not m:
            fail("4.2.3", iid, "related_requirements", "pattern %r" % item)
            continue
        n = int(m.group(1))
        if n not in req_sections:
            fail("4.4.1", iid, "related_requirements", "%s: no heading '### Requirement %d'" % (item, n))
        elif m.group(2) and int(m.group(2)) not in req_sections[n]:
            fail("4.4.1", iid, "related_requirements", "%s: criterion %s not found" % (item, m.group(2)))
    ra = e.get("related_adrs")
    if not isinstance(ra, list) or not ra:
        fail("4.2.1", iid, "related_adrs", "need at least 1 item")
        ra = []
    for a in ra:
        if not re.fullmatch(r"ADR-\d{3}", str(a)):
            fail("4.2.3", iid, "related_adrs", "pattern %r" % a)
        elif not 1 <= int(a[4:]) <= 26:
            fail("4.4.2", iid, "related_adrs", "%s outside ADR-001..ADR-026" % a)
        elif a not in adr_files:
            fail("4.4.2", iid, "related_adrs", "%s has no file" % a)
        elif a == "ADR-026":
            warns.append("%s cites ADR-026 (schema section 3 text says ADR-001 to ADR-025; ADR-026 added by RD-02)" % iid)
    for p in e.get("related_properties") or []:
        m = re.fullmatch(r"Property (\d+)", str(p))
        if not m:
            fail("4.2.3", iid, "related_properties", "pattern %r" % p)
        elif int(m.group(1)) not in props:
            fail("4.4.3", iid, "related_properties", "%s not in design.md" % p)
    for r in e.get("related_engineering_rules") or []:
        if not re.fullmatch(r"ER-\d{2}", str(r)) or not 1 <= int(str(r)[3:]) <= 25:
            fail("4.2.3", iid, "related_engineering_rules", "pattern or range %r" % r)
        elif r not in er_ids:
            fail("4.4.4", iid, "related_engineering_rules", "%s not in engineering-rules.md" % r)
    ff = e.get("fitness_function")
    if ff is None:
        fail("4.2.4", iid, "fitness_function", "null on an active entry")
    elif not re.fullmatch(r"FF-\d{3}", ff):
        fail("4.2.3", iid, "fitness_function", "pattern %r" % ff)
    elif ff not in ff_rows:
        fail("4.4/FF", iid, "fitness_function", "%s not in fitness-functions.md" % ff)
    elif ff_rows[ff][1] != iid:
        fail("4.4/FF", iid, "fitness_function", "%s row names %s, not this entry" % (ff, ff_rows[ff][1]))
    # catalog agreement 4.4.7
    row = [c for _, c in table_rows(cat_text) if c and c[0] == iid]
    if not row:
        fail("4.4.7", iid, "catalog", "no summary row")
    else:
        c = row[0]
        want = [e["domain"], e["severity"], "`%s`" % e["owner_module"], e["status"]]
        if c[2:6] != want:
            fail("4.4.7", iid, "catalog", "summary row %r differs from %r" % (c[2:6], want))
    norm = lambda s: re.sub(r"\s+", " ", s.strip())
    if norm(e["statement"]) not in norm(cat_text):
        fail("4.4.7", iid, "statement", "statement text not found in invariant-catalog.md")

# 4.3 uniqueness and set
dups = sorted({i for i in ids if ids.count(i) > 1})
for d in dups:
    fail("4.3.1", d, "id", "appears more than once")
want = {"INV-%03d" % n for n in range(1, 35)}
for m in sorted(want - set(ids)):
    fail("4.3.3", m, "id", "missing")
for m in sorted(set(ids) - want):
    fail("4.3.3", m, "id", "outside INV-001..INV-034 (needs amendment entry)")
# 4.4.5 merge links
for iid, e in by_id.items():
    if e.get("status") == "Retired":
        t = e.get("merged_into")
        te = by_id.get(t)
        if te is None or te.get("status") not in ("Active", "Adopted"):
            fail("4.4.5", iid, "merged_into", "target %r missing or not active" % t)
        elif iid not in str(te.get("interpretation_note")):
            fail("4.4.5", iid, "merged_into", "target %s interpretation_note does not name %s" % (t, iid))
exp = {"INV-031": ("INV-021", "AM-06"), "INV-032": ("INV-014", "AM-07")}
for iid, (tgt, am) in exp.items():
    e = by_id.get(iid, {})
    ok = e.get("merged_into") == tgt and e.get("amendment") == am
    print("%s: merged_into=%s amendment=%s -> %s" % (iid, e.get("merged_into"), e.get("amendment"), "OK" if ok else "MISMATCH"))
    if not ok:
        fail("4.4.5/6", iid, "merged_into/amendment", "expected %s and %s" % (tgt, am))
print("status counts: %s" % kinds)
print("warnings: %d" % len(warns))
for w in warns:
    print("  WARN " + w)
print("failed checks: %d" % len(fails))
for f in fails:
    print("  FAIL " + f)
print("RESULT: %s" % ("PASS" if not fails else "FAIL"))
````

#### v3_capacity.py

````python
"""V3: Capacity_Model reproducibility (read-only; python -B; no files written)."""
import ast
import hashlib
import os
import subprocess
import sys

ROOT = r"d:\Workspace\Personal Media Ecosystem"
VAL = os.path.join(ROOT, "docs", "10-validation")
script = os.path.join(VAL, "capacity_model.py")
doc = os.path.join(VAL, "capacity-performance-model.md")
env = dict(os.environ, PYTHONDONTWRITEBYTECODE="1")
fail = 0


def run(args):
    p = subprocess.run([sys.executable, "-B", script] + args, capture_output=True, env=env, cwd=os.environ["TEMP"])
    return p.returncode, p.stdout, p.stderr


h = []
for n in (1, 2):
    rc, out, err = run([])
    h.append(hashlib.sha256(out).hexdigest())
    print("run %d: exit=%d bytes=%d lines=%d sha256=%s stderr_bytes=%d" % (n, rc, len(out), out.count(b"\n"), h[-1], len(err)))
    fail += rc != 0
same = h[0] == h[1]
print("two runs identical: %s" % same)
fail += not same
for sec in ("inputs", "results", "assumptions"):
    rc, out, _ = run(["--section", sec])
    print("section %-12s exit=%d bytes=%6d sha256=%s" % (sec, rc, len(out), hashlib.sha256(out).hexdigest()[:16]))
rc, out, err = run(["--check-doc", doc])
print("--check-doc %s: exit=%d stdout=%r" % (os.path.relpath(doc, ROOT), rc, out.decode().strip()))
fail += rc != 0
src = open(script, encoding="utf-8").read()
tree = ast.parse(src)
mods = set()
for n in ast.walk(tree):
    if isinstance(n, ast.Import):
        mods.update(a.name.split(".")[0] for a in n.names)
    elif isinstance(n, ast.ImportFrom):
        mods.add((n.module or "").split(".")[0])
        if n.level:
            mods.add("<relative>")
std = set(sys.stdlib_module_names)
non = sorted(m for m in mods if m not in std)
print("imports found: %s" % sorted(mods))
print("non-standard-library imports: %s" % non)
fail += bool(non)
calls = {"open", "exec", "eval", "__import__", "compile"}
used = sorted({n.func.id for n in ast.walk(tree) if isinstance(n, ast.Call) and isinstance(n.func, ast.Name) and n.func.id in calls})
print("builtin calls of interest (open/exec/eval): %s" % used)
print("script bytes=%d sha256=%s" % (len(src.encode()), hashlib.sha256(open(script, "rb").read()).hexdigest()))
print("RESULT: %s" % ("PASS" if not fail else "FAIL"))
````

#### v4_trace.py

````python
"""V4: traceability completeness (criteria of Requirements 1..31 vs matrix rows)."""
import os
import re
import sys

sys.path.insert(0, os.path.dirname(__file__))
from common import *

req = read(os.path.join(SPEC, "requirements.md"))
crit = {}
cur = None
for line in req.split("\n"):
    m = re.match(r"^### Requirement (\d+):", line)
    if m:
        cur = int(m.group(1))
        crit[cur] = []
        continue
    if re.match(r"^#{1,3} ", line):
        cur = None
    if cur is not None:
        m = re.match(r"^(\d+)\. ", line)
        if m:
            crit[cur].append("%d.%s" % (cur, m.group(1)))
want = [c for n in sorted(crit) for c in crit[n]]
dupe_req = [c for c in set(want) if want.count(c) > 1]
print("requirements with headings: %d (numbers %d..%d)" % (len(crit), min(crit), max(crit)))
print("numbered criteria in requirements.md (R1..R31): %d" % len(want))
print("duplicate criterion numbers in requirements.md: %s" % dupe_req)

text = read(os.path.join(DOCS, "10-validation", "traceability-matrix.md"))
rows = {}
dup_rows = []
for ln, cells in table_rows(text):
    if cells and re.fullmatch(r"\d+\.\d+", cells[0]) and len(cells) == 7:
        if cells[0] in rows:
            dup_rows.append(cells[0])
        rows[cells[0]] = (ln, cells)
print("matrix rows (7-cell, criterion id): %d" % len(rows))
missing = [c for c in want if c not in rows]
extra = [c for c in rows if c not in set(want)]
print("criteria without a row: %d %s" % (len(missing), missing))
print("rows without a criterion: %d %s" % (len(extra), extra))
print("duplicate rows: %s" % dup_rows)
gap = [(c, rows[c][0]) for c in rows if re.search(r"\bGAP\b", " | ".join(rows[c][1][1:]))]
print("rows marked GAP: %d %s" % (len(gap), gap))
pend = [(c, rows[c][0], [x for x in rows[c][1][1:] if re.search(r"[Pp]ending|\(ref\)|TBD", x)]) for c in rows
        if re.search(r"[Pp]ending|\(ref\)|TBD", " | ".join(rows[c][1][1:]))]
print("rows pending or marked (ref): %d" % len(pend))
for c, ln, cells in pend:
    print("  %s (line %d): %s" % (c, ln, "; ".join(x[:80] for x in cells)))
empty = [c for c in rows if any(not x for x in rows[c][1])]
print("rows with an empty cell: %d %s" % (len(empty), empty))
bad = len(missing) + len(extra) + len(gap) + len(dup_rows) + len(empty)
print("RESULT: %s (%d defects; %d pending rows listed)" % ("PASS" if bad == 0 else "FAIL", bad, len(pend)))
````

#### v5_adr.py

````python
"""V5: ADR references, ADR header statuses, ADR index agreement."""
import collections
import os
import re
import sys

sys.path.insert(0, os.path.dirname(__file__))
from common import *

DEC = os.path.join(DOCS, "11-decisions")
files = {n[:-3] for n in os.listdir(DEC) if re.fullmatch(r"ADR-\d{3}\.md", n)}
print("ADR files on disk: %d (%s .. %s)" % (len(files), min(files), max(files)))
exp = {"ADR-%03d" % n for n in range(1, 27)}
print("expected ADR-001..ADR-026 all present: %s" % (exp == files))

# mentions anywhere in docs (all text, including code spans and fences)
ment = collections.Counter()
unres = []
mf = 0
for f in md_files():
    t = read(f)
    for ln, line in enumerate(t.split("\n"), 1):
        for m in re.finditer(r"\bADR-(\d{3})\b", line):
            ment[m.group(0)] += 1
            mf += 1
            if m.group(0) not in files:
                unres.append((rel(f), ln, m.group(0), line.strip()[:110]))
print("ADR-nnn mentions in docs/**/*.md: %d, distinct ids %d" % (mf, len(ment)))
print("mentions that do not resolve to a file: %d" % len(unres))
for r in unres:
    print("  %s:%d %s | %s" % r)
# non-numeric ADR placeholders
ph = collections.Counter()
for f in md_files():
    for m in re.finditer(r"\bADR-(?!\d{3}\b)[A-Za-z0-9]+\b", read(f)):
        ph[(rel(f), m.group(0))] += 1
print("non-numeric ADR-xxx tokens: %s" % dict(ph))
# also links to ADR files that do not exist were covered in V1

# header status
ALLOWED = {"Proposed", "Accepted", "Superseded"}
hdr = {}
for n in sorted(files):
    t = read(os.path.join(DEC, n + ".md"))
    st = [c[1] for _, c in table_rows(t)[:8] if c and c[0] == "Status"]
    hdr[n] = st[0] if st else None
c = collections.Counter(hdr.values())
print("ADR header Status counts: %s" % dict(c))
bad = {n: s for n, s in hdr.items() if s not in ALLOWED}
print("headers outside {Proposed, Accepted, Superseded}: %d %s" % (len(bad), bad))

# index README rows
readme = read(os.path.join(DEC, "README.md"))
idx = {}
for _, cells in table_rows(readme):
    m = re.search(r"ADR-(\d{3})", cells[0]) if cells else None
    if m and len(cells) == 4:
        idx["ADR-" + m.group(1)] = cells[3]
print("README section 4 rows: %d" % len(idx))
mism = [(n, hdr[n], idx.get(n)) for n in sorted(files) if hdr[n] != idx.get(n)]
print("header status vs README row mismatches: %d %s" % (len(mism), mism))
rc = collections.Counter(idx.values())
print("README status counts: %s; README states: 'Status count: 26 ADRs, 13 Accepted and 13 Proposed'" % dict(rc))

# CONVENTIONS section 3 set
CONV = {"Planned", "Draft", "In review", "Approved"}
print("CONVENTIONS section 3 Status set: %s" % sorted(CONV))
print("ADR headers whose Status is outside the CONVENTIONS set: %d of %d" % (sum(1 for s in hdr.values() if s not in CONV), len(hdr)))
print("overlap between ADR header values %s and CONVENTIONS set: %s" % (sorted(set(hdr.values())), sorted(set(hdr.values()) & CONV)))
tmpl = read(os.path.join(DEC, "ADR-TEMPLATE.md"))
print("ADR-TEMPLATE Status row: %s" % [c for _, c in table_rows(tmpl)[:8] if c and c[0] == "Status"])
conv = read(os.path.join(DOCS, "CONVENTIONS.md"))
print("CONVENTIONS.md mentions 'Proposed': %s, 'Accepted': %s, 'ADR': %s" % (
    "Proposed" in conv, "Accepted" in conv, "ADR" in conv))
# index.md rows for ADRs
index = read(os.path.join(DOCS, "00-product", "index.md"))
for _, cells in table_rows(index):
    if cells and "ADR" in cells[0]:
        print("index.md ADR row: path=%s status=%s" % (cells[0][:90], cells[2]))
# other header fields of ADRs
sup = {}
for n in sorted(files):
    t = read(os.path.join(DEC, n + ".md"))
    for _, cs in table_rows(t)[:10]:
        if cs and cs[0] in ("Supersedes", "Superseded by"):
            sup.setdefault(n, {})[cs[0]] = cs[1]
print("ADRs with Supersedes/Superseded by other than None: %s" % {n: v for n, v in sup.items() if set(v.values()) != {"None"}})
fails = len(unres) + len(bad) + len(mism)
print("RESULT: %s" % ("PASS" if not unres and not bad and not mism else "FAIL"))
print("   resolve=%s allowed-set=%s index-agreement=%s" % (not unres, not bad, not mism))
````

#### v6_inv.py

````python
"""V6: INV-nnn references; retired INV-031 / INV-032 live use vs retirement note."""
import collections
import os
import re
import sys

import yaml

sys.path.insert(0, os.path.dirname(__file__))
from common import *

data = yaml.safe_load(read(os.path.join(DOCS, "03-governance", "invariants.yaml")))
ids = {e["id"]: e["status"] for e in data["invariants"]}
print("invariants.yaml ids: %d (%s)" % (len(ids), dict(collections.Counter(ids.values()))))
ment = collections.Counter()
unknown = []
for f in md_files():
    for ln, line in enumerate(read(f).split("\n"), 1):
        for m in re.finditer(r"\bINV-(\d{3})\b", line):
            ment[m.group(0)] += 1
            if m.group(0) not in ids:
                unknown.append((rel(f), ln, m.group(0), line.strip()[:100]))
print("INV-nnn mentions in docs: %d; distinct %d" % (sum(ment.values()), len(ment)))
print("mentions with no entry in invariants.yaml: %d" % len(unknown))
for u in unknown:
    print("  %s:%d %s | %s" % u)
print("identifiers in yaml never mentioned outside yaml: %s" % sorted(set(ids) - set(ment)))

# retired identifiers
NOTE = re.compile(r"retire|merge|not issued|AM-06|AM-07|no longer|until retired|carried by|replaced|former|formerly|were INV|was INV", re.I)
rows = []
for f in md_files():
    for ln, line in enumerate(read(f).split("\n"), 1):
        for m in re.finditer(r"\bINV-03[12]\b", line):
            rows.append((rel(f), ln, m.group(0), bool(NOTE.search(line)), line.strip()))
print("mentions of INV-031 or INV-032: %d in %d files" % (len(rows), len({r[0] for r in rows})))
note = [r for r in rows if r[3]]
live = [r for r in rows if not r[3]]
print("keyword-classified retirement or merge notes: %d" % len(note))
print("NOT matching a retirement keyword on the same line (candidates for live use): %d" % len(live))
for r in live:
    print("  LIVE? %s:%d %s | %s" % (r[0], r[1], r[2], r[4][:230]))
print("--- lines classified as notes (for review) ---")
for r in note:
    print("  note  %s:%d %s | %s" % (r[0], r[1], r[2], r[4][:170]))
# files by count
c = collections.Counter(r[0] for r in rows)
print("per-file counts: %s" % dict(c))
print("RESULT (references resolve): %s" % ("PASS" if not unknown else "FAIL"))
print("RESULT (no retired id used as a live rule): %s" % ("PASS" if not live else "FAIL (%d candidates, see review)" % len(live)))
````

#### v7_headers.py

````python
"""V7: header checks (five fields, version format, date classes vs date-audit.md)."""
import collections
import datetime
import os
import re
import sys

sys.path.insert(0, os.path.dirname(__file__))
from common import *

FIELDS = ["Title", "Status", "Version", "Last updated", "Linked requirements"]
CONV_STATUS = {"Planned", "Draft", "In review", "Approved"}
CLOCK = "2026-11-30"
files = md_files()
print("Markdown files: %d" % len(files))
defects = collections.defaultdict(list)
hdr = {}
for f in files:
    t = read(f)
    lines = t.split("\n")
    r = rel(f)
    if not lines[0].startswith("# "):
        defects["no H1 on line 1"].append(r)
        continue
    title = lines[0][2:].strip()
    rows = table_rows("\n".join(lines[:25]))
    d = {c[0]: c[1] for _, c in rows if len(c) >= 2}
    order = [c[0] for _, c in rows if c and c[0] in FIELDS]
    hdr[r] = d
    miss = [x for x in FIELDS if x not in d]
    if miss:
        defects["missing field(s): " + ",".join(miss)].append(r)
        continue
    if order != FIELDS:
        defects["fields out of order"].append(r)
    if d["Title"] != title:
        defects["Title differs from heading"].append("%s (field %r, heading %r)" % (r, d["Title"], title))
    if not re.fullmatch(r"\d+\.\d+\.\d+", d["Version"]):
        defects["version not MAJOR.MINOR.PATCH"].append("%s (%r)" % (r, d["Version"]))
    if not (re.fullmatch(r"\d{4}-\d{2}-\d{2}", d["Last updated"]) or d["Last updated"] == "date not recorded"):
        defects["date not YYYY-MM-DD"].append("%s (%r)" % (r, d["Last updated"]))
    if d["Status"] not in CONV_STATUS:
        defects["Status outside CONVENTIONS set"].append("%s (%r)" % (r, d["Status"]))
    if not d["Linked requirements"].strip():
        defects["empty Linked requirements"].append(r)
print("files with all five fields in order: %d of %d" % (sum(1 for r in hdr if all(x in hdr[r] for x in FIELDS)), len(files)))
for k, v in defects.items():
    print("DEFECT %-34s %3d" % (k, len(v)))
    for x in v:
        print("      " + x)

boms = [rel(f) for f in files if has_bom(f)]
print("files starting with a UTF-8 byte order mark (BOM, bytes EF BB BF): %d" % len(boms))
for b in boms:
    print("      BOM " + b)
# date classes
def klass(d):
    if d == "2025-01-01":
        return "placeholder"
    if d == "date not recorded":
        return "unknown historical date"
    if re.fullmatch(r"\d{4}-\d{2}-\d{2}", d):
        try:
            datetime.date.fromisoformat(d)
        except ValueError:
            return "invalid"
        return "unverified future date" if d > CLOCK else "actual date"
    return "template token / other"

mine = {r: klass(h.get("Last updated", "")) for r, h in hdr.items()}
census = collections.Counter(h.get("Last updated") for h in hdr.values())
print("Last updated census: %s" % dict(sorted(census.items(), key=lambda kv: str(kv[0]))))
print("class census (this run): %s" % dict(collections.Counter(mine.values())))
# date-audit table
audit = {}
for _, c in table_rows(read(os.path.join(DOCS, "10-validation", "date-audit.md"))):
    if len(c) == 5:
        m = re.match(r"\[(docs/[^\]]+)\]", c[0])
        if m:
            audit[m.group(1)] = (c[1], c[3])
print("rows in date-audit.md section 4: %d" % len(audit))
cmap = {"actual date": "actual date", "placeholder": "placeholder", "unverified future date": "unverified future date",
        "template token (not a date)": "template token / other"}
notin = sorted(r for r in hdr if r not in audit)
gone = sorted(r for r in audit if r not in hdr)
print("Markdown files not listed in date-audit: %d" % len(notin))
for r in notin:
    print("   not in audit: %s (header %s -> %s)" % (r, hdr[r].get("Last updated"), mine[r]))
print("audit rows with no file: %s" % gone)
dd = []
for r, (hd, kl) in sorted(audit.items()):
    if r in hdr:
        cur = hdr[r].get("Last updated")
        if cur != hd or cmap.get(kl, kl) != mine[r]:
            dd.append((r, "audit: %s / %s" % (hd, kl), "now: %s / %s" % (cur, mine[r])))
print("audit rows whose header date or class differs now: %d" % len(dd))
for x in dd:
    print("   %s | %s | %s" % x)
# file mtime vs header (actual-date rows only), local time
mm = []
for r, k in mine.items():
    if k == "actual date":
        mt = datetime.datetime.fromtimestamp(os.path.getmtime(os.path.join(ROOT, r))).date().isoformat()
        if mt != hdr[r]["Last updated"]:
            mm.append((r, hdr[r]["Last updated"], mt))
print("actual-date headers that differ from file modification date: %d" % len(mm))
for x in mm:
    print("   %s header %s mtime %s" % x)
fu = sorted(r for r, k in mine.items() if k == "unverified future date")
print("unverified future date documents: %d" % len(fu))
cnt = collections.Counter(hdr[r]["Last updated"] for r in fu)
print("   by date: %s" % dict(cnt))
nfail = sum(len(v) for k, v in defects.items())
print("header structure defects (excluding Status-set): %d" % sum(len(v) for k, v in defects.items() if not k.startswith("Status outside")))
print("Status-outside-CONVENTIONS defects: %d" % len(defects.get("Status outside CONVENTIONS set", [])))
ok_struct = not [k for k in defects if not k.startswith("Status outside")]
print("RESULT five fields/version/date format: %s" % ("PASS" if ok_struct else "FAIL"))
print("RESULT status values within CONVENTIONS set: %s" % ("PASS" if "Status outside CONVENTIONS set" not in defects else "FAIL"))
print("RESULT date classes agree with date-audit: %s" % ("PASS" if not notin and not gone and not dd else "FAIL"))
````

#### v8_index.py

````python
"""V8: index completeness. Every file under docs/ is in index.md; every indexed path exists."""
import os
import re
import sys

sys.path.insert(0, os.path.dirname(__file__))
from common import *

index_path = os.path.join(DOCS, "00-product", "index.md")
text = read(index_path)
indexed = {}  # repo-relative path -> (status, row text)
range_rows = []
for ln, c in table_rows(text):
    if len(c) < 5 or c[0] == "Path":
        continue
    first = c[0]
    paths = re.findall(r"`(docs/[^`]+)`", first)
    # link-only shorthand such as [`ADR-025.md`](../11-decisions/ADR-025.md)
    targets = re.findall(r"\]\(([^)]+)\)", first)
    row_paths = set(paths)
    for t in targets:
        p = os.path.normpath(os.path.join(os.path.dirname(index_path), t.split("#")[0]))
        row_paths.add(rel(p)[0:] if p.startswith(ROOT) else p)
    nums = [int(x) for x in re.findall(r"ADR-(\d{3})\.md", first)]
    if len(nums) >= 2 and " to " in first:
        a, b = min(nums), max(nums)
        range_rows.append((ln, a, b))
        for n in range(a, b + 1):
            row_paths.add("docs/11-decisions/ADR-%03d.md" % n)
    for p in row_paths:
        indexed.setdefault(p, (c[2], ln))
print("index rows with a path: %d; distinct indexed paths (ranges expanded): %d; range rows: %s" % (
    len([1 for _ in table_rows(text)]) - 1, len(indexed), range_rows))

on_disk = []
for d, _, fs in os.walk(DOCS):
    for n in fs:
        on_disk.append(rel(os.path.join(d, n)))
on_disk.sort()
print("files under docs/ (all types): %d" % len(on_disk))
import collections
print("by type: %s" % dict(collections.Counter(os.path.splitext(f)[1] or f.rsplit("/", 1)[-1] for f in on_disk)))

not_indexed = [f for f in on_disk if f not in indexed]
md_missing = [f for f in not_indexed if f.endswith(".md")]
other_missing = [f for f in not_indexed if not f.endswith(".md")]
print("Markdown files not in index: %d" % len(md_missing))
for f in md_missing:
    print("   MD    " + f)
print("non-Markdown files not in index: %d" % len(other_missing))
for f in other_missing:
    print("   OTHER " + f)
missing_on_disk = []
planned = []
for p, (st, ln) in sorted(indexed.items()):
    if not os.path.exists(os.path.join(ROOT, p.replace("/", os.sep))):
        (planned if st == "Planned" else missing_on_disk).append((p, st, ln))
print("indexed paths that do not exist: %d (of which status Planned: %d)" % (len(missing_on_disk) + len(planned), len(planned)))
for x in missing_on_disk + planned:
    print("   MISSING %s status=%s line=%d" % x)
# status agreement of indexed md rows
disagree = []
for p, (st, ln) in sorted(indexed.items()):
    f = os.path.join(ROOT, p.replace("/", os.sep))
    if p.endswith(".md") and os.path.isfile(f):
        hs = {c[0]: c[1] for _, c in table_rows("\n".join(read(f).split("\n")[:25])) if len(c) >= 2}.get("Status")
        if hs != st:
            disagree.append((p, st, hs))
print("indexed Markdown rows whose Status differs from the file header: %d" % len(disagree))
for x in disagree:
    print("   STATUS %s index=%r header=%r" % x)
print("index.md header: %s" % {c[0]: c[1] for _, c in table_rows("\n".join(text.split("\n")[:12])) if len(c) >= 2})
ok_md = not md_missing
print("RESULT every Markdown file indexed: %s (%d missing)" % ("PASS" if ok_md else "FAIL", len(md_missing)))
print("RESULT every file under docs/ indexed: %s (%d missing, %d of them non-Markdown)" % (
    "PASS" if not not_indexed else "FAIL", len(not_indexed), len(other_missing)))
print("RESULT every indexed path exists: %s (%d missing)" % ("PASS" if not missing_on_disk else "FAIL", len(missing_on_disk)))
````

#### v9_amend.py

````python
"""V9: Appendix F (requirements.md) against amendment-log.md section 2."""
import os
import re
import sys

sys.path.insert(0, os.path.dirname(__file__))
from common import *

req = read(os.path.join(SPEC, "requirements.md"))
start = req.index("## Appendix F: Amendment Log")
nxt = re.search(r"^## ", req[start + 5:], re.M)
appf = req[start: start + 5 + nxt.start()]
F, L, bad_cells = {}, {}, []
for ln, c in table_rows(appf):
    if c and re.fullmatch(r"AM-\d{2,}", c[0]):
        F[c[0]] = c
        if len(c) != 5:
            bad_cells.append(("AppendixF", c[0], len(c)))
log = read(os.path.join(DOCS, "10-validation", "amendment-log.md"))
sec = log[log.index("## 2. Entries"): log.index("## 3. Pending entries")]
for ln, c in table_rows(sec):
    if c and re.fullmatch(r"AM-\d{2,}", c[0]):
        L[c[0]] = c
        if len(c) != 6:
            bad_cells.append(("log", c[0], len(c)))
want = ["AM-%02d" % n for n in range(1, 16)]
print("Appendix F rows: %d (%s..%s); amendment-log rows: %d (%s..%s)" % (len(F), min(F), max(F), len(L), min(L), max(L)))
print("AM-01..AM-15 present in Appendix F: %s; in log: %s; cell-count defects: %s" % (
    all(w in F for w in want), all(w in L for w in want), bad_cells))
print("only in Appendix F: %s; only in log: %s" % (sorted(set(F) - set(L)), sorted(set(L) - set(F))))
plain = lambda s: re.sub(r"\s+", " ", re.sub(r"[`*]", "", s)).strip()
DATE = re.compile(r"\d{4}-\d{2}-\d{2}")


def approver_text(s):
    s = plain(s)
    s = re.sub(r"Date:\s*(not recorded|\d{4}-\d{2}-\d{2})\.?", "", s)
    s = DATE.sub("", s)
    return re.sub(r"[\s,.;:]+", " ", s).strip().lower()


def f_date(c):
    m = re.search(r"Date:\s*(not recorded|\d{4}-\d{2}-\d{2})", c[4])
    return m.group(1) if m else None


def l_date(c):
    d = plain(c[1])
    return "not recorded" if d == "date not recorded" else d.replace(" (placeholder)", " placeholder")


cnt = dict(item=0, approver=0, date=0, date_nodate=0)
differ = []
for a in want:
    f, l = F[a], L[a]
    item_ok = plain(f[1]) == plain(l[2])
    appr_ok = approver_text(f[4]) == approver_text(l[5])
    fd, ld = f_date(f), l_date(l)
    if fd == ld:
        date_state = "EQUAL"
        cnt["date"] += 1
    elif fd is None and ld.endswith("placeholder"):
        date_state = "F-HAS-NO-DATE (log: %s)" % ld
        cnt["date_nodate"] += 1
    else:
        date_state = "DIFFER"
    cnt["item"] += item_ok
    cnt["approver"] += appr_ok
    emb = DATE.findall(l[5])
    extra = (" | log approver embeds date %s that Appendix F lacks" % emb[0]) if emb and fd != emb[0] else ""
    print("%s | id=EQUAL item=%s approver=%s date=%s | F-date=%s log-date=%s%s" % (
        a, "EQUAL" if item_ok else "DIFFER", "EQUAL" if appr_ok else "DIFFER", date_state, fd, ld, extra))
    if not item_ok:
        print("      item F  : %s" % f[1])
        print("      item log: %s" % l[2])
    if not appr_ok:
        print("      approver F  : %s" % f[4])
        print("      approver log: %s" % l[5])
    if not (item_ok and appr_ok and date_state != "DIFFER"):
        differ.append(a)
chg = sum(plain(F[a][2]) == plain(L[a][3]) for a in want)
rsn = sum(plain(F[a][3]) == plain(L[a][4]) for a in want)
print("rows of 15 with identifier equal: 15; item equal: %d; approver equal (dates removed): %d; date equal: %d; date only in log as placeholder: %d" % (
    cnt["item"], cnt["approver"], cnt["date"], cnt["date_nodate"]))
print("additional columns (not required by the task): change equal %d of 15, reason equal %d of 15" % (chg, rsn))
print("rows with an item, approver or date difference: %d %s" % (len(differ), differ))
print("RESULT identifier/item/approver/date agree for all 15: %s" % ("PASS" if not differ else "FAIL (%d rows differ)" % len(differ)))
````

#### v10_backup.ps1

````powershell
# V10: backup integrity (read-only) and diff of requirements.md / design.md against the backup copies.
$bk = 'd:\Workspace\Personal Media Ecosystem-backups\20261130-152429'
$spec = 'd:\Workspace\Personal Media Ecosystem\.kiro\specs\personal-media-ecosystem'
$files = Get-ChildItem -LiteralPath $bk -Recurse -File -Force
$dirs = Get-ChildItem -LiteralPath $bk -Recurse -Directory -Force
"backup root: $bk"
"files: $($files.Count); directories: $($dirs.Count); total bytes: $(($files | Measure-Object Length -Sum).Sum)"
$maxC = ($files | Measure-Object CreationTimeUtc -Maximum).Maximum
$minC = ($files | Measure-Object CreationTimeUtc -Minimum).Minimum
$maxW = ($files | Measure-Object LastWriteTimeUtc -Maximum).Maximum
"creation time range (UTC): $($minC.ToString('o')) .. $($maxC.ToString('o'))"
"latest LastWriteTime (UTC): $($maxW.ToString('o'))"
$mod = $files | Where-Object { $_.LastWriteTimeUtc -gt $_.CreationTimeUtc }
"files with LastWriteTime later than CreationTime: $($mod.Count)"
$mod | ForEach-Object { "   MODIFIED-AFTER-CREATION $($_.FullName) created $($_.CreationTimeUtc.ToString('o')) written $($_.LastWriteTimeUtc.ToString('o'))" }
$late = $files | Where-Object { $_.LastWriteTimeUtc -gt $minC.AddMinutes(10) }
"files whose LastWriteTime is more than 10 minutes after the earliest creation time: $($late.Count)"
$ro = ($files | Where-Object { $_.IsReadOnly }).Count
"read-only files: $ro"
$agg = [System.Security.Cryptography.SHA256]::Create()
$lines = foreach ($f in ($files | Sort-Object FullName)) {
  $h = (Get-FileHash -LiteralPath $f.FullName -Algorithm SHA256).Hash
  "$h  $($f.FullName.Substring($bk.Length + 1))"
}
$manifest = ($lines -join "`n")
$mh = [BitConverter]::ToString($agg.ComputeHash([Text.Encoding]::UTF8.GetBytes($manifest))).Replace('-', '')
"manifest hash over per-file SHA-256 (informational, no earlier baseline exists): $mh"
"RESULT backup unchanged since creation: " + $(if ($mod.Count -eq 0) { 'PASS (no file modified after its creation time)' } else { 'FAIL' })
""
foreach ($n in 'requirements.md', 'design.md') {
  $a = [IO.File]::ReadAllText("$bk\.kiro\specs\personal-media-ecosystem\$n", [Text.Encoding]::UTF8) -replace "`r`n", "`n"
  $b = [IO.File]::ReadAllText("$spec\$n", [Text.Encoding]::UTF8) -replace "`r`n", "`n"
  "$n : backup lines=$(($a -split "`n").Count) current lines=$(($b -split "`n").Count); backup sha256=$((Get-FileHash "$bk\.kiro\specs\personal-media-ecosystem\$n").Hash.Substring(0,16)) current sha256=$((Get-FileHash "$spec\$n").Hash.Substring(0,16))"
}
````

#### v10_diff.py

````python
"""V10b: line diff of requirements.md and design.md against the backup copies (read-only)."""
import difflib
import os
import re

BK = r"d:\Workspace\Personal Media Ecosystem-backups\20261130-152429\.kiro\specs\personal-media-ecosystem"
CUR = r"d:\Workspace\Personal Media Ecosystem\.kiro\specs\personal-media-ecosystem"


def lines(p):
    with open(p, encoding="utf-8-sig", newline="") as f:
        return f.read().replace("\r\n", "\n").split("\n")


for n in ("requirements.md", "design.md"):
    a, b = lines(os.path.join(BK, n)), lines(os.path.join(CUR, n))
    sm = difflib.SequenceMatcher(None, a, b, autojunk=False)
    added = removed = 0
    hunks = []
    for tag, i1, i2, j1, j2 in sm.get_opcodes():
        if tag == "equal":
            continue
        removed += i2 - i1
        added += j2 - j1
        hunks.append((tag, i1, i2, j1, j2))
    print("== %s: backup %d lines, current %d lines; lines added %d, removed %d; hunks %d; identical=%s" % (
        n, len(a), len(b), added, removed, len(hunks), a == b))
    for tag, i1, i2, j1, j2 in hunks:
        print("  %s: backup lines %d-%d replaced by current lines %d-%d (removed %d, added %d)" % (
            tag, i1 + 1, i2, j1 + 1, j2, i2 - i1, j2 - j1))
        for l in a[i1:i2]:
            print("      - " + l[:140])
        for l in b[j1:j2]:
            print("      + " + (l[:140] if l else "(blank line)"))
````

## 15. Run 2 (task 21.19)

Run 1 (task 20.11) is sections 1 to 14 above. Its text is kept as written. Statements in it that describe the repository (for example "this document is not in the index") describe the state at Run 1. Run 2 is sections 15 to 19 and was made by task 21.19 on 2026-11-30 (system clock) after tasks 21.1 to 21.18. It re-runs the ten validations of Run 1 and adds four: 11 assumption count, 12 acceptance assessment tally, 13 encoding census, 14 stray and generated files. Failures are reported, not fixed. Apart from the two corrections of section 15.2 and this document, Run 2 changed nothing in the repository.

### 15.1 Method

- Environment: Windows, PowerShell, Python 3.14.6, PyYAML 6.0.3 (validations 2 and 6 only), as in Run 1. Clock 2026-11-30.
- The scripts of section 14 were extracted by a script from this document and run unchanged from a temporary folder outside the repository (`%TEMP%\mv2119`) with `python -B`. New or changed scripts are in section 19. The folder is deleted after this document is written. The scripts only read the repository.
- Scan set: the 132 Markdown files under `docs/` other than this report (133 files with it), plus `requirements.md` and `design.md`. It includes the stray file `docs/00-product/rd-05-run-liveness-proposal.md` (validation 14). Run 1 scanned 128 files. The self-check in section 18 adds this report.
- Pass condition and result words are those of section 1. New validations have their pass condition in their own section.
- Changes to scripts (section 19): `common.py` leaves this report out of the scan set (an environment variable puts it back for the self-check). `v7_headers.py` became `v7n.py` and has three changes: it reads only the first table after the title (a revision history table in the first 25 lines overwrote the Version cell of four files in a first attempt), it applies the Status rule of [CONVENTIONS](../CONVENTIONS.md) sections 3.1 and 3.2 (the value is the text before the first comma, an ADR uses the ADR vocabulary, a cell that is a placeholder in angle brackets is not tested), and it prints the count of the old strict rule for comparison.
- Two scripts print FAIL for a reason that the section of the validation explains: `v5_adr.py` counts the literal text "ADR-027" as an unresolved mention, and `v6_inv.py` lists every line with INV-031 or INV-032 and no retirement keyword as a candidate. The result in the tables is the result after that explanation.

### 15.2 Corrections applied before the run

Two defects found by the re-assessment of group K (task 21.18, checks K-06 and K-07) were corrected first. Each has one row in the [change register](./change-register.md) (type "consistency"). Nothing else was edited. Each file keeps its byte order mark state (none) and line endings (LF).

| # | File | Correction | Verified against |
|---|---|---|---|
| a | [ADR-026](../11-decisions/ADR-026.md) line 19 | Only the link anchor changed, from `#rd-02-adr-026-cryptographic-library-decision-option-a-proposed` to `#rd-02-adr-026-cryptographic-library-decided-implemented-as-proposed`. The decision text, Status, Confidence, Version and Last updated are untouched. | The heading of [reviewer-remediation-plan](./reviewer-remediation-plan.md) line 57, "RD-02 ADR-026 cryptographic library (decided, implemented as Proposed)". The anchor resolves in validation 1. |
| b | [rd-05-run-liveness-proposal](./rd-05-run-liveness-proposal.md) line 63 | Status text of the row "ADR-022, ADR-023" changed from "Accepted." to "ADR-022 Accepted, ADR-023 Proposed." (one word replaced by the two statuses, because the row names both ADRs). The rest of the row is unchanged. | ADR-023 header (Status Proposed), [ADR index](../11-decisions/README.md) row ADR-023 (Proposed), ADR-022 (Accepted in both). Validation 5 finds no mismatch. |

I did not run the link and status checks between the findings of task 21.18 and the corrections. The results below are after the corrections.

## 16. Run 2: results and comparison with Run 1

### 16.1 Summary of Run 2

| # | Validation | Result | Counts |
|---|---|---|---|
| 1 | Relative links and anchors | **PASS** | 4,411 links in 132 files. 0 unresolved files, 0 unresolved anchors, 0 absolute links. 239 links into the spec folder, 0 unresolved. |
| 2 | `invariants.yaml` against schema section 4 | **PASS** | 34 entries (28 Active, 4 Adopted, 2 Retired). 0 failed checks, 0 warnings. |
| 3 | Capacity_Model reproducibility | **PASS** | 2 runs, identical SHA-256 (`e36b86d8...1179`). `--check-doc` exit 0. Imports: `re`, `sys`. |
| 4 | Traceability completeness | **PASS** | 274 of 274 criteria have a row. 0 GAP. 3 rows pending (23.2, 23.3, 24.5). |
| 5 | ADR references and statuses | **PASS** (2 non-reference mentions listed) | 26 of 26 ADR files. 2,012 of 2,014 mentions resolve. 26 of 26 header statuses in the ADR vocabulary of CONVENTIONS 3.1 and equal to the index row. 0 prose status claims that disagree. |
| 6 | Invariant references | **PASS** (after classification) | 1,964 mentions, 0 unknown. 158 mentions of INV-031 or INV-032: 0 live rules, 0 stale labels, 158 retirement, merge or descriptive mentions. |
| 7 | Header checks | **FAIL** | 131 of 132 files have the five fields (the stray file has no header). 1 Status value outside the vocabulary. 28 files with a byte order mark. date-audit disagrees with 33 current headers and omits 4 files. |
| 8 | Index completeness | **FAIL** | 1 Markdown file not indexed (the stray file). 13 files of all types not indexed. 0 indexed paths missing. 1 Status cell differs from its header in form only (the ADR-TEMPLATE placeholder in a code span). |
| 9 | Appendix F against the amendment log | **PASS** (5 rows have no date in Appendix F) | 15 of 15 identifiers, items and approvers agree. Dates agree for 10 rows. |
| 10 | Backup integrity and diff | **PASS** | 132 backup files, 0 modified after creation. requirements.md +12 and design.md +2 lines, 0 removed, each line approved and recorded. |
| 11 | Assumption count | **PASS** | 263 Assumptions, 263 unique identifiers, equal to the 263 stated in the log. High 3, Medium 71, Low 189. 28 schemes. |
| 12 | Acceptance assessment tally | **PASS** for coverage (tally is a finding) | 128 of 128 checks, each file covers exactly its checks. 85 PASS, 13 FAIL, 23 PENDING, 7 BLOCKED. |
| 13 | Encoding census | **FAIL** | 132 files: 28 with a byte order mark, 8 with CRLF (2 only CRLF, 6 mixed). 8 files changed encoding state since the backup. |
| 14 | Stray and generated files | **FAIL** | 1 stray Markdown file, 1 generated folder with 1 `.pyc` file. |

Result tally: 10 PASS (1 to 6, 9 to 12, of which 5 and 9 carry a qualifier), 4 FAIL (7, 8, 13, 14). Run 1 had 4 PASS, 1 PASS with a qualifier and 5 FAIL out of 10.

### 16.2 Side by side comparison

| # | Validation | Run 1 (task 20.11) result and counts | Run 2 (task 21.19) result and counts | What changed and why |
|---|---|---|---|---|
| 1 | Links and anchors | FAIL. 3,783 links in 128 files. 2 unresolved files (ADR-TEMPLATE placeholders), 0 anchors. 228 spec links (225 requirements, 3 design). | PASS. 4,411 links in 132 files. 0 unresolved files, 0 anchors, 0 absolute. 239 spec links (235 requirements, 4 design). | The two template placeholders are code spans since task 21.13. The one anchor failure that the K-07 re-assessment found (ADR-026 to the renamed RD-02 heading) was corrected for this run (15.2 a). Links grew with new documents. The spec links to `design.md` grew from 3 to 4 and still go beyond CONVENTIONS section 4 (observation, not counted). |
| 2 | invariants.yaml | PASS. 34 entries, 0 failed, 0 warnings. | PASS. Same counts. | No change. |
| 3 | Capacity_Model | PASS. 28,595 bytes, SHA-256 `e36b86d8...1179`, script 36,055 bytes. | PASS. Same bytes, same hashes, same imports. | No change. The model, the script and the document did not change. |
| 4 | Traceability | PASS. 274 of 274, 3 pending rows. | PASS. Same. | No change. The three pending rows are process criteria (23.2, 23.3, 24.5) and stay pending. |
| 5 | ADR references and statuses | PASS with qualifier. 1,743 of 1,745 mentions resolve. 26 of 26 statuses in the ADR set. All 26 outside the CONVENTIONS set. The index showed `Draft` for ADR rows (28 mismatches in validation 8). | PASS with qualifier. 2,012 of 2,014 mentions resolve (the 2 others are the text "ADR-027"). 26 of 26 statuses in the vocabulary of CONVENTIONS 3.1 (13 Proposed, 13 Accepted). 26 of 26 equal to the ADR index and to the documentation index. 49 prose statements "ADR-nnn <status>" checked, 0 disagree (2 name a future Accepted state as an exit criterion). | The vocabulary difference (K-10) is resolved by CONVENTIONS 0.3.0 section 3.1. The documentation index now copies the ADR status (task 21.13). The prose status error found by K-06 (ADR-023 Accepted in rd-05-run-liveness-proposal) was corrected for this run (15.2 b). |
| 6 | Invariant references | FAIL. 1,778 mentions, 0 unknown. INV-031 or INV-032 as a live rule at 10 places, stale label or link at 4. | PASS after classification. 1,964 mentions, 0 unknown. 158 mentions in 21 files: 145 with a retirement keyword, 13 without. 0 live rules, 0 stale labels. | Task 21.11 (change register) removed the citations from deletion-lifecycle-and-purge, replication-integrity-health, backup-architecture, the runbooks overview, node-trust, engineering-rules and ADR-018. The 13 mentions without a keyword are all descriptive (section 17.6). The script line "RESULT ... FAIL (13 candidates)" is the list, not the classification. |
| 7 | Headers | FAIL. 128 files, 128 with five fields. 4 format defects in 2 files. 32 Status values outside the set. date-audit: 2 reclassified, 11 not audited. 30 BOM. | FAIL. 132 files, 131 with five fields. 0 format defects in files with a header. 1 Status value outside the vocabulary. date-audit: 33 rows differ, 4 files not audited. 28 BOM. | Sections 3.1 and 3.2 of CONVENTIONS (task 21.13) made the ADR statuses (26) and the qualified Status values valid and exempted template placeholders. The Title of rd-05-run-liveness-proposal now equals its heading. The remaining Status defect is the fifth RD-05 document, whose qualifier is not separated by a comma. The stray file adds the missing header. 23 headers that date-audit lists as future dates and 10 listed as placeholders now carry 2026-11-30. date-audit was not updated, so it disagrees. |
| 8 | Index | FAIL. 10 Markdown files not indexed. 22 files of all types not indexed. 28 Status cells differ. 0 missing paths. | FAIL. 1 Markdown file not indexed (stray). 13 files of all types not indexed (11 `.gitkeep`, 1 `.pyc`, the stray). 1 Status cell differs in form only. 0 missing paths. | Task 21.13 indexed the 10 files, replaced the ADR range row by 26 rows with their own status and aligned the other cells. The only Markdown file left out is the stray file, which is not a Blueprint document. `.gitkeep` and `.pyc` files stay outside the index (whether they belong there is open, section 10). |
| 9 | Appendix F against the log | FAIL. 15 of 15 identifiers and approvers. 13 of 15 items (AM-14, AM-15 differ). 10 of 15 dates. | PASS (qualifier). 15 of 15 identifiers, items and approvers. Change cells equal 13 of 15, reason cells 15 of 15. 10 of 15 dates. | Task 21.12 added "D-01a" and "D-03a" to the AM-14 and AM-15 items in Appendix F. AM-01 to AM-05 still have no date in Appendix F (the log holds the placeholder 2025-01-01). Two change cells (AM-06, AM-07) still differ by one added sentence. |
| 10 | Backup | PASS. 132 files, 0 modified. requirements.md +12 lines, design.md +2, 0 removed. | PASS. Same backup, same manifest hash. requirements.md +12 lines (2 hunks), design.md +2 (1 hunk), 0 removed. | The line counts are equal to Run 1, but the SHA-256 of requirements.md changed (`1B3AA24A...` to `0DFEA002...`) because task 21.12 edited the text of five added rows (AM-06, AM-07, AM-08, AM-14, AM-15). design.md is byte-identical to Run 1 (`CE703CDF...`). |
| 11 | Assumption count | Not run. The count differed between documents (221, 226, 224). | PASS. 263 (High 3, Medium 71, Low 189). | New. Task 21.12 fixed the counting method (section 1.3 of the log) and registered 37 rows of the RD-05 documents. |
| 12 | Acceptance tally | Not run. The five files had the task 20 results only. | 128 of 128 checks. 85 PASS, 13 FAIL, 23 PENDING, 7 BLOCKED. The task 20 results in the same files are 77 PASS, 23 FAIL, 21 PENDING, 7 BLOCKED. | New. 14 results changed (section 17.12). |
| 13 | Encoding census | Not run. Run 1 counted 30 files with a BOM in validation 7 only. | 28 of 132 files with a BOM. 8 with CRLF. 8 files changed state since the backup. | New. See section 17.13. |
| 14 | Stray and generated files | Not run. Run 1 noted the `.pyc` file in validation 8. | 1 stray Markdown file. 1 `__pycache__` folder with 1 `.pyc` file (unchanged since 15:43 on 2026-11-30). | New. See section 17.14. |

## 17. Run 2: details

### 17.1 Validation 1: links and anchors

Command: `python -B v1_links.py`. Raw output:

```text
markdown files scanned: 132
relative links checked (outside fences and code spans): 4411
external links (scheme:) not checked: 0
links from docs into .kiro/specs: 239
   by spec file: {'requirements.md': 235, 'design.md': 4}
absolute-path links: 0
unresolved file targets in docs: 0
unresolved anchors in docs: 0
unresolved links into spec folder (file or anchor): 0
RESULT: PASS (0 unresolved or absolute)
```

### 17.2 Validation 2: invariants.yaml

Command: `python -B v2_yaml.py`. Result: 34 entries, status counts `{'Active': 28, 'Adopted': 4, 'Retired': 2}`, 31 requirements and 274 criteria, 32 FF rows, 15 amendment identifiers, 26 ADR files, 25 ER identifiers, 30 design Properties, INV-031 and INV-032 merge targets OK, warnings 0, failed checks 0, RESULT PASS. The output is line for line the output of Run 1.

### 17.3 Validation 3: Capacity_Model

Command: `python -B v3_capacity.py`. Result: both runs exit 0, 28,595 bytes, 401 lines, SHA-256 `e36b86d804ce9964a5bfc359f4df108261af2991f553da324537fab33b021179`, stderr 0 bytes. Section hashes: inputs `3643ad88...`, results `7a19cbae...`, assumptions `83f11b46...`. `--check-doc` exit 0, "document matches the model". Imports `['re', 'sys']`, no non-standard-library import. Script 36,055 bytes, SHA-256 `adccdfba151ad944841d17448d8ce104813aa3ffae03bd15aa6d0b249f0cab0e`, as in Run 1. RESULT PASS.

### 17.4 Validation 4: traceability

Command: `python -B v4_trace.py`. Result: 31 requirements, 274 criteria, 274 matrix rows, 0 without a row, 0 rows without a criterion, 0 duplicates, 0 GAP, 0 empty cells, 3 pending (23.2 line 427, 23.3 line 428, 24.5 line 442). RESULT PASS.

### 17.5 Validation 5: ADR references and statuses

Commands: `python -B v5_adr.py` and `python -B v5b_claims.py`. Raw output (shortened):

```text
ADR files on disk: 26 (ADR-001 .. ADR-026)
ADR-nnn mentions in docs/**/*.md: 2014, distinct ids 27
mentions that do not resolve to a file: 2
  docs/10-validation/acceptance-assessment/group-I-J-K.md:162 ADR-027 (K-06 row text)
  docs/11-decisions/README.md:24 ADR-027 (next free number)
ADR header Status counts: {'Proposed': 13, 'Accepted': 13}
headers outside {Proposed, Accepted, Superseded}: 0
README section 4 rows: 26; header status vs README row mismatches: 0
CONVENTIONS.md mentions 'Proposed': True, 'Accepted': True
index.md ADR rows: 26 rows, each status equal to the header (ADR-TEMPLATE shows the placeholder in a code span)
ADRs with Supersedes/Superseded by other than None: {}
direct 'ADR-nnn <status word>' statements: 49 mismatches: 2 (both name a future state, see below)
```

Result: **PASS** with a qualifier.

| Sub-check | Result | Count |
|---|---|---|
| ADR-001 to ADR-026 exist | PASS | 26 of 26 |
| Every ADR-nnn mention resolves | PASS for references | 2,012 of 2,014. The 2 others are the text "ADR-027" (README line 24, group-I-J-K line 162). |
| Header Status in {Proposed, Accepted, Superseded} (CONVENTIONS 3.1) | PASS | 26 of 26 (13 Proposed, 13 Accepted) |
| Header equals ADR index row and documentation index row | PASS | 26 of 26 each. README states 13 Accepted and 13 Proposed. |
| Supersession fields | PASS | All 26 say None. |
| Prose statements of an ADR status | PASS | 49 statements, 0 misstate a status. The 2 pattern hits are "ADR-026 Accepted" as an exit criterion in [reviewer-remediation-plan](./reviewer-remediation-plan.md) line 221 (D-11) and [risk-disposition](./risk-disposition.md) line 423. ADR-026 is Proposed and neither line says otherwise. |

The ADR-023 statement of [rd-05-run-liveness-proposal](./rd-05-run-liveness-proposal.md) line 63 now reads "ADR-022 Accepted, ADR-023 Proposed" (15.2 b). Pattern search finds status statements that name the ADR and the status word within a few characters. It does not read prose in other forms.

### 17.6 Validation 6: Invariant references

Commands: `python -B v6_inv.py` and `python -B v6b_context.py`. Raw output (shortened):

```text
invariants.yaml ids: 34 ({'Active': 28, 'Adopted': 4, 'Retired': 2})
INV-nnn mentions in docs: 1964; distinct 34
mentions with no entry in invariants.yaml: 0
identifiers in yaml never mentioned outside yaml: []
mentions of INV-031 or INV-032: 158 in 21 files
keyword-classified retirement or merge notes: 145
NOT matching a retirement keyword on the same line (candidates for live use): 13
RESULT (references resolve): PASS
RESULT (no retired id used as a live rule): FAIL (13 candidates, see review)
```

Classification of the 158 mentions (read by me, line by line, where stated):

| Group | Mentions | Classification |
|---|---|---|
| Outside `docs/10-validation` (domain-model 3, glossary 2, fitness-functions 2, invariant-catalog 8, failover 1, and 6 in the stray file) plus [reviewer-decisions](./reviewer-decisions.md) 2 and [scenario-catalog](./scenario-catalog.md) 1. Every one read in its context (`v6b_context.py`, 25 mentions). | 25 | Retirement or merge notes (22), history of the DD-03 decision request (2, reviewer-decisions lines 57 and 59), a merge pointer "INV-014 (with the INV-032 interpretation note)" (1, scenario-catalog line 69). 0 live rules. The 6 in the stray file are the old plan text (validation 14). |
| Other validation reports and assessments, with a retirement keyword | 122 | Classified by the keyword (retire, merge, AM-06, AM-07, formerly and similar). Not read one by one. |
| Other validation reports and assessments, without a keyword | 11 | group-C-D lines 70 and 100 (6 mentions), group-E-F line 121 (2), group-G-H line 69 (1), group-I-J-K line 214 (2). Each is a description of a fix ("No row cites INV-031 or INV-032", "citations were fixed", "INV-032 removed"). 0 live rules. |

No document cites INV-031 or INV-032 as a rule, as a linked Invariant or as a "candidate" any more. The ten live uses and four stale labels of Run 1 (deletion-lifecycle-and-purge, replication-integrity-health, backup-architecture, runbooks overview, node-trust, engineering-rules, ADR-018) no longer appear. The mention counts of 122 and 11 add to 133, which with the 25 above gives 158.

### 17.7 Validation 7: headers

Command: `python -B v7n.py`. Raw output (the BOM list and the date-audit rows are summarized):

```text
Markdown files: 132
old rule (strict CONVENTIONS set, no 3.1/3.2): 33 outside
files with all five fields in order: 131 of 132
DEFECT missing field(s): Title,Status,Version,Last updated,Linked requirements   1
      docs/00-product/rd-05-run-liveness-proposal.md
DEFECT Status outside CONVENTIONS set       1
      docs/10-validation/rd-05-run-liveness-proposal.md ('Draft proposal for Reviewer decision. **Nothing in this document is adopted.**')
files starting with a UTF-8 byte order mark: 28
Last updated census: {'2025-01-01': 7, '2026-11-30': 116, '2026-12-01': 2, '2026-12-03': 3, '2026-12-04': 2, '<YYYY-MM-DD>': 1, None: 1}
class census: {'actual date': 116, 'template token / other': 2, 'placeholder': 7, 'unverified future date': 7}
rows in date-audit.md section 4: 129
Markdown files not listed in date-audit: 4
audit rows whose header date or class differs now: 33
actual-date headers that differ from file modification date: 0
```

Results:

| Sub-check | Result | Count |
|---|---|---|
| Five fields present and in order | **FAIL** | 131 of 132. The stray file has no header (validation 14). |
| Title equals heading, Version format, date format, Linked requirements not empty | **PASS** | 0 defects in the 131 files with a header (the ADR-TEMPLATE placeholders are exempt under CONVENTIONS 3.1). |
| Status value in the vocabulary (CONVENTIONS 3, 3.1, 3.2) | **FAIL** | 1 of 131. [rd-05-run-liveness-proposal](./rd-05-run-liveness-proposal.md) says "Draft proposal for Reviewer decision. ...", which has no comma, so the value before the first comma is not in the set. The four other RD-05 documents use the comma form. Under the strict Run 1 rule 33 files are outside the set (26 ADR, 1 template, 6 qualified). |
| Date classes agree with date-audit | **FAIL** | 33 of 129 rows differ (23 listed as unverified future dates and 10 listed as the placeholder 2025-01-01 now have the header date 2026-11-30). 4 files are not in the table: the stray file, [change-register](./change-register.md), [cleanup-scope-proposal](./cleanup-scope-proposal.md) and [rd-05-g1-clarified-guard](./rd-05-g1-clarified-guard.md). The row for this report has no file only because the run leaves this report out. |
| Actual-date headers equal the modification date | **PASS** | 116 of 116 |
| Unverified dates remaining | Reported | 7 placeholders (2025-01-01) and 7 future dates (2026-12-01: 2, 2026-12-03: 3, 2026-12-04: 2) |
| No byte order mark | **FAIL** | 28 files (validation 13) |

The Run 1 comparison: Run 1 found 28 future dates and 17 placeholders. The change is the result of edits to 33 files that set the date to the edit date (CONVENTIONS section 5). The 33 files are not re-audited in [date-audit](./date-audit.md), which this task does not edit.

### 17.8 Validation 8: index

Command: `python -B v8_index.py`. Raw output (shortened):

```text
index rows with a path: 140; distinct indexed paths: 134; range rows: []
files under docs/ (all types): 147
by type: {'.gitkeep': 11, '.md': 133, '.yaml': 1, '.pyc': 1, '.py': 1}
Markdown files not in index: 1
   MD    docs/00-product/rd-05-run-liveness-proposal.md
non-Markdown files not in index: 12 (11 .gitkeep and docs/10-validation/__pycache__/capacity_model.cpython-314.pyc)
indexed paths that do not exist: 0
indexed Markdown rows whose Status differs from the file header: 1
   STATUS docs/11-decisions/ADR-TEMPLATE.md index='`<Proposed / Accepted / Superseded>`' header='<Proposed / Accepted / Superseded>'
RESULT every Markdown file indexed: FAIL (1 missing)
RESULT every file under docs/ indexed: FAIL (13 missing, 12 of them non-Markdown)
RESULT every indexed path exists: PASS (0 missing)
```

Results: every Markdown file indexed **FAIL** (1 of 133 missing, the stray file). Every file under `docs/` indexed **FAIL** (13 of 147 missing). Every indexed path exists **PASS** (0 of 134). Status cells equal headers **PASS in substance** (the one listed difference is the backticks around the template placeholder, which CONVENTIONS 3.1 requires so that it is not a link). The 147 files include this report, which has an index row.

### 17.9 Validation 9: Appendix F and the log

Command: `python -B v9_amend.py`. Result: 15 rows on both sides, no identifier on one side only, identifier equal 15, item equal 15, approver equal (dates removed) 15, date equal 10, date only in the log as the placeholder 5 (AM-01 to AM-05), change cells equal 13 of 15, reason cells equal 15 of 15, 0 rows with an item, approver or date difference. AM-06 to AM-08: both sides say "date not recorded", the log approver cell embeds 2026-12-01 (AM-11). AM-14 and AM-15 items now carry "(RD-01, D-01a)" and "(RD-03, D-03a)" on both sides. Result **PASS**. The strict statement "dates equal in 10 of 15" is as in Run 1.

### 17.10 Validation 10: backup integrity and diff

Commands: `powershell -NoProfile -File v10_backup.ps1` and `python -B v10_diff.py`. Raw output:

```text
backup root: d:\Workspace\Personal Media Ecosystem-backups\20261130-152429
files: 132; directories: 18; total bytes: 2565261
files with LastWriteTime later than CreationTime: 0
read-only files: 0
manifest hash over per-file SHA-256: 3DF8C2EF2A1391417689675FB4C467B45DBEAFAD41053625430B868FA411709E
RESULT backup unchanged since creation: PASS
requirements.md : backup lines=769 current lines=781; backup sha256=E152A38D1C823809 current sha256=0DFEA002E3CC2582
design.md : backup lines=1065 current lines=1067; backup sha256=4DD1BD50B1E36631 current sha256=CE703CDFAAA4F2E7
== requirements.md: lines added 12, removed 0; hunks 2
  insert at current lines 663-664 (2 lines: the Appendix C disposition line and a blank line)
  insert at current lines 724-733 (10 lines: Appendix F rows AM-06 to AM-15)
== design.md: lines added 2, removed 0; hunks 1
  insert at current lines 947-948 (2 lines: the AM-14 "Superseded entry" note and a blank line)
```

Result **PASS**. The backup manifest hash equals the Run 1 value, so the backup did not change between the runs. The differing lines are exactly the approved ones:

| Added lines | Authority |
|---|---|
| requirements.md 663 and 664 (disposition of the proposed candidates, blank line) | [reviewer-remediation-plan](./reviewer-remediation-plan.md) K-13, change register 21.12 |
| requirements.md 724 to 726 (AM-06, AM-07, AM-08) | Reviewer confirmation AM-11 (DD-03), [amendment-log](./amendment-log.md), change register 21.12 |
| requirements.md 727 to 731 (AM-09 to AM-13) | Reviewer decisions DD-01, DD-02, DD-03, DD-04, DD-05 (task 17.4) |
| requirements.md 732 and 733 (AM-14, AM-15) | RD-01 (D-01a) and RD-03 (D-03a), task 19.1, text aligned by 21.12 |
| design.md 947 and 948 (AM-14 note, blank line) | AM-14, task 19.1 |

The Appendix F rows equal the log (validation 9), which is the machine check that the text of each added row matches an amendment record. The diff cannot show who approved an edit or when. The limit stated in section 12 stands: LastWriteTime can be reset, and approvals are recorded only in the log and the decision records (row 23.3 of the traceability matrix).

### 17.11 Validation 11: assumption count (new)

Pass condition: the total of the method in [assumptions-log](./assumptions-log.md) section 1.3 is computed from section 2 of the log, has no duplicate identifier, and equals the total stated in section 1.2 and 1.3 of the log. Command: `python -B v11_assump.py` (the script of section 1.3 plus a count per scheme). Raw output:

```text
TOTAL 263 {'Medium': 71, 'Low': 189, 'High': 3}
{'A-101..119': 19, 'A-131..144': 14, 'A-F': 6, 'A-C': 5, 'A-L': 3, 'A-B': 9, 'A-R': 5, 'A-VP': 9, 'A-D': 10, 'A-I': 5, 'A-K': 9, 'A-N': 9, 'A-V': 10, 'TM-A': 4, 'A-A': 14, 'MA': 9, 'A-CM': 30, 'A-SB': 10, 'A-DT': 9, 'A-RM': 8, 'A-RT': 7, 'A-RP': 9, 'A-MVP': 4, 'A-ADR': 11, 'A-ADR26': 5, 'A-CG': 5, 'A-LV': 15, 'PE': 10}
stated total in section 1.2: ['263']
```

Result **PASS**. 263 Assumptions, 263 unique identifiers, equal to the stated 263 (High 3, Medium 71, Low 189). The 28 scheme counts add to 263 and equal the per-family table of section 1.3 of the log. The count of 263 replaces the 221, 226 and 224 found in earlier documents.

### 17.12 Validation 12: acceptance assessment tally (new)

Pass condition: every one of the 128 checks of [acceptance-groups](./acceptance-groups.md) has exactly one row with a result in the "Current result" column of the file for its group, no row exists for another check, and each result starts with PASS, FAIL, PENDING or BLOCKED. The tally is reported, not judged. Command: `python -B v12_tally.py`. Raw output (shortened):

```text
acceptance-groups.md: 128 check rows; per group {'A': 13, 'B': 12, 'C': 10, 'D': 11, 'E': 14, 'F': 10, 'G': 12, 'H': 10, 'I': 10, 'J': 13, 'K': 13}
group-A-B.md: expected 25 found 25 unique; missing [] extra [] dup []
group-C-D.md: expected 21 found 21 unique; missing [] extra [] dup []
group-E-F.md: expected 24 found 24 unique; missing [] extra [] dup []
group-G-H.md: expected 22 found 22 unique; missing [] extra [] dup []
group-I-J-K.md: expected 36 found 36 unique; missing [] extra [] dup []
TOTAL checks found: 128 unique 128 ; expected ids all covered: True
current  tally {'PASS': 85, 'PENDING': 23, 'FAIL': 13, 'BLOCKED': 7}
previous tally {'PASS': 77, 'PENDING': 21, 'FAIL': 23, 'BLOCKED': 7}
```

Result **PASS** for coverage: 128 of 128, each file has exactly its checks.

| File | Checks | PASS (task 20 / now) | FAIL | PENDING | BLOCKED-RD-05 |
|---|---|---|---|---|---|
| group-A-B | 25 | 16 / 18 | 4 / 1 | 5 / 6 | 0 / 0 |
| group-C-D | 21 | 13 / 14 | 3 / 2 | 3 / 3 | 2 / 2 |
| group-E-F | 24 | 17 / 18 | 3 / 1 | 4 / 5 | 0 / 0 |
| group-G-H | 22 | 15 / 16 | 1 / 0 | 3 / 3 | 3 / 3 |
| group-I-J-K | 36 | 16 / 19 | 12 / 9 | 6 / 6 | 2 / 2 |
| **Total** | **128** | **77 / 85** | **23 / 13** | **21 / 23** | **7 / 7** |

By group now (PASS / FAIL / PENDING / BLOCKED): A 9/0/4/0, B 9/1/2/0, C 5/2/2/1, D 9/0/1/1, E 11/0/3/0, F 7/1/2/0, G 7/0/2/3, H 9/0/1/0, I 8/1/0/1, J 6/4/3/0, K 5/4/3/1. The groups add to 128.

Changes of result since task 20 (14 checks): FAIL to PASS A-09, B-04, B-06, D-06, G-07, I-08, K-05, K-11, K-13 (9). FAIL to PENDING E-03, F-01 (2). PENDING to PASS F-05 (1). PASS to PENDING B-10 (1). PASS to FAIL K-06 (1). The other 114 results are unchanged.

The tally reads the files as they are. Two results in group-I-J-K are mechanically outdated by the corrections of 15.2: K-06 (ADR-023 status, validation 5 now passes) and K-07 (one anchor, validation 1 now passes). This task does not edit the assessment files. Task 21.20 synchronizes them. The basis of every row is agent inspection, and none is Reviewer-approved.

**Addendum (task 21.20, 2026-11-30):** task 21.20 rechecked K-06 and K-07 by agent inspection and changed both rows in [group-I-J-K](./acceptance-assessment/group-I-J-K.md) (version 0.2.1) from FAIL to PASS. The final acceptance tally for the repository state of 2026-11-30 is **PASS 87, FAIL 11, PENDING 23, BLOCKED-RD-05 7** (128 checks). The validation 12 output above, which shows 85 PASS and 13 FAIL, describes the state before those two corrections.

### 17.13 Validation 13: encoding census (new)

Pass condition: no Markdown file under `docs/` has a different byte order mark or line-ending state than its copy in the backup (a changed state is listed, whatever the cause). Command: `python -B v13_enc.py`. A file is "CRLF only" when it has no bare LF, "mixed" when it has both CRLF and bare LF. Raw output (shortened):

```text
Markdown files: current docs/ 133 (132 excluding mechanical-validation.md); backup docs/ 114
current (excl. mechanical-validation.md): files 132; BOM 28; pure CRLF 2; mixed 6; any CRLF 8; BOM-free pure LF 99
backup: files 114; BOM 29; pure CRLF 0; mixed 7; any CRLF 7; BOM-free pure LF 83
mechanical-validation.md (run 1 version): (BOM,CRLFonly,mixed)= (False, False, False)
requirements.md current (False, False, False) backup (False, False, False)
design.md current (False, False, False) backup (False, False, False)
tasks.md current (True, False, False) backup (False, False, False)
new since backup: 18; state changed since backup: 8
```

| Measure | Backup (114 files) | Now (132 files, without this report) |
|---|---|---|
| With a byte order mark | 29 | 28 |
| CRLF only | 0 | 2 |
| Mixed CRLF and LF | 7 | 6 |
| Any CRLF | 7 | 8 |
| LF only, no BOM | 83 | 99 |

Result **FAIL**: 8 files changed state since the backup (all present in both):

| File | Backup | Now |
|---|---|---|
| `00-product/index.md` | no BOM, mixed | BOM, CRLF only |
| `07-backup-recovery/runbooks/00-overview.md` | BOM, LF | no BOM, LF |
| `08-security/node-trust.md` | BOM, mixed | no BOM, mixed |
| `10-validation/assumptions-log.md` | BOM, mixed | BOM, LF |
| `10-validation/final-report.md` | no BOM, mixed | no BOM, LF |
| `10-validation/unverified-claims-index.md` | BOM, mixed | BOM, CRLF only |
| `CONVENTIONS.md` | no BOM, LF | no BOM, mixed |
| `requirements-review.md` | BOM, mixed | no BOM, mixed |

Of the 18 files that are new since the backup, 1 has a BOM (reviewer-remediation-plan) and 2 have CRLF (the stray file, mixed; [change-register](./change-register.md), mixed, whose last rows I appended in CRLF, the style of its last line). The 65 of 114 files that are in both and differ in bytes include these 8. The change register rows of tasks 21.10 to 21.13 say "BOM and CRLF kept" or "unchanged" for some of these files, relative to the file as the task found it, so the change from the backup state happened earlier or was not recorded. This census does not say which task did it. The spec files: `requirements.md` and `design.md` have the same state as in the backup. `tasks.md` has a BOM now and had none in the backup (observation, outside `docs/`). Rendering is not affected by a BOM or by line endings, and a header parser that expects `# ` at byte 0 fails on a BOM (as stated in Run 1).

### 17.14 Validation 14: stray and generated files (new)

Pass condition: every Markdown file under `docs/` is in the index and has the five-field header (is a Blueprint document), and no generated file exists. Commands: `python -B v14_stray.py`, plus the results of validation 8. Raw output:

```text
stray              bytes=51989 lines=530 sha256=799c6ab71e57e656 bom=False crlf=9
backup tasks.md    bytes=33079 lines=386 sha256=965eb64f16bf07dd bom=False crlf=0
current tasks.md   bytes=51984 lines=531 sha256=5223320e8950344b bom=True crlf=0
stray vs backup tasks.md : identical= False ratio=0.8410 ; lines only in backup tasks.md 1 ; lines only in stray 145
stray vs current tasks.md : identical= False ratio=0.9614 ; lines only in current tasks.md 21 ; lines only in stray 20
first lines of stray: ['# Implementation Plan: Personal Media Ecosystem Architecture Blueprint', '']
no header table: docs\00-product\rd-05-run-liveness-proposal.md
generated: docs\10-validation\__pycache__
generated: docs\10-validation\__pycache__\capacity_model.cpython-314.pyc
```

Result **FAIL**.

- **Stray Markdown file.** `docs/00-product/rd-05-run-liveness-proposal.md` is the only Markdown file that is not in the index and has no header. It is not a Blueprint document. It is a copy of `tasks.md`, which confirms the statement that it is a misplaced copy of an older `tasks.md`, with one correction: it is not a copy of the backup. The backup `tasks.md` has 386 lines and ends before the task 21 list. The stray file has 530 lines (the task 21 list is in it), so it is a later version. Against the current `tasks.md` it differs only in the task states: 21.1 to 21.20 are `[ ]` in the stray file and `[x]`, `[-]` or `[~]` now (20 lines), plus one trailing empty line. It was therefore taken after task 21 was added to the plan and before task 21.1 was done. It has 9 CRLF line endings and no BOM. The 6 mentions of INV-031 and INV-032 and the ADR-TEMPLATE token that validations 5 and 6 find in it come from that plan text. [cleanup-scope-proposal](./cleanup-scope-proposal.md) section 2.3 and finding F-22 of group-I-J-K already list it. It is not deleted or moved by this task.
- **Other files outside the index.** 11 `.gitkeep` files (empty-directory markers) and the generated file below. `invariants.yaml` and `capacity_model.py` are indexed.
- **Generated files.** `docs/10-validation/__pycache__/capacity_model.cpython-314.pyc` (46,752 bytes, written at 15:43:22 on 2026-11-30). It is the file that Run 1 found. Task 21.19 did not create it (all runs used `python -B`) and did not delete it. No other `__pycache__` folder, `.pyc` or `.pyo` file exists in the workspace.

## 18. Run 2: repository state after the run

| Check | Result |
|---|---|
| Scripts and output files | Written to `%TEMP%\mv2119` only. The folder is deleted after this document is written. |
| Files changed in the repository | Four: [ADR-026](../11-decisions/ADR-026.md) (anchor, 15.2 a), [rd-05-run-liveness-proposal](./rd-05-run-liveness-proposal.md) (status words, 15.2 b), [change-register](./change-register.md) (two rows appended), this document (0.1.0 to 0.2.0). Nothing under `.kiro/` or in the backup folder was touched. |
| Bytecode | All runs used `python -B`. The one `.pyc` file pre-dates this task and was not touched. |
| Encoding of the edited files | ADR-026 and rd-05-run-liveness-proposal: no BOM, LF, bytes outside the edited text unchanged. change-register: no BOM, rows appended with CRLF as in its last line. This document: no BOM, LF. |

Self-check (validations 1, 5, 7 and 8 re-run with this document in the scan set): see the line below.

Self-check (validations 1, 2, 4, 5, 6, 7 and 8 re-run on the 133 files with this document present): 4,488 links, 0 unresolved files, 0 unresolved anchors, 0 unresolved spec links (validation 1 stays PASS). Validations 2 and 4 are unchanged. Validation 7: still 132 of 133 files with the five fields (this document has them, no BOM, date 2026-11-30, Version 0.2.0), still 1 Status defect, 28 BOM files, 117 actual dates, 4 files not in date-audit, 33 rows that differ. Validation 8: still 1 Markdown file not indexed (the stray file) and this document is indexed. Validation 5: the document's own text adds 10 mentions of the text "ADR-027" (12 unresolved mentions instead of 2), all of them quotations of the next-free-number rule, and no status mismatch. Validation 6: this document quotes INV-031 and INV-032 in its descriptions of Run 1 and Run 2 and in script listings, which adds 94 mentions (252 in 22 files), all of them descriptions of retired identifiers and none a rule. The results of sections 16 and 17 are the results of the 132-file run and are not changed by this self-check.

## 19. Run 2: scripts

All scripts of section 14 were run unchanged except as stated here. `common.py` has one changed line in `md_files` (the environment variable `MV_SELF` includes this report in the scan set, used only for the self-check):

```text
-            if n.endswith(".md"):
+            if n.endswith(".md") and (n != "mechanical-validation.md" or os.environ.get("MV_SELF")):
```

#### v5b_claims.py

````python
"""V5b: statements of the form 'ADR-nnn <Accepted|Proposed>' in prose against the ADR header Status (read-only)."""
import re, os, sys
sys.path.insert(0, os.path.dirname(__file__))
from common import *
st = {}
for n in range(1, 27):
    t = read(os.path.join(DOCS, "11-decisions", "ADR-%03d.md" % n))
    st["ADR-%03d" % n] = re.search(r"\| Status \| (\w+)", t).group(1)
bad = []; tot = 0
for f in md_files():
    for ln, line in enumerate(read(f).split("\n"), 1):
        for m in re.finditer(r"\b(ADR-\d{3})\b(?:\]\([^)]*\))?[`*]*[ :(,=-]{1,4}(?:status |Status )?[`*]*(Accepted|Proposed)\b", line):
            tot += 1
            if st[m.group(1)] != m.group(2):
                bad.append((rel(f), ln, m.group(1), m.group(2), st[m.group(1)], line.strip()[:120]))
print("direct 'ADR-nnn <status word>' statements:", tot, "mismatches:", len(bad))
for b in bad:
    print(b)
````

#### v6b_context.py

````python
"""V6b: every mention of INV-031 or INV-032 outside docs/10-validation (plus reviewer-decisions and scenario-catalog) with context, for manual classification."""
import re, os, sys
sys.path.insert(0, os.path.dirname(__file__))
from common import *
for f in md_files():
    r = rel(f)
    if '/10-validation/' in r and 'scenario' not in r and 'reviewer-decisions' not in r:
        continue
    for ln, line in enumerate(read(f).split("\n"), 1):
        for m in re.finditer(r"\bINV-03[12]\b", line):
            print("%s:%d %s | ...%s" % (r.replace('docs/', ''), ln, m.group(0), line[max(0, m.start() - 90):m.end() + 110].strip()))
````

#### v7n.py (changed copy of v7_headers.py)

````python
"""V7: header checks (five fields, version format, date classes vs date-audit.md)."""
import collections
import datetime
import os
import re
import sys

sys.path.insert(0, os.path.dirname(__file__))
from common import *

FIELDS = ["Title", "Status", "Version", "Last updated", "Linked requirements"]
CONV_STATUS = {"Planned", "Draft", "In review", "Approved"}
ADR_STATUS = {"Proposed", "Accepted", "Superseded"}
PH = lambda v: bool(re.fullmatch(r"<[^>]*>", v.strip()))
old_rule = 0
CLOCK = "2026-11-30"
files = md_files()
print("Markdown files: %d" % len(files))
defects = collections.defaultdict(list)
hdr = {}
for f in files:
    t = read(f)
    lines = t.split("\n")
    r = rel(f)
    if not lines[0].startswith("# "):
        defects["no H1 on line 1"].append(r)
        continue
    title = lines[0][2:].strip()
    hl, started = [], False
    for L in lines[1:30]:
        if L.strip().startswith("|"):
            started = True; hl.append(L)
        elif started:
            break
    rows = table_rows("\n".join(hl))
    d = {c[0]: c[1] for _, c in rows if len(c) >= 2}
    order = [c[0] for _, c in rows if c and c[0] in FIELDS]
    hdr[r] = d
    miss = [x for x in FIELDS if x not in d]
    if miss:
        defects["missing field(s): " + ",".join(miss)].append(r)
        continue
    if order != FIELDS:
        defects["fields out of order"].append(r)
    if d["Title"] != title:
        defects["Title differs from heading"].append("%s (field %r, heading %r)" % (r, d["Title"], title))
    isadr = bool(re.search(r"/ADR-\d{3}\.md$", r))
    if not PH(d["Version"]) and not re.fullmatch(r"\d+\.\d+\.\d+", d["Version"]):
        defects["version not MAJOR.MINOR.PATCH"].append("%s (%r)" % (r, d["Version"]))
    if not PH(d["Last updated"]) and not (re.fullmatch(r"\d{4}-\d{2}-\d{2}", d["Last updated"]) or d["Last updated"] == "date not recorded"):
        defects["date not YYYY-MM-DD"].append("%s (%r)" % (r, d["Last updated"]))
    base = d["Status"].split(",")[0].strip()
    if d["Status"] not in CONV_STATUS: old_rule += 1
    if not PH(d["Status"]) and base not in (ADR_STATUS if isadr else CONV_STATUS):
        defects["Status outside CONVENTIONS set"].append("%s (%r)" % (r, d["Status"]))
    if not d["Linked requirements"].strip():
        defects["empty Linked requirements"].append(r)
print("old rule (strict CONVENTIONS set, no 3.1/3.2): %d outside" % old_rule)
print("files with all five fields in order: %d of %d" % (sum(1 for r in hdr if all(x in hdr[r] for x in FIELDS)), len(files)))
for k, v in defects.items():
    print("DEFECT %-34s %3d" % (k, len(v)))
    for x in v:
        print("      " + x)

boms = [rel(f) for f in files if has_bom(f)]
print("files starting with a UTF-8 byte order mark (BOM, bytes EF BB BF): %d" % len(boms))
for b in boms:
    print("      BOM " + b)
# date classes
def klass(d):
    if d == "2025-01-01":
        return "placeholder"
    if d == "date not recorded":
        return "unknown historical date"
    if re.fullmatch(r"\d{4}-\d{2}-\d{2}", d):
        try:
            datetime.date.fromisoformat(d)
        except ValueError:
            return "invalid"
        return "unverified future date" if d > CLOCK else "actual date"
    return "template token / other"

mine = {r: klass(h.get("Last updated", "")) for r, h in hdr.items()}
census = collections.Counter(h.get("Last updated") for h in hdr.values())
print("Last updated census: %s" % dict(sorted(census.items(), key=lambda kv: str(kv[0]))))
print("class census (this run): %s" % dict(collections.Counter(mine.values())))
# date-audit table
audit = {}
for _, c in table_rows(read(os.path.join(DOCS, "10-validation", "date-audit.md"))):
    if len(c) == 5:
        m = re.match(r"\[(docs/[^\]]+)\]", c[0])
        if m:
            audit[m.group(1)] = (c[1], c[3])
print("rows in date-audit.md section 4: %d" % len(audit))
cmap = {"actual date": "actual date", "placeholder": "placeholder", "unverified future date": "unverified future date",
        "template token (not a date)": "template token / other"}
notin = sorted(r for r in hdr if r not in audit)
gone = sorted(r for r in audit if r not in hdr)
print("Markdown files not listed in date-audit: %d" % len(notin))
for r in notin:
    print("   not in audit: %s (header %s -> %s)" % (r, hdr[r].get("Last updated"), mine[r]))
print("audit rows with no file: %s" % gone)
dd = []
for r, (hd, kl) in sorted(audit.items()):
    if r in hdr:
        cur = hdr[r].get("Last updated")
        if cur != hd or cmap.get(kl, kl) != mine[r]:
            dd.append((r, "audit: %s / %s" % (hd, kl), "now: %s / %s" % (cur, mine[r])))
print("audit rows whose header date or class differs now: %d" % len(dd))
for x in dd:
    print("   %s | %s | %s" % x)
# file mtime vs header (actual-date rows only), local time
mm = []
for r, k in mine.items():
    if k == "actual date":
        mt = datetime.datetime.fromtimestamp(os.path.getmtime(os.path.join(ROOT, r))).date().isoformat()
        if mt != hdr[r]["Last updated"]:
            mm.append((r, hdr[r]["Last updated"], mt))
print("actual-date headers that differ from file modification date: %d" % len(mm))
for x in mm:
    print("   %s header %s mtime %s" % x)
fu = sorted(r for r, k in mine.items() if k == "unverified future date")
print("unverified future date documents: %d" % len(fu))
cnt = collections.Counter(hdr[r]["Last updated"] for r in fu)
print("   by date: %s" % dict(cnt))
nfail = sum(len(v) for k, v in defects.items())
print("header structure defects (excluding Status-set): %d" % sum(len(v) for k, v in defects.items() if not k.startswith("Status outside")))
print("Status-outside-CONVENTIONS defects: %d" % len(defects.get("Status outside CONVENTIONS set", [])))
ok_struct = not [k for k in defects if not k.startswith("Status outside")]
print("RESULT five fields/version/date format: %s" % ("PASS" if ok_struct else "FAIL"))
print("RESULT status values within CONVENTIONS set: %s" % ("PASS" if "Status outside CONVENTIONS set" not in defects else "FAIL"))
print("RESULT date classes agree with date-audit: %s" % ("PASS" if not notin and not gone and not dd else "FAIL"))
````

#### v11_assump.py

````python
"""V11: assumption count by the method of assumptions-log.md section 1.3 (read-only), plus per-scheme counts."""
import re, sys, collections
lines = open(r"d:\Workspace\Personal Media Ecosystem\docs\10-validation\assumptions-log.md", encoding='utf-8-sig').read().split('\n')
start = next(i for i, l in enumerate(lines) if l.startswith('## 2. Assumptions'))
end = next(i for i, l in enumerate(lines) if l.startswith('## 3.'))
ID = re.compile(r'^(A-\d{3}|A-[A-Z]+\d+|A-ADR26-\d+|MA-\d+|TM-A\d+|PE-\d+)$')
rows = []
for l in lines[start:end]:
    if l.startswith('|'):
        c = [x.strip() for x in l.strip().strip('|').split('|')]
        if ID.match(c[0]):
            rows.append((c[0], c[2]))
ids = [r[0] for r in rows]
assert len(ids) == len(set(ids)), 'duplicate identifier'
conf = collections.Counter(re.match(r'High|Medium|Low', c).group(0) for _, c in rows)
print('TOTAL', len(ids), dict(conf))
def scheme(i):
    if re.fullmatch(r'A-\d{3}', i):
        return 'A-101..119' if int(i[2:]) <= 119 else 'A-131..144'
    return re.match(r'(A-ADR26|A-[A-Z]+|MA|TM-A|PE)', i).group(1)
print(dict(collections.Counter(scheme(i) for i in ids)))
t = '\n'.join(lines)
print('stated total in section 1.2:', re.findall(r'Total: \*\*(\d+)\*\* Assumptions', t))
````

#### v12_tally.py

````python
import re,sys,os,collections
sys.path.insert(0,os.environ['TEMP']+r'\mv2119')
from common import *
V=os.path.join(DOCS,"10-validation")
ID=re.compile(r"^[A-K]-\d\d$")
exp=collections.defaultdict(list)
for _,c in table_rows(read(os.path.join(V,"acceptance-groups.md"))):
    if ID.match(c[0]): exp[c[0][0]].append(c[0])
print("acceptance-groups.md: %d check rows; per group %s"%(sum(map(len,exp.values())),{g:len(v) for g,v in sorted(exp.items())}))
files={"group-A-B.md":"AB","group-C-D.md":"CD","group-E-F.md":"EF","group-G-H.md":"GH","group-I-J-K.md":"IJK"}
tot=collections.Counter(); ptot=collections.Counter(); allids=[]
bygroup=collections.defaultdict(collections.Counter); pbyg=collections.defaultdict(collections.Counter)
trans=collections.Counter()
for fn,gs in files.items():
    p=os.path.join(V,"acceptance-assessment",fn)
    col=pc=None; got={}; dup=[]; prev=collections.Counter()
    for ln,c in table_rows(read(p)):
        if c[0] in ("Check","Check ID"):
            names=[x.lower() for x in c]
            col=next((i for i,x in enumerate(names) if x=="current result"),None)
            pc=next((i for i,x in enumerate(names) if x.startswith("previous result")),None)
            continue
        if c[0] in ("ID","#"):
            col=pc=None; continue
        if ID.match(c[0]) and c[0][0] in gs and col is not None and len(c)>col:
            if c[0] in got: dup.append(c[0])
            got[c[0]]=(c[col], c[pc] if pc is not None else "")
    want=[i for g in gs for i in exp[g]]
    miss=[i for i in want if i not in got]; extra=[i for i in got if i not in want]
    cnt=collections.Counter(); odd=[]
    def cls(r):
        m=re.match(r"\*{0,2}(PASS|FAIL|PENDING|BLOCKED)",r)
        return m.group(1) if m else "OTHER"
    for i,(r,pr) in got.items():
        k=cls(r); q=cls(pr)
        if k=="OTHER": odd.append((i,r[:40]))
        cnt[k]+=1; bygroup[i[0]][k]+=1; tot[k]+=1
        prev[q]+=1; pbyg[i[0]][q]+=1; ptot[q]+=1
        if q!=k: trans[(q,k)]+=1
    allids+=list(got)
    print("%s: expected %d (%s) found %d unique; missing %s extra %s dup %s\n    current %s\n    previous %s unparsed %s"%(fn,len(want),",".join(gs),len(got),miss,extra,dup,dict(cnt),dict(prev),odd))
print("per group current :",{g:dict(c) for g,c in sorted(bygroup.items())})
print("per group previous:",{g:dict(c) for g,c in sorted(pbyg.items())})
print("TOTAL checks found:",len(allids),"unique",len(set(allids)),"; expected ids all covered:",set(allids)=={i for v in exp.values() for i in v})
print("current  tally",dict(tot)); print("previous tally",dict(ptot)); print("transitions",{"%s>%s"%k:v for k,v in trans.items()})
````

#### v13_enc.py

````python
import os,re,collections,sys
BK=r"d:\Workspace\Personal Media Ecosystem-backups\20261130-152429"
ROOT=r"d:\Workspace\Personal Media Ecosystem"
def walk(base):
    out={}
    for d,_,fs in os.walk(base):
        for n in fs:
            if n.endswith(".md"):
                p=os.path.join(d,n); out[os.path.relpath(p,base).replace("\\","/")]=p
    return out
def enc(p):
    b=open(p,"rb").read()
    crlf=b.count(b"\r\n"); lf=b.count(b"\n")-crlf
    return (b[:3]==b"\xef\xbb\xbf", crlf>0 and lf==0, crlf>0 and lf>0, crlf, lf)
MV="10-validation/mechanical-validation.md"
cur_all=walk(os.path.join(ROOT,"docs"))
cur={k:v for k,v in cur_all.items() if k!=MV}
bk=walk(os.path.join(BK,"docs"))
print("Markdown files: current docs/ %d (%d excluding mechanical-validation.md); backup docs/ %d"%(len(cur_all),len(cur),len(bk)))
for name,fs in (("current (excl. mechanical-validation.md)",cur),("backup",bk)):
    e={k:enc(p) for k,p in fs.items()}
    print("%s: files %d; BOM %d; pure CRLF %d; mixed %d; any CRLF %d; BOM-free pure LF %d"%(name,len(e),sum(1 for v in e.values() if v[0]),sum(1 for v in e.values() if v[1]),sum(1 for v in e.values() if v[2]),sum(1 for v in e.values() if v[1] or v[2]),sum(1 for v in e.values() if not v[0] and not v[1] and not v[2])))
print("mechanical-validation.md (run 1 version): (BOM,CRLFonly,mixed)=",enc(cur_all[MV])[:3])
for n in ("requirements.md","design.md","tasks.md"):
    a=os.path.join(ROOT,".kiro","specs","personal-media-ecosystem",n); b=os.path.join(BK,".kiro","specs","personal-media-ecosystem",n)
    print(n,"current",enc(a)[:3],"backup",enc(b)[:3] if os.path.exists(b) else None)
changed=[];new=[]
for k in sorted(cur):
    if k not in bk: new.append(k); continue
    a,b=enc(cur[k]),enc(bk[k])
    if a[:3]!=b[:3]: changed.append((k,b[:3],a[:3]))
print("in backup, not in current: %s"%[k for k in bk if k not in cur_all])
print("new since backup: %d"%len(new))
print("   new with BOM:",[k for k in new if enc(cur[k])[0]]); print("   new with CRLF:",[k for k in new if enc(cur[k])[1] or enc(cur[k])[2]])
print("state changed since backup: %d"%len(changed))
for k,b,a in changed: print("   %s backup=%s current=%s"%(k,b,a))
ch=sum(1 for k in cur if k in bk and open(cur[k],'rb').read()!=open(bk[k],'rb').read())
print("files in both with different bytes: %d of %d"%(ch,len(set(cur)&set(bk))))
````

#### v14_stray.py

````python
import os,difflib,hashlib
ROOT=r"d:\Workspace\Personal Media Ecosystem"
BK=r"d:\Workspace\Personal Media Ecosystem-backups\20261130-152429"
s=os.path.join(ROOT,"docs","00-product","rd-05-run-liveness-proposal.md")
b=os.path.join(BK,".kiro","specs","personal-media-ecosystem","tasks.md")
cur=os.path.join(ROOT,".kiro","specs","personal-media-ecosystem","tasks.md")
rb=lambda p:open(p,"rb").read()
for n,p in (("stray",s),("backup tasks.md",b),("current tasks.md",cur)):
    x=rb(p); print("%-18s bytes=%d lines=%d sha256=%s bom=%s crlf=%d"%(n,len(x),x.count(b"\n"),hashlib.sha256(x).hexdigest()[:16],x[:3]==b"\xef\xbb\xbf",x.count(b"\r\n")))
def L(p): return open(p,encoding="utf-8-sig",newline="").read().replace("\r\n","\n").split("\n")
for n,p in (("backup tasks.md",b),("current tasks.md",cur)):
    a,c=L(p),L(s)
    sm=difflib.SequenceMatcher(None,a,c,autojunk=False)
    print("stray vs",n,": identical=",a==c,"ratio=%.4f"%sm.ratio(),"; lines only in",n,sum(i2-i1 for t,i1,i2,j1,j2 in sm.get_opcodes() if t!="equal"),"; lines only in stray",sum(j2-j1 for t,i1,i2,j1,j2 in sm.get_opcodes() if t!="equal"))
a,c=L(b),L(s)
print("first lines of stray:",c[:2])
# is stray a line-prefix / subset?
print("stray lines contained in backup tasks.md (as a set):",sum(1 for l in c if l in set(a)),"of",len(c))
# any other md stray? no five-field header
import re
for d,_,fs in os.walk(os.path.join(ROOT,"docs")):
    for n in fs:
        if n.endswith(".md"):
            t=open(os.path.join(d,n),encoding="utf-8-sig").read()
            if "| Linked requirements |" not in t[:3000]: print("no header table:",os.path.relpath(os.path.join(d,n),ROOT))
for d,ds,fs in os.walk(ROOT):
    for x in ds+fs:
        if x=="__pycache__" or x.endswith((".pyc",".pyo")): print("generated:",os.path.relpath(os.path.join(d,x),ROOT))
````

## 20. Traceability

| Requirement | Where addressed |
|---|---|
| 24.3 | Sections 2 to 12 (Run 1) and 15 to 18 (Run 2: mechanical results of checks K-05 to K-13, assessment tally, comparison) |
| 21.7 | Section 3 (relative links), section 9 (headers), sections 17.1, 17.7 and 17.13 (Run 2) |
| 16.5 | Section 4 (field presence, uniqueness, referential integrity of invariants.yaml), section 17.2 |
| 17.6 | Section 5 (Capacity_Model reproducibility and standard-library-only check), section 17.3 |
