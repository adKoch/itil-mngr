---
covers: [crates/cli/src/commands/traits/**, crates/cli/tests/traits*.rs]
reviewed: 2026-10-12
---
# Trait commands

`itil trait list|show|add|edit|remove|restore` manage the trait library (ADR-005). The commands only read files,
call storage and print; the kernel decides what is accepted (`../metamodel/fields-and-traits/README.md`).

## Trait files
- TOML (ADR-009), or JSON when the file name ends in `.json`. Keys: `key`, `name`, optional `description`, and
  `[[fields]]` with the field definition keys (`name`, `kind`, `required`, `min`, `max`, `after`, `values`).
- `origin` and `version` are not written by the owner: `add` makes the trait custom at version 1, `edit` grows the
  version. Unknown keys are refused (ADR-011), as is an unreadable file (exit code 1, `Failure::rejected`): one
  `error: cannot read <file>: <problem> (line N)` line (`README.md`).
- `edit` takes the whole file: its `key` picks the trait and its `fields` are the complete new list, so only the
  safe edits pass (name, description, an added optional field).

## Output
| Command | Human | `--json` |
|---|---|---|
| `list` | one line per trait with its origin | `{"traits": [{key, name, origin, version}]}` |
| `show <key>` | name, origin, version, one line per field with kind and checks | the trait as stored |
| `add`, `edit` | the same as `show` | the same as `show` |
| `remove <key>` | the impact, then "nothing changed" | `{trait, removed, types, cleared_fields, rules, ...}` |
| `restore <key>` | the impact, then "nothing changed" | `{trait, restored, types, restored_fields, rules, ...}` |

## Removal
The `--json` removal object also holds `records_holding_values`: `[{type, records}]`.
`remove` without `--yes` calls `plan_trait_removal` and changes nothing; with `--yes` it calls `remove_trait` and
prints the same impact with `removed: true`. A base trait or an unknown key is refused by storage (exit code 1);
the base traits are the ITIL pack's (`packs/new-file.md`), and `edit` refuses them too, naming the trait.

## Restore
`restore` undoes the newest removal of the key the same way: without `--yes` `plan_trait_restore`, with it
`restore_trait`. The `--json` object also holds `records_getting_values` (record keys). A key present, never
removed, or a field name taken since is refused (exit code 1, naming it).

## Testing
Binary tests (`tests/traits.rs`, `tests/traits_removal.rs`, `tests/traits_restore.rs`) set up a type that uses a
trait through the storage crate, in a temporary database file.
