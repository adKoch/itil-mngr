---
covers: [crates/kernel/src/types/**, crates/kernel/src/records/**]
reviewed: 2026-10-11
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
Known gap: `FieldEdit::clear` of a name the type does not have is accepted and logs a `field_changed` event
(`nope: (none) -> (none)`), and clearing an empty field logs a no-op event; unknown names are refused only when a
value is set.

`Schema::new(&type, &library)` resolves the fields; records are checked against it. `Schema::problems` returns every
problem: field validation, fields the type does not have (`UnknownField`) and the `required_on` fields missing in
the record's state (`RequiredOnState`). `create`, `change_field` and `move_to` check the whole record they would
leave behind and return a `RecordError` (the problems, or a transition the workflow does not allow); the two changes
return a `RecordEvent` (`Created` comes from `Record::creation_event`; `FieldChanged` carries old and new value;
`Moved`; serde, tagged `event`). `Record::apply` replays an event, so storage appends events and rebuilds
records. `RecordEvent::FieldCleared` (from `Record::clearing_events`) is what a trait removal logs: the value the
field held, the trait and the time; `kind()` and `at()` name an event's kind and time. `Record`, `RecordEvent`, `Trait`,
`FieldDefinition` and `Transition` refuse unknown keys when read. Times are RFC 3339 strings given to the kernel. A
record's `fields` are flat values keyed by field name; a JSON null or a cleared field counts as no value.

Example, in the serialised form of `kernel::RecordType` (unknown keys are refused; `own_fields` and `required_on`
may be omitted; the first state is the initial one):
```yaml
key: change
name: Change
prefix: CHG
trait_keys: [assignable, planned_window, actual_window, approvable, risk_assessed, change_plans, resolvable]
required_on:
  assess: [implementation_plan, backout_plan]
  scheduled: [planned_start, planned_end]
workflow:
  states: [new, assess, authorize, scheduled, implement, review, closed]
  transitions:
    - { from: new, to: assess }
    - { from: assess, to: authorize }
```
