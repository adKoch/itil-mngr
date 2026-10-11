# Storage: pack on first open (TSK-019 review, 2026-10-11)

- `Database::created_file()` is decided by `!path.exists()` before `Connection::open`. It is true only for the open
  that made the file. If that process stops (crash, Ctrl-C, migration error) before `load_pack` commits, the file
  stays without its pack, and every later open says false. A caller that loads the pack only on
  `created_file()` never repairs it. The CLI task that uses it (TSK-024) should be checked for this.
- `load_pack` runs its own immediate transaction instead of `Database::write`, because `write` bodies can only fail
  with `StorageError`, which cannot name the refused trait or type (`PackError` does).
