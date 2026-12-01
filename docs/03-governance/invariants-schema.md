# Invariants_Spec Schema and Validation Procedure

| Field | Value |
|---|---|
| Title | Invariants_Spec Schema and Validation Procedure |
| Status | Draft |
| Version | 0.1.1 |
| Last updated | 2026-11-30 |
| Linked requirements | [R16](../../.kiro/specs/personal-media-ecosystem/requirements.md) (16.3, 16.5) |

## 1. Purpose

This document defines the schema of [invariants.yaml](./invariants.yaml), the allowed values of each field and the procedure that validates the file. The narrative form of each Invariant is in [invariant-catalog.md](./invariant-catalog.md). If the two differ, fix the difference and record it in the amendment log. The statements of INV-001 to INV-028 never change (Requirement 25.5).

## 2. File structure

`invariants.yaml` is a YAML 1.2 file with two top-level keys:

| Key | Type | Required | Meaning |
|---|---|---|---|
| `schema_version` | string `MAJOR.MINOR.PATCH` | yes | Version of this schema. Increase it when a field or allowed value changes. |
| `invariants` | list of entries | yes | One entry per identifier ever issued, including retired ones. |

## 3. Entry fields

Entry kinds: an **active entry** has status `Active` or `Adopted`. A **retired entry** has status `Retired`.

| Field | Type | Active entry | Retired entry | Allowed values and rules |
|---|---|---|---|---|
| `id` | string | required | required | Pattern `^INV-[0-9]{3}$`. Unique in the file. Never reused. |
| `name` | string | required | required | Non-empty short label. |
| `statement` | string | required | required | Non-empty. Verbatim from Appendix C for INV-001 to INV-028. |
| `interpretation_note` | string or null | required | not allowed | `null` when there is no note. The statement is never edited. |
| `rationale` | string | required | not allowed | Non-empty. |
| `domain` | enum | required | not allowed | `Media`, `Sync`, `Storage`, `Backup`, `Security`, `AI`, `Governance`. |
| `severity` | enum | required | not allowed | `Critical` (loss or exposure of user media, or false claim of protection), `High` (loss of a protection guarantee or integrity of state). |
| `owner_module` | enum | required | not allowed | A module in the design module catalog: `catalog-core`, `sync-engine`, `replication-engine`, `backup-engine`, `integrity-repair`, `governance-kernel`, `security-kernel`, `health-observability`. Extend this list only when the module catalog gains a module. |
| `enforcement_point` | string | required | not allowed | Non-empty. Names the Commit_Gate, state-machine guard or component that checks the rule at run time. |
| `validation_method` | string | required | not allowed | Non-empty. Review now and check later. |
| `negative_test` | string | required | not allowed | Non-empty. An input or fault that is refused or leaves state unchanged. |
| `recovery_behavior` | string | required | not allowed | Non-empty. |
| `status` | enum | required | required | `Active` (baseline INV-001 to INV-028), `Adopted` (accepted candidate), `Retired` (merged, identifier not reused). |
| `related_requirements` | list of strings | required, at least 1 | not allowed | Each item matches `^R[0-9]{1,2}(\.[0-9]{1,2})?$`. `R12.8` is criterion 8 of Requirement 12. `R3` is the whole of Requirement 3. A range is written as separate items. |
| `related_adrs` | list of strings | required, at least 1 | not allowed | Each item matches `^ADR-[0-9]{3}$` and is one of the 26 existing ADRs (ADR-001 to ADR-026). ADR-001 to ADR-025 are the ADR plan of the design document. ADR-026 was added by Reviewer decision RD-02. |
| `related_properties` | list of strings | optional | not allowed | Each item is `Property N` where N is a Correctness Property of the design document. Empty list when none. |
| `related_engineering_rules` | list of strings | optional | not allowed | Each item matches `^ER-[0-9]{2}$` and is in ER-01 to ER-25. Empty list when none. |
| `fitness_function` | string or null | required | not allowed | `null` until task 6.5 defines the Fitness_Functions. After that, an identifier of the form `FF-nnn` that exists in the Fitness_Function document. |
| `merged_into` | string | not allowed | required | An `id` of an active entry. |
| `retired_reason` | string | not allowed | required | Non-empty. |
| `amendment` | string | not allowed | required | Pattern `^AM-[0-9]{2,}$`. An entry of the amendment log. |

Fields not listed above are not allowed.

## 4. Validation procedure

Run the checks in order. Each check reports every failure, not only the first. The file is valid when all checks pass. A manual review applies the same steps. The standard-library-only script of task 6.4 applies them automatically.

### 4.1 Structure

1. The file parses as YAML and the top level has `schema_version` and `invariants`.
2. Every entry is a mapping and has `id` and `status`.
3. The entry kind follows from `status`. For every entry, the fields of its kind with "required" in section 3 are present, and no field marked "not allowed" or missing from section 3 is present.

### 4.2 Field presence and allowed values

1. Every required field of the entry kind is present and, for strings, non-empty after trimming. `interpretation_note` and `fitness_function` are present and may be `null`.
2. `domain`, `severity`, `owner_module` and `status` hold an allowed value of section 3.
3. `id`, `related_requirements`, `related_adrs`, `related_engineering_rules`, `amendment` and (after task 6.5) `fitness_function` match their patterns.
4. After task 6.5, every active entry has a non-null `fitness_function`. Before then, a null value is reported as a warning, not a failure.
5. Every active entry has a non-empty `enforcement_point` and a non-empty `negative_test`.

### 4.3 Identifier uniqueness

1. No `id` appears twice.
2. The order of entries in the file carries no meaning. The file groups entries by domain.
3. The set of identifiers is exactly INV-001 to INV-034. A missing identifier fails the check. An identifier above the highest issued one is allowed only with a matching amendment log entry.
4. A retired identifier stays in the file. Removing it fails the check (Requirement 25.6).

### 4.4 Referential integrity

1. **Requirements.** For each item of `related_requirements`, the requirement number exists as a heading `### Requirement N` in `requirements.md`. If the item has a criterion number, the numbered criterion exists in that requirement.
2. **ADRs.** Each item of `related_adrs` is one of ADR-001 to ADR-026 (ADR-001 to ADR-025 are the ADR plan of the design document, ADR-026 was added by Reviewer decision RD-02). Each item has a matching file in `docs/11-decisions`.
3. **Properties.** Each `Property N` exists in the Correctness Properties of `design.md`.
4. **Engineering rules.** Each ER identifier exists in the engineering rules document once it exists.
5. **Merge links.** Each `merged_into` names an entry whose status is `Active` or `Adopted`. The target `interpretation_note` names the retired identifier.
6. **Amendments.** Each `amendment` exists in the amendment log ([amendment-log.md](../10-validation/amendment-log.md)).
7. **Catalog agreement.** For every identifier, the `statement` equals the statement in `invariant-catalog.md`, and status, domain, severity and owner module equal the summary table of the catalog.

### 4.5 Result

The result lists each failed check with the entry `id` and the field name. A change to the file is not accepted while any check fails. A warning (null `fitness_function` before task 6.5) does not block the change.

## 5. Change rules

1. A new Invariant takes the next unused identifier and an amendment log entry (Requirement 25.2).
2. A change to the statement of INV-001 to INV-028 is made only through the amendment log and a new schema or file version.
3. To retire an Invariant, set the status to `Retired`, replace the active-only fields by `merged_into`, `retired_reason` and `amendment`, and keep the entry (Requirement 25.6).
4. Update `invariant-catalog.md` in the same change.

## 6. Traceability

| Requirement | Where addressed |
|---|---|
| 16.3 | Section 3 (each Invariant has identifier, name, statement, rationale, domain, severity, owner module, enforcement point, validation method, negative test, recovery behavior, status, related requirements and ADRs) |
| 16.5 | Sections 3 and 4 (required fields, allowed values and the validation procedure for field presence, uniqueness and referential integrity) |
| 25.5, 25.6 | Section 3 (`statement`, retired entries) and section 5 |

## 7. Open items

- Fitness_Function identifiers (`FF-nnn`) are assigned in task 6.5.
- The ADR file check applies once the ADR files exist.
