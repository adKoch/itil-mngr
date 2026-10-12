# markdown-records

Imports a folder of Markdown files with YAML front matter as `itil` records (REQ-001 §3). It talks to the tool only
by running `itil --json`, so it needs a built `itil` binary and none of the tool's crates.

## Run it
Inside `nix develop`, from the repository root:
```sh
cargo build -p cli
cargo run --manifest-path importers/markdown-records/Cargo.toml -- \
  importers/markdown-records/samples/records \
  --mapping importers/markdown-records/samples/mapping.toml \
  --db /path/to/trial.db --itil target/debug/itil
```
- `<folder>`: read with its subfolders; every `.md` file is a candidate.
- `--mapping <file>`: the mapping below.
- `--db <file>`: passed on to `itil --db`; without it `itil` picks its database as usual.
- `--itil <binary>`: the `itil` to run (default: `itil` on the `PATH`).

It prints one line per file: `<path>: created TSK-1`, `<path>: already imported as TSK-1`,
`<path>: skipped, <reason>`, and `<path>: linked TSK-1 depends_on TSK-2` per link added. It also prints
`<path>: moved TSK-1 to <state>` per move to a file's status, and `<path>: line 4 is not valid YAML, its value is
the text after the first ": "` per front-matter line read loosely. A refused file prints
`<path>: refused` and one `  error: <problem>` line per problem on stderr. The exit code is 1 when any file or link
was refused, 0 otherwise.

## The mapping file (TOML)
```toml
id = "id"                     # front-matter key with the file's own id (default "id")
title = "title"               # front-matter key with the title (default "title")
title_fallback = "heading"    # a file without a title takes the body's first `# ` heading, or "id" (default none)
status = "status"             # front-matter key with the status (default "status")
description_from_body = true  # the Markdown body becomes the description (default false)

[[types]]                     # tried in order; the first whose prefix the id starts with wins
id_prefix = "TSK-"
type = "task"                 # an itil type that exists in the database
fields = { team = "assignment_group", impact = "impact" }   # front-matter key = itil field
states = { completed = "done", working = "in_progress" }    # status value = itil state (default none)

[links]                       # front-matter key = relation kind; its value is one id or a list of ids
depends_on = "depends_on"
```
- Field values are passed as `--set field=value`: text, numbers and `true`/`false` as written, a list as comma
  separated items, so a list item holding a comma is refused. The tool reads them by the field's kind and refuses
  what does not fit. A title or body starting with `-` is fine; an empty title is refused by the tool.
- A title, body or value longer than one command-line argument may be (128 KiB on Linux) is refused; the other
  files still go in.
- A front-matter line that is not valid YAML (`requirement: REQ-001 (rules: REQ-001-A §1)`) gets the text after
  its first `: ` as its value, and the output names the line. A broken value over several lines is still refused.
- A file without a title (or with an empty `title:`) takes `title_fallback`; a `# ` line inside a fenced code
  block is no heading. Without a fallback, or without a heading to take, it is refused. `title: ""` is passed on and the tool refuses it.
- For a type with `states`, a new record is moved, one transition at a time, to the state its status translates
  to. A status with no translation, a state the workflow lacks or cannot reach, or a move the tool refuses (a
  field the state requires) is refused for that file; the record stays where it is. A type without `states`
  ignores the status.
- A file without front matter, without an id, or whose id no rule maps is skipped and is no problem.
- A link to an id that no imported file has is refused; the record itself stays. A link named twice is added once.

## Running it again
Each record gets the tag `markdown:<id>`. A file whose id is already tagged is reported as already imported and
left as it is (a changed file is not updated, nor moved to its status); its missing links are still added.

## Tests
`scripts/test.sh` runs them with `ITIL_BIN` set to the built binary. The sample records are in `samples/`;
`samples/lenient/` with `samples/lenient-mapping.toml` shows loose lines, a title fallback and statuses.
