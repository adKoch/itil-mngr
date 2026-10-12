---
id: TSK-027
title: "Follow-ups: very large Markdown bodies, empty titles"
status: completed
requirement: REQ-001
release: 0.1
branch: task/TSK-027-importer-and-title-follow-ups
depends_on: [TSK-023]
scope: [importers/markdown-records/**, crates/kernel/src/records.rs, crates/kernel/src/records/**, crates/kernel/src/problem.rs, wiki/pages/importers/markdown-records.md, wiki/pages/metamodel/types-and-records.md, wiki/pages/metamodel/fields-and-traits.md, wiki/pages/cli/records.md]
wiki:
  - wiki/pages/cli/records.md   # how `record create` and a title change print a refusal and exit (the importer reads it)
  - wiki/pages/importers/README.md   # importer rules and how importer tests run against `itil`
  - wiki/pages/metamodel/development.md   # write/read symmetry when a new check sits on one path
rounds: { review: 2/3, defect: 0/3 }
approved_by: owner (chat, 2026-10-11 — M3 plan "ok"; follow-ups within REQ-001)
---
## Must read

[worker, reviewer]
- wiki/pages/importers/markdown-records.md   # closest model: the importer flow, refusal handling and exit codes this task extends
- wiki/pages/metamodel/types-and-records.md   # where records are created and fields changed (the title check)
- wiki/pages/metamodel/fields-and-traits.md   # `Problem` and `Reason` (problem.rs), how a refusal is reported

[tester]
- wiki/pages/testing/README.md   # how importer and binary tests run on temporary databases

## Goal
One file can never stop an import, and every record has a real title (findings from the TSK-023 review; REQ-001
§2.1, §3).

## Acceptance criteria
```gherkin
Scenario: A very large body is reported, not fatal
  Given a Markdown file whose body is larger than one command-line argument may be (over 128 KiB)
  When the importer runs
  Then that file is reported with its path and the reason, the other files are imported, and the exit code is 1

Scenario: An empty title is refused
  When a record is created, or its title changed, with an empty or blank title
  Then it is refused naming the title, and nothing is saved

Scenario: An empty title in a file is reported
  Given a Markdown file with `title: ""`
  When the importer runs
  Then that file is reported as refused and the others are imported
```

## Constraints
- The importer still talks to the tool only through `itil` (REQ-001 §3). The kernel validates the title.

## Out of scope
- Raising the size limit of descriptions in the tool.

## Testing notes
- Kernel unit tests; importer process tests with generated files.

## Release notes
- Records need a title; the importer reports oversized files instead of stopping.

## Log
- 2026-10-12 Leader: created from the TSK-023 review round 2 (findings 1, 2). Empty title refused: Leader decision
  within REQ-001 (the base record has a title).
- 2026-10-12 Leader: scope adds metamodel/fields-and-traits.md and cli/records.md (librarian flag; cli/records.md is
  shared text with TSK-025). Dispatched on its branch, merged up to the references batch.
- 2026-10-12 Leader: worker submission @ 5dcb9a5. Noted for the owner at the RC: in 0.1 no command changes a record's
  title (title is a base field; `--set title=…` is refused as unknown), so "or its title changed" is met by that
  refusal. Wiki lines (worker):
  Wiki: must-read wiki/pages/importers/markdown-records.md — itil exit code 1 refuses one file and the run goes on, but any other failure (such as the binary not starting) stops the run; so an oversized argument has to become a refusal before the spawn.
  Wiki: must-read wiki/pages/metamodel/types-and-records.md — create, change_fields and move_to check the whole record through `problems`; the title check went into create only, so existing records are not locked.
  Wiki: must-read wiki/pages/metamodel/fields-and-traits.md — title is in RESERVED_FIELD_NAMES, so a `title` field edit is refused as UnknownField; refusals are Problem plus Reason.
  Wiki: also used wiki/pages/metamodel/development.md — write/read symmetry: the title check is on write only and records are not re-checked on read, so no stored database stops loading.
  Wiki: also used wiki/pages/importers/README.md — importer tests run with ITIL_BIN from the test group.
  Wiki: updated wiki/pages/metamodel/types-and-records.md — the blank-title rule (REQ-001, Leader decision) and why it is checked in create only.
  Wiki: updated wiki/pages/importers/markdown-records.md — oversized-argument refusals (MAX_ARG_STRLEN, ArgumentListTooLong), empty title passed on to the tool, unit tests for itil.
  Wiki: updated wiki/pages/cli/records.md — one line: create refuses an empty or blank --title (kernel check).
- 2026-10-12 Leader: review round 1 — CHANGES REQUESTED: (blocking) importers/markdown-records/src/itil.rs is 204 lines
  with no exception marker. The Leader's title decision was confirmed with the binary. Wiki lines (reviewer):
  Wiki: must-read wiki/pages/importers/markdown-records.md — `itil` exit code 1 refuses one file and the run continues; any other failure stops the run, so no file's content may cause exit code 2. The pre-check and the `ArgumentListTooLong` handling keep that true.
  Wiki: must-read wiki/pages/metamodel/types-and-records.md — `Schema::problems` returns every problem, and `create`/`change_fields`/`move_to` check the whole record they would leave. Putting the title check only in `create` is the deliberate exception, and the page now says so.
  Wiki: must-read wiki/pages/metamodel/fields-and-traits.md — a `Problem` is a field name plus a `Reason`. `Problem("title", Reason::Required)` gives the message "title: is required".
  Wiki: also used .claude/rules/clean-code.md (rules 3 and 11); wiki/pages/cli/records.md
  Wiki: missing nothing in the wiki states the 200-line file limit or that the lint check does not enforce it. Note for the librarian: /home/adam/projects/itil-mngr/agents/reviewer/file-length-soft-limit.md
- 2026-10-12 Leader: worker resubmission @ e9c17fa (on merge b209c3f of release/0.1 with TSK-025). Wiki lines (worker):
  Wiki: must-read wiki/pages/importers/markdown-records.md — itil exit code 1 refuses one file and the run goes on, but any other failure stops the run; so an oversized argument has to become a refusal before the spawn.
  Wiki: must-read wiki/pages/metamodel/types-and-records.md — create, change_fields and move_to check the whole record through `problems`; the title check went into create only.
  Wiki: must-read wiki/pages/metamodel/fields-and-traits.md — title is in RESERVED_FIELD_NAMES, so a `title` field edit is refused as UnknownField.
  Wiki: updated wiki/pages/importers/markdown-records.md — the argument-size check is named in `src/itil/arguments.rs`; unit tests listed as `itil/arguments`.
  Wiki: updated wiki/pages/metamodel/types-and-records.md — the reviewer's wording for why the title check is in create only.
- 2026-10-12 Leader: review round 2 — PASS. Wiki lines (reviewer):
  Wiki: must-read wiki/pages/importers/markdown-records.md — `itil` exit code 1 refuses one file and the run continues; the oversized-argument refusal follows that path, and the page now names `src/itil/arguments.rs`.
  Wiki: must-read wiki/pages/metamodel/types-and-records.md — the title is checked only in `create`; an edit of `title` is refused as `UnknownField`. I confirmed both with the binary.
  Wiki: must-read wiki/pages/metamodel/fields-and-traits.md — a `Problem` is a field name plus a `Reason`. `Problem("title", Reason::Required)` gives "title: is required".
  Wiki: also used wiki/pages/cli/records.md; .claude/rules/clean-code.md (rules 3 and 11)
- 2026-10-12 Leader: merged into release/0.1; `scripts/check.sh` all groups pass.
