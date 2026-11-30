#!/usr/bin/env bash
# Prepares the release of a tag, and publishes it with --publish (REQ-004, docs/release.md): runs the checks at the
# tagged commit, builds the static binaries of its source, packs them with a SHA256SUMS, and takes the notes from
# the version's section of CHANGELOG.md in this checkout. Nothing is published unless every step passed.
# Usage: scripts/release.sh <tag> [--publish | --skip-checks] [--out DIR]
# shellcheck source=lib/common.sh
source "$(dirname "${BASH_SOURCE[0]}")/lib/common.sh"
ensure_devshell "$@"
# shellcheck source=lib/release.sh
source "$REPO_ROOT/scripts/lib/release.sh"

usage() {
  die "usage: scripts/release.sh <tag> [--publish | --skip-checks] [--out DIR]"
}

tag=""
publish=no
checks=yes
out=""
while [[ $# -gt 0 ]]; do
  case "$1" in
    --publish) publish=yes ;;
    --skip-checks) checks=no ;;
    --out)
      [[ $# -ge 2 ]] || usage
      out=$2
      shift
      ;;
    -*) usage ;;
    *)
      [[ -z "$tag" ]] || usage
      tag=$1
      ;;
  esac
  shift
done
[[ -n "$tag" ]] || usage
[[ "$publish" == no || "$checks" == yes ]] || die "--publish needs the checks; drop --skip-checks"

read_tag "$tag"
out=$(realpath -m "${out:-$CACHE_DIR/release/$tag}")
prepare_workspace "$out"
write_notes "$out/notes.md"
prepare_source
[[ "$checks" == no ]] || run_checks
build_archives "$out/dist"
echo "prepared $tag in $out: dist/ (archives, SHA256SUMS) and notes.md"
[[ "$publish" == no ]] || publish_release "$out"
