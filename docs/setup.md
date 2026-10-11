# Setup

## Prerequisites
- Nix with flakes enabled. Every other tool (Python, Postgres, ruff, shellcheck) comes from `flake.nix` (ADR-002).
- Optional: direnv; `.envrc` loads the dev shell when you enter the folder (`direnv allow` once).

## First run
```sh
scripts/check.sh          # builds the dev shell on first use, then runs lint, tests and the wiki check
scripts/db.sh start       # local Postgres in .cache/postgres, Unix socket only
scripts/run-server.sh     # API on http://127.0.0.1:8000 (GET /health)
```

Scripts re-enter `nix develop` by themselves, so they work from a plain shell too.
