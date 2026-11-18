---
covers: [crates/cli/src/commands/packs/**, crates/cli/tests/packs*.rs, crates/storage/src/pack_import.rs, crates/storage/src/pack_import/**]
reviewed: 2026-11-18
---
# Pack import: all or nothing

Split from `README.md` (the export file and the commands).

`Database::import_pack_with_views(&Pack, &[View], at)` (`crates/storage/src/pack_import.rs`; `import_pack(&Pack,
at)` is the same without views) runs in one immediate transaction:
- A trait, type or view whose key is stored with identical content (a trait's origin and version included) is
  `unchanged`.
- A new one is added in memory through the kernel, a trait with its own origin (`add_to_library`): the kernel
  refuses a field name in use, a bad workflow, an unknown trait. A view goes through `Views::add` against the types
  as they will be with the file's own, so a view on a field no type has is refused (`view "x": no type queried has
  a field "colour"`); the key is named once, so a bad key is `view "a b": the key cannot hold spaces` (TSK-048).
- A key in use with other content, a key twice in the file (`the file holds it twice`, whatever the database holds:
  the second of two copies identical to a stored trait too), or a kernel refusal is an `ImportConflict`
  (`trait "x": <problem>`). Every item is checked, so all conflicts are listed; any conflict returns
  `ImportError::Conflicts` and nothing is written. The CLI prints one `error:` line per conflict, exit code 1.
  A type that uses a refused trait is listed too (unknown trait), since that trait never reached the library.
- Otherwise the added items are written, each with its `trait_added` / `type_added` / `view_added` event.
- A stored view the kernel refuses when read back is `ImportError::StoredViews`.

## Testing
Binary tests: `tests/packs.rs` (export, stdout, round trip into `db init --empty` with `view list` compared,
stdin) and `tests/packs_import.rs` (unchanged, conflicts, view conflicts, unknown key), sharing
`tests/packs_support.rs`. Storage: `crates/storage/tests/import.rs` (origins kept, events, nothing kept on a
conflict, a key twice) and `import_views.rs` (views added with events, unchanged, refused).
