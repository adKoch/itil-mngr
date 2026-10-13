---
id: TSK-031
title: "Storage: record queries in the database"
status: completed
requirement: REQ-002
release: 0.2
branch: task/TSK-031-storage-query
depends_on: [TSK-030, TSK-042]
scope: [crates/storage/src/query.rs, crates/storage/src/query/**, crates/storage/src/record_table.rs, crates/storage/src/lib.rs, crates/storage/tests/query*.rs, crates/kernel/src/query.rs, crates/kernel/src/query/**, crates/kernel/src/lib.rs, wiki/pages/storage/persisting/records.md, wiki/pages/storage/query.md, wiki/pages/storage/README.md]
wiki:
  - wiki/pages/architecture/README.md   # the query type is kernel code with no IO; storage turns it into SQL
  - wiki/pages/metamodel/fields-and-traits.md   # field kinds, to compare numbers and dates as such
  - wiki/pages/storage/persisting/README.md   # each Database method, one immediate transaction
  - wiki/pages/storage/development.md   # SQLite practice found in earlier reviews
  - wiki/pages/development/rust.md   # tests in child modules, file size limit
rounds: { review: 1/3, defect: 0/3 }
approved_by: owner (chat, 2026-10-13 — REQ-002 "approved")
---
## Must read

[worker, reviewer]
- wiki/pages/storage/persisting/records.md   # closest model: `records_of_type`, `record_table` and how records are read
- wiki/pages/storage/README.md   # opening, the schema and where the columns are
- wiki/pages/metamodel/development.md   # ADR-011 for the new kernel type: unknown keys refused, write/read symmetry
- wiki/pages/testing/README.md   # Timing tests: compare two sizes, take the fastest of a few runs

[tester]
- wiki/pages/storage/README.md   # opening a database file of your own and the schema
- wiki/pages/testing/acceptance.md   # how the acceptance crate is built, to time against fetching all

## Goal
Storage answers a record query in the database — by type, state, state category, any field with comparisons, tag, built-in values, title text, with sort and limit — so nothing fetches every record to filter it (REQ-002 §2.2; owner: "fetching everything … will be outscaled very fast").

## Acceptance criteria
```gherkin
Scenario: Filters combine
  Given records of several types
  When a query asks for incidents in category active with impact = 1, tag prod and title containing "checkout"
  Then exactly the matching records come back, in key order

Scenario: Comparisons on numbers and dates
  When a query asks for priority <= 2 and planned_start before a given time
  Then numbers and datetimes compare as numbers and instants, not as text

Scenario: Built-in values
  Given assignment and due on
  When a query asks for assignee adam, or due before a time, or no assignee
  Then the matching records come back

Scenario: Sort and limit
  When a query sorts by a field or by updated time, descending, with a limit of 10
  Then at most 10 records come back in that order

Scenario: The database does the work
  Given 20,000 records
  When a query matches 10 of them
  Then it reads only what it needs (verified with the query plan or by timing against fetching all)
```

## Constraints
- The query is a kernel type (no IO); storage turns it into SQL with bound parameters only — no text from input in
  the SQL. Unknown fields or a wrong value kind are refused naming them.
- Crate roots (`lib.rs`): only this task's own lines (ADR-012). Stored data refuses unknown keys and reads back
  what was written (ADR-011). Tests use temporary database files, never the default one.

## Out of scope
- CLI options (TSK-036), indexes (TSK-037), saved views (TSK-038).

## Testing notes
- Storage integration tests on temporary files; a timing test follows wiki/pages/testing/README.md "Timing tests".

## Release notes
- Records are filtered in the database.

## Log
- 2026-10-13 Leader: created from REQ-002 (v0.2 plan).
- 2026-10-13 Leader: dispatched (wave 3) after TSK-042.
- 2026-10-13 Leader: worker submission @ 1132c99. Gap noted: no OR between conditions; the "urgent" view needs it →
  added to TSK-038 (kernel query module in its scope). Wiki lines (worker):
  Wiki: must-read wiki/pages/storage/persisting/records.md — listing returns records in key order by prefix then number; I reused that order (`KEY_ORDER`) as the default and as the tie-break
  Wiki: must-read wiki/pages/storage/README.md — schema 5 records columns (scope, assignee, assignment_group, due) are where built-in conditions read from
  Wiki: must-read wiki/pages/metamodel/development.md — ADR-011: `Query` and its parts refuse unknown keys; a test writes and reads back the same query
  Wiki: must-read wiki/pages/testing/README.md — Timing tests: fastest of a few runs, sizes taking turns, twice the margin; applied as query vs fetch-all, taken in turns, 3 runs
  Wiki: read wiki/pages/storage/builtin.md, wiki/pages/metamodel/builtin-traits.md, wiki/pages/metamodel/fields-and-traits.md, wiki/pages/architecture/README.md, wiki/pages/storage/development.md, wiki/pages/development/rust.md, wiki/pages/development/reviewing.md
  Wiki: created wiki/pages/storage/query.md
  Wiki: updated wiki/pages/storage/README.md (intro and Items table), wiki/pages/storage/persisting/records.md (listing line points to query_records)
  Wiki: missing — field names are unique across types' own fields too (TypeCatalog "keeps own field names unique across types"); fields-and-traits.md states it only for traits. Now noted in query.md.
- 2026-10-13 Leader: review round 1 — PASS (SQL all bound; timing ratio ~15x vs 4x asked). Follow-ups: field names
  with `"` break the JSON path → field-name character rule, new task before the RC; query size unbounded → TSK-036
  bounds the CLI options. Wiki lines (reviewer):
  Wiki: must-read wiki/pages/storage/persisting/records.md — `all_records()` returns key order by prefix then number; the new `KEY_ORDER` const keeps it and is the tiebreak for queries.
  Wiki: must-read wiki/pages/storage/README.md — schema and columns; the built-in columns (`scope`, `assignee`, `assignment_group`, `due`) that `builtin_column` maps to.
  Wiki: must-read wiki/pages/metamodel/development.md — ADR-011: `Query` refuses unknown keys and reads back what it wrote; the kernel tests `a_query_reads_back_what_was_written` and `a_stored_query_with_an_unknown_key_is_refused` cover this.
  Wiki: must-read wiki/pages/testing/README.md — Timing tests: twice the expected ratio and the fastest of a few runs in turns; the test asks for 4x where about 15x is measured.
  Wiki: read wiki/pages/development/reviewing.md, wiki/guidelines.md (width rule and the `covers:` exemption)
  Wiki: missing — field-name character rules: no page says which characters a field name may contain, which matters wherever a name goes into a JSON path.
- 2026-10-13 Leader: merged into release/0.2; `scripts/check.sh` all groups pass.
- 2026-10-13 Leader: review round 1 — PASS (SQL all bound; timing ratio ~15x vs 4x asked). Follow-ups: field names
  with `"` break the JSON path → field-name character rule, new task before the RC; query size unbounded → TSK-036
  bounds the CLI options. Wiki lines (reviewer):
  Wiki: must-read wiki/pages/storage/persisting/records.md — `all_records()` returns key order by prefix then number; the new `KEY_ORDER` const keeps it and is the tiebreak for queries.
  Wiki: must-read wiki/pages/storage/README.md — schema and columns; the built-in columns (`scope`, `assignee`, `assignment_group`, `due`) that `builtin_column` maps to.
  Wiki: must-read wiki/pages/metamodel/development.md — ADR-011: `Query` refuses unknown keys and reads back what it wrote; the kernel tests `a_query_reads_back_what_was_written` and `a_stored_query_with_an_unknown_key_is_refused` cover this.
  Wiki: must-read wiki/pages/testing/README.md — Timing tests: twice the expected ratio and the fastest of a few runs in turns; the test asks for 4x where about 15x is measured.
  Wiki: read wiki/pages/development/reviewing.md, wiki/guidelines.md (width rule and the `covers:` exemption)
  Wiki: missing — field-name character rules: no page says which characters a field name may contain, which matters wherever a name goes into a JSON path.
- 2026-10-13 Leader: merged into release/0.2 (crate-root conflict with TSK-043 kept both lines); `scripts/check.sh` all
  groups pass.
