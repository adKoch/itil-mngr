---
covers: [Cargo.toml, flake.nix, crates/*/Cargo.toml, scripts/format.sh, scripts/ruff.toml, scripts/lib/check_file_size.py, scripts/lib/check_function_length*.py, scripts/lib/rust_*.py, scripts/lib/function_length_baseline.txt]
reviewed: 2026-11-18
---
# Rust

## Toolchain
- Rust (stable), cargo, clippy and rustfmt come from the Nix flake (`flake.nix`); nothing is installed with rustup.
- **Rule (ADR-002):** a new tool is a change to `flake.nix`, approved by the owner.
- **Rule (ADR-009):** crates come from the approved list in ADR-009 only; anything else needs the owner.
- Versions are declared once in `[workspace.dependencies]` of the root `Cargo.toml`; a crate takes one with
  `name.workspace = true`. The workspace version (`[workspace.package]`) is the version `itil --version` prints and
  the flake package takes.
- `nix build` installs `result/bin/itil`; it builds the `cli` package and runs its tests.

## Layout
- The workspace is `crates/kernel`, `crates/storage`, `crates/cli` and `crates/acceptance` (tests only)
  (`../architecture/README.md`).
- **Rule (ADR-008):** unit tests live in a child module in its own file (`mod tests;`, tests in `<module>/tests.rs`),
  never inline. Tests that drive the binary sit in `crates/cli/tests/`, using `assert_cmd`.
- Python is only for the tooling in `scripts/` (the wiki and dependency checks); its ruff settings are
  `scripts/ruff.toml`.

## Style
- `cargo fmt` and clippy with warnings as errors: `scripts/lint.sh` checks, `scripts/format.sh` fixes.
- The `lint` group runs `scripts/lib/check_file_size.py`: it fails on a `.rs` file under `crates/` or `importers/`
  over 300 lines and names it with its count; the file limits are rule 11 of `.claude/rules/clean-code.md`.
- It also runs `scripts/lib/check_function_length.py` (after its tests, `check_function_length_tests.py`) on the
  same files: it names each function over 20 lines with its file, `fn` line and length. It counts from the `fn`
  line to the closing brace, every line. A `#[test]` function may reach 30 (rule 11), and so may a function whose
  comment and attribute lines right above the `fn` line include a `//` line with `clean-code exception`, e.g.
  `// One arm per event kind reads better than splitting the match (clean-code exception).`
  The function limits are rule 1. Give it file paths to check sample files: `nix develop -c python3 ... a.rs`.
  The counting is in `rust_functions.py`; `rust_literals.py` blanks comments and literals first.
- `scripts/lib/function_length_baseline.txt` lists the functions too long when the check came
  (`<file> <fn> <length>`): they pass while no longer than listed. The check names a listed function that is no
  longer long, without failing; remove its line then. Never add one.
- Commit `Cargo.lock`; the flake and the check groups build with `--locked`.
- **Rule (ADR-011):** a dependency of `kernel` is declared without the default features that do IO (e.g. `jiff`
  without its system time-zone features); `cargo tree -p kernel -e features` shows them
  (`../architecture/README.md`).
