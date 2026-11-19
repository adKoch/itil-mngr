---
covers: [crates/cli/src/commands/packs/file.rs, crates/cli/src/commands/packs/file/**, crates/storage/src/pack_import.rs, crates/storage/src/pack_import/**]
reviewed: 2026-10-13
---
# Writing a pack file

A pack file is TOML: `[[traits]]` first, then `[[types]]`, then `[[views]]`. `itil pack import <file>` adds what
the database lacks (`../cli/packs/README.md`); `itil pack export -` prints the database's own as a model to copy. It is
the form of the kernel's serde types, which refuse an unknown key (ADR-011).

## Example
A trait with two fields and a type that uses it and the pack's `categorization` (tried against a fresh database):
```toml
[[traits]]
key = "vendor"
name = "Vendor"
version = 1
origin = "custom"

[[traits.fields]]
name = "vendor_name"
kind = "text"
required = true

[[traits.fields]]
name = "contract_end"
kind = "datetime"

[[types]]
key = "contract"
name = "Contract"
prefix = "CON"
trait_keys = ["vendor", "categorization"]

[types.workflow]
states = ["draft", "active", "expired"]
transitions = [
  { from = "draft", to = "active" },
  { from = "active", to = "expired" },
]
```
Importing it prints `added trait vendor` and `added type contract`; again, `unchanged` for both.

## What each part takes
- A trait: `key`, `name`, optional `description`, `version` and `origin` (`base` or `custom`; write `custom`
  and `1`), and its fields. A field has `name`, `kind` and the checks `required`, `min`, `max`, `after` (another
  field of the trait) and `values` (for an enum). Kinds: `text`, `markdown`, `number`, `bool`, `datetime`, `enum`,
  `user_reference`, `record_reference`, `list` (`fields-and-traits/README.md`). Optional `[traits.exclusive]`:
  `on` (key fields), `start` and `end` (datetime fields of the trait), so no two open records with the same key
  overlap (`fields-and-traits/exclusive-windows.md`).
- A type: `key`, `name`, `prefix` (capital letters A-Z, one type each), `trait_keys` (traits of the file or the
  database), optional `own_fields` and `required_on` (a state, then the fields it needs), and `[types.workflow]`:
  `states` (the first is the initial one) and `transitions` of `{ from, to }` (`types/README.md`,
  `types/type-example.md`).
- A view: `key`, `name`, optional `description` and `[views.query]`, the query whose fields the types of the file
  or the database must have (`../storage/query/views.md`). For example a view of the contracts about to expire:
  `query = { types = ["contract"], conditions = [{ on = { field = "contract_end" }, test = { lt = { now = "30d" }
  } }] }` on one line after `[[views]]`, `key = "expiring"` and `name = "Expiring"`.
- The trait files of `itil trait add` and the type files of `itil type add` are the same shapes, one item each and,
  for a trait, without `version` and `origin` (`../cli/traits.md`, `../cli/setup/types.md`); so are the view files
  of `itil view add` (`../cli/find/views.md`).

## Before it is accepted
- Every item is checked and all conflicts are listed; a refusal changes nothing (`../cli/errors/README.md` has the
  messages). A key that exists with other content is a conflict:
  import does not edit what exists (`trait edit` does).
- A record is checked against the type when it is created or changed: `required = true` on `vendor_name` refuses
  `record create contract` without it (`vendor_name: is required`).
