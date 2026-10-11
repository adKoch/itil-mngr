---
id: REQ-001
title: Metamodel core — records, traits and types over an API
status: draft — for the owner to discuss and approve
release: 0.1
approved_by:
---
# REQ-001 — Metamodel core (draft)

## 1. Goal
A running API in which the owner and agents can define traits and types and create, change and query records of
those types, with the ITIL defaults available from the first start. The decisions it builds on: ADR-004, ADR-005,
ADR-006.

## 2. Candidate scope (the Leader's proposal)
1. **Kernel:** base record; field kinds; traits (base and custom) with declared validation; types with prefix,
   workflow and `required_on` rules; key derived from prefix and number.
2. **Trait library:** list, read, add custom traits; remove a custom trait (clears its fields from every record).
   Base traits cannot be removed or altered; field names are unique.
3. **Types:** create a type from traits and own fields; list and read types.
4. **Records:** create, read, update, move through the workflow (rejected when `required_on` fields are missing),
   list with filters by type, state and trait.
5. **Relations** between records (`caused_by`, `resolves`, `depends_on`, `affects` …).
6. **Event log:** every change to records, traits and types appended; readable per record.
7. **Generated schema:** JSON Schema per type, so clients and agents know the fields and rules.
8. **ITIL seed pack:** base traits and the types incident, problem, change, service request, release and task,
   loaded on first start.
9. **Storage:** Postgres, one records table with JSONB fields (ADR-001).

## 3. Open questions for the owner
1. **UI in 0.1?** Example: a read-only list and detail page vs. API only. Recommendation: API only in 0.1; the UI
   is 0.2.
2. **MCP server in 0.1?** Example: `describe_type("change")`, `create_record(...)` for Claude agents.
   Recommendation: 0.2, right after the API is stable.
3. **Import of the gamedev playground's records** (about 250 Markdown records) as the 0.1 acceptance test?
   Recommendation: yes, as the last milestone; it proves the trait model on real data.
4. **Auth in 0.1?** Recommendation: a single API token from the environment; users and roles later.
5. **The three proposals of ADR-005** (impact preview before removal, removed values kept in the event log, only
   safe edits of custom traits). Recommendation: accept all three.

## 4. Out (candidate)
Web UI, SLA timers, automation rules and webhooks, notifications, users and permissions, hosting setup.
