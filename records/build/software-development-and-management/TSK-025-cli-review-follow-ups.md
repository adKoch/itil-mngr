---
id: TSK-025
title: "CLI: review follow-ups (set and clear of one field, refusal heading, parser messages)"
status: submitted
requirement: REQ-001
release: 0.1
branch: task/TSK-025-cli-review-follow-ups
depends_on: [TSK-020, TSK-021]
scope: [crates/cli/src/commands/records/change.rs, crates/cli/src/commands/records/change/**, crates/cli/tests/records_set.rs, crates/cli/tests/records_list_and_history.rs, crates/cli/src/commands/traits/file.rs, crates/cli/src/commands/types/source.rs, crates/cli/tests/types_commands.rs, crates/cli/src/commands/packs/file.rs, crates/cli/src/commands/packs/file/**, crates/cli/src/toml_problem.rs, crates/cli/src/main.rs, crates/cli/tests/traits.rs, crates/cli/tests/packs*.rs, wiki/pages/cli/records.md, wiki/pages/cli/packs.md, wiki/pages/cli/traits.md]
wiki:
rounds: { review: 0/3, defect: 0/3 }
approved_by: owner (chat, 2026-10-11 — M3 plan "ok"; follow-ups within REQ-001)
---
## Must read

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
