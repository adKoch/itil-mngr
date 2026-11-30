---
covers: [flake.nix, docs/release.md, scripts/release.sh, scripts/lib/release*, .github/workflows/release.yml]
reviewed: 2026-11-30
---
# Releasing

How a release's binaries are built and published. The commands are in `docs/release.md`; the requirement is
REQ-004. How a release is tested and accepted is in `defects.md`; its records in `records.md`.

## Static binaries
- The flake has one builder, `itilWith pkgs` in `flake.nix`; `itil` (the `nix build` default) and the static
  packages differ only in the package set they pass.
- `itil-static-x86_64-linux` and `itil-static-aarch64-linux` are built with nixpkgs' `pkgsStatic` (musl): the
  native one on its own system, `pkgsCross.<musl target>.pkgsStatic` on the other. Both are packages of every
  system in the flake, so an x86_64-linux runner builds both.
- The binary cache has the musl cross C toolchain but not the cross Rust toolchain: the first aarch64 build on a
  machine builds it (about 10 minutes on 16 cores, in 2026-11); a CI job without a Nix store cache pays it each time.
- A release run needs about 20 GB of free disk, more than a GitHub runner has: the workflow first removes its
  preinstalled SDKs (`docs/release.md`).
- SQLite is compiled in by `rusqlite`'s `bundled` feature (ADR-009); it builds with the musl C compiler as is.
- The native build runs the `cli` tests like `nix build`; the cross build skips them (nixpkgs turns the check phase
  off when the build machine can't run the target). Test the aarch64 binary under qemu-user or on an aarch64 machine.
- A static binary holds no `/nix/store` path: `strings <binary> | grep /nix/store` finds nothing, `file` says
  "static-pie linked" (x86_64) or "statically linked". `ldd` says "statically linked" only for the binary of the
  machine's own architecture; the other one it cannot read.
- The derivation name carries the target (`itil-static-x86_64-unknown-linux-musl-<version>`); the binary is
  `bin/itil`.
- `itil --version` prints the workspace version of `Cargo.toml` (`rust.md`).

## Publishing
- `scripts/release.sh <tag>` does every step, locally and in CI (`.github/workflows/release.yml`, on a pushed `v*`
  tag or run by hand); `docs/release.md` lists the steps. The helpers are in `scripts/lib/release.sh`, the tag and
  changelog parsing in `scripts/lib/release_notes.py`.
- Version names: tag `v0.3.1-rc.1` → archives `itil-0.3.1-rc.1-<arch>-linux.tar.gz`, a pre-release; the notes and
  the binary's version are the base version `0.3.1`. The binary of a candidate prints `itil 0.3.1`.
- It builds from `git archive <tag>` through a `path:` flake, not from a git worktree: a worktree that ran the
  checks holds `target/`, which a `path:` flake would copy into the store. The checks run in a separate worktree.
- A run that fails before the archives are built removes `dist/` and `notes.md` from the output folder (the EXIT
  trap set by `prepare_workspace`), so nothing is left that looks prepared. `build_archives` sets `PREPARED=yes` as
  its last step; from then on the output stays, also when publishing fails.
- A tag whose `flake.nix` has no `itil-static-` package gets the current `flake.nix` and `flake.lock`; this works
  while the old `Cargo.toml` has `[workspace.package] version` (v0.1.0 on) and builds with the current nixpkgs.
- GitHub marks a new release latest by default; the script passes `--latest=false` for a version lower than the
  highest release tag, so publishing an earlier version later keeps the newest one latest. If that cannot be
  decided (listing the tags or `release_notes.py latest` fails, or it prints neither `yes` nor `no`), the run stops
  before `gh`: a guessed flag could take "latest" from the newest release.
- `scripts/lib/release_notes_tests.py` tests the parsing; the `lint` group runs it (TSK-065). Run it alone with
  `python3 scripts/lib/release_notes_tests.py` in the dev shell.
- `actionlint` is not in the flake; `nix run --inputs-from . nixpkgs#actionlint -- .github/workflows/release.yml`
  runs the pinned one.
