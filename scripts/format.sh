#!/usr/bin/env bash
# Formats the Rust code (the workspace and the importers) with rustfmt, and fixes and formats the Python in
# scripts/ with ruff.
# Usage: scripts/format.sh
# shellcheck source=lib/common.sh
source "$(dirname "${BASH_SOURCE[0]}")/lib/common.sh"
ensure_devshell "$@"
cd "$REPO_ROOT" || exit
cargo fmt --all
# Importers are Cargo projects of their own, outside the workspace, so `--all` does not reach them.
cargo fmt --manifest-path importers/markdown-records/Cargo.toml
ruff check --fix-only scripts
ruff format scripts
