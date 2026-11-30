# shellcheck shell=bash
# The steps of scripts/release.sh (docs/release.md). They share the tag read by read_tag and the work folder made
# by prepare_workspace; every step dies with the reason, so nothing after a failed step runs.

ARCHITECTURES=(x86_64 aarch64)
RELEASE_NOTES="$REPO_ROOT/scripts/lib/release_notes.py"

# Sets TAG, VERSION (archive names), BASE_VERSION (changelog section, binary version) and PRERELEASE.
read_tag() {
  TAG=$1
  git -C "$REPO_ROOT" rev-parse --verify --quiet "refs/tags/$TAG" >/dev/null || die "no tag $TAG in this repository"
  local parsed
  parsed=$(python3 "$RELEASE_NOTES" version "$TAG") || exit 1
  read -r VERSION BASE_VERSION PRERELEASE <<<"$parsed"
}

# Clears what an earlier run left in the output folder, and makes the work folder, which is removed on exit. Until
# build_archives finishes, the output is unfinished: a run that fails before then removes it, so that no dist/ or
# notes.md is left that looks like a prepared release.
prepare_workspace() {
  OUTPUT=$1
  WORK="$OUTPUT/work"
  PREPARED=no
  remove_output
  rm -rf "$WORK"
  mkdir -p "$OUTPUT/dist" "$WORK"
  trap finish_run EXIT
}

remove_output() {
  rm -rf "$OUTPUT/dist" "$OUTPUT/notes.md"
}

finish_run() {
  local status=$?
  remove_workspace
  if [[ $status -ne 0 && "$PREPARED" == no ]]; then
    remove_output
  fi
}

remove_workspace() {
  if [[ -d "$WORK/checkout" ]]; then
    git -C "$REPO_ROOT" worktree remove --force "$WORK/checkout" || true
  fi
  rm -rf "$WORK"
}

# The notes are the base version's section of this checkout's CHANGELOG.md: a candidate shows what it will release.
write_notes() {
  python3 "$RELEASE_NOTES" notes "$REPO_ROOT/CHANGELOG.md" "$BASE_VERSION" >"$1" || exit 1
}

# The tag's files, checked to build the tag's version: SOURCE.
prepare_source() {
  SOURCE="$WORK/source"
  export_source "$SOURCE"
  check_source_version "$SOURCE"
}

# The tag's files, built with the tag's flake; a tag from before the static packages (TSK-062) gets this
# checkout's flake.nix and flake.lock, so earlier versions are released the same way.
export_source() {
  mkdir -p "$1"
  git -C "$REPO_ROOT" archive "$TAG" | tar -x -C "$1"
  if ! grep -q 'itil-static-' "$1/flake.nix"; then
    echo "$TAG has no static packages of its own: building it with this checkout's flake.nix"
    cp "$REPO_ROOT/flake.nix" "$REPO_ROOT/flake.lock" "$1/"
  fi
}

check_source_version() {
  local built
  built=$(nix eval --raw "path:$1#itil-static-x86_64-linux.version") || die "cannot read the version of $TAG"
  [[ "$built" == "$BASE_VERSION" ]] ||
    die "tag $TAG is version $BASE_VERSION, but its source builds itil $built (Cargo.toml)"
}

# The tag's own scripts/check.sh in a checkout of the tag, in the tag's own dev shell.
run_checks() {
  echo "== checks at $TAG"
  git -C "$REPO_ROOT" worktree add --quiet --detach "$WORK/checkout" "$TAG"
  (cd "$WORK/checkout" && env -u ITIL_DEVSHELL scripts/check.sh) || die "the checks failed at $TAG"
}

# The last step of preparing: once it finishes, the output is kept even if publishing fails.
build_archives() {
  local dist=$1 architecture store_path
  for architecture in "${ARCHITECTURES[@]}"; do
    echo "== building itil $VERSION for $architecture-linux"
    store_path=$(nix build --no-link --print-out-paths "path:$SOURCE#itil-static-$architecture-linux") ||
      die "the $architecture-linux build failed"
    check_binary_version "$store_path/bin/itil" "$architecture"
    pack "$store_path/bin/itil" "$architecture" "$dist"
  done
  (cd "$dist" && sha256sum -- *.tar.gz >SHA256SUMS)
  PREPARED=yes
}

# Only a binary of this machine's architecture can run here; the other was checked by check_source_version.
check_binary_version() {
  local binary=$1 architecture=$2 printed
  [[ "$architecture" == "$(uname -m)" ]] || return 0
  printed=$("$binary" --version)
  [[ "$printed" == *" $BASE_VERSION" ]] || die "the built binary prints '$printed', not version $BASE_VERSION"
}

# itil-<version>-<arch>-linux.tar.gz holds the folder itil-<version>-<arch>-linux/ with the binary itil. Owner,
# order and times are fixed, so the same binary packs to the same archive.
pack() {
  local binary=$1 architecture=$2 dist=$3
  local name="itil-$VERSION-$architecture-linux"
  local commit_time
  commit_time=$(git -C "$REPO_ROOT" log -1 --format=%ct "$TAG")
  install -D -m 755 "$binary" "$WORK/pack/$name/itil"
  tar --sort=name --owner=0 --group=0 --numeric-owner --mtime="@$commit_time" \
    -C "$WORK/pack" -cf - "$name" | gzip -n >"$dist/$name.tar.gz"
}

publish_release() {
  local out=$1
  command -v gh >/dev/null || die "gh not found: publishing needs the GitHub CLI (docs/release.md)"
  local flags=(--verify-tag --title "itil $VERSION" --notes-file "$out/notes.md")
  [[ "$PRERELEASE" == no ]] || flags+=(--prerelease)
  local latest
  latest=$(latest_flag) || exit 1
  flags+=("$latest")
  gh release create "$TAG" "${flags[@]}" "$out"/dist/*.tar.gz "$out/dist/SHA256SUMS"
  echo "published $TAG"
}

# GitHub would mark every new release latest, also an earlier version published later. A failure to decide stops
# the run: a guessed flag could take "latest" from the newest release, or not give it to this one.
latest_flag() {
  local tag_list latest
  tag_list=$(git -C "$REPO_ROOT" tag -l 'v*') || die "cannot list the release tags"
  local tags
  mapfile -t tags <<<"$tag_list"
  latest=$(python3 "$RELEASE_NOTES" latest "$TAG" "${tags[@]}") ||
    die "cannot tell whether $TAG is the latest release"
  case "$latest" in
    yes) echo "--latest" ;;
    no) echo "--latest=false" ;;
    *) die "release_notes.py latest printed '$latest', not yes or no" ;;
  esac
}
