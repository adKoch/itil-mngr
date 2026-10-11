---
covers: [crates/cli/**]
reviewed: 2026-10-11
---
# Command line

The `itil` binary (`crates/cli`, ADR-009): an adapter that parses arguments, calls the kernel and storage, and prints.
It never validates on its own; the kernel decides and storage persists (`../architecture/README.md`).

## Global options
| Option | Meaning |
|---|---|
| `--db <PATH>` | The database file; without it `ITIL_DB`, then the default path (`../storage/README.md`) |
| `--json` | One JSON object on stdout; errors as one JSON object on stderr |

The file is created and migrated on first use (`Database::open`). Only commands that need the database open it.

## Commands
- `itil db info`: the path used and the schema version. JSON: `{"path": ..., "schema_version": ...}`.
- `itil trait list|show|add|edit|remove`: the trait library (`traits.md`).
- `itil type list|show|add|describe` (`types.md`); `itil record create|show|set|move|list|history` (`records.md`).
- `itil link add|remove|list`: relations between records (`links.md`).

## Errors and exit codes
- Exit code 0 on success, 1 when the kernel or storage refuses, a command rejects its input or the output cannot be
  written, 2 for a usage error (unknown command or option, clap shows the usage) or a group not built yet.
- A refusal writes `error: <problem>` to stderr, one line per problem (a record with several failed checks lists
  each). With `--json` stderr holds `{"error": <summary>, "problems": [<line>, ...]}`.
- `Failure` (`src/failure.rs`) holds the cases; a command returns `Result<(), Failure>` and `main` prints and exits.

## Items
| Item | What it covers |
|---|---|
| `commands.md` | How a command group is laid out, and how to add a command and its tests |
| `traits.md` | The `itil trait` commands: files, output, the removal impact |
| `types.md` | `itil type`: the type file, show, and the JSON Schema that describe prints |
| `links.md` | The `itil link` commands: kinds, output, errors |
| `records.md` | `itil record`: naming a record, reading `--set` values, listing, history output |
