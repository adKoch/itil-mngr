{
  description = "itil-mngr: a lightweight, local ITSM tool built on a trait-based metamodel (Rust + SQLite, a CLI first)";

  # Every tool used to build, lint, test and run the project comes from here (ADR-002).
  # Versions are pinned by flake.lock; update deliberately with `nix flake update`.
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixos-26.05";

  outputs =
    { nixpkgs, ... }:
    let
      systems = [
        "x86_64-linux"
        "aarch64-linux"
      ];
      forAllSystems = f: nixpkgs.lib.genAttrs systems (system: f nixpkgs.legacyPackages.${system});
      manifest = builtins.fromTOML (builtins.readFile ./Cargo.toml);

      # The itil binary, built with the Rust toolchain of the given package set (native, or static and cross).
      itilWith =
        pkgs:
        pkgs.rustPlatform.buildRustPackage {
          pname = "itil";
          inherit (manifest.workspace.package) version;
          src = ./.;
          cargoLock.lockFile = ./Cargo.lock;
          # The binary comes from the cli crate; the library crates install nothing.
          cargoBuildFlags = [
            "--package"
            "cli"
          ];
          cargoTestFlags = [
            "--package"
            "cli"
          ];
          meta.mainProgram = "itil";
        };

      # Static musl package sets for the release binaries (REQ-004): the native pkgsStatic on its own system, a
      # cross build on the other. The binaries run on any Linux of that architecture, without Nix.
      staticPkgs =
        pkgs: target: crossName:
        if pkgs.stdenv.hostPlatform.system == target then
          pkgs.pkgsStatic
        else
          pkgs.pkgsCross.${crossName}.pkgsStatic;
    in
    {
      packages = forAllSystems (pkgs: rec {
        itil = itilWith pkgs;
        default = itil;
        itil-static-x86_64-linux = itilWith (staticPkgs pkgs "x86_64-linux" "musl64");
        itil-static-aarch64-linux = itilWith (staticPkgs pkgs "aarch64-linux" "aarch64-multiplatform-musl");
      });

      devShells = forAllSystems (pkgs: {
        default = pkgs.mkShell {
          packages = [
            # Build and test (ADR-009)
            pkgs.cargo
            pkgs.rustc
            # Lint
            pkgs.clippy
            pkgs.rustfmt
            pkgs.ruff
            pkgs.shellcheck
            # Tooling in scripts/ (the wiki and dependency checks)
            pkgs.python3
            pkgs.git
          ];

          # scripts/ re-enter the dev shell unless this is set (see scripts/lib/common.sh).
          ITIL_DEVSHELL = "1";
        };
      });
    };
}
