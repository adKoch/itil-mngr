---
covers: [crates/kernel/src/field.rs, crates/kernel/src/problem.rs, crates/kernel/src/validation.rs, crates/kernel/src/validation/**, crates/kernel/src/traits.rs, crates/kernel/src/traits/**]
reviewed: 2026-10-11
---
# Metamodel

The approved design of the base record, traits and types; field kinds, field validation and the trait library are built in the kernel
(Field validation and Trait library below), the rest is planned. Decisions and their reasons:
ADR-004, ADR-005, ADR-006.

## Base record
Every record has `id`, `type`, `number`, `title`, `description`, `state`, `created_at`, `updated_at`, `tags`, plus
relations to other records, comments, and its events in the event log.

- **Rule (ADR-004):** the prefix belongs to the type; a record stores its type and a number counted per type, and its
  key (`CHG-12`) is derived from them.

## Traits
A trait is a named bundle of fields with their validation, e.g. `planned_window`: `planned_start`, `planned_end`,
end after start.

- **Rule (ADR-005):** base traits ship with the tool and cannot be removed or altered.
- **Rule (ADR-005):** a field name is unique among all field names; data is stored flat.
- **Rule (ADR-005):** removing a custom trait removes it and clears its fields from every record.
- **Rule (ADR-006):** validation is declared (field kind, `required`, `required_on`, `min`/`max`, `after`, enum
  values), never scripted; derived values exist only in base traits.

Field kinds (fixed, in code): text, markdown, number, bool, datetime, enum, user reference, record reference, list.

## Field validation (built)
`kernel::validate(&[FieldDefinition], &FieldValues)` returns every `Problem` (field name plus a `Reason`: required,
wrong kind, not an allowed enum value, below min, above max, not after another field). Values are JSON; datetimes
are RFC 3339 strings, parsed with `jiff` (which also accepts a space separator and a bracketed zone annotation). An enum without declared
values refuses every value; the trait library rejects such a definition. A definition is `name`, `kind` and the declared checks; it is serde
(de)serialisable, and a list kind is written `{ list = "text" }`. A JSON null counts as no value; `min`/`max` apply
to number fields and to the items of a list of number, `values` to enum fields and lists of enum. `after` is skipped
while either datetime is missing or invalid (an invalid one has its own problem). Traits and types (TSK-003,
TSK-005) validate by calling this function with their fields.

## Trait library (built)
`kernel::TraitLibrary` holds `Trait`s (`key`, `name`, `description`, `version`, `origin` base or custom, `fields`;
serde). It accepts base traits with `add_base` (the ITIL pack supplies them, M3) and custom ones with `add_custom`.
It refuses: a repeated trait key, a field name already in any trait (the error names the field and the owner), an
enum field without values. `edit` takes a `TraitEdit` whose `fields` is the complete new list: name, description and
added fields are accepted (the version grows by one); removing, renaming or changing the kind of an existing field is
refused, and every edit or removal of a base trait is refused ("base traits are fixed"). `plan_removal(key, types)`
returns a `RemovalPlan` (the types using the trait, which the caller supplies, and the fields to clear) without
changing anything; `remove` then removes. Record counts are added by storage (TSK-006).

## Types
A type is a prefix, a workflow (states and transitions), the traits it uses, and `required_on` rules per state.

Example:
```yaml
type: change
prefix: CHG
traits: [assignable, planned_window, actual_window, approvable, risk_assessed, change_plans, resolvable]
required_on:
  assess: [implementation_plan, backout_plan]
  scheduled: [planned_start, planned_end]
workflow:
  states: [new, assess, authorize, scheduled, implement, review, closed]
```

## Candidate base traits
`assignable`, `prioritized` (derives priority from impact × urgency), `severity`, `planned_window`,
`actual_window`, `point_in_time`, `categorized`, `requested`, `resolvable` (stamps `resolved_at`), `approvable`,
`risk_assessed`, `change_plans`, `versioned`. The list is settled by REQ-001.
