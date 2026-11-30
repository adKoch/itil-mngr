# Setup

## Prerequisites
- Nix with flakes enabled. Every other tool (Rust, clippy, rustfmt, ruff, shellcheck, Python for `scripts/`) comes
  from `flake.nix` (ADR-002).
- Optional: direnv; `.envrc` loads the dev shell when you enter the folder (`direnv allow` once).

## First run
```sh
scripts/check.sh          # builds the dev shell on first use, then runs lint, tests and the wiki check
nix build                 # builds the itil binary into ./result
./result/bin/itil --version
```

Scripts re-enter `nix develop` by themselves, so they work from a plain shell too. Inside `nix develop`,
`cargo run -p cli -- --help` runs the binary without installing it.

Static Linux binaries that run without Nix (x86_64 and aarch64) build from the flake too: `docs/release.md`.
