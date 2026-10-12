---
id: TSK-025
title: "CLI: review follow-ups (set and clear of one field, refusal heading, parser messages)"
status: completed
requirement: REQ-001
release: 0.1
branch: task/TSK-025-cli-review-follow-ups
depends_on: [TSK-020, TSK-021]
scope: [crates/cli/src/commands/records/change.rs, crates/cli/src/commands/records/change/**, crates/cli/tests/records_set.rs, crates/cli/tests/records_list_and_history.rs, crates/cli/src/commands/traits/file.rs, crates/cli/src/commands/types/source.rs, crates/cli/tests/types_commands.rs, crates/cli/src/commands/packs/file.rs, crates/cli/src/commands/packs/file/**, crates/cli/src/toml_problem.rs, crates/cli/src/main.rs, crates/cli/tests/traits.rs, crates/cli/tests/packs*.rs, wiki/pages/cli/records.md, wiki/pages/cli/packs.md, wiki/pages/cli/traits.md, wiki/pages/cli/types.md, wiki/pages/cli/README.md]
wiki:
  - wiki/pages/cli/README.md   # error line format, exit codes, JSON output of a refusal
  - wiki/pages/cli/types.md   # `type add` reading and its refusal of an unreadable file
  - wiki/pages/metamodel/development.md   # ADR-011 rules on reading files into kernel types, unknown keys
  - wiki/pages/testing/README.md   # binary tests and how the listing-speed test is run
rounds: { review: 1/3, defect: 0/3 }
approved_by: owner (chat, 2026-10-11 — M3 plan "ok"; follow-ups within REQ-001)
---
## Must read
[worker, reviewer]
- wiki/pages/cli/records.md   # closest model: `record set`, its readable edits and the refusal that lists both kinds of problem
- wiki/pages/cli/traits.md   # `trait add` file reading, one of three readers whose parser message changes
- wiki/pages/cli/packs.md   # `pack import` file reading and its refusals

[tester]
- wiki/pages/cli/records.md   # expected behaviour of `record set` and its refusals
- wiki/pages/cli/README.md   # the `error:` line and `--json` error form

## Goal
The command line says exactly what happens: a set that names one field twice is not silently reordered, the same
kind of refusal has one heading, and a file that cannot be read is named on one line (findings from the TSK-020 and
TSK-021 reviews; REQ-001 §2.4, §2.8).

## Acceptance criteria
```gherkin
Scenario: One field set and cleared in one command
  When `itil record set CHG-1 --clear backout_plan --set backout_plan=x` runs
  Then it is refused with exit code 1 naming backout_plan, and the record is unchanged

Scenario: One heading for a refused set
  When a set is refused for an unreadable value, or only for a value the kernel refuses
  Then `--json` gives the same `error` text in both cases, with every problem in `problems`

Scenario: Unreadable files are named on one line
  When `itil trait add`, `itil type add` or `itil pack import` reads a file with a TOML syntax error
  Then the refusal is one `error:` line naming the file, the problem and its line number

Scenario: Listing speed is checked without depending on a slow machine
  Then the 1,000-record listing test still guards the speed of `record list` but does not fail on a loaded machine
```

## Constraints
- Only the files in scope; the parser-message helper is shared, not copied (clean-code rule 17).

## Out of scope
- Input size bounds (ADR-012 rule 3: none for now).

## Testing notes
- Binary tests on temporary database files.

## Release notes
- Clearer refusals from `itil record set` and when a file cannot be read.

## Log
- 2026-10-12 Leader: created from the TSK-020 review (findings 1–3) and the TSK-021 review (finding 2).
- 2026-10-12 Leader: scope adds cli/types.md and cli/README.md (librarian flag; the shared parser-message helper).
- 2026-10-12 Leader: dispatched on its branch @ be5d54b.
- 2026-10-12 Leader: worker submission @ fae07eb. Wiki lines (worker):
  Wiki: must-read wiki/pages/cli/records.md — set saves the `--set` edits, then the `--clear` ones, so a set and a clear of one field would silently end cleared; that is why the conflict is refused
  Wiki: must-read wiki/pages/cli/traits.md — an unreadable trait file is `Failure::rejected` with exit code 1; its `error: cannot read <file>: ...` form is kept
  Wiki: must-read wiki/pages/cli/packs.md — reading the pack file already gave the parser's message on one line with its line number; now it is the shared helper
  Wiki: read wiki/pages/cli/README.md, wiki/pages/cli/types.md, wiki/pages/testing/README.md
  Wiki: updated wiki/pages/cli/README.md (one-line TOML error, `src/toml_problem.rs`), wiki/pages/cli/records.md (set refusal heading, set/clear conflict, how the listing-speed test works), wiki/pages/cli/types.md, wiki/pages/cli/traits.md, wiki/pages/cli/packs.md (one-line form, shared helper)
- 2026-10-12 Leader: review round 1 — PASS (two nitpicks left). Wiki lines (reviewer):
  Wiki: must-read wiki/pages/cli/records.md — `record set` applies the `--set` edits in their order, then the `--clear` ones. I used it to confirm the set-and-clear refusal is needed and that two `--set` of one field must keep their order.
  Wiki: must-read wiki/pages/cli/traits.md — reading a trait file refuses unknown keys and an unreadable file with exit code 1 and `Failure::rejected`. I checked the new one-line form `error: cannot read <file>: <problem> (line N)` against the binary.
  Wiki: must-read wiki/pages/cli/packs.md — reading a pack file prints the parser's message on one line with its line number. It now points to the shared `src/toml_problem.rs`, which I confirmed for `pack import`.
  Wiki: read wiki/pages/cli/README.md, wiki/pages/cli/types.md, wiki/pages/testing/README.md, .claude/rules/clean-code.md
  Wiki: also used agents/reviewer/cli-set-clear-order.md (earlier note: how to reach the unreadable-value path)
- 2026-10-12 Leader: merged into release/0.1; `scripts/check.sh` all groups pass.
