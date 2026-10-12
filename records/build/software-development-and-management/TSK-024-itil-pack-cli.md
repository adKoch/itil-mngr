---
id: TSK-024
title: "The ITIL pack: base traits and six types in every new database (CLI)"
status: completed
requirement: REQ-001
release: 0.1
branch: task/TSK-024-itil-pack-cli
depends_on: [TSK-019]
scope: [crates/cli/pack/**, crates/cli/src/pack.rs, crates/cli/src/pack/**, crates/cli/src/main.rs, crates/cli/src/context.rs, crates/cli/src/commands/db/**, crates/cli/tests/support/**, crates/cli/tests/db*.rs, crates/cli/tests/pack*.rs, crates/acceptance/tests/cli_support/**, wiki/pages/cli/README.md, wiki/pages/cli/pack.md, wiki/pages/metamodel/itil-pack.md, wiki/pages/metamodel/README.md, wiki/pages/cli/traits.md, wiki/pages/cli/types.md, wiki/pages/testing/README.md]
wiki:
  - wiki/pages/cli/traits.md   # base-trait refusal on edit and remove; trait file form
  - wiki/pages/cli/types.md   # the type file form the pack uses
  - wiki/pages/storage/README.md   # Database::open, schema, where a fresh file is created
  - wiki/pages/architecture/README.md   # kernel validates, storage persists, cli loads the pack
  - wiki/pages/development/rust.md   # include_str, dependencies (ADR-009), crate roots (ADR-012)
rounds: { review: 2/3, defect: 0/3 }
approved_by: owner (chat, 2026-10-11 — M3 plan "ok", with questions 1 (a) and 2 as proposed)
---
## Must read
[worker, reviewer]
- wiki/pages/metamodel/fields-and-traits.md   # closest model: the trait library, base traits and add_base
- wiki/pages/metamodel/types-and-records.md   # type catalog, workflow, required_on: what the six types declare
- wiki/pages/cli/commands.md   # how a command group (db init) is laid out and tested
- wiki/pages/metamodel/development.md   # unknown keys refused when files are read (ADR-011): the pack TOML

[tester]
- wiki/pages/cli/README.md   # global options, exit codes, db commands
- wiki/pages/testing/README.md   # binary acceptance tests with a temporary database

## Goal
A new database starts with the ITIL defaults, so `itil record create incident` works on a fresh install
(REQ-001 §2.7, §1: "with the ITIL defaults available from the first start").

## Acceptance criteria
```gherkin
Scenario: A new database has the pack
  Given no database file
  When `itil type list` runs
  Then incident (INC), problem (PRB), change (CHG), service_request (REQ), release (REL) and task (TSK) are listed
  And `itil trait list` shows assignment, prioritization, categorization, service_context, planned_window and
    resolution as base traits

Scenario: Base traits are fixed
  When a base trait is edited or removed
  Then it is refused with exit code 1, naming the trait as a base trait

Scenario: An empty database on request
  When `itil db init --empty` runs for a new file
  Then the file has no traits and no types; `itil db init` without --empty creates it with the pack
  And either is refused, naming the file, when the file already exists

Scenario: Existing databases are left alone
  Given a database file created before, with or without the pack
  When any command opens it
  Then no trait or type is added

Scenario: The pack works end to end
  When an incident is created and moved new → in_progress → resolved → closed
  Then each move is saved
  And a change moved to authorize without backout_plan is refused naming it
```

## Constraints
- The pack's content is the owner-approved list in the release plan (M3, question 2): traits and fields, the six
  types with their prefixes, workflows, own fields and required_on rules; impact, urgency and priority are 1–4; a
  record can be cancelled from any state before closed where ITIL needs it.
- The pack is TOML files in the repository compiled into the binary, in the same form `itil trait add` and
  `itil type add` read (export and import, TSK-021, will use it). Loading it is one transaction.
- The kernel validates; storage loads the pack in one transaction (TSK-019); no new crate.
- A first command interrupted after creating the file but before the pack is loaded must not leave a database that
  later commands treat as a finished one without the pack (TSK-019 review: `created_file()` is true only once).
- Other command groups' tests keep testing what they tested; their shared test support may create empty databases.

## Out of scope
- Export and import (TSK-021), changing the pack after it is loaded, pack versions.

## Testing notes
- Binary tests on temporary database files.

## Release notes
- New databases start with the ITIL pack: six base traits and the types incident, problem, change, service request,
  release and task; `itil db init --empty` for a bare one.

## Log
- 2026-10-11 Leader: created from REQ-001 §2.7; owner decisions 2026-10-11 ("ok"): load on creating a new database,
  `itil db init --empty` to skip; pack content as proposed.
- 2026-10-11 Leader: split from TSK-019 after the librarian flagged it as too large; this is the CLI part (pack
  content, loading on a new file, `db init`, test support). Scope adds cli/traits.md, cli/types.md, testing/README.md.
  Status proposed until TSK-019 merges.
- 2026-10-11 Leader: TSK-019 merged (API: `Database::load_pack(&Pack, at)`, `Database::created_file()`); constraint added from its review (interrupted first open). Ready for dispatch.
- 2026-10-11 Leader: dispatched on its branch @ e8fbb97.
- 2026-10-11 Leader: worker submission @ 12a2efd. Pack content choices beyond the approved list accepted as within
  REQ-001 and to be shown to the owner in the RC checklist: traits per type; `cancelled` on all six types from every
  state before the last; incident reopen and on_hold moves; backout_plan required in authorize, scheduled and
  implement; impact/urgency/priority numbers 1–4 (priority not derived); resolution_code text; no resolution on
  service_request. Wiki lines (worker):
  Wiki: must-read wiki/pages/metamodel/fields-and-traits.md — add_base marks traits as base, and base traits refuse every edit and removal ("base traits are fixed"); the pack relies on this for scenario 2.
  Wiki: must-read wiki/pages/metamodel/types-and-records.md — RecordType's serde form (key, name, prefix, trait_keys, own_fields, workflow with explicit transitions, required_on) is the pack's type file form; the first state is the initial one.
  Wiki: must-read wiki/pages/cli/commands.md — the command group layout (Args + run in commands/db/mod.rs, Report for output, Failure::rejected for input refused before storage) and Sandbox-based binary tests.
  Wiki: must-read wiki/pages/metamodel/development.md — serialised kernel types refuse unknown keys (ADR-011), so the pack's TraitFile copy also uses deny_unknown_fields.
  Wiki: read wiki/pages/storage/persisting.md, wiki/pages/cli/traits.md, wiki/pages/cli/types.md, wiki/pages/development/rust.md, wiki/guidelines.md
  Wiki: created wiki/pages/cli/pack.md, wiki/pages/metamodel/itil-pack.md
  Wiki: updated wiki/pages/cli/README.md, wiki/pages/cli/traits.md, wiki/pages/metamodel/README.md (the "Candidate base traits" description was replaced by the settled pack traits; no rule line was changed), wiki/pages/testing/README.md
- 2026-10-11 Leader: review round 1 — CHANGES REQUESTED: (blocking) incident lacks the approved on_hold → resolved
  move; storage/README.md "Opening" made untrue. Leader decision: the `db` group's help line in crates/cli/src/cli.rs
  (finding 6) may change in this round. Wiki lines (reviewer):
  Wiki: must-read wiki/pages/metamodel/fields-and-traits.md — every edit or removal of a base trait is refused ("base traits are fixed"); `add_base` takes the pack's traits
  Wiki: must-read wiki/pages/metamodel/types-and-records.md — `chain` allows each state to move to the next only, the first state is the initial one; I used it to read the approved arrow lists as edges
  Wiki: must-read wiki/pages/cli/commands.md — a group lives in `commands/<group>/mod.rs` with `run(args, &Context)`, refusals are `Failure::rejected` (exit 1), binary tests use `Sandbox`
  Wiki: must-read wiki/pages/metamodel/development.md — kernel types refuse unknown keys when read (ADR-011); the pack's `TraitFile` copy keeps `deny_unknown_fields`
  Wiki: also used wiki/pages/storage/README.md, wiki/pages/storage/persisting.md (load_pack, created_file), wiki/pages/cli/pack.md, wiki/pages/metamodel/itil-pack.md, records/transition/release-management/v0.1-plan.md "M3 decisions"
  Wiki: missing — a note for reviewers to check pack workflows edge by edge against the approved chains; written to /home/adam/projects/itil-mngr/agents/reviewer/itil-pack-review.md
- 2026-10-11 Leader: worker resubmission @ 7e3c7d5 (on merge 81806cb of release/0.1 @ bc4b252). Wiki lines (worker):
  Wiki: must-read wiki/pages/metamodel/types-and-records.md — `Workflow` allows only the transitions it lists, so every step of the approved chain has to be written out, which is why on_hold → resolved was missing.
  Wiki: must-read wiki/pages/metamodel/fields-and-traits.md — base traits refuse every edit and removal; not changed this round.
  Wiki: must-read wiki/pages/cli/commands.md — clap help lines are the one-line doc comments on the `Command` variants in src/cli.rs.
  Wiki: must-read wiki/pages/metamodel/development.md — when a rule is enforced in one place, check that the matching path enforces it too; the new chain test covers this for the pack.
  Wiki: updated wiki/pages/metamodel/itil-pack.md, wiki/pages/storage/README.md (outside scope, ADR-012)
- 2026-10-11 Leader: review round 2 — PASS. Wiki lines (reviewer):
  Wiki: must-read wiki/pages/metamodel/fields-and-traits.md — every edit or removal of a base trait is refused ("base traits are fixed"); confirmed with `trait remove assignment --yes`
  Wiki: must-read wiki/pages/metamodel/types-and-records.md — `chain` allows each state to move to the next only; the approved arrow lists read as edges, now checked by the new unit test
  Wiki: must-read wiki/pages/cli/commands.md — refusals are `Failure::rejected` with exit code 1; `db init` on an existing file follows it
  Wiki: must-read wiki/pages/metamodel/development.md — kernel types refuse unknown keys when read (ADR-011); the pack's TOML is read through those types and `TraitFile` with `deny_unknown_fields`
  Wiki: also used wiki/pages/storage/README.md, wiki/pages/metamodel/itil-pack.md, wiki/pages/cli/pack.md
  Wiki: read /home/adam/projects/itil-mngr/agents/reviewer/itil-pack-review.md (round-1 note: check workflows edge by edge)
- 2026-10-11 Leader: merged into release/0.1 after TSK-020; `scripts/check.sh` all groups pass.
