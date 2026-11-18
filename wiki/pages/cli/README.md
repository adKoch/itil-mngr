---
covers: [crates/cli/src/main.rs, crates/cli/src/cli.rs, crates/cli/src/context.rs, crates/cli/src/failure.rs, crates/cli/src/toml_problem.rs, crates/cli/Cargo.toml]
reviewed: 2026-11-18
---
# Command line

The `itil` binary (`crates/cli`, ADR-009): an adapter that parses arguments, calls the kernel and storage, and prints.
It never validates on its own; the kernel decides and storage persists (`../architecture/README.md`).

## Global options
| Option | Meaning |
|---|---|
| `--db <PATH>` | The database file; without it `ITIL_DB`, then the default path (`../storage/README.md`) |
| `--json` | One JSON object on stdout; errors as one JSON object on stderr |
| `--utc` | Times in text in UTC; `ITIL_UTC=1` too (`records/times-for-people.md`) |

A missing file is created with the ITIL pack on first use; an existing one is only migrated (`packs/new-file.md`). Only
commands that need the database open it. Exit codes and how refusals are shown: `errors/README.md`.

## Commands
One row per command; the page holds the output and the refusals. A new command is a new row (`commands.md`).

| Command | Page | `--json` |
|---|---|---|
| `db info` | `setup/me.md` | `{path, schema_version, me}` |
| `db set me <user>` | `setup/me.md` | `{setting, value}` |
| `db init [--empty]` | `packs/new-file.md` | `{path, created, pack}` |
| `trait list\|show\|add\|edit` | `traits.md` | `{traits: [...]}`; the trait as stored |
| `trait remove\|restore` | `traits.md` | the impact: `{trait, removed\|restored, types, ...}` |
| `type list\|show\|add\|edit` | `setup/types.md` | `{types: [...]}`; the type as stored |
| `type describe` | `setup/types.md` | the JSON Schema |
| `record create\|set\|move` | `records/README.md`, `records/set.md` | `{id, key, record}` |
| `record show` | `records/README.md` | the record, built-in values under `record.builtin` |
| `record list` | `find/list.md` | an array of records |
| `record history` | `find/history.md` | `[{at, kind, event}]` |
| `record related` | `find/related.md` | `[{key, id, record, shared, linked}]` |
| `index list\|add\|remove` | `setup/indexes.md` | `{indexes: [...]}`; `{indexed}`; `{removed}` |
| `builtin list\|set` | `setup/builtin.md` | `{builtin: {...}}`; `{builtin, mode, changed}` |
| `scope add\|list` | `setup/directory.md` | the scope; `{scopes: [...]}` |
| `user add\|list\|show` | `setup/directory.md`, `setup/people.md` | `{key, name, groups}`; `{users: [...]}` |
| `group add\|list\|show\|add-member` | `setup/directory.md`, `setup/people.md` | the group; `{groups: [...]}` |
| `link add\|remove\|list` | `links.md` | `{change, source, kind, target}`; `{record, outgoing, incoming}` |
| `view list\|show\|add\|remove` | `find/views.md` | `{views: [...]}`; the view; `{removed}` |
| `status [set <view>...]` | `find/status.md` | `{views: [...]}`; `{dashboard: [keys]}` |
| `reserve <record> (--for\|--until)` | `reservations.md` | `{id, key, record}` |
| `release <reservation>` | `reservations.md` | `{id, key, record}` |
| `extend <reservation> (--for\|--until)` | `reservations.md` | `{id, key, record}` |
| `pack export\|import <file>` | `packs/` | `{path, traits, types, views}`; `{added, ...}` |

## Items
| Item | What it covers |
|---|---|
| `commands.md` | How a command group is laid out, and how to add a command and its tests |
| `traits.md` | The `itil trait` commands: files, output, the removal impact |
| `setup/` | Setting up what records may hold: types, built-in trait modes, the directory (scopes, users, groups) |
| `links.md` | The `itil link` commands: kinds, output, errors |
| `reservations.md` | `itil reserve`, `release` and `extend`: shortcuts over the record commands for reservations |
| `records/` | `itil record`: naming a record, reading `--set` values, create, set, move; `record set` |
| `find/` | Finding and focusing: `record list`, related records, views, status |
| `packs/` | How a new file gets the ITIL pack; `itil pack export\|import`: the export file, the all-or-nothing import |
| `errors/` | How errors are shown, exit codes, and the refusals of each command group |
