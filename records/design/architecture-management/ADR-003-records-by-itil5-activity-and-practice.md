---
id: ADR-003
title: Records organised by ITIL 5 lifecycle activities and practice names
status: accepted
date: 2026-10-11
deciders: owner (chat, 2026-10-11; the gamedev playground's layout, ADR-004 there)
---
## Context
Until the tool can hold its own records, they live in the repository as Markdown with YAML front matter, as in the
gamedev playground.

## Decision
`records/<lifecycle activity>/<practice>/<ID>-<slug>.md`:

| Record | Folder |
|---|---|
| Requirements (REQ) | `records/discover/business-analysis/` |
| Decisions (ADR) | `records/design/architecture-management/` |
| Tasks (TSK) | `records/build/software-development-and-management/` |
| Defects (DEF) | `records/build/service-validation-and-testing/` |
| Changes (CHG) | `records/transition/change-enablement/` |
| Releases (REL) and release plans | `records/transition/release-management/` |

## Trade-offs
- Once the tool can hold these types, the records move into it and this folder becomes an export (dogfooding; a
  candidate goal of REQ-001).
