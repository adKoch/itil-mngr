---
covers: [crates/cli/src/pack.rs, crates/cli/src/pack/**, crates/cli/src/commands/db/**, crates/cli/pack/**]
reviewed: 2026-11-18
---
# Loading the ITIL pack

What the pack holds is in `../../metamodel/itil-pack/README.md`. This page is how the binary gives it to a new file.

## Compiled in
- `src/pack.rs` embeds the TOML files with `include_str!` and parses them into `storage::Pack` (`itil_pack()`). The
  types are read straight into `kernel::RecordType`; the traits through a copy of the `itil trait add` file form
  (`TraitFile`, no origin or version), since the command's reader takes a path. Both refuse unknown keys (ADR-011).
  The pack's `TraitFile` also reads an exclusive-window rule, an `[exclusive]` table (TSK-054, for `reservation`).
- A bad pack file is a bug, so parsing panics naming the file. `src/pack/tests.rs` checks that the kernel accepts
  the whole pack; `tests/pack_files.rs` adds each file with `itil trait add` / `itil type add`, so the form stays
  the same. Until `trait add` reads the rule (TSK-057), that test adds a copy of each trait file cut before its
  `[exclusive]` table, which must therefore be the file's last table.
- Storage loads it with `Database::load_pack` in one transaction and makes the traits base traits.
- The default views (`pack/views/*.toml`, the `itil view add` form) are not part of `storage::Pack` (an export
  carries views beside it, `README.md`): `itil_views()` parses them and `create_database` adds each with
  `add_view` after the modes, in the draft file, so they appear with the file or not at all. `tests/pack_files.rs`
  adds each file with `itil view add`.
- After the views it indexes the fields in `INDEXED_FIELDS` (`pack.rs`): `resource`, the key of the reservation's
  exclusive window, so the conflict check finds the reservations of a resource through the index
  (`../../storage/indexes.md`; Leader, 2026-11-18). Indexes are not part of a pack file: `pack import` into a
  database made before 0.3 adds no index; `itil index add resource` does.
- The pack also turns the built-in traits assignment and due on (`BUILTINS_ON` in `pack.rs`; Leader, 2026-10-13);
  scope stays off. The modes are not part of `storage::Pack`, so `itil pack export|import` does not carry them
  (`../setup/builtin.md`).

## A new file, whole or not at all
`pack::create_database(path, Contents::ItilPack | Contents::Empty, at)` builds the file under a draft name beside
it (`<file>.creating-<pid>`), loads the pack there, closes it and publishes it with a hard link. Then the draft is
removed. So:
- A command interrupted before the pack is loaded leaves only a draft; the next command finds no file and creates
  it again, with the pack and its modes. `Database::created_file()` alone could not tell this case apart: it is
  true only for the open that created the file.
- A hard link never replaces a file: when two processes create one file at once, the first wins and the second
  reports `Creation::AlreadyThere` and opens that one. `rename` would replace it.
- Closing the last connection writes the WAL back into the file; a `-wal` file left behind refuses the creation,
  since only the main file is published.
- Hard links need a file system that has them (any Linux one).

## Who calls it
- `Context::open_database`: when no file is at the path, create it with the pack, then open it. A file that exists
  is only opened and migrated; no trait or type is ever added to it.
- `itil db init [--empty]` (`commands/db/`): creates the file with the pack, or empty with `--empty` (no traits,
  types or built-in traits on); refused (exit code 1, `Failure::rejected`) naming the path when the file exists.
  JSON: `{"path", "created", "pack"}`. A file that exists keeps its modes, as it keeps its traits.
