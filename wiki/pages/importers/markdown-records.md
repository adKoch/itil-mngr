---
covers: [importers/markdown-records/**]
reviewed: 2026-10-12
---
# Markdown records importer

`importers/markdown-records` reads a folder of Markdown files with YAML front matter and a mapping file, and makes
records and links with `itil record create` and `itil link add`. How to run it and the mapping file's keys are in
its `README.md`; its inputs are only the folder and the mapping, so it knows no project's records.

## Flow (`src/import.rs`)
1. `itil record list` gives every record tagged `markdown:<id>`: the files imported before, by id.
2. Each `.md` file, in path order, is read (`document.rs`: front matter between `---` lines, then the body) and
   planned (`plan.rs`): the id picks the type by the first matching `id_prefix`; title, mapped fields,
   references and status are read. It is skipped (no front matter, no id, no type for the id), already imported,
   created, or refused.
3. A created record whose rule has `states` is moved to its status's state (`markdown-loose-records.md`).
4. Then the links: for each file whose record exists, `itil link list` gives the links it starts and the missing
   ones are added. Records come first so a file may refer to one read after it.

## Decisions
- The `markdown:<id>` tag is the only mark of an import; the importer keeps no state. A second run finds every file
  and adds nothing; a changed file is not updated (out of scope).
- Values pass as `--set field=text` (`values.rs`): scalars as written, lists comma separated
  (`../cli/records/README.md`). The importer checks no kind or range; the tool's refusal is printed as it is.
- Every text from a file is joined to its option (`--title=<text>`) and positionals follow `--` (`itil.rs`): clap
  reads a separate argument starting with `-` (a body opening with a list) as an option and exits with 2.
- Problems the importer finds itself are refused the same way: an unreadable file, a missing title, a nested value,
  a list item holding a comma (the tool would split it), an id two files give, a link to an id no imported file
  has. A link a file names twice is planned once.
- An argument longer than Linux allows (`MAX_ARG_STRLEN`, 128 KiB with its closing zero byte; a large body;
  `src/itil/arguments.rs`) is refused before `itil` runs, naming its option (`--description is 204814 bytes`):
  the start would fail. A start that fails because all arguments together are too long (`ArgumentListTooLong`)
  is refused the same way.
- The tool refuses an empty or blank title (`title: is required`); the importer passes `title: ""` on.
- Loose front-matter lines, the title fallback and statuses: `markdown-loose-records.md`.
- `itil` exit code 1 is a refusal of one file and the run goes on; any other failure (the binary missing, exit code
  2, unreadable JSON) stops the run with `error:`, so no file's content may cause exit code 2.
- The importer prints to stdout per file, link, move and loose line, and refusals to stderr; exit code 1 when
  anything was refused.

## Tests
- Unit tests (`src/*/tests.rs`): front matter (strict and loose), values, mapping, plan, workflow steps,
  oversized arguments (`itil/arguments`).
- `tests/import.rs`, `tests/problems.rs`, `tests/lenient.rs`: the built importer and `itil` (`ITIL_BIN`) on a
  temporary database, with the sample records in `samples/` (`records/` imports cleanly, `refused/` holds a file
  the tool refuses, `lenient/` with `lenient-mapping.toml` holds loose lines, a heading title and statuses).
