---
covers: [crates/cli/src/commands/scopes/**, crates/cli/tests/scopes*.rs, crates/kernel/src/scopes.rs, crates/kernel/src/scopes/**, crates/storage/src/scopes.rs, crates/kernel/src/people.rs, crates/kernel/src/people/**, crates/storage/src/people.rs, crates/cli/src/commands/users/**, crates/cli/src/commands/groups/**, crates/cli/tests/users*.rs, crates/cli/tests/groups*.rs, crates/storage/tests/people*.rs]
reviewed: 2026-10-13
---
# The directory: scopes, users and groups

REQ-002 §2.1. Scopes, users and groups are data the tool manages, like traits: a record's built-in `scope` value must
name a scope whenever the built-in trait scope is on, and with assignment enforced its assignee and group must name
a user and a group (`../../metamodel/builtin-traits.md`). Only adding, listing (and members) exist in 0.2;
removing, renaming, passwords and tokens are later.

## Scopes
- Kernel `Scope { key, name, description }` (description optional, empty by default) refuses unknown keys when
  read (ADR-011). `Scopes::add` refuses a blank key, a key holding whitespace (a record's value is matched whole),
  a blank name, and a key in use (`ScopeError`).
- Storage keeps each scope in the `scopes` table (key in `name`, the scope as JSON in `definition`) and rebuilds
  `Scopes` through the kernel on every read. `add_scope(scope, at)` writes the row and a `scope_added` schema event
  (payload: the scope, no record id) in one immediate transaction. Its error, `ScopesError`, is `Refused`
  (the kernel's `ScopeError`) or `Storage`, like `BuiltinModeError` (`../../storage/builtin.md`).
- The known names of a record change are the keys in the tables (`builtin::rules`), so a scope, user or group is
  known as soon as it is added.

## Users and groups
- Kernel `People` holds every `User` (`key`, optional display `name`) and `Group` (`key`, optional `name`,
  `members`: user keys in the order added), and decides `add_user`, `add_group` and `add_member` (which gives the
  `MemberAdded` event). `People::from_stored` re-adds stored rows, so an unknown or repeated member is refused on
  read. A user and a group may share a key.
- Storage: `Database::people`, `add_user`, `add_group`, `add_group_member`, each with its schema event in one
  immediate transaction: `user_added`, `group_added` (the item) and `group_member_added` (`{group, user}`).
  **Group membership lives in the group's JSON** (`groups.definition`); there is no membership table. The error,
  `PeopleChangeError`, is `Refused` or `Storage`.

## Commands
| Command | Human | `--json` |
|---|---|---|
| `scope add <key> --name <name> [--description <text>]` | `added scope <key>  <name>` | the scope as stored |
| `scope list` | one line per scope, `<key>  <name>  (<description>)`, or `no scopes` | `{"scopes": [scope]}` |
| `user add <key> [--name N]`, `user show` | `adam (Adam K)`, then `groups: dba` (or `none`) | `{key, name, groups}` |
| `user list` | the first `user show` line per user, or `no users` | `{"users": [user]}` |
| `group add <key> [--name N]`, `group show` | `dba, 1 member`, one line per member | the group as stored |
| `group add-member <group> <user>` | the same as `group show` | the same as `group show` |
| `group list` | the first `group show` line per group, or `no groups` | `{"groups": [group]}` |

A refusal exits with code 1 and one line, for example `error: scope "checkout" already exists`,
`error: scope key "check out" cannot hold spaces`, `error: there is no user "adma"` or
`error: user "adam" is already a member of group "dba"`.

## Testing
Kernel unit tests (`scopes/tests.rs`, `people/tests.rs`), storage tests (`tests/scopes.rs`, `tests/people.rs`:
reopening, the events, a refusal keeps nothing, enforced assignment) and binary tests (`crates/cli/tests/`
`scopes.rs`, `users.rs`, `groups.rs`). `scopes.rs` and `tests/people.rs` check a record change against the
directory through the storage crate; `record create|set --scope` with an added scope and `--assignee` with
assignment enforced are tested through the binary in `builtin_values.rs` and `builtin_refusals.rs` (TSK-033).
