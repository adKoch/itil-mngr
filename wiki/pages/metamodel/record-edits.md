---
covers: [crates/kernel/src/records/edit.rs, crates/kernel/src/records/event.rs]
reviewed: 2026-10-13
---
# Changing a record (built)

Split from `types-and-records.md`, which describes the records and events these edits produce.

`change_record(&record, Vec<RecordEdit>, at)` applies the edits in order (`records/edit.rs`) and checks the record
they leave once, so edits valid only together are accepted and a refusal lists the problems of every edit. A
`RecordEdit` is `Title`, `Description`, `Tag`, `Untag`, `Field(FieldEdit)` or `Builtin(BuiltinEdit)`; their events are
`TitleChanged` and `DescriptionChanged` (old and new text; an empty description is none), `Tagged`, `Untagged`,
`FieldChanged` and `BuiltinChanged` (the value's name, old and new text; `builtin-traits.md` has its checks).
An edit leaving the record as it is (clearing an empty field, adding a held tag) has no event. Clearing a name
the type does not have is refused as `UnknownField` (a set leaves the name in the record, where `problems` finds
it). `change_fields` takes field edits only, `change_field` one and returns an `Option`.

Tags are plain strings in the order added, each held once (`apply` of `Tagged` skips a held tag). A blank tag is
refused (`tag: is required`, after the `--tag` option; Leader, 2026-10-12) on `create` and in a `Tag` or `Untag`
edit: like the title, only where given.

