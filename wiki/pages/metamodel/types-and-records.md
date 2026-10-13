---
covers: [crates/kernel/src/types/**, crates/kernel/src/records/**]
reviewed: 2026-10-12
---
# Types and records (built)

A type is a prefix, a workflow (states and transitions), the traits it uses, own fields and `required_on` rules per
state. `kernel::RecordType` is serde (de)serialisable and holds `trait_keys`, `own_fields`, a `Workflow` (`chain`
lets each state move to the next only; `with_transition` adds more; the first state is initial) and
`required_on`. `TypeCatalog::add(type, &library)` refuses: a repeated key or prefix, a prefix that is not capital
letters, a trait missing from the library or used twice, an own field name that is not plain (write only)
or that any trait, another type's own field or the base record (`RESERVED_FIELD_NAMES`) holds (ADR-005), a
workflow without states or with unknown ones, a state without a category (`StateWithoutCategory`), and a
`required_on` naming an unknown state or field. `add_trait_to_type`: `../cli/setup/types.md`.
`RecordType::fields(&library)` gives trait fields, then own fields; `key_of(number)` gives the key (`CHG-12`).

## State categories
Every workflow state has a `StateCategory` (REQ-002 §2.4): `new`, `active`, `waiting`, `done` or `cancelled`, kept
in `Workflow::categories` (state name to category; `category_of(state)`), so filters can ask across types whose
state names differ. Code: `types/workflow/category.rs`. A workflow read with `categories` must give a known one
for every state: an unknown name is refused when read (`UnknownCategory`, naming the state), a missing state when
added. A workflow read without the key (a type 0.1 stored, or a 0.1 type file) gets them derived from its shape
(Leader, TSK-030): the first state is new, a state named `cancelled` (or `canceled`) is cancelled, a state with no
transition out is done, every other one is active. Storage keeps a 0.1 type's row as it is and derives again on
each load (an edit writes them); a type added now is stored with its categories. `Workflow::chain` derives them
the same way; `with_category` sets one.

## Records
A `Record` has an opaque `id` (a UUID v7 that the adapter generates and hands in through `NewRecord`, like the
times; the kernel has no `uuid` dependency) and a `key` (`Schema::create` derives it from the type and the
number); events refer to the id (ADR-010). Built-in values: `builtin-traits.md`.
`Schema::new(&type, &library)` resolves the fields; records are checked against it. `Schema::problems` returns every
problem: field validation, fields the type does not have (`UnknownField`) and the `required_on` fields missing in
the record's state (`RequiredOnState`). `create` and a title edit refuse an empty or blank title (`title: is
required`; REQ-001: the base record has a title; `records/base_rules.rs`). Only a title given is checked, never
in `problems`: that would lock a record an earlier version saved with a blank title. An edit of a `title` *field*
is refused as `UnknownField`; the title is a base field, changed with `RecordEdit::Title`.
`create`, `change_record` and `move_to` check the whole record they would leave behind and return a `RecordError`
(the problems, or a transition the workflow does not allow); `move_to` returns a `RecordEvent` (`Created` comes from
`Record::creation_event`; `FieldChanged` carries old and new value; `Moved`; serde, tagged `event`).

Changes by `change_record` and the tags: `record-edits.md`.

`Record::apply` replays an event, so storage appends events and rebuilds records. `RecordEvent::FieldCleared`
(from `Record::clearing_events`) is what a trait removal logs: the value the field held, the trait and the time;
a restore sets the value again with a `FieldChanged` (`fields-and-traits.md`, Restoring a trait).
`kind()` and `at()` name an event's kind and time. `Record`, `RecordEvent`, `Trait`, `FieldDefinition`, `Workflow`
and `Transition` refuse unknown keys when read. Times are RFC 3339 strings given to the kernel. A
record's `fields` are flat values keyed by field name; a JSON null or a cleared field counts as no value.

An example type, in the form of `kernel::RecordType`: `type-example.md`.
