---
covers: [crates/cli/src/main.rs, crates/cli/src/cli.rs, crates/cli/src/context.rs, crates/cli/src/failure.rs, crates/cli/src/toml_problem.rs, crates/cli/Cargo.toml]
reviewed: 2026-10-13
---
# Command line

The `itil` binary (`crates/cli`, ADR-009): an adapter that parses arguments, calls the kernel and storage, and prints.
It never validates on its own; the kernel decides and storage persists (`../architecture/README.md`).

## Global options
| Option | Meaning |
|---|---|
| `--db <PATH>` | The database file; without it `ITIL_DB`, then the default path (`../storage/README.md`) |
| `--json` | One JSON object on stdout; errors as one JSON object on stderr |

A missing file is created with the ITIL pack on first use; an existing one is only migrated (`pack.md`). Only
commands that need the database open it.

## Commands
- `itil db info`: the path, the schema version and who "me" is (`setup/me.md`; JSON: `path`,
  `schema_version`, `me`).
- `itil db set me <user>`: store who runs the commands; `ITIL_USER` wins over it (`setup/me.md`).
- `itil db init [--empty]`: create the file with the pack (assignment and due on, the default views), or without
  traits, types, views and built-in traits on; refused if it exists.
- `itil trait list|show|add|edit|remove|restore`: the trait library (`traits.md`).
- `itil type list|show|add|describe|edit` (`setup/types.md`); `itil record create|show|set|move|list|history|related`
  (`records.md`, `find/list.md`, `find/history.md`, `find/related.md`).
- `itil index list|add|remove`: indexes on fields, to keep a query fast (`setup/indexes.md`).
- `itil builtin list|set`: the modes of the built-in traits (`setup/builtin.md`).
- `itil scope add|list`: the scopes records may be given (`setup/directory.md`).
- `itil link add|remove|list`: relations between records (`links.md`).
- `itil view list|show|add|remove`: saved queries, run with `record list --view` (`find/views.md`).
- `itil status [set <view>...]`: the dashboard of views with their records (`find/status.md`).
- `itil pack export|import <file>`: the traits, types and views as TOML, (`packs.md`).
- `itil user add|list|show`, `itil group add|list|show|add-member`: users, groups and members
  (`setup/directory.md`).

## Errors and exit codes
- Exit code 0 on success, 1 when the kernel or storage refuses, a command rejects its input or the output cannot be
  written, 2 for a usage error (unknown command or option, clap shows the usage).
- A refusal writes `error: <problem>` to stderr, one line per problem (a record with several failed checks lists
  each). With `--json` stderr holds `{"error": <summary>, "problems": [<line>, ...]}`.
- `Failure` (`src/failure.rs`) holds the cases; a command returns `Result<(), Failure>` and `main` prints and exits.
- A file that is not valid TOML is one `error:` line naming the file, the parser's message and its line number:
  `src/toml_problem.rs` joins the message's lines (the parser may write two) and drops its source excerpt. Every
  command that reads a TOML file uses it (`trait add|edit`, `type add`, `pack import`).

## Items
| Item | What it covers |
|---|---|
| `commands.md` | How a command group is laid out, and how to add a command and its tests |
| `traits.md` | The `itil trait` commands: files, output, the removal impact |
| `setup/` | Setting up what records may hold: types, built-in trait modes, the directory (scopes, users, groups) |
| `links.md` | The `itil link` commands: kinds, output, errors |
| `records.md` | `itil record`: naming a record, reading `--set` values, create, set, move |
| `find/` | Finding and focusing: `record list`, related records, views, status, their refusals |
| `pack.md` | How a new file gets the ITIL pack: compiled-in files, creation whole or not at all, `db init` |
| `packs.md` | `itil pack export\|import`: the export file, the all-or-nothing import and its conflicts |
| `errors.md` | The refusals of each command, their messages and exit codes |
