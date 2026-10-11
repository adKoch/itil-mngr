#!/usr/bin/env bash
# Formats the Rust code with rustfmt, and fixes and formats the Python in scripts/ with ruff.
# Usage: scripts/format.sh
# shellcheck source=lib/common.sh
source "$(dirname "${BASH_SOURCE[0]}")/lib/common.sh"
ensure_devshell "$@"
cd "$REPO_ROOT" || exit
cargo fmt --all
ruff check --fix-only scripts
ruff format scripts
