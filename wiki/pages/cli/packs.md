---
covers: [crates/cli/src/commands/packs/**, crates/cli/tests/packs*.rs, crates/storage/src/pack_import.rs, crates/storage/src/pack_import/**]
reviewed: 2026-10-13
---
# Export and import

`itil pack export <file>` and `itil pack import <file>` move the trait library, the type catalog and the views
between databases as TOML (REQ-001 §2.7, REQ-002 §2.6), so a setup can be kept in a repository. Records are not
exported, nor are the built-in modes (`setup/builtin.md`).

## The file
- One TOML file: `[[traits]]`, then `[[types]]`, then `[[views]]`, each in the kernel's serde form
  (`../metamodel/development.md`). Unlike the pack's trait files (`pack.md`), a trait carries its `origin` (`base`
  or `custom`) and `version`. A view is the `itil view add` form (`find/views.md`).
- In the CLI, `packs::file::Setup` holds a `storage::Pack` (traits and types) and the views; `storage::Pack` has no
  views because `load_pack` loads only the compiled-in pack, whose default views come after it (`pack.md`).
- `toml::to_string` writes it (the `display` feature, workspace `Cargo.toml`), keys in the order of the kernel's
  structs: `[[traits.fields]]`, `[types.workflow]`, `[views.query]`, `[[views.query.sort]]` and the like become
  tables; with no views there is no `views` key. The unit tests in `packs/file/tests.rs` read every export back,
  the ITIL pack and its default views included.
- Reading refuses unknown keys (ADR-011) and an unreadable file: exit code 1, `Failure::rejected`, the parser's
  message on one line with its line number (`src/toml_problem.rs`, shared with `trait add` and `type add`).

## Commands
| Command | Human | `--json` |
|---|---|---|
| `export <file>` | `exported N traits, M types and K views to <file>` | `{path, traits, types, views}`, keys |
| `export -` | the TOML on stdout, also with `--json` | the same |
| `import <file>` | one line per item: `added trait x`, `unchanged view y` | `{added, unchanged}` |

`export` replaces a file that exists; `import -` reads stdin. `added` and `unchanged` are each
`{traits, types, views}`.

## Import: all or nothing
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
