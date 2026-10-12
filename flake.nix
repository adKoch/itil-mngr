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
    in
    {
      packages = forAllSystems (pkgs: rec {
        itil = pkgs.rustPlatform.buildRustPackage {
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
        default = itil;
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
