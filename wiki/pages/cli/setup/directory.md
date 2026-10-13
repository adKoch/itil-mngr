---
covers: [crates/kernel/src/people.rs, crates/kernel/src/people/**, crates/storage/src/people.rs, crates/cli/src/commands/users/**, crates/cli/src/commands/groups/**, crates/cli/tests/users*.rs, crates/cli/tests/groups*.rs, crates/storage/tests/people*.rs]
reviewed: 2026-10-13
---
# Users and groups (the directory)

REQ-002 §2.1: the users and groups records can be assigned to are data the tool manages, like traits. Their keys
are the known names the assignment check reads when assignment is enforced (`../../metamodel/builtin-traits.md`).
No passwords or tokens (0.3). Removing or renaming is not built.

## Commands
| Command | Human | `--json` |
|---|---|---|
| `user add <key> [--name N]`, `user show` | `adam (Adam K)`, then `groups: dba` (or `none`) | `{key, name, groups}` |
| `user list` | one `user show` first line per user, or `no users` | `{"users": [{key, name}]}` |
| `group add <key> [--name N]`, `group show` | `dba (Name), 1 member`, a line per member | the group as stored |
| `group add-member <group> <user>` | the same as `group show` | the same as `group show` |
| `group list` | the first `group show` line per group, or `no groups` | `{"groups": [{key, name, members}]}` |

`name` is a display name, `null` when not given. Refusals (exit code 1, one `error:` line): `user "adam" already
exists`, `group "dba" already exists`, `there is no user "x"`, `there is no group "x"`, `user "adam" is already a
member of group "dba"`, `a user needs a key that is not blank`. A user and a group may share a key.

## Kernel
`People` (`crates/kernel/src/people.rs`) holds every `User` (`key`, optional `name`) and `Group` (`key`, optional
`name`, `members`: user keys in the order added) and decides each addition: `add_user`, `add_group`,
`add_member` (returns the `MemberAdded` event). `People::from_stored` re-adds stored rows, so a group naming an
unknown or repeated member is refused on read. `User`, `Group` and `MemberAdded` refuse unknown keys (ADR-011).

## Storage
`Database::people`, `add_user`, `add_group` and `add_group_member` (`crates/storage/src/people.rs`). Each change
reads the people through the kernel, asks it, then writes the row and its schema event in one immediate
transaction: `user_added` (the user), `group_added` (the group), `group_member_added` (`{group, user}`).
**Group membership lives in the group's JSON** (`groups.definition`, its `members` list); there is no membership
table. A refusal is `PeopleChangeError::Refused` (kernel) or `::Storage`; the CLI maps the first to
`Failure::rejected`. Stored people the kernel refuses read as `StorageError::Json`.

## Testing
Kernel unit tests in `people/tests.rs`; storage tests in `crates/storage/tests/people.rs` (kept after reopening,
the schema events, a refusal leaves no row or event, enforced assignment); binary tests in `tests/users.rs` and
`tests/groups.rs`.
