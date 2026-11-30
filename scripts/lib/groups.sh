#!/usr/bin/env bash
# The check groups (docs/checks.md). Each one runs within its budget (ADR-008): the script calls
# itself with --inside-budget under `timeout`, since `timeout` cannot run a shell function.
# Usage: scripts/lib/groups.sh lint|test|wiki
# shellcheck source=common.sh
source "$(dirname "${BASH_SOURCE[0]}")/common.sh"
ensure_devshell "$@"
cd "$REPO_ROOT" || exit

# Importers are Cargo projects of their own, outside the workspace (TSK-023).
IMPORTER_MANIFEST=importers/markdown-records/Cargo.toml

lint_group() {
  # Before the --locked cargo steps: a stale lock file must not hide the dependency it names.
  python3 scripts/lib/check_kernel_dependencies.py
  python3 scripts/lib/check_file_size.py
  python3 scripts/lib/check_function_length_tests.py
  python3 scripts/lib/check_function_length.py
  python3 scripts/lib/release_notes_tests.py
  cargo fmt --all --check
  cargo clippy --workspace --all-targets --locked -- -D warnings
  cargo fmt --manifest-path "$IMPORTER_MANIFEST" --check
  cargo clippy --manifest-path "$IMPORTER_MANIFEST" --all-targets --locked -- -D warnings
  ruff check scripts
  ruff format --check scripts
  mapfile -t shell_scripts < <(find scripts -name '*.sh' | sort)
  shellcheck -x --source-path=SCRIPTDIR "${shell_scripts[@]}"
}

test_group() {
  cargo test --workspace --locked
  # The importer reaches the tool only through the itil binary the workspace tests have just built.
  ITIL_BIN="$REPO_ROOT/target/debug/itil" cargo test --manifest-path "$IMPORTER_MANIFEST" --locked
}

wiki_group() {
  python3 scripts/lib/check_wiki.py
}

case "${1:-}" in
  --inside-budget) "${2}_group" ;;
  lint | test | wiki) run_group "$1" "$0" --inside-budget "$1" ;;
  *) die "usage: scripts/lib/groups.sh lint|test|wiki" ;;
esac
