# Scripts

Every script works from the host or inside `nix develop` (`scripts/lib/common.sh` re-enters the dev shell).

| Script | What it does |
|---|---|
| `scripts/check.sh [--group lint\|test\|wiki ...]` | Runs every check group, or the ones named (`checks.md`) |
| `scripts/test.sh` | The `test` group: unit tests |
| `scripts/lint.sh` | The `lint` group: ruff check, ruff format check, shellcheck |
| `scripts/format.sh` | Fixes what ruff can fix by itself and formats the Python code |
| `scripts/run-server.sh` | Serves the API with reload on `127.0.0.1:${ITIL_PORT:-8000}` |
| `scripts/db.sh start\|stop\|status\|psql` | A local Postgres in `.cache/postgres`, socket in `.cache/postgres/run`, port `${ITIL_DB_PORT:-54329}` |

Logs and scratch files go to `.cache/` (gitignored).
