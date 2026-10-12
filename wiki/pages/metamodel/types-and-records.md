---
covers: [crates/kernel/src/types/**, crates/kernel/src/records/**]
reviewed: 2026-10-12
---
# Types and records (built)

A type is a prefix, a workflow (states and transitions), the traits it uses, own fields and `required_on` rules per
state. `kernel::RecordType` is serde (de)serialisable and holds `trait_keys`, `own_fields`, a `Workflow` (`chain`
allows each state to move to the next only; `with_transition` adds more; the first state is the initial one) and
`required_on`. `TypeCatalog::add(type, &library)` refuses: a repeated key or prefix, a prefix that is not capital
letters, a trait missing from the library or used twice, an own field whose name any trait, another type's own
field or the base record (`RESERVED_FIELD_NAMES`) holds (ADR-005), a workflow without states or with
unknown ones, and a `required_on` naming an unknown state or field. `RecordType::fields(&library)` returns the
trait fields then the own fields; `key_of(number)` gives the key (`CHG-12`). A `Record` has an opaque `id`
(a UUID v7 that the adapter generates and hands in through `NewRecord`, like the times; the kernel has no `uuid`
dependency) and a `key` (`Schema::create` derives it from the type and the number); events refer to the id (ADR-010).
`Schema::new(&type, &library)` resolves the fields; records are checked against it. `Schema::problems` returns every
problem: field validation, fields the type does not have (`UnknownField`) and the `required_on` fields missing in
the record's state (`RequiredOnState`). `create` also refuses an empty or blank title (`title: is required`;
REQ-001: the base record has a title). It is checked there only: no change edits a title (an edit of a `title`
field is refused as `UnknownField`), and a check in `problems` would lock a record that an earlier version saved
with a blank title.
`create`, `change_fields` and `move_to` check the whole record they would leave behind and return a `RecordError`
(the problems, or a transition the workflow does not allow); `move_to` returns a `RecordEvent` (`Created` comes from
`Record::creation_event`; `FieldChanged` carries old and new value; `Moved`; serde, tagged `event`).

`change_fields(&record, Vec<FieldEdit>, at)` applies the edits in order (`records/edit.rs`) and checks the record
they leave once, so edits valid only together are accepted and a refusal lists the problems of every edit. It
returns one `FieldChanged` per edit that changed a value; an edit leaving the value as it is (clearing an empty
field) has none. Clearing a name the type does not have is refused as `UnknownField` (a set leaves the name in the
record, where `problems` finds it). `change_field` is the one-edit form and returns an `Option`.

`Record::apply` replays an event, so storage appends events and rebuilds records. `RecordEvent::FieldCleared`
(from `Record::clearing_events`) is what a trait removal logs: the value the field held, the trait and the time;
a restore sets the value again with a `FieldChanged` (`fields-and-traits.md`, Restoring a trait).
`kind()` and `at()` name an event's kind and time. `Record`, `RecordEvent`, `Trait`, `FieldDefinition` and
`Transition` refuse unknown keys when read. Times are RFC 3339 strings given to the kernel. A
record's `fields` are flat values keyed by field name; a JSON null or a cleared field counts as no value.

Example: the pack's change type, shortened (`crates/cli/pack/types/change.toml`), in the form of
`kernel::RecordType` (`own_fields` and `required_on` may be omitted; the first state is the initial one):
```yaml
key: change
name: Change
prefix: CHG
trait_keys: [assignment, prioritization, categorization, service_context, planned_window]
own_fields:
  - { name: change_type, kind: enum, values: [standard, normal, emergency] }
required_on:
  authorize: [backout_plan]
  scheduled: [backout_plan]
  implement: [backout_plan]
workflow:
  states: [new, assess, authorize, scheduled, implement, review, closed, cancelled]
  transitions:
    - { from: new, to: assess }
    - { from: assess, to: authorize }
    # ... and each state to cancelled
```
