---
id: TSK-027
title: "Follow-ups: very large Markdown bodies, empty titles"
status: working
requirement: REQ-001
release: 0.1
branch: task/TSK-027-importer-and-title-follow-ups
depends_on: [TSK-023]
scope: [importers/markdown-records/**, crates/kernel/src/records.rs, crates/kernel/src/records/**, crates/kernel/src/problem.rs, wiki/pages/importers/markdown-records.md, wiki/pages/metamodel/types-and-records.md, wiki/pages/metamodel/fields-and-traits.md, wiki/pages/cli/records.md]
wiki:
  - wiki/pages/cli/records.md   # how `record create` and a title change print a refusal and exit (the importer reads it)
  - wiki/pages/importers/README.md   # importer rules and how importer tests run against `itil`
  - wiki/pages/metamodel/development.md   # write/read symmetry when a new check sits on one path
rounds: { review: 0/3, defect: 0/3 }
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
