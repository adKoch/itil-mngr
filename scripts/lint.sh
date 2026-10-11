#!/usr/bin/env bash
# Lints Rust, Python and shell (the `lint` check group, docs/checks.md); scripts/format.sh fixes style.
# Usage: scripts/lint.sh
# shellcheck source=lib/common.sh
source "$(dirname "${BASH_SOURCE[0]}")/lib/common.sh"
ensure_devshell "$@"
exec "$REPO_ROOT/scripts/lib/groups.sh" lint
