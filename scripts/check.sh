#!/usr/bin/env bash
# Runs check groups (docs/checks.md): every group by default, or the ones named.
# Usage: scripts/check.sh [--group lint|test|wiki ...]
# shellcheck source=lib/common.sh
source "$(dirname "${BASH_SOURCE[0]}")/lib/common.sh"
ensure_devshell "$@"

ALL_GROUPS=(lint test wiki)
groups=()
while [[ $# -gt 0 ]]; do
  case "$1" in
    --group)
      [[ $# -ge 2 ]] || die "--group needs a name: ${ALL_GROUPS[*]}"
      groups+=("$2")
      shift 2
      ;;
    *) die "usage: scripts/check.sh [--group lint|test|wiki ...]" ;;
  esac
done
[[ ${#groups[@]} -gt 0 ]] || groups=("${ALL_GROUPS[@]}")

failed=()
for group in "${groups[@]}"; do
  "$REPO_ROOT/scripts/lib/groups.sh" "$group" || failed+=("$group")
done
if [[ ${#failed[@]} -gt 0 ]]; then
  die "failed groups: ${failed[*]}"
fi
echo "all groups passed: ${groups[*]}"
