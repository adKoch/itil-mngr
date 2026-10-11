#!/usr/bin/env bash
# Runs the workspace's tests (the `test` check group, docs/checks.md).
# Usage: scripts/test.sh
# shellcheck source=lib/common.sh
source "$(dirname "${BASH_SOURCE[0]}")/lib/common.sh"
ensure_devshell "$@"
exec "$REPO_ROOT/scripts/lib/groups.sh" test
