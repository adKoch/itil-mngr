---
covers: [Cargo.toml, flake.nix, crates/**, scripts/format.sh, scripts/ruff.toml, scripts/lib/check_file_size.py]
reviewed: 2026-10-11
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
- File length: at most 200 lines, never more than 300 (`.claude/rules/clean-code.md`, ADR-008). The `lint` group
  runs `scripts/lib/check_file_size.py`, which fails on a `.rs` file under `crates/` or `importers/` over 300
  lines and names it with its count; no file is exempt (owner, 2026-10-11: "no, split it"). The 200-line soft
  limit stays a review matter.
- Commit `Cargo.lock`; the flake and the check groups build with `--locked`.
- **Rule (ADR-011):** a dependency of `kernel` is declared without the default features that do IO (e.g. `jiff`
  without its system time-zone features); `cargo tree -p kernel -e features` shows them
  (`../architecture/README.md`).
