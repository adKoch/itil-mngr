---
covers: [src/itil_mngr/**]
reviewed: 2026-10-11
---
# Architecture

A hexagon: the **kernel** in the middle, **adapters** around it.

| Part | Package | What it holds |
|---|---|---|
| Kernel | `itil_mngr.kernel` (planned) | Base record, traits, types, validation, the event model. Pure Python: no HTTP, no SQL, no clock read directly |
| HTTP adapter | `itil_mngr.api` | FastAPI routes; turns requests into kernel calls and kernel results into responses |
| Storage adapter | `itil_mngr.storage` (planned) | Postgres through psycopg 3; records in one table, trait fields in JSONB (ADR-001) |

Today only `itil_mngr.api` exists, with `GET /health` (`api/app.py`).

## Rules
- **Rule (ADR-008):** dependencies point inward: the kernel never imports the adapters.
- **Rule (ADR-006):** reactions to changes (timestamps aside from base traits, notifications, cascades) go through
  the event log, never into trait definitions.

## Why
The kernel holds the metamodel's rules (`../metamodel/README.md`). Keeping it free of IO lets its unit tests run fast
and lets other adapters (an MCP server, an importer of Markdown records) reuse it.
