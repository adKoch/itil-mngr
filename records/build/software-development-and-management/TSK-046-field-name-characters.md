---
id: TSK-046
title: "Kernel: field names use plain characters"
status: completed
requirement: REQ-002
release: 0.2
branch: task/TSK-046-field-name-characters
depends_on: [TSK-031]
scope: [crates/storage/src/indexes/tests.rs, crates/storage/src/query/tests.rs, crates/kernel/src/traits/library.rs, crates/kernel/src/types/catalog.rs, crates/kernel/src/types/catalog_removal.rs, crates/storage/src/definitions.rs, crates/storage/tests/field_names.rs, crates/kernel/src/traits/fields.rs, crates/kernel/src/traits/error.rs, crates/kernel/src/traits/tests/**, crates/kernel/src/types/rules.rs, crates/kernel/src/types/error.rs, crates/kernel/src/types/tests/**, crates/kernel/src/field.rs, wiki/pages/metamodel/fields-and-traits.md, wiki/pages/storage/query.md, wiki/pages/storage/indexes.md]
wiki:
  - wiki/pages/metamodel/types-and-records.md   # a type's own fields and where the type rules check them
  - wiki/pages/cli/errors.md   # how a refusal names the field and the rule
  - wiki/pages/storage/persisting/README.md   # stored traits and types read back when opening (no check on read)
  - wiki/pages/metamodel/builtin-traits.md   # built-in values have fixed names; not renamed here
rounds: { review: 2/3, defect: 0/3 }
approved_by: owner (chat, 2026-10-13 — REQ-002 "approved")
---
## Must read
[worker, reviewer]
- wiki/pages/metamodel/fields-and-traits.md   # closest model: where the trait field rules live (reserved names, duplicates, TraitError)
- wiki/pages/metamodel/development.md   # ADR-011: the check is on write only; stored data reads back what was written
- wiki/pages/storage/query.md   # why: a field is read as a JSON path (`$."name"`), which a quote breaks

## Goal
A field name is lowercase letters, digits and underscores, starting with a letter, so every name works in queries, indexes, `--set name=value` and JSON paths (TSK-031 review: a name holding `"` breaks the query's JSON path).

## Acceptance criteria
```gherkin
Scenario: A plain name is accepted
  When a trait or a type's own field is named `planned_start` or `cab2_decision`
  Then it is accepted as before

Scenario: Other names are refused
  When a field is named `Planned`, `plan-start`, `a b`, `2fa` or holds a quote
  Then it is refused naming the field and the rule

Scenario: Stored names still load
  Given a database whose stored traits already use another name
  Then it still opens and its records read; only new or edited definitions are checked
```

## Constraints
- The kernel holds the rule; the check is on write only, so no stored database stops loading (ADR-011 is about what is
  written now).
- Crate roots (`lib.rs`): only this task's own lines (ADR-012). Stored data refuses unknown keys and reads back
  what was written (ADR-011). Tests use temporary database files, never the default one.

## Out of scope
- Renaming existing fields.

## Testing notes
- Kernel unit tests; one storage or binary test for a stored name.

## Release notes
- Field names are lowercase letters, digits and underscores.

## Log
- 2026-10-13 Leader: created from REQ-002 (v0.2 plan).
- 2026-10-13 Leader: proposed until the librarian sets its references (wave with the next batch).
- 2026-10-13 Leader: referenced (librarian @ 0019d95); scope adds storage/query.md and storage/indexes.md; dispatched.
- 2026-10-13 Leader: worker Exception (stored definitions load through the same kernel calls) — option 1: kernel
  stored-read entry points that skip only the name rule; scope adds traits/library.rs, types/catalog.rs,
  types/catalog_removal.rs, storage definitions.rs (load functions) and storage tests/field_names.rs. Restoring a
  removed trait is allowed whatever its stored names (it brings back what existed).
- 2026-10-13 Leader: worker submission @ a72e1bf (on fb20ac2, before TSK-037 merged). Wiki lines (worker):
  Wiki: must-read wiki/pages/metamodel/fields-and-traits.md — `check_own_fields` is shared by traits, base traits and types' own fields (through `TypeError::OwnField`), so the new refusal follows the same shape.
  Wiki: must-read wiki/pages/metamodel/development.md — storage rebuilds the library and catalog by adding stored definitions again through the kernel, so a check placed there runs on read too; this is why the load path got `add_stored`.
  Wiki: must-read wiki/pages/storage/query.md — fields are read with `json_extract(fields, '$."name"')`, which a `"` breaks; the path stays a bound parameter because older databases may still hold other names.
  Wiki: read wiki/pages/development/reviewing.md, wiki/pages/storage/persisting/README.md
  Wiki: updated wiki/pages/metamodel/fields-and-traits.md (plain-name rule, write only, add_stored), wiki/pages/storage/query.md (quote in a name, older databases)
  Wiki: updated wiki/pages/metamodel/development.md (a rule added later goes on write only: add_stored; the storage test that edits the file), wiki/pages/metamodel/types-and-records.md (type refusal list), wiki/pages/storage/persisting/README.md (load skips the write-only rule)
- 2026-10-13 Leader: review round 1 — CHANGES REQUESTED: (blocking) merged with TSK-037, four of its tests build a
  quoted field name through the write path; query.md conflicts. Decision: crates/storage/src/indexes/tests.rs and
  crates/storage/src/query/tests.rs added to scope, only to build those names in stored rows as field_names.rs does.
  Wiki lines (reviewer):
  Wiki: must-read wiki/pages/metamodel/fields-and-traits.md — trait field rules (reserved names, duplicates) are refused in `add` with `TraitError`; the new plain-name rule sits beside them on `add_base`/`add_custom` only.
  Wiki: must-read wiki/pages/metamodel/development.md — when a rule exists on one path, the other path must have it and the write path is tested; TSK-046 is the stated exception (write only), which I checked against `load_library`/`load_catalog`/`restore_trait`.
  Wiki: must-read wiki/pages/storage/query.md — on release/0.2 a field is read by a literal path `'$."name"'` with quotes escaped (`indexes::field_value_sql`), not a bound parameter; this is what makes finding 2 untrue after the merge.
  Wiki: read wiki/pages/development/reviewing.md, wiki/pages/metamodel/types-and-records.md, wiki/pages/storage/persisting/README.md, wiki/pages/storage/indexes.md
  Wiki: also used agents/reviewer/merge-wiki-word-limit.md, agents/reviewer/sql-field-name-probes.md
  Wiki: missing — a new write-only rule breaks fixtures of tests merged later that build data through the write path; written to /home/adam/projects/itil-mngr/agents/reviewer/write-only-rule-fixtures.md
- 2026-10-13 Leader: worker resubmission @ 448edb3 (merged release/0.2 @ 6e68697; fixtures write odd names into
  stored rows; query.md resolved, exactly 600 words). Not yet sent to review (usage limit). Wiki lines (worker):
  Wiki: updated wiki/pages/storage/query.md (merge resolved per review), wiki/pages/storage/indexes.md (how the quoted-name fixtures are built), wiki/pages/storage/persisting/README.md (single path span)
- 2026-10-13 Leader: review round 2 — PASS (on merge with release/0.2 @ 921f444; round-1 findings 1, 2, 4 fixed;
  finding 3, types-and-records.md at 600 words, for the librarian). Wiki lines (reviewer):
  Wiki: must-read wiki/pages/metamodel/fields-and-traits.md — the plain-name rule sits with the other trait field rules on `add_base`/`add_custom` only; `add_stored` skips it.
  Wiki: must-read wiki/pages/metamodel/development.md — a rule added later is checked on write only so older databases still open; the storage test writes the old name into the database file with rusqlite.
  Wiki: must-read wiki/pages/storage/query.md — fields are read by a literal `'$."name"'` path with quotes escaped; a stored `"` reads no value, without error.
  Wiki: read wiki/pages/storage/indexes.md, wiki/pages/storage/persisting/README.md, wiki/pages/metamodel/types-and-records.md
  Wiki: also used agents/reviewer/write-only-rule-fixtures.md (written in round 1)
- 2026-10-13 Leader: merged into release/0.2 (c03b926); `scripts/check.sh` all groups pass.
