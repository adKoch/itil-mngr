---
covers: [crates/cli/src/commands/packs/**, crates/cli/tests/packs*.rs, crates/storage/src/pack_import.rs]
reviewed: 2026-10-11
---
# Export and import

`itil pack export <file>` and `itil pack import <file>` move the trait library and the type catalog between
databases as TOML (REQ-001 §2.7), so a setup can be kept in a repository. Records are not exported.

## The file
- One TOML file: `[[traits]]` then `[[types]]`, each in the kernel's serde form (`../metamodel/development.md`).
  Unlike the pack's trait files (`pack.md`), a trait carries its `origin` (`base` or `custom`) and `version`.
- Tables go two levels deep (`[[traits.fields]]`, `[types.workflow]`, `[types.required_on]`); anything deeper is
  inline (`kind = { list = "text" }`), and a list of tables such as `transitions` gets one line per table. Each
  item starts with `key` and `name`; the other keys are in alphabetical order.
- The `toml` dependency is built for parsing only (workspace `Cargo.toml`), so `toml_text.rs` writes the text from
  the JSON value. Strings use JSON's escapes, which TOML shares, plus `\u007F` for DEL; non-bare keys are quoted;
  nulls are left out. The unit tests parse every export back, the whole ITIL pack included.
- Reading refuses unknown keys (ADR-011) and an unreadable file: exit code 1, `Failure::rejected`, the parser's
  message on one line with its line number.

## Commands
| Command | Human | `--json` |
|---|---|---|
| `export <file>` | `exported N traits and M types to <file>` | `{path, traits: [key], types: [key]}` |
| `export -` | the TOML on stdout, also with `--json` | the same |
| `import <file>` | one line per item: `added trait x`, `unchanged type y` | `{added, unchanged}` |

`export` replaces a file that exists; `import -` reads stdin. `added` and `unchanged` are each `{traits, types}`.

## Import: all or nothing
`Database::import_pack(&Pack, at)` (`crates/storage/src/pack_import.rs`) runs in one immediate transaction:
- A trait or type whose key is stored with identical content (origin and version included) is `unchanged`.
- A new one is added in memory through the kernel, a trait with its own origin (`add_to_library`): the kernel
  refuses a field name in use, a bad workflow, an unknown trait.
- A key in use with other content, a key twice in the file, or a kernel refusal is an `ImportConflict`
  (`trait "x": <problem>`). Every item is checked, so all conflicts are listed; any conflict returns
  `ImportError::Conflicts` and nothing is written. The CLI prints one `error:` line per conflict, exit code 1.
  A type that uses a refused trait is listed too (unknown trait), since that trait never reached the library.
- Otherwise the added items are written, each with its `trait_added` / `type_added` event.

## Testing
Binary tests: `tests/packs.rs` (export, stdout, round trip into `db init --empty`, stdin) and
`tests/packs_import.rs` (unchanged, conflicts, unknown key), sharing `tests/packs_support.rs`. Storage:
`crates/storage/tests/import.rs` (origins kept, events, nothing kept on a conflict).
