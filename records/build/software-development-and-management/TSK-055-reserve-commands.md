---
id: TSK-055
title: "CLI: itil reserve, release and extend"
status: completed
requirement: REQ-003
release: 0.3
branch: task/TSK-055-reserve-commands
depends_on: [TSK-052, TSK-053, TSK-054]
scope: [crates/cli/src/commands/reservations.rs, crates/cli/src/commands/reservations/**, crates/cli/src/cli.rs, crates/cli/src/commands.rs, crates/cli/tests/reservations*.rs, crates/cli/tests/command_groups.rs, wiki/pages/cli/**]
wiki:
  - wiki/pages/cli/errors/README.md   # exit codes; code 3 from TSK-053 and usage errors for a missing --for or --until
  - wiki/pages/cli/records/set.md   # `extend` changes the end through the same change as `record set`
  - wiki/pages/metamodel/itil-pack/README.md   # the reservation type from TSK-054 and its states
  - wiki/pages/cli/README.md   # the command table to add three rows to
  - wiki/pages/cli/find/list.md   # time filters, to list reservations in tests
rounds: { review: 1/3, defect: 0/3 }
approved_by: owner (chat, 2026-11-18 — REQ-003 "Approved")
---
## Must read
[worker, reviewer]
- wiki/pages/cli/commands.md   # adding a command group: layout, `Context`, `Report`, the lists to keep true
- wiki/pages/cli/records/README.md   # closest model: the record commands these shortcuts wrap (create, move, set)
- wiki/pages/cli/setup/me.md   # "me" as the default holder and the hint when it is not set

## Goal
Testers, scripts and agents reserve a resource for a time window, release it early and extend it with one command
each, holder "me" by default, with `--json` (REQ-003 §2.4, §2.5).

## Acceptance criteria
```gherkin
Scenario: Reserve
  Given me is adam and RES-1 is free
  When `itil reserve RES-1 --for 2h`
  Then it prints the new RSV key held by adam from now for two hours, exit code 0

Scenario: Taken
  Given alice holds RES-1 until 14:30 in RSV-5
  When `itil reserve RES-1 --from now --until 13:00`
  Then exit code 3 naming alice, 14:30 and RSV-5

Scenario: An end is required
  When `itil reserve RES-1` has neither --for nor --until
  Then exit code 2 saying one of them is needed

Scenario: Release and extend
  When adam runs `itil release RSV-7`, then another reserves RES-1 from now
  Then RSV-7 ends now in a done state and the new reservation is accepted;
  and `itil extend RSV-8 --for 1h` into a held window exits with 3

Scenario: Ended reservations free the resource
  Given RSV-9 for RES-1 ended an hour ago and was never released
  When `itil reserve RES-1 --for 1h`
  Then it is accepted
```

## Constraints
- The commands are shortcuts over the record commands: the same records, events and history.
- The resource may be any record key (REQ-003 §4). With me unset, `--holder` is needed, saying how to set me.
- `cli.rs`, `commands.rs`: only this task's own lines (ADR-012). Tests use temporary database files.

## Out of scope
- Waiting or queueing, several resources at once, "any free database" (REQ-003 §5).

## Testing notes
- Binary tests; the time the command sees can be fixed (TSK-052).

## Release notes
- `itil reserve`, `itil release` and `itil extend` reserve shared resources; a taken one exits with 3.

## Log
- 2026-11-18 Leader: references set by the librarian @ 555ca9e.
- 2026-11-18 Leader (from TSK-052): `Command::Record` sits at clippy's large_enum_variant limit; a new command variant here may need boxing in cli.rs (in scope).
- 2026-11-18 Leader: dispatched to the worker (wave 4), branch from release/0.3 @ e2eb601.
- 2026-11-18 Leader: worker submission @ 037f15e (on release/0.3 @ e2eb601): reserve checks the resource exists;
  release is two writes (set end, then move to done). Wiki lines (worker):
  Wiki: must-read wiki/pages/cli/commands.md — a group's own `use` line in cli.rs keeps concurrent tasks off the shared one; I also updated its group list (ADR-012).
  Wiki: must-read wiki/pages/cli/records/README.md — create prints the key and JSON is `{id, key, record}`; reserve follows the same output.
  Wiki: must-read wiki/pages/cli/setup/me.md — `Context::me` gives ITIL_USER then the stored setting; with none, refuse with `HOW_TO_SET_ME`.
  Wiki: also used wiki/pages/cli/errors/README.md, wiki/pages/cli/errors/records.md, wiki/pages/metamodel/itil-pack/README.md, wiki/pages/metamodel/itil-pack/reservations.md, wiki/pages/cli/records/typed-times.md, wiki/pages/metamodel/time-input.md
  Wiki: created wiki/pages/cli/reservations.md
  Wiki: updated wiki/pages/cli/README.md (three command rows and an item line), wiki/pages/cli/commands.md (group list: `reservations` exports a function per command), wiki/pages/cli/errors/records.md (reserve/extend conflicts point to reservations.md)
- 2026-11-18 Leader: sent to the reviewer (round 1).
- 2026-11-18 Leader: review round 1 — PASS (merge with release/0.3 @ e702232 passes all groups). Non-blocking:
  (1) a blank `--holder` is accepted, and a `required` text field takes an empty value in general → RC/follow-up;
  (2) `--for -1h` gives clap's confusing message; (3) release is two writes; (4) release of a not-yet-started
  window prints its future end. Wiki lines (reviewer):
  Wiki: must-read wiki/pages/cli/commands.md — a group's own `use` line in cli.rs keeps concurrent tasks off the shared one (ADR-012); the group list and README "Commands" are lists to correct under ADR-012, which the change does.
  Wiki: must-read wiki/pages/cli/records/README.md — `record create` prints only the key and JSON `{id, key, record}`; reserve matches both.
  Wiki: must-read wiki/pages/cli/setup/me.md — a blank me counts as unset and `db set me` refuses a blank value; used for finding 1.
  Wiki: read wiki/pages/development/reviewing.md, wiki/pages/metamodel/itil-pack/reservations.md
  Wiki: also used agents/reviewer/exclusive-window-probes.md, agents/reviewer/typed-time-cli-probes.md (run checks on the merge result; fixing ITIL_NOW/TZ)
  Wiki: missing — whether a `required` text field may be blank (the kernel accepts `--set holder=`); no page says
- 2026-11-18 Leader: merged into release/0.3 (6871fd6); `scripts/check.sh` all groups pass.
