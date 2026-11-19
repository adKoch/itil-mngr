---
covers: [crates/cli/src/commands/db/settings.rs, crates/cli/src/context.rs, crates/storage/src/settings.rs, crates/cli/tests/db_me.rs, crates/storage/tests/settings.rs]
reviewed: 2026-11-18
---
# Me: who runs the command

REQ-002 §2.5, for views such as "mine" (TSK-038): the tool knows who runs a command, from `ITIL_USER` or from the
database's `me` setting.

## Who me is
- `Context::me(&database)` gives `Me { user, source }`, or `None`: `ITIL_USER` first, then the stored setting; a
  blank value counts as unset. `ITIL_USER` is read once, by `Context::new`; a value that is not UTF-8 counts as unset.
- Me need not name a known user (TSK-044): it is only compared with the values records hold, a new database has no
  users, and `ITIL_USER` is the same for every database.

## Commands
- `db info` adds a third line: `me: adam (from ITIL_USER)`, `me: adam (from the database)` or `me: not set; ...`
  naming both ways to set it. Its JSON gets `"me": "adam"`, left out when nobody is named, so the 0.1 object is
  unchanged then.
- `db set me <user>` prints `me is now adam`; with `ITIL_USER` set, also `ITIL_USER (eve) wins while it is set`.
  JSON: `{"setting": "me", "value": "adam"}`.

A blank value is refused before storage (`error: me cannot be blank`, exit code 1); another setting name is a usage
error (exit code 2, `expected one of me`).

## Storage
`storage/src/settings.rs` keeps the settings in the `settings` table (`../../storage/builtin.md`).
`Database::settings()` reads every row as one JSON object into `Settings` (`me`, `None` when never written), which
refuses a name it does not know (`StorageError::Json`, ADR-011). `set_setting(Setting::Me, value)` inserts or
replaces the row in one immediate transaction and keeps the value as given; it logs no event (a setting is local,
not managed data). `Setting::named` reads the word `db set` takes. `Settings` also holds `dashboard`, the view keys
`itil status` shows, which `set_dashboard` writes as one text, keys apart by a space; it is not a `Setting`, so
`db set` does not take it (`../find/status.md`).

## Testing
Storage tests `crates/storage/tests/settings.rs`, binary tests `crates/cli/tests/db_me.rs`. The binary tests remove
`ITIL_USER` from each child process and set it there when needed, never in the test's own environment.
