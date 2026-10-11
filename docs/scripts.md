# Scripts

Every script works from the host or inside `nix develop` (`scripts/lib/common.sh` re-enters the dev shell).

| Script | What it does |
|---|---|
| `scripts/check.sh [--group lint\|test\|wiki ...]` | Runs every check group, or the ones named (`checks.md`) |
| `scripts/test.sh` | The `test` group: `cargo test --workspace` |
| `scripts/lint.sh` | The `lint` group: rustfmt, clippy, the kernel dependency check, ruff over `scripts/`, shellcheck |
| `scripts/format.sh` | Formats the Rust code with rustfmt, and fixes and formats `scripts/` with ruff |

Logs and scratch files go to `.cache/` (gitignored).
