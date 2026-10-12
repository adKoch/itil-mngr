---
id: ADR-001
title: Python + FastAPI + Postgres (JSONB)
status: superseded by ADR-009 (2026-10-11)
date: 2026-10-11
deciders: owner (chat, 2026-10-11 — "all that sounds good", on the proposed stack)
---
## Context
The tool stores records of many types whose fields differ per type and change at runtime (ADR-004, ADR-005). It
should be light to host on the owner's NixOS machine and easy for agents to extend and automate.

## Decision
- **Python 3.13** with **FastAPI** for the HTTP API, **pydantic** for request and response models.
- **Postgres 17**: one table for every record, the trait fields in a **JSONB** column; expression indexes on the
  fields that need sorting or filtering. **psycopg 3** as the driver.
- **pytest** for tests, **ruff** for lint and format.
- Every tool from the Nix flake (ADR-002); nothing installed with pip.

## Trade-offs
- JSONB instead of a column per field: no schema migration when a trait is added; validation moves from the database
  into the kernel. ServiceNow's single wide `task` table is the model we deliberately avoid (sparse columns).
- Python over Go: faster to change while the metamodel is still moving; a single binary is lost.
- Migrations tooling, the ORM question and auth are left to the first tasks that need them.
