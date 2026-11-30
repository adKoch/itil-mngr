# Checks

`scripts/check.sh` runs the check groups one after another and fails if any group fails. `--group <name>` (repeatable)
runs only the groups named. The groups are defined in `scripts/lib/groups.sh`.

| Group | Runs | Budget |
|---|---|---|
| `lint` | `scripts/lib/check_kernel_dependencies.py` (fails and names a dependency of `kernel` on `storage`, `cli`, `rusqlite` or `clap`); `scripts/lib/check_file_size.py` (fails and names each Rust file under `crates/` or `importers/` over 300 lines, with its count); `scripts/lib/check_function_length_tests.py`, then `scripts/lib/check_function_length.py` (fails and names each Rust function over 20 lines, over 30 with the exception comment or as a `#[test]`, with its file, line and length; the functions in `scripts/lib/function_length_baseline.txt` pass while no longer than listed); `scripts/lib/release_notes_tests.py` (the release-notes reader); `cargo fmt --all --check`; `cargo clippy --workspace --all-targets -- -D warnings`; the same `cargo fmt --check` and clippy on each importer (`importers/markdown-records/Cargo.toml`, a Cargo project outside the workspace); `ruff check` and `ruff format --check` over `scripts/`; `shellcheck` over `scripts/**/*.sh` | 300 s |
| `test` | `cargo test --workspace`, then each importer's tests with `ITIL_BIN` set to the `target/debug/itil` the workspace tests built | 300 s |
| `wiki` | `scripts/lib/check_wiki.py`: page and folder limits, 120-character lines, front matter, READMEs, links, `covers:`, Must read, glossary terms, rule copies | 300 s |

A group that runs over its budget is stopped and fails (ADR-008). Groups run whole for now; selective runs by changed
files come when a group gets slow.
