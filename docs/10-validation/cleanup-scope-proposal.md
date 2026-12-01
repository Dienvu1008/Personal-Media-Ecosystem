# Cleanup Scope Proposal: `__pycache__` and Byte Order Marks

| Field | Value |
|---|---|
| Title | Cleanup Scope Proposal: `__pycache__` and Byte Order Marks |
| Status | Draft, proposal for Reviewer approval. **Nothing in this document has been done.** |
| Version | 0.1.0 |
| Last updated | 2026-11-30 |
| Linked requirements | [R21](../../.kiro/specs/personal-media-ecosystem/requirements.md) (21.5, 21.6, 21.7) |

## 1. Purpose and status

[Mechanical validation](./mechanical-validation.md) (validations 7 and 9) reported a stray compiled file in `docs/10-validation/__pycache__/` and Markdown files that start with a UTF-8 byte order mark (BOM). Task 21.13 was told to propose the cleanup and not to carry it out. This document states exactly what each cleanup would touch, what it would not touch, and the options. **No file has been deleted, rewritten or re-encoded for this proposal.** The Reviewer chooses an option in section 7.

Counts were taken on 2026-11-30 by reading the bytes of each file (script, read-only, `python -B`).

## 2. What exists now

### 2.1 `__pycache__`

| Item | Value |
|---|---|
| Directory | `docs/10-validation/__pycache__/` |
| Content | One file: `capacity_model.cpython-314.pyc`, 46,752 bytes, written 2026-11-30 15:43 |
| Origin | Python writes it when `capacity_model.py` is imported or compiled without `-B`. Running the script directly (`python capacity_model.py`) does not write a `.pyc` for the main script. Importing it (for example from a validation script) does. |
| In the backup | No. The backup folder holds 132 files and no `.pyc` (the backup was created at 15:24, before the file existed). |
| Referenced by any document | No link and no index row. It is not a Markdown file. |

### 2.2 Byte order marks

| Measure | Value |
|---|---|
| Markdown files under `docs/` | 132 |
| Files that start with `EF BB BF` now | **28** |
| Files that started with a BOM in the backup of 2026-11-30 15:24 | 29 of 132 |
| Files that carried a BOM in validation 7 (task 20.11) | 30 |
| `.yaml` and `.py` files with a BOM | 0 of 2 |

The 28 files now:

- `00-product/index.md`
- `01-research/`: `backup-snapshot-systems.md`, `technology-evaluation.md`
- `02-architecture/deployment-topologies.md`
- `07-backup-recovery/runbooks/`: `01-primary-disk-failure.md`, `02-primary-pc-failure.md`, `07-database-corruption.md`
- `10-validation/`: `assumptions-log.md`, `consistency-review.md`, `reviewer-remediation-plan.md`, `rpo-rto-matrix.md`, `unverified-claims-index.md`
- `11-decisions/`: `ADR-001.md`, `ADR-003.md`, `ADR-004.md`, `ADR-007.md`, `ADR-008.md`, `ADR-009.md`, `ADR-010.md`, `ADR-011.md`, `ADR-012.md`, `ADR-013.md`, `ADR-016.md`, `ADR-021.md`, `ADR-025.md`, `README.md`
- `12-roadmap/`: `mvp-evaluation.md`, `roadmap.md`

How the set changed since the backup:

- 26 files carry a BOM both in the backup and now.
- Three files had a BOM in the backup and have none now: `07-backup-recovery/runbooks/00-overview.md`, `08-security/node-trust.md` and `requirements-review.md`. The first two were edited by task 21.11 and now carry no BOM. `requirements-review.md` also differs from the backup in content (90,417 bytes now against 90,133, last written 2026-11-30 16:09). That file is Reviewer input. This proposal does not explain that change, and the Reviewer or Author should check it separately from the cleanup.
- Two files have a BOM now and had none in the backup: `00-product/index.md` and `10-validation/reviewer-remediation-plan.md`.
- So the BOM state of files has already changed in both directions since the backup. Section 5 explains why this matters.

Line endings are a separate matter that the cleanup would not touch. Two Markdown files use CRLF throughout (`00-product/index.md`, `10-validation/unverified-claims-index.md`). Six files mix CRLF and LF (`CONVENTIONS.md`, `requirements-review.md`, `01-research/backup-snapshot-systems.md`, `08-security/node-trust.md`, `10-validation/change-register.md`, and a stray file described in section 2.3). The rest use LF.

### 2.3 A related finding, not part of the cleanup

`docs/00-product/rd-05-run-liveness-proposal.md` (51,989 bytes, written 2026-11-30 18:21) is a Markdown file whose content is the implementation plan (`tasks.md`), not the run-liveness proposal. The real proposal is `docs/10-validation/rd-05-run-liveness-proposal.md`. The stray file has no header table, is not linked from any document and is not in the documentation index. It looks like a misplaced write. Task 21.13 did not create, change or delete it. The Reviewer should decide whether to delete it. It is listed here because it is the only file in `docs/` that the index does not list.

## 3. What each cleanup would touch

### 3.1 Remove `__pycache__`

- Touches: one file (`docs/10-validation/__pycache__/capacity_model.cpython-314.pyc`) and the then-empty directory `docs/10-validation/__pycache__/`.
- Does not touch: any `.py`, `.md` or `.yaml` file.
- Capacity_Model: `capacity_model.py` does not need the cache. Removing it changes no output. [Mechanical validation 3](./mechanical-validation.md) shows two runs with identical SHA-256, and a `.pyc` has no effect on the printed figures.
- Link and anchor checks: not affected, they read Markdown only.
- Hashes and backup comparison: the file is not in the backup, so the backup comparison (validation 10) does not change. Any scan that counts "files under `docs/`" goes down by one (142 files in validation 1 included it).
- Reversibility: a deleted `.pyc` is rebuilt by running Python. The file is not unique content. No backup copy is needed, though one can be made.
- Recurrence: Python writes `__pycache__/` again whenever `capacity_model.py` is imported or compiled without `-B`, or without the environment variable `PYTHONDONTWRITEBYTECODE=1`. Removing the file once does not stop that. Running every validation with `python -B` avoids it.
- Risk: none for content. The only risk is deleting a different `__pycache__` by mistake, so the command must name the one path.

### 3.2 Normalize the BOM

Two directions are possible. Both touch the same 28 files and change the first three bytes only (remove them, or add them to the 104 files that have none). No other byte of a file changes.

**Remove the BOM (normalize to none).**
- Touches: the 28 files listed in section 2.2.
- Effect on tools: Markdown readers, GitHub rendering, the link and anchor checks and the header checks of validation 7 already read the files with a decoder that skips the BOM (`utf-8-sig`). Results do not change. A reader that does not skip it would see the character U+FEFF before `#` and might not recognize the title heading. Removing the BOM removes that risk. Windows tools that guess encoding (older Notepad, some Excel imports) may then read a file with non-ASCII characters as ANSI. The documents use mostly ASCII, with some non-ASCII characters in the research files, so a small number of files could display wrongly in such a tool.
- Effect on hashes: the SHA-256 of each of the 28 files changes (3 bytes fewer). Any recorded hash of these files stops matching. No hash manifest of `docs/` is kept (validation 10 notes that none exists), so no stored value breaks. Line counts and anchors do not change.
- Effect on the backup comparison: the 26 files that carry a BOM in both the backup and the present would differ from the backup in 3 bytes each. A backup diff must then be made after the BOM is removed from both sides, or reported as an expected difference.

**Add the BOM (normalize to BOM).**
- Touches: the 104 files that have none, plus the 28 files already correct (no change for those).
- Effect on tools: the reverse of the above. It adds a character that some tools show or mishandle (a YAML or script reader, a Markdown tool that does not skip the BOM). It would also have to be applied again after every edit that a tool saves without a BOM, which has already happened since the backup.
- Effect on hashes: 104 files change by 3 bytes.

In both directions the content that a reader sees is the same. No text, link, anchor or line number changes.

## 4. Reversibility

- The backup folder `d:\Workspace\Personal Media Ecosystem-backups\20261130-152429\` holds 132 files from 15:24 on 2026-11-30. It is a copy of the state before the later edits, not a copy of the state at the time of the cleanup. Restoring from it would **undo content edits** made after 15:24, so it is not a valid way to undo a BOM change on files edited since.
- A reversible cleanup therefore needs a **new backup** immediately before it (a second dated folder next to the first), and a before-and-after list of the files and their SHA-256 values.
- A BOM change is also reversible by script (add or remove the three bytes), because it changes nothing else. That is exact if the old state of each file is recorded first (the list in section 2.2).
- Removing `__pycache__` is reversible by running Python.

## 5. Risks

| Risk | Detail | Mitigation |
|---|---|---|
| Encoding differences | A file saved without a BOM is read as UTF-8 by current tools, but some Windows tools read it as ANSI | Check the non-ASCII characters of the 28 files before removing; keep the BOM where a Windows-only reader matters (none is known) |
| Mixed state returns | An editing tool that saves with or without a BOM re-creates the difference. 5 files changed BOM state between the backup and now (section 2.2) | Choose one rule, record it in [CONVENTIONS](../CONVENTIONS.md), and re-run the count after the last edit task |
| Edits colliding with other tasks | Another task may be editing one of the 28 files when the cleanup runs | Run the cleanup after the last document edit task, as a task of its own |
| Line endings | A careless rewrite can turn CRLF into LF (or the reverse) in the 8 files that use CRLF | The cleanup script must work on bytes and change only the first three bytes |
| Backup comparison | Validation 10 would report a 3-byte difference for 26 files | Record it as expected, or compare after normalizing both sides |
| Wrong scope | A recursive delete of `__pycache__` would also touch caches outside `docs/` | Name the single path |
| False sense of integrity | A BOM change is not a content change but changes every hash it touches | State that in the final report; do not use hashes of the earlier state as proof of "unchanged" for these files |

## 6. Options

| Option | What is done | Files touched | Hash and backup effect | Reversible | Residual issue |
|---|---|---|---|---|---|
| A. Do nothing | Nothing. Document the state | 0 | None | Not applicable | The `.pyc` stays and is rebuilt on any run without `-B`. Validation 7 keeps reporting the BOM count. 5 files changed BOM state since the backup and more may follow |
| B. Remove `__pycache__` only | Delete the one `.pyc` and the empty directory | 1 file, 1 directory | None for Markdown. Backup unchanged | Yes, by running Python | The BOM count stays 28. The directory returns when Python runs without `-B` |
| C. Normalize BOM to none | B plus remove the BOM from 28 files | 28 files (3 bytes each) and the `.pyc` | 28 hashes change. 26 files differ from the backup by 3 bytes | Yes, from a new backup or by script | Some Windows tools may misread non-ASCII text. A later tool may add a BOM again |
| D. Normalize BOM to BOM | B plus add the BOM to the 104 files without one | 104 files (3 bytes each) and the `.pyc` | 104 hashes change | Yes, from a new backup or by script | Adds a character that other tools may show. Must be repeated after edits |

## 7. Recommendation

Option **B now, and option C as a later task**, in that order, after the Reviewer approves.

- B changes no document, has no hash effect on Markdown and cannot lose content. It removes the only non-document file in `docs/`. The recurrence is controlled by running validations with `python -B`.
- C is worth doing for consistency, because no tool in the Blueprint needs a BOM and the checks already skip it. It should wait until the last task that edits documents has finished, so that the result lasts, and it needs a new backup first. The `requirements-review.md` difference of section 2.2 should be settled before C, since C would touch the Reviewer's input file only if it still has a BOM (it has none now).
- D is not recommended. It touches four times more files and adds the character that the checks have to skip.
- A is acceptable if the Reviewer prefers no change before the Blueprint is reviewed. The cost is a recurring defect line in validation 7 and 9.

## 8. Approval requested

**The Reviewer is asked to approve one of A, B, C or D**, and to say whether the stray file `docs/00-product/rd-05-run-liveness-proposal.md` (section 2.3) should be deleted. Until then the repository stays as it is. If B or C is approved, the cleanup would be a separate task that (1) makes a new dated backup folder, (2) records the SHA-256 of each file to be changed, (3) acts on bytes only, (4) re-runs the link and anchor check and the header check, and (5) records the result in the [change register](./change-register.md) as an **editorial** change.
