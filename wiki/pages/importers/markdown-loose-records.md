---
covers: [importers/markdown-records/src/document/front_matter.rs, importers/markdown-records/src/import/states.rs, importers/markdown-records/src/workflow.rs]
reviewed: 2026-10-12
---
# Loose records in the Markdown importer

Real records are not always strict: a front-matter line that is not YAML, no `title`, a `status` to carry over.
The owner's decisions of 2026-10-12 (1a, 2a, 3a; TSK-028) let them import; the rest of the importer is in
`markdown-records.md`, the mapping keys in its `README.md`.

## Loose front-matter lines (1a)
- `document/front_matter.rs` reads strict YAML first; only when that fails is each top-level entry read alone: a
  key at column 0 with the indented, `-`, blank and comment lines after it.
- A one-line entry that is not YAML (`requirement: REQ-001 (rules: REQ-001-A §1)`) keeps the text after its first
  `: ` as a text value. Its file line number (the opening `---` is line 1) is printed on stdout before the file's
  outcome, on every run.
- A broken entry over several lines, or a line without `: `, still refuses the file with the strict parser's
  error. A key given twice is refused naming the line and the key (line 4 repeats the key `id`).

## Title fallback (2a)
- A title left out or empty (`title:`) takes `title_fallback`: `heading` is the body's first line starting `# `
  outside a fenced code block (```` ``` ```` or `~~~`, closed by the same marker), where `# ` is a shell comment;
  `id` is the file's own id. Without a fallback, or with no heading, the file is refused as before.
- `title: ""` is a written title: it goes to the tool, which refuses it.

## Status to state (3a)
- Only a type rule with `states` (status value = itil state) carries the status; other rules ignore it.
- After `record create`, `import/states.rs` asks `itil type show` for the workflow (once per type per run),
  `workflow.rs` finds the fewest transitions from the first state (breadth first), and each one is an
  `itil record move`, so the history has a `moved` event per step and stdout a `moved <key> to <state>` line.
- A status without a translation, a state the workflow lacks or cannot reach, or a move the tool refuses (a
  `required_on` field missing) refuses the file with the reason and `<key> stays in <state>`; the record stays.
- A record imported before is never moved: a second run moves nothing, even if the status changed.
