{
  description = "itil-mngr: a lightweight, hosted ITSM tool built on a trait-based metamodel (Python + FastAPI + Postgres)";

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
    in
    {
      devShells = forAllSystems (pkgs: {
        default = pkgs.mkShell {
          packages = [
            # Application and tests (ADR-001)
            (pkgs.python3.withPackages (ps: [
              ps.fastapi
              ps.uvicorn
              ps.psycopg
              ps.pydantic
              ps.pytest
              ps.httpx
            ]))
            pkgs.postgresql_17
            # Lint
            pkgs.ruff
            pkgs.shellcheck
            # Scripts
            pkgs.git
          ];

          # scripts/ re-enter the dev shell unless this is set (see scripts/lib/common.sh).
          ITIL_DEVSHELL = "1";
        };
      });
    };
}
