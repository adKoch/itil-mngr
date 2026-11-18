---
covers: [crates/cli/src/commands/packs/**, crates/cli/tests/packs*.rs, crates/storage/src/pack_import.rs, crates/storage/src/pack_import/**]
reviewed: 2026-10-13
---
# Export and import

`itil pack export <file>` and `itil pack import <file>` move the trait library, the type catalog and the views
between databases as TOML (REQ-001 §2.7, REQ-002 §2.6), so a setup can be kept in a repository. Records are not
exported, nor are the built-in modes (`../setup/builtin.md`).

## The file
- One TOML file: `[[traits]]`, then `[[types]]`, then `[[views]]`, each in the kernel's serde form
  (`../../metamodel/development.md`). Unlike the pack's trait files (`new-file.md`), a trait carries its `origin`
  (`base`
  or `custom`) and `version`. A view is the `itil view add` form (`../find/views.md`).
- In the CLI, `packs::file::Setup` holds a `storage::Pack` (traits and types) and the views; `storage::Pack` has no
  views because `load_pack` loads only the compiled-in pack, whose default views come after it (`new-file.md`).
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

## Import and testing
The all-or-nothing import, its conflicts and the tests: `import.md`.
