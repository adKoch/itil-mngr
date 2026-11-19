---
covers: [crates/kernel/src/people.rs, crates/kernel/src/people/**, crates/storage/src/people.rs, crates/cli/src/commands/users/**, crates/cli/src/commands/groups/**, crates/cli/tests/users*.rs, crates/cli/tests/groups*.rs, crates/storage/tests/people*.rs]
reviewed: 2026-11-18
---
# Users and groups

Split from `directory.md` (scopes, and the commands of the directory).

- Kernel `People` holds every `User` (`key`, optional display `name`) and `Group` (`key`, optional `name`,
  `members`: user keys in the order added), and decides `add_user`, `add_group` and `add_member` (which gives the
  `MemberAdded` event). `People::from_stored` re-adds stored rows, so an unknown or repeated member is refused on
  read. A user and a group may share a key.
- Storage: `Database::people`, `add_user`, `add_group`, `add_group_member`, each with its schema event in one
  immediate transaction: `user_added`, `group_added` (the item) and `group_member_added` (`{group, user}`).
  **Group membership lives in the group's JSON** (`groups.definition`); there is no membership table. The error,
  `PeopleChangeError`, is `Refused` or `Storage`.
