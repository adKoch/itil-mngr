# shellcheck shell=bash
# Shared helpers for scripts/. Every script starts with:
#   source "$(dirname "${BASH_SOURCE[0]}")/lib/common.sh"
#   ensure_devshell "$@"

set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
# Logs, scratch files and the local database of scripts (gitignored).
CACHE_DIR="$REPO_ROOT/.cache"
# Every check group stays within this budget (ADR-008).
GROUP_BUDGET_SECONDS=300
export REPO_ROOT CACHE_DIR

die() {
  printf 'error: %s\n' "$*" >&2
  exit 1
}

# Re-runs the calling script inside the pinned Nix dev shell (ADR-002) unless already there,
# so every script works the same from a plain host shell and from `nix develop`.
ensure_devshell() {
  if [[ "${ITIL_DEVSHELL:-}" == "1" ]]; then
    return
  fi
  command -v nix >/dev/null || die "nix not found; install Nix with flakes enabled (docs/setup.md)"
  local script
  script="$(cd "$(dirname "$0")" && pwd)/$(basename "$0")"
  exec nix develop "$REPO_ROOT" --command "$script" "$@"
}

# Runs one check group within its budget and reports how it ended:
#   run_group NAME command args...
run_group() {
  local name=$1
  shift
  printf '== %s\n' "$name"
  if timeout "$GROUP_BUDGET_SECONDS" "$@"; then
    printf '== %s: passed\n' "$name"
  else
    local status=$?
    [[ $status -eq 124 ]] && printf '== %s: over the %ss budget\n' "$name" "$GROUP_BUDGET_SECONDS"
    printf '== %s: FAILED\n' "$name"
    return 1
  fi
}
