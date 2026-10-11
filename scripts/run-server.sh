#!/usr/bin/env bash
# Serves the API on http://127.0.0.1:${ITIL_PORT:-8000}, reloading on code changes.
# Usage: scripts/run-server.sh
# shellcheck source=lib/common.sh
source "$(dirname "${BASH_SOURCE[0]}")/lib/common.sh"
ensure_devshell "$@"
cd "$REPO_ROOT" || exit
exec python3 -m uvicorn itil_mngr.api.app:app --app-dir src --reload \
  --host 127.0.0.1 --port "${ITIL_PORT:-8000}"
