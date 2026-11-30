---
covers: [flake.nix, docs/release.md]
reviewed: 2026-11-30
---
# Releasing

How a release's binaries are built. The commands are in `docs/release.md`; the requirement is REQ-004. How a
release is tested and accepted is in `defects.md`; its records in `records.md`.

## Static binaries
- The flake has one builder, `itilWith pkgs` in `flake.nix`; `itil` (the `nix build` default) and the static
  packages differ only in the package set they pass.
- `itil-static-x86_64-linux` and `itil-static-aarch64-linux` are built with nixpkgs' `pkgsStatic` (musl): the
  native one on its own system, `pkgsCross.<musl target>.pkgsStatic` on the other. Both are packages of every
  system in the flake, so an x86_64-linux runner builds both.
- The binary cache has the musl cross C toolchain but not the cross Rust toolchain: the first aarch64 build on a
  machine builds it (about 10 minutes on 16 cores, in 2026-11); a CI job without a Nix store cache pays it each time.
- SQLite is compiled in by `rusqlite`'s `bundled` feature (ADR-009); it builds with the musl C compiler as is, so
  no extra settings are needed.
- The native build runs the `cli` tests like `nix build`; the cross build skips them (nixpkgs turns the check phase
  off when the build machine can't run the target). Test the aarch64 binary under qemu-user or on an aarch64 machine.
- A static binary holds no `/nix/store` path: `strings <binary> | grep /nix/store` finds nothing, `ldd` says
  "statically linked", `file` says "static-pie linked" (x86_64) or "statically linked".
- The derivation name carries the target (`itil-static-x86_64-unknown-linux-musl-<version>`); the binary is still
  `bin/itil`.
- `itil --version` prints the workspace version of `Cargo.toml` (`rust.md`), so the binary's version follows it.
