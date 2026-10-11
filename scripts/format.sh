#!/usr/bin/env bash
# Fixes what ruff can fix by itself and formats the Python code.
# Usage: scripts/format.sh
# shellcheck source=lib/common.sh
source "$(dirname "${BASH_SOURCE[0]}")/lib/common.sh"
ensure_devshell "$@"
cd "$REPO_ROOT" || exit
ruff check --fix-only src tests scripts
ruff format src tests scripts
