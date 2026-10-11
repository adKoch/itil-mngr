# Checks

`scripts/check.sh` runs the check groups one after another and fails if any group fails. `--group <name>` (repeatable)
runs only the groups named. The groups are defined in `scripts/lib/groups.sh`.

| Group | Runs | Budget |
|---|---|---|
| `lint` | `ruff check` and `ruff format --check` over `src tests scripts`; `shellcheck` over `scripts/**/*.sh` | 300 s |
| `test` | `pytest tests/unit` | 300 s |
| `wiki` | `scripts/lib/check_wiki.py`: page and folder limits, front matter, READMEs, links, `covers:`, Must read, glossary terms, rule copies | 300 s |

A group that runs over its budget is stopped and fails (ADR-008). Groups run whole for now; selective runs by changed
files come when a group gets slow.
