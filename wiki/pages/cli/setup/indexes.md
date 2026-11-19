---
covers: [crates/cli/src/commands/indexes/**, crates/cli/tests/indexes*.rs]
reviewed: 2026-11-18
---
# Index commands

`itil index list|add|remove` keep chosen fields fast to query (REQ-002 §2.3). The commands call storage and print;
storage decides what is accepted (`../../storage/indexes.md`).

## Output
| Command | Human | `--json` |
|---|---|---|
| `list` | one line per value: `<name>  built-in` or `<name>  field` | `{"indexes": [{name, builtin}]}` |
| `add <field>` | `indexed field <field>` | `{"indexed": <field>}` |
| `remove <field>` | `removed the index on field <field>` | `{"removed": <field>}` |

The built-in values (`scope`, `assignee`, `assignment_group`, `due`) are listed first, then the fields by name.

## Refusals
Exit code 1 (`Failure::rejected`), one `error:` line naming the value: an unknown field (`no type has a field
"<field>"`: a field no type has, as in a query), a field or built-in value already indexed, removing a field not
indexed or a built-in value's index.

## Testing
`tests/indexes.rs` runs the binary on a new file (the ITIL pack, `configuration_item` and `impact`) and checks the
query after a removal through the storage crate.
