---
covers: [crates/kernel/src/lib.rs, crates/kernel/src/records.rs, crates/kernel/src/types.rs, crates/kernel/src/traits.rs, crates/kernel/src/field.rs]
reviewed: 2026-11-18
---
# Metamodel

The design of the base record, traits and types, and the kernel code that builds it. Decisions and their reasons:
ADR-004, ADR-005, ADR-006.

| Item | What it covers |
|---|---|
| `fields-and-traits/` | Built: field kinds, validation, trait library, removing and restoring, exclusive windows |
| `relations.md` | Built: relation kinds, links, link events |
| `types/` | Built: type catalog, workflow, `required_on`, records, events; record edits; the type file example |
| `builtin-traits/` | Built in the kernel: scope, assignment and due: modes, values, checks; the old assignment move |
| `time-input.md` | Built: times and lengths people type (`now`, `+2h`, `tomorrow 09:00`), with a given now and zone |
| `time-display.md` | Built: times written for people (`18.11.2026 14:30`, or `… UTC`) in a given zone, and read back |
| `development.md` | Changing the kernel safely: what reviews of the built code found |
| `writing-a-pack.md` | A pack file: its parts, a tried example, what makes the import refuse it |
| `itil-pack/` | Built: the ITIL pack: base traits, eight types; workflows and state categories |

## Base record
Every record has `id`, `type`, `number`, `title`, `description`, `state`, `created_at`, `updated_at`, `tags`, plus
relations to other records, comments, and its events in the event log.
The built-in traits add base values to every record when a database turns them on: `builtin-traits/`.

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
A type is a prefix, a workflow, its traits, own fields and `required_on` rules; see `types/README.md`.

## Base traits
The ITIL pack's six base traits: prioritization, categorization, service_context, planned_window and resolution are
the ones settled for 0.1, less `assignment`, which the built-in trait replaces from 0.2; reservation came in 0.3
(TSK-054); see `itil-pack/README.md`. None derives a value yet.
