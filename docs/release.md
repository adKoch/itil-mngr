# Release binaries

The flake builds static Linux binaries of `itil` (musl, no `/nix/store` paths) that run on any Linux machine of
their architecture, without Nix (REQ-004).

| Package | Binary |
|---|---|
| `.#itil-static-x86_64-linux` | x86_64, statically linked |
| `.#itil-static-aarch64-linux` | aarch64, statically linked |

Both build on an x86_64-linux machine: the one for the machine's own architecture natively (its tests run), the
other cross-compiled (its tests are skipped, since the build machine can't run it).

```sh
nix build .#itil-static-x86_64-linux -o result-x86_64
nix build .#itil-static-aarch64-linux -o result-aarch64
file -L result-x86_64/bin/itil result-aarch64/bin/itil   # "statically linked" / "static-pie linked"
```

The first cross build fetches the musl cross C toolchain and builds the aarch64 Rust toolchain, which is not in
the binary cache (about 10 minutes on a 16-core machine); later builds reuse it from the Nix store.

## Trying a binary without Nix
```sh
cp -L result-x86_64/bin/itil ./itil-x86_64
podman run --rm -v "$PWD/itil-x86_64:/usr/local/bin/itil:ro" docker.io/library/debian:stable-slim \
  sh -c 'itil --version && itil --db /tmp/t.db db init && itil --db /tmp/t.db status'
```
`docker` works the same way. Run the aarch64 binary on an aarch64 machine, or under qemu-user
(`qemu-aarch64 ./itil-aarch64 --version`).

# Publishing a release

Pushing a tag `v<x.y.z>` (or a candidate `v<x.y.z>-rc.<n>`) runs `.github/workflows/release.yml`, which runs
`scripts/release.sh <tag> --publish`. The same script prepares a release locally:

```sh
scripts/release.sh v0.3.1 --skip-checks     # prepare only, quickly: .cache/release/v0.3.1/
scripts/release.sh v0.3.1                   # prepare, with the checks at the tag
scripts/release.sh v0.3.1 --publish         # prepare and publish with gh (needs `gh auth login`)
```

Its steps, each one failing the run with the reason, so nothing is published after a failed step:
1. The tag is read: `v0.3.1-rc.1` is version `0.3.1-rc.1` of base version `0.3.1`, a pre-release.
2. The notes are the body of the section `## [<base version>] - YYYY-MM-DD` of `CHANGELOG.md` in the checkout the
   script runs from (on a pushed tag: the tag), without its heading. No section, or an empty one: no release.
3. The tag's files (`git archive`) must build the base version (`version` of `Cargo.toml`). A tag from before the
   static packages (v0.3.0 and earlier) is built with the current `flake.nix` and `flake.lock`.
4. The checks: the tag's own `scripts/check.sh`, in a git worktree of the tag. `--skip-checks` leaves them out;
   `--publish` refuses it.
5. Both static packages are built; the native binary's `--version` must print the base version.
6. `dist/` gets `itil-<version>-x86_64-linux.tar.gz`, `itil-<version>-aarch64-linux.tar.gz` (each the folder
   `itil-<version>-<arch>-linux/` with the binary `itil`) and `SHA256SUMS`; the notes are `notes.md`.
7. With `--publish`: `gh release create <tag>` titled `itil <version>`, with the archives and `SHA256SUMS`. A
   candidate is a pre-release; a version lower than the highest released one is not marked latest. If the script
   cannot tell whether the version is the highest, it stops before publishing.

A run that fails before the archives are built leaves no `dist/` or `notes.md` in the output folder. Once they are
built, they stay, also when publishing fails.

`--out DIR` puts the output in `DIR` instead of `.cache/release/<tag>/`. Check an archive:

```sh
cd .cache/release/v0.3.1/dist && sha256sum -c SHA256SUMS
tar -xzf itil-0.3.1-x86_64-linux.tar.gz && ./itil-0.3.1-x86_64-linux/itil --version
```

## In CI
- The workflow runs on a pushed `v*` tag, or by hand (Actions → release → Run workflow) for a tag already pushed,
  e.g. an earlier version; then the notes come from `CHANGELOG.md` of the branch it is run on.
- It publishes with the workflow's own `GITHUB_TOKEN` (`contents: write`); there are no other secrets. Nix comes
  from `cachix/install-nix-action`; every build step runs through the flake.
- The runner has no Nix store cache: each run builds the aarch64 Rust cross toolchain again (about 10 minutes on 16
  cores, longer on a 4-core runner) and runs the three check groups (at most 5 minutes each). The job stops after
  120 minutes.
- A run needs about 20 GB of free disk: the dev shell (3 GB), the checks' `target/` (5 GB), the build inputs
  (5 GB) and the aarch64 Rust toolchain's build folder (6 GB). A GitHub-hosted runner starts with less, so the
  workflow's first step removes the runner image's preinstalled SDKs (.NET, Android, GHC, the tool cache) and Docker
  images, and prints the free space before and after.
