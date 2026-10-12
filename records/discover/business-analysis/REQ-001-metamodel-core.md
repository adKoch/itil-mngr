---
id: REQ-001
title: Metamodel core — records, traits and types through the itil CLI
status: approved
release: 0.1
approved_by: owner (chat, 2026-10-11 — "All sound good, proceed")
---
# REQ-001 — Metamodel core

## 1. Goal
A local `itil` command in which the owner, scripts and agents define traits and types and create, change and query
records of those types, with the ITIL defaults available from the first start. It builds on ADR-004, ADR-005,
ADR-006 and ADR-009.

## 2. Scope
1. **Kernel:** the base record; field kinds; traits (base and custom) with declared validation; types with prefix,
   workflow and `required_on` rules; the key derived from prefix and number.
2. **Trait library:** list, show, add custom traits; safe edits only (add a field, change a label or description);
   remove a custom trait after showing its impact (types using it, records holding values, workflow rules naming its
   fields), clearing its fields from every record. Base traits cannot be removed or altered; field names are unique.
3. **Types:** create a type from traits and own fields; list types; describe a type as JSON Schema.
4. **Records:** create, show, update, move through the workflow (refused while `required_on` fields are missing),
   list with filters by type, state and trait.
5. **Relations** between records (`caused_by`, `resolves`, `depends_on`, `affects` …).
6. **Event log:** every change to records, traits and types appended; readable per record. Values cleared by a trait
   removal are kept in it, so the removal can be undone.
7. **ITIL pack:** base traits and the types incident, problem, change, service request, release and task, in TOML,
   loaded into a new database; export and import of traits and types as TOML.
8. **Output for scripts and agents:** every command can print JSON (`--json`).
9. **Storage:** one SQLite file, default `~/.local/share/itil-mngr/itil.db`, `--db`/`ITIL_DB` to override.
10. **Install:** the flake builds `itil` as a package.

## 3. Markdown importer (last milestone)
The owner: "Sure but in a dedicated folder that is BARELY coupled to current project. Let's not depend on this
project" (2026-10-11).
- It lives in its own folder (`importers/markdown-records/`) and talks to the tool **only through the `itil`
  CLI** — no use of the tool's crates.
- It knows nothing of the gamedev playground: it takes a folder and a mapping file (front-matter keys to fields and
  relations). Its tests use a few sample records kept in its own folder.
- Acceptance: the owner points it at the playground's records and gets them as records in `itil`.

## 4. Owner's answers (2026-10-11)
1. API only, no UI in 0.1 → "Ok"; the CLI then replaced the API.
2. "cli would be better for this case because you can use it in scripts and automation. Maybe mcp is completely
   redundant."
3. The importer as §3.
4. "For now I believe it would be local only. Let's do centralisation later."
5. ADR-005's proposals: "Those are all good".

## 5. Out
HTTP API, web UI, MCP server, central server and sync, users, auth and permissions, SLA timers, automation rules,
webhooks and notifications.
