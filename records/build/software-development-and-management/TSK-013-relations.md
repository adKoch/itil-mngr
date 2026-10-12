---
id: TSK-013
title: Relations between records (kernel, storage, itil link)
status: completed
requirement: REQ-001
release: 0.1
branch: task/TSK-013-relations
depends_on: [TSK-007, TSK-008, TSK-009]
scope: [crates/kernel/src/lib.rs, crates/kernel/src/relations.rs, crates/kernel/src/relations/**, crates/storage/**, crates/cli/src/commands/links/**, crates/cli/tests/links*.rs, Cargo.toml, Cargo.lock, wiki/pages/metamodel/relations.md, wiki/pages/metamodel/README.md, wiki/pages/storage/**, wiki/pages/cli/links.md]
wiki:
  - wiki/pages/metamodel/types-and-records.md   # records and events the relations attach to
  - wiki/pages/storage/development.md   # one transaction per change; checks on write and on read; testing storage
  - wiki/pages/development/rust.md   # shared Cargo.toml and Cargo.lock; binary tests; style limits
  - wiki/pages/glossary/metamodel.md   # terms: record, key, event log
rounds: { review: 1/3, defect: 0/3 }
approved_by: owner (chat, 2026-10-11 — M2 scope "3. ok")
---
## Must read
[worker, reviewer]
- wiki/pages/storage/README.md   # closest model: change and event in one transaction, numbered migrations, ids (ADR-010)
- wiki/pages/metamodel/README.md   # the base record has relations; this task adds relations.md to the folder
- wiki/pages/architecture/README.md   # kernel validates, storage persists, cli presents (ADR-008, ADR-006)
- wiki/pages/metamodel/development.md   # write/read symmetry (ADR-011); unknown keys refused

[tester]
- wiki/pages/testing/README.md   # layers and temporary databases
- wiki/pages/metamodel/README.md   # what a relation is

## Goal
Records are linked to each other by named relations — an incident caused by a change, a change that resolves a
problem — which are the backbone of ITIL work (REQ-001 §2.5).

## Acceptance criteria
```gherkin
Scenario: Two records are linked
  Given the records INC-1 and CHG-3
  When `itil link add INC-1 caused_by CHG-3` runs
  Then `itil link list INC-1` shows it as outgoing, `itil link list CHG-3` shows it as incoming, and --json gives both

Scenario: Only known relation kinds
  When a link of the kind "blames" is added
  Then it is refused with exit code 1, listing the known kinds: caused_by, resolves, depends_on, affects, duplicates,
    relates_to

Scenario: Bad links are refused
  Then a link to an unknown record, a record linked to itself, and the same link twice are each refused

Scenario: A link is removed
  When `itil link remove INC-1 caused_by CHG-3` runs
  Then neither record lists it any more

Scenario: Links are kept and logged
  Given links added and removed
  When the database is opened again
  Then the links read back, refer to the records' ids (ADR-010), and each add and remove is an event of the source
    record
```

## Constraints
- The relation kinds are a fixed set in the kernel for 0.1; the kernel validates, storage persists in one
  transaction with the event, the CLI changes only its own module and test files (TSK-009's layout).
- The schema change is the next numbered migration after TSK-007's.
- Tests use temporary database files.

## Out of scope
- Custom relation kinds, cascades over relations (automation, ADR-006), graph queries.

## Testing notes
- Kernel unit tests, storage integration tests, binary tests for the commands.

## Release notes
- `itil link add|remove|list` connect records with named relations.

## Log
- 2026-10-11 Leader: created from REQ-001 §2.5.
- 2026-10-11 Leader: librarian flagged the task as spanning kernel, storage and CLI; kept whole — it runs alone in wave 2 after TSK-007's migration, and its parts depend on each other.
- 2026-10-11 Leader: dispatched; also allowed: drop `link` from crates/cli/tests/command_groups.rs, the page's index line in wiki/pages/cli/README.md, crates/cli/Cargo.toml dependency lines, and the schema version expected in crates/cli/tests/database_options.rs.
- 2026-10-11 Leader: work interrupted by the quota stop and resumed; worker merged release/0.1 (f99c4ce) into the branch.
- 2026-10-11 Leader: worker submission @ 9251221 (on 826ecec merge and c37f55f; allowed shared edits only). Leader
  decision: link events as a separate `kernel::LinkEvent`, stored in the source record's log and kept out of
  `events_of`, is within the criteria ("each add and remove is an event of the source record"); showing them in
  `record history` is left for later. Wiki lines (worker):
  Wiki: must-read wiki/pages/storage/README.md — change and event in one transaction (`Database::write`), numbered migrations (added 0004), ids per ADR-010
  Wiki: must-read wiki/pages/metamodel/README.md — the base record has relations; added relations.md to its index
  Wiki: must-read wiki/pages/architecture/README.md — kernel validates, storage persists, cli presents; link rules are in the kernel, no IO there
  Wiki: must-read wiki/pages/metamodel/development.md — stored data is re-read through the kernel and unknown values refused, applied to the stored link kind
  Wiki: read wiki/pages/cli/README.md, wiki/pages/cli/commands.md, wiki/pages/storage/development.md, wiki/pages/development/rust.md
  Wiki: created wiki/pages/cli/links.md, wiki/pages/metamodel/relations.md
  Wiki: updated wiki/pages/cli/README.md, wiki/pages/metamodel/README.md, wiki/pages/storage/README.md (schema version 4 and a one-line link entry; the full storage description is in relations.md to stay under the 600-word page limit)
- 2026-10-11 Leader: review round 1 — PASS. Non-blocking: finding 1 (SQL mode passed as text in event_log.rs
  `payloads_of`) → TSK-017; finding 2 (stale "not built yet" help) is TSK-015; finding 4 (links not in `record
  history`) left for the owner. Wiki lines (reviewer):
  Wiki: must-read wiki/pages/storage/README.md — every accepted change appends its event in the same immediate transaction as the change (`Database::write`); checked that add_link/remove_link insert the link row and the event inside one `write`, and that migrations are numbered files appended to `MIGRATIONS` (0004 added).
  Wiki: must-read wiki/pages/metamodel/README.md — the base record has relations to other records; relations.md is added and indexed in the folder's item table.
  Wiki: must-read wiki/pages/architecture/README.md — kernel depends on no other workspace crate and does no IO; relations module uses only serde/std, validation in kernel, persistence in storage, presentation in cli.
  Wiki: must-read wiki/pages/metamodel/development.md — a rule checked on read is also checked on write, and stored types refuse unknown keys; the kind is checked on both paths, and `LinkEvent` and `Link` use deny_unknown_fields.
  Wiki: read wiki/guidelines.md (covers, 120-char wrap), wiki/pages/glossary/metamodel.md (event log), wiki/pages/cli/README.md, wiki/pages/cli/links.md, wiki/pages/metamodel/relations.md
  Wiki: also used .claude/rules/clean-code.md (rules 5, 11, 17)
  Wiki: missing — no page says that group help text in crates/cli/src/cli.rs must be updated when a group is built (note saved to /home/adam/projects/itil-mngr/agents/reviewer/cli-group-help-stale.md)
- 2026-10-11 Leader: merged into release/0.1; `scripts/check.sh` all groups pass on the merge.
