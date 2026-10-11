---
covers: [crates/kernel/src/**]
reviewed: 2026-10-11
---
# Metamodel

The approved design of the base record, traits and types; field kinds, field validation and the trait library are
built in the kernel (Field validation, Trait library, Types and records below), the rest is planned. Decisions and their reasons:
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
`kernel::TraitLibrary` holds `Trait`s (key, name, description, version, base or custom origin, fields; serde).
`add_base` accepts base traits (the ITIL pack supplies them, M3); `add_custom` adds custom ones. Refused: a repeated
key, a field name already in any trait (the error names field and owner), an enum field without values.
`edit(key, TraitEdit)` takes the complete new field list. Safe edits (ADR-005) are exactly: change name or
description, add a field that is not `required`; the version grows by one. Removing, renaming or changing any
part of an existing field is refused, as is every edit or removal of a base trait ("base traits are fixed").
`plan_removal(key, types)` returns a `RemovalPlan` (the types, supplied by the caller, and the fields to clear)
and changes nothing; `remove` then removes. Record counts are added by storage (TSK-006).

## Types and records (built)
A type is a prefix, a workflow (states and transitions), the traits it uses, own fields and `required_on` rules per
state. `kernel::RecordType` is serde (de)serialisable and holds `trait_keys`, `own_fields`, a `Workflow` (`chain`
allows each state to move to the next only; `with_transition` adds more; the first state is the initial one) and
`required_on`. `TypeCatalog::add(type, &library)` refuses: a repeated key or prefix, a prefix that is not capital
letters, a trait missing from the library or used twice, an own field whose name any trait or another type's own
field holds (ADR-005), a workflow without states or with unknown ones, and a `required_on` naming an unknown
state or field. `RecordType::fields(&library)` returns the trait fields then the own fields; `key_of(number)` gives
the key (`CHG-12`).

`Schema::new(&type, &library)` resolves the fields; records are checked against it. `Schema::problems` returns every
problem: field validation, fields the type does not have (`UnknownField`) and the `required_on` fields missing in
the record's state (`RequiredOnState`). `create`, `change_field` and `move_to` check the whole record they would
leave behind and return a `RecordError` (the problems, or a transition the workflow does not allow); the two changes
return a `RecordEvent` (`Created` comes from `Record::creation_event`; `FieldChanged` carries old and new value;
`Moved`; serde, tagged `event`). `Record::apply` replays an event, so storage (TSK-006) appends events and rebuilds
records. Times are RFC 3339 strings given to the kernel. A record's `fields` are flat values keyed by field name; a
JSON null or a cleared field counts as no value.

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
