---
id: TSK-021
title: "CLI: export and import of traits and types"
status: completed
requirement: REQ-001
release: 0.1
branch: task/TSK-021-export-import
depends_on: [TSK-024]
scope: [Cargo.toml, Cargo.lock, crates/storage/src/pack_import.rs, crates/cli/tests/command_groups.rs, crates/cli/src/commands/packs/**, crates/cli/src/cli.rs, crates/cli/src/commands.rs, crates/cli/tests/packs*.rs, crates/storage/src/schema_changes.rs, crates/storage/src/definitions.rs, crates/storage/src/lib.rs, crates/storage/tests/import*.rs, wiki/pages/cli/README.md, wiki/pages/cli/packs.md, wiki/pages/storage/persisting.md, wiki/pages/cli/traits.md, wiki/pages/cli/types.md]
wiki:
  - wiki/pages/cli/README.md   # global options, exit codes, command list this task extends
  - wiki/pages/cli/commands.md   # layout of a command group and its registration in cli.rs
  - wiki/pages/metamodel/fields-and-traits.md   # trait library, origin (base or custom), what the kernel validates
  - wiki/pages/storage/README.md   # schema: traits and types tables, definitions as JSON
  - wiki/pages/architecture/README.md   # layer rules
rounds: { review: 1/3, defect: 0/3 }
approved_by: owner (chat, 2026-10-11 — M3 plan "ok")
---
## Must read
[worker, reviewer]
- wiki/pages/cli/traits.md   # closest model: trait files read and refused by the CLI; output and exit codes
- wiki/pages/cli/types.md   # the type file form that export writes and import reads
- wiki/pages/storage/persisting.md   # one immediate transaction per change; extended by the one-transaction import
- wiki/pages/metamodel/development.md   # unknown keys refused, write/read symmetry (ADR-011)

[tester]
- wiki/pages/cli/README.md   # global options and exit codes
- wiki/pages/testing/README.md   # binary tests with temporary databases

## Goal
The trait library and the type catalog are exported to TOML and imported into another database, so a setup can be
kept in a repository and shared (REQ-001 §2.7).

## Acceptance criteria
```gherkin
Scenario: Export
  When `itil pack export setup.toml` runs (or `-` for stdout)
  Then the file holds every trait, base and custom with its origin, and every type, in the pack's TOML form

Scenario: Round trip
  Given an export from one database
  When it is imported into a database made with `itil db init --empty`
  Then `itil --json trait list` and `itil --json type list` give the same in both

Scenario: Importing what is already there
  When a file holds a trait or type identical to one in the database
  Then it is skipped and reported as unchanged

Scenario: A conflicting import changes nothing
  When a file holds a trait or type with a key in use but different content, a field name in use, or an unknown key
  Then the import is refused naming each conflict, and nothing from the file is added
```

## Constraints
- The import is one transaction; the kernel validates every trait and type. Unknown keys are refused (ADR-011).
- `cli.rs` and `commands.rs`: only this group's lines.

## Out of scope
- Records (export of records is a later release), merging differing definitions.

## Testing notes
- Binary tests; storage tests for the one-transaction import.

## Release notes
- `itil pack export|import` move traits and types between databases as TOML.

## Log
- 2026-10-11 Leader: created; status proposed until TSK-024 merges (it fixes the pack's TOML form).
- 2026-10-11 Leader: scope widened to the wiki pages the librarian flagged (references batch @ 6e0c97a).
- 2026-10-11 Leader: TSK-024 merged; ready for dispatch.
- 2026-10-11 Leader: dispatched on its branch @ 2ea9d31.
- 2026-10-11 Leader: work interrupted by a session stop and resumed; worker merged release/0.1 (with TSK-022).
- 2026-10-12 Leader: worker submission @ 3df6dcd. Decisions: crates/storage/src/pack_import.rs accepted (keeps
  schema_changes.rs under 200 lines; lib.rs lines are its own, ADR-012). The hand-written TOML writer
  (toml_text.rs) is replaced by the approved `toml` crate's serializer: scope widened to the toml line of the root
  Cargo.toml (add the `display` feature, update its comment) and Cargo.lock; crates/cli/tests/command_groups.rs may
  add `pack` to the groups it checks. Wiki lines (worker):
  Wiki: must-read wiki/pages/cli/traits.md — trait files refuse unknown keys and an unreadable file is `Failure::rejected` with exit code 1; import follows the same pattern.
  Wiki: must-read wiki/pages/cli/types.md — the type file is read straight into `kernel::RecordType`, so the export writes the kernel's serde form.
  Wiki: must-read wiki/pages/storage/persisting.md — `load_pack` runs its own immediate transaction because `Database::write` bodies can only fail with a `StorageError`; `import_pack` does the same so it can list conflicts.
  Wiki: must-read wiki/pages/metamodel/development.md — ADR-011 write/read symmetry: import adds items through the same kernel calls `load_library` uses, so what is imported loads again.
  Wiki: also used wiki/pages/cli/pack.md, wiki/pages/cli/commands.md, wiki/pages/cli/README.md, wiki/guidelines.md
  Wiki: created wiki/pages/cli/packs.md
  Wiki: updated wiki/pages/cli/README.md, wiki/pages/storage/persisting.md (Imports line, shortened to keep the page under 600 words after the merge with TSK-022)
  Wiki: updated wiki/pages/cli/commands.md (outside scope, ADR-012: the list of command groups now includes `packs`)
- 2026-10-12 Leader: worker resubmission @ fa573ad (toml crate's serializer; `toml_write` is a transitive package of
  the approved `toml` crate, accepted). Wiki lines (worker):
  Wiki: must-read wiki/pages/cli/traits.md — trait files refuse unknown keys, and an unreadable file is `Failure::rejected` with exit code 1; import follows the same pattern.
  Wiki: must-read wiki/pages/cli/types.md — the type file is read straight into `kernel::RecordType`, so the export writes the kernel's serde form.
  Wiki: must-read wiki/pages/storage/persisting.md — `load_pack` runs its own immediate transaction because `Database::write` bodies can only fail with a `StorageError`; `import_pack` does the same so it can list conflicts.
  Wiki: must-read wiki/pages/metamodel/development.md — ADR-011 write/read symmetry: import adds items through the same kernel calls that `load_library` uses, so what is imported loads again.
  Wiki: also used wiki/pages/cli/pack.md, wiki/pages/cli/commands.md, wiki/pages/cli/README.md, wiki/guidelines.md
  Wiki: created wiki/pages/cli/packs.md
  Wiki: updated wiki/pages/cli/README.md, wiki/pages/storage/persisting.md (Imports line kept short so the page stays under 600 words after TSK-022), wiki/pages/cli/types.md (`toml` is now used for parsing and for writing)
  Wiki: updated wiki/pages/cli/commands.md (outside scope, ADR-012: `packs` added to the list of command groups)
- 2026-10-12 Leader: review round 1 — PASS. Non-blocking → clean-up task before the RC: a key twice in the file and
  already stored identically is not refused (packs.md says it is); multi-line parser messages (also traits/file.rs,
  shared helper); `check_trait`/`check_type` change state. Wiki lines (reviewer):
  Wiki: must-read wiki/pages/cli/traits.md — a refused file is exit code 1 through `Failure::rejected`, one `error:` line per problem; the pack import follows this, and `--json` puts them in `problems`
  Wiki: must-read wiki/pages/cli/types.md — the type file is the kernel's serde form read with `toml` parsing; its line now correctly says `toml` also writes for `itil pack export`
  Wiki: must-read wiki/pages/storage/persisting.md — each change runs in one immediate transaction and a refusal rolls back with no row or event left; `import_pack` follows `load_pack`'s own-transaction pattern, and the storage test checks the event count stays unchanged on a conflict
  Wiki: must-read wiki/pages/metamodel/development.md — ADR-011: unknown keys are refused, and checks on write match checks on read; `check_trait_fields` plus `add_to_library` run in the same order as `add_trait`, and an unknown key (`feilds`) is refused and named
  Wiki: read wiki/pages/cli/packs.md, wiki/pages/cli/commands.md, wiki/pages/cli/README.md, wiki/pages/storage/README.md, .claude/rules/clean-code.md
  Wiki: missing — no page says that `toml::de::Error::message()` can hold several lines
- 2026-10-12 Leader: merged into release/0.1; `scripts/check.sh` all groups pass.
