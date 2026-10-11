---
covers: [tests/**, scripts/check.sh, scripts/lib/groups.sh]
reviewed: 2026-10-11
---
# Testing

## Layers
| Layer | Where | What it checks |
|---|---|---|
| Unit | `tests/unit/` | The kernel's rules, and the API through FastAPI's `TestClient` |
| Black-box API (planned) | `tests/e2e/` | The running server over HTTP with a real Postgres; written by the tester once it joins (ADR-007) |

## Check groups
`scripts/check.sh` runs every group; `--group <name>` runs one (`docs/checks.md`).

| Group | Runs |
|---|---|
| `lint` | ruff check, ruff format check, shellcheck |
| `test` | `pytest tests/unit` |
| `wiki` | `scripts/lib/check_wiki.py` |

- **Rule (ADR-008):** every group finishes within 300 s; `scripts/check.sh` stops a group that runs longer.

## What to test
- Test the risky logic: validation, trait and type changes, removals and their effect on records, API edge cases.
- Skip trivial code. One concept per test; test names are sentences.
