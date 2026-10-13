---
covers: [crates/cli/src/commands/scopes/**, crates/cli/tests/scopes*.rs, crates/kernel/src/scopes.rs, crates/kernel/src/scopes/**, crates/storage/src/scopes.rs]
reviewed: 2026-10-13
---
# The directory: scopes

REQ-002 §2.1. Scopes are data the tool manages, like traits: a record's built-in `scope` value must name one of
them whenever the built-in trait scope is on (`../../metamodel/builtin-traits.md`). Only adding and listing exist
in 0.2; removing, renaming and enforcing scopes by tokens are later.

## Model
- Kernel `Scope { key, name, description }` (description optional, empty by default) refuses unknown keys when
  read (ADR-011). `Scopes::add` refuses a blank key, a key holding whitespace (a record's value is matched whole),
  a blank name, and a key in use (`ScopeError`).
- Storage keeps each scope in the `scopes` table (key in `name`, the scope as JSON in `definition`) and rebuilds
  `Scopes` through the kernel on every read. `add_scope(scope, at)` writes the row and a `scope_added` schema event
  (payload: the scope, no record id) in one immediate transaction. Its error, `ScopesError`, is `Refused`
  (the kernel's `ScopeError`) or `Storage`, like `BuiltinModeError` (`../../storage/builtin.md`).
- The known scopes of a record change are the keys in the table (`builtin::rules`), so a scope is known as soon as
  it is added.

## Commands
| Command | Human | `--json` |
|---|---|---|
| `scope add <key> --name <name> [--description <text>]` | `added scope <key>  <name>` | the scope as stored |
| `scope list` | one line per scope, `<key>  <name>  (<description>)`, or `no scopes` | `{"scopes": [scope]}` |

A refused scope exits with code 1 and one line, for example `error: scope "checkout" already exists` or
`error: scope key "check out" cannot hold spaces`.

## Testing
Kernel unit tests (`scopes/tests.rs`), storage tests (`tests/scopes.rs`: reopening, the event, a stored unknown
key) and binary tests (`crates/cli/tests/scopes.rs`). The binary test checks a record change against
CLI-added scopes through the storage crate; `record create|set --scope` with a scope added by `itil scope add` is
tested in `builtin_values.rs` (TSK-033).
