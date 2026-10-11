---
covers: []
reviewed: 2026-10-11
---
# Metamodel (planned)

The approved design of the base record, traits and types; no code builds it yet. Decisions and their reasons:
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
