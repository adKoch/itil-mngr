# Scripts

Every script works from the host or inside `nix develop` (`scripts/lib/common.sh` re-enters the dev shell).

| Script | What it does |
|---|---|
| `scripts/check.sh [--group lint\|test\|wiki ...]` | Runs every check group, or the ones named (`checks.md`) |
| `scripts/test.sh` | The `test` group: `cargo test --workspace` |
| `scripts/lint.sh` | The `lint` group: rustfmt, clippy, the kernel dependency check, ruff over `scripts/`, shellcheck |
| `scripts/format.sh` | Formats the Rust code with rustfmt, and fixes and formats `scripts/` with ruff |
| `scripts/release.sh <tag> [--publish \| --skip-checks] [--out DIR]` | Prepares the release of a tag in `.cache/release/<tag>/`: archives, `SHA256SUMS`, notes; `--publish` publishes it with `gh` (`release.md`) |

Logs and scratch files go to `.cache/` (gitignored).
