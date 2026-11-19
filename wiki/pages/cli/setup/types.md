---
covers: [crates/cli/src/commands/types/**]
reviewed: 2026-10-13
---
# Type commands

`itil type list | show <key> | add <file> | describe <key> | edit <key> --add-trait <trait>`; the module is
`crates/cli/src/commands/types/`.

- **add** reads a TOML file (a file ending in `.json` is read as JSON) straight into `kernel::RecordType`, whose
  serde form refuses unknown keys (ADR-011); the key is named in the error. The file must say `key`, `name`,
  `prefix` and `workflow`; the shape is the example in `../../metamodel/types/type-example.md`. A file that is
  unreadable or fails to parse is `Failure::rejected`, one `error: <file> is not a valid type file: <problem>
  (line N)` line (`../errors/README.md`), an unknown state category among them; everything else (unknown trait,
  duplicate key or prefix, bad workflow, a state without a category) is the kernel's refusal, returned by
  `Database::add_type` and printed with `?`. The dependency is `toml` (parsing, and writing for
  `itil pack export`, `../packs/README.md`).
- **list** prints `key (PREFIX): name` per type; `--json` is `{"types": [...]}`.
- **show** prints traits, own fields, states with their categories (`on_hold (waiting)`), transitions and
  `required_on`; `--json` is the type as stored (the categories under `workflow.categories`).
  An unknown key is rejected (exit code 1).
- **describe** prints the JSON Schema (draft 2020-12) of a record of the type, built at runtime from
  `RecordType::fields` (`schema.rs`): one property per field, trait fields first, each with its JSON type, enum
  values, `minimum`/`maximum` and an `x-itil-kind` that keeps the exact kind (a list is `{"list": "text"}`);
  `required` lists the fields declared required; `additionalProperties` is false. The workflow (states,
  transitions and `categories`) and the `required_on` rules, which JSON Schema cannot express, sit under
  `x-itil`. The base record's own fields (title, state, ...) are not in the schema. With `--json` the document is
  on one line.
- **edit** `--add-trait` (`edit.rs`, REQ-002 §2.8) adds a library trait to a type, pack types included, through
  `Database::add_trait_to_type`, and prints the edited type like `show`. The records keep their values; the new
  fields are empty until set, and a required one is checked on a record's next change, as after a trait restore.
  `TypeCatalog::add_trait_to_type` refuses, naming it (exit code 1): an unknown type (`UnknownType`) or trait, a
  trait the type uses (`TraitAlreadyUsed`), a trait field named like a field of the type (`FieldNameTaken`). The
  last needs a library that skipped `check_trait_fields`, so only kernel tests reach it. The edit is logged as
  `type_edited` with the whole edited type. Other edits (removing a trait, `required_on`, the workflow) do not
  exist yet.

Tests: unit tests of the schema in `schema/tests.rs`; binary tests in `crates/cli/tests/types_commands.rs`, which
seed traits through the storage crate, `types_categories.rs` (state categories, the pack's among them) and
`types_edit.rs` (a trait added to the pack type `change`).
