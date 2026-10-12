---
id: TSK-023
title: "Markdown importer: records from a folder of Markdown files"
status: completed
requirement: REQ-001
release: 0.1
branch: task/TSK-023-markdown-importer
depends_on: [TSK-024]
scope: [importers/markdown-records/**, scripts/lib/groups.sh, scripts/format.sh, docs/checks.md, wiki/pages/importers/**, wiki/pages/README.md, wiki/pages/architecture/README.md, wiki/pages/testing/README.md, wiki/pages/glossary/**]
wiki:
  - wiki/pages/cli/types.md   # the types and fields the mapping targets
  - wiki/pages/architecture/README.md   # importers are separate programs coupled only through the CLI
  - wiki/pages/testing/README.md   # test group and its 300 s budget (the importer's tests join it)
  - wiki/pages/glossary/project.md   # terms: records, check groups
rounds: { review: 2/3, defect: 0/3 }
approved_by: owner (chat, 2026-10-11 — M3 plan "ok", question 3 (a))
---
## Must read
[worker, reviewer]
- wiki/pages/cli/records.md   # closest model: record create/--set value forms and JSON output the importer parses
- wiki/pages/cli/links.md   # link add and its kinds: references become links
- wiki/pages/cli/README.md   # global options, --json, exit codes the importer relies on
- wiki/pages/development/rust.md   # style limits and dependency rules (ADR-009) in a Cargo project outside the workspace

[tester]
- wiki/pages/testing/README.md   # layers; how importer tests run in the test group
- wiki/pages/cli/records.md   # what the importer's output is checked against

## Goal
Markdown records with front matter become records in `itil`, so existing project records (such as the gamedev
playground's) move into the tool (REQ-001 §3).

## Acceptance criteria
```gherkin
Scenario: Files become records
  Given a folder of Markdown files with front matter and a mapping file (front-matter keys to types, title and fields)
  When the importer runs against a database
  Then each mapped file is a record of its type with the mapped fields, and the importer prints each file's new key

Scenario: References become links
  Given front-matter keys that name other records (e.g. requirement: REQ-001)
  When the import runs
  Then they are links of the mapped kind between the imported records

Scenario: A second run adds nothing
  When the importer runs again on the same folder and database
  Then every file is reported as already imported and nothing changes

Scenario: Refused files are reported
  Given a file whose values the tool refuses
  Then its path and the tool's problems are printed, the other files are imported, and the exit code is 1

Scenario: Barely coupled
  Then the importer builds and is tested without the tool's crates, talks to it only by running `itil` (--json),
    and its tests use sample records kept in its own folder
```

## Constraints
- A Rust program in its own folder with its own Cargo files, not a member of the workspace (owner, 2026-10-11).
- YAML front matter is read with serde_norway, approved for the importer only (ADR-009, owner 2026-10-11).
- Knows nothing of the playground: a folder and a mapping file are its only inputs (REQ-001 §3).
- Its tests run in the test group within the budget (ADR-008).

## Out of scope
- Writing back to Markdown, watching a folder, importing comments or file bodies beyond one description field.

## Testing notes
- Tests run the built `itil` against temporary databases with the sample records.

## Release notes
- `importers/markdown-records` imports Markdown records with front matter through the `itil` CLI.

## Log
- 2026-10-11 Leader: created from REQ-001 §3; owner decision 2026-10-11 ("ok"): Rust, own Cargo project.
  Open: a YAML front-matter parser is not on ADR-009's crate list (owner).
- 2026-10-11 Leader: scope widened to the wiki pages the librarian flagged (references batch @ 6e0c97a).
- 2026-10-11 Leader: owner approved serde_norway for the importer ("a sounds good"); recorded in ADR-009.
- 2026-10-11 Leader: TSK-024 merged; ready for dispatch.
- 2026-10-11 Leader: dispatched on its branch @ 2ea9d31.
- 2026-10-11 Leader: worker submission @ 736b094. Follow-up noted: docs/checks.md and scripts/format.sh do not cover
  the importer (outside scope). Wiki lines (worker):
  Wiki: must-read wiki/pages/cli/records.md — create prints JSON `{"id","key","record"}` and `--set` reads lists as comma-separated items by the item kind, so the importer passes values as text and reads `key`
  Wiki: must-read wiki/pages/cli/links.md — `link list` JSON has `outgoing: [{"kind","key","id"}]`, used to skip links that already exist; refusals exit 1
  Wiki: must-read wiki/pages/cli/README.md — exit 1 is a refusal with `{"error","problems"}` on stderr, 2 a usage error; the importer treats only 1 as a per-file refusal
  Wiki: must-read wiki/pages/development/rust.md — crates only from ADR-009's list; Cargo.lock committed and built `--locked`; check_file_size covers importers/ and skips `<package>/target/`
  Wiki: read wiki/guidelines.md, wiki/pages/cli/types.md, wiki/pages/cli/pack.md, wiki/pages/metamodel/itil-pack.md, wiki/pages/metamodel/relations.md, wiki/pages/development/wiki.md
  Wiki: created wiki/pages/importers/README.md, wiki/pages/importers/markdown-records.md
  Wiki: updated wiki/pages/README.md, wiki/pages/architecture/README.md, wiki/pages/testing/README.md, wiki/pages/glossary/project.md, wiki/pages/glossary/README.md
  Wiki: missing how to format and check a Cargo project outside the workspace (docs/checks.md, scripts/format.sh are outside this task's scope)
- 2026-10-11 Leader: review interrupted by a session stop and resumed.
- 2026-10-12 Leader: review round 1 — CHANGES REQUESTED: (blocking) a title or body starting with `-` makes `itil`
  exit 2 and stops the whole run. Leader decision: scripts/format.sh and docs/checks.md added to scope (finding 5),
  so formatting and the checks page cover the importer. Wiki lines (reviewer):
  Wiki: must-read wiki/pages/cli/records.md — `record list` has no limit, so `imported_keys` sees every tagged record. `--set` reads a list as comma separated items (finding 3).
  Wiki: must-read wiki/pages/cli/links.md — a duplicate link and a link to itself are refusals with exit 1 (finding 2). `link list` JSON is `{"outgoing": [{"kind","key","id"}]}`, which matches `LinkList`.
  Wiki: must-read wiki/pages/cli/README.md — exit 1 means refused, with `{"error","problems"}` on stderr under --json. Exit 2 is a usage error, which is what a title or description starting with `-` causes (finding 1).
  Wiki: must-read wiki/pages/development/rust.md — crates come from ADR-009's list only (serde_norway approved for this importer). Unit tests are in `<module>/tests.rs`, and the change follows both.
  Wiki: read wiki/pages/architecture/README.md, wiki/pages/testing/README.md, wiki/pages/glossary/project.md, wiki/pages/importers/README.md, wiki/pages/importers/markdown-records.md, .claude/rules/clean-code.md
  Wiki: also used scripts/lib/check_file_size.py — it does walk `importers/` and skip `<package>/target/`, as the new importers README says
  Wiki: missing how text from files must be passed to `itil` when it may start with `-` (written up in /home/adam/projects/itil-mngr/agents/reviewer/cli-hyphen-values.md for the librarian)
- 2026-10-12 Leader: worker resubmission @ 993bc3e (on merge 5530da4 of release/0.1). Wiki lines (worker):
  Wiki: must-read wiki/pages/cli/records.md — `--set` splits a list at commas by item kind, which is why a list item holding a comma is now refused
  Wiki: must-read wiki/pages/cli/links.md — link add refusals exit 1 (the duplicate "already linked" case of finding 2)
  Wiki: must-read wiki/pages/cli/README.md — exit 2 is a clap usage error, the cause of finding 1
  Wiki: must-read wiki/pages/development/rust.md — `scripts/format.sh` fixes what `cargo fmt --check` in lint finds, so it now covers the importer
  Wiki: updated wiki/pages/importers/markdown-records.md (values joined to options and `--`; comma items; repeated links), wiki/pages/importers/README.md (format.sh formats the importer)
- 2026-10-12 Leader: review round 2 — PASS. Non-blocking → TSK-027: a body over 128 KiB (one argument's limit) stops
  the run; `itil record create --title ""` is accepted. Wiki lines (reviewer):
  Wiki: must-read wiki/pages/cli/records.md — `--set` splits a list at commas, which is why refusing an item that holds a comma is right.
  Wiki: must-read wiki/pages/cli/links.md — the kernel refuses a duplicate link, which the plan now avoids by planning each link once.
  Wiki: must-read wiki/pages/cli/README.md — exit code 2 is a usage error. The importer stops on it, and the page markdown-records.md now says no file's content may cause it.
  Wiki: must-read wiki/pages/development/rust.md — unit tests sit in `<module>/tests.rs`; the new tests follow this.
  Wiki: read wiki/pages/importers/README.md, wiki/pages/importers/markdown-records.md, docs/checks.md
  Wiki: missing the per-argument size limit when a program runs `itil` with file text (added to /home/adam/projects/itil-mngr/agents/reviewer/cli-hyphen-values.md for the librarian)
- 2026-10-12 Leader: merged into release/0.1; `scripts/check.sh` all groups pass.
