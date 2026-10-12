---
id: TSK-028
title: "Importer: lenient front-matter lines, title fallback, status to state"
status: completed
requirement: REQ-001
release: 0.1
branch: task/TSK-028-importer-lenient-title-status
depends_on: []
scope: [importers/markdown-records/**, wiki/pages/importers/**]
wiki:
  - wiki/pages/importers/README.md   # how an importer is built and checked (own Cargo project, ITIL_BIN)
  - wiki/pages/testing/README.md   # importer process tests and the check groups
  - wiki/pages/metamodel/types-and-records.md   # workflow and the Moved events the history shows
  - wiki/pages/cli/types.md   # workflow states and transitions as the tool reports them
rounds: { review: 1/3, defect: 0/3 }
approved_by: owner (chat, 2026-10-12 — "1a 2a 3a")
---
## Must read

[worker, reviewer]
- wiki/pages/importers/markdown-records.md   # closest model: the importer's flow, mapping and problem rules to extend
- wiki/pages/cli/records.md   # the `record create`, `move` and `list` the importer calls, and their refusals

[tester]
- wiki/pages/importers/markdown-records.md   # what the importer does and how it reports files
- wiki/pages/testing/acceptance.md   # how the black-box importer tests build and run it

## Goal
The owner's real Markdown records import fully: front-matter lines that are not strict YAML, files without a title
and their status all come across (REQ-001 §3 acceptance: "the owner points it at the playground's records and gets
them as records in `itil`"; found in final testing).

## Acceptance criteria
```gherkin
Scenario: A front-matter line that is not valid YAML is still read
  Given a file whose front matter has `requirement: REQ-001 (rules: REQ-001-A §1–§4)`
  When the importer runs
  Then the value is the text after the first `: `, the file is imported, and the output names the file and line read
    this way

Scenario: A title fallback
  Given a mapping that names a title fallback (the first `#` heading, or the id) and a file without `title`
  When the importer runs
  Then the record's title is taken from the fallback; without a fallback the file is still refused

Scenario: Status becomes state
  Given a mapping that translates `status: completed` to the state `done` for tasks
  When the importer runs
  Then the record is moved through its type's workflow to `done`, each move in its history
  And a status with no translation, or a state the workflow cannot reach, is reported for that file and the record
    stays in its first state

Scenario: A second run still adds nothing
  When the importer runs again on the same folder
  Then every file is reported as already imported
```

## Constraints
- The importer still talks to the tool only through `itil` (REQ-001 §3) and knows nothing of the playground.
- Owner decisions 2026-10-12: 1a, 2a, 3a (release plan, "Decisions after final testing").

## Out of scope
- Updating records that were imported before (a changed file is not re-imported).

## Testing notes
- Process tests with sample files in the importer's own folder; the playground is not used in tests.

## Release notes
- The importer reads loose front-matter lines, takes a title fallback and carries status over as state.

## Log
- 2026-10-12 Leader: created from final testing checkpoint 1 and the owner's decisions 1a, 2a, 3a.
- 2026-10-12 Leader: referenced (librarian @ 9b037e4); dispatched on its branch.
- 2026-10-12 Leader: worker submission @ ca136ad. Wiki lines (worker):
  Wiki: must-read wiki/pages/importers/markdown-records.md — problems the importer finds itself are refused per file and the run goes on (exit 1); I used the same pattern for status problems.
  Wiki: must-read wiki/pages/cli/records.md — `record move` prints the moved record and refuses with exit code 1 (a transition the workflow does not allow, `required_on`); I used it to step through the workflow.
  Wiki: read wiki/pages/importers/README.md, wiki/pages/cli/types.md, wiki/pages/metamodel/types-and-records.md, wiki/guidelines.md
  Wiki: created wiki/pages/importers/markdown-loose-records.md
  Wiki: updated wiki/pages/importers/markdown-records.md, wiki/pages/importers/README.md
- 2026-10-12 Leader: review round 1 — PASS. Finding 1 (a `# ` comment inside a code fence is taken as the heading,
  silently giving a wrong title) → small follow-up on branch task/TSK-028b-heading-outside-fences before the RC.
  Wiki lines (reviewer):
  Wiki: must-read wiki/pages/importers/markdown-records.md — positionals follow `--` and text is joined to its option, so no file content may cause exit code 2. I checked that `move_record` uses `record move -- <key> <state>` and that a loose title starting with `-` imports.
  Wiki: must-read wiki/pages/cli/records.md — `move` prints `<key> moved to <state>` with JSON `{"id","key","record"}`, and a refused change exits 1 and saves nothing. The importer reads `record.state` from create's JSON and treats exit 1 from move as a per-file refusal.
  Wiki: read wiki/pages/development/reviewing.md, wiki/guidelines.md, wiki/pages/importers/README.md, wiki/pages/importers/markdown-loose-records.md
  Wiki: also used crates/cli/pack/types/*.toml (workflow transitions, to check shortest paths)
- 2026-10-12 Leader: merged into release/0.1; `scripts/check.sh` all groups pass.
- 2026-10-12 Leader: follow-up (TSK-028b) submission @ 45fc369: heading taken outside code fences; a repeated key
  is named. Wiki lines (worker):
  Wiki: must-read wiki/pages/importers/markdown-records.md — the importer's own problems are refused per file and the run goes on; the repeated-key refusal follows this.
  Wiki: must-read wiki/pages/cli/records.md — the tool refuses an empty or blank title; a file whose only `# ` lines are in code blocks gets no heading and is refused before the tool runs, as before.
  Wiki: updated wiki/pages/importers/markdown-loose-records.md
- 2026-10-12 Leader: TSK-028b review — PASS. Wiki lines (reviewer):
  Wiki: must-read wiki/pages/importers/markdown-records.md — the importer refuses problems it finds itself, per file, on stderr. I checked that the repeated key comes out as one `error:` line for that file and the run goes on (exit 1).
  Wiki: must-read wiki/pages/cli/records.md — `record create` refuses an empty or blank `--title`. A file whose fences hide every heading gets no fallback title and is refused before `itil` is called, as before.
  Wiki: read wiki/pages/importers/markdown-loose-records.md, wiki/pages/development/reviewing.md
- 2026-10-12 Leader: TSK-028b merged into release/0.1; `scripts/check.sh` all groups pass.
