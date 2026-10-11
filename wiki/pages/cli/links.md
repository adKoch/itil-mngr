---
covers: [crates/cli/src/commands/links/**, crates/cli/tests/links*.rs]
reviewed: 2026-10-11
---
# `itil link`

Connects records with named relations (`../metamodel/relations.md`). A record is given by its key (`INC-1`) or id.

| Command | Does |
|---|---|
| `link add <source> <kind> <target>` | Adds the link; prints `link added: INC-1 caused_by CHG-3` |
| `link remove <source> <kind> <target>` | Removes it; prints `link removed: ...` |
| `link list <record>` | Shows the links the record starts (`outgoing`) and receives (`incoming`) |

JSON: add and remove print `{"change", "source", "kind", "target"}` (keys); list prints
`{"record", "outgoing": [{"kind", "key", "id"}], "incoming": [...]}`, the other record's key and id in each entry.

Every refusal (unknown kind, unknown record, link to itself, duplicate, removing a link that is not there) comes
from the kernel or storage and exits with 1; an unknown kind lists the known ones.

Binary tests (`tests/links.rs`) seed the database through `storage` rather than `itil record`, so they do not depend
on the record commands.
