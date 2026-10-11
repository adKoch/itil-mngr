---
id: ADR-005
title: Traits are data in the tool; base traits are fixed, field names unique
status: accepted
date: 2026-10-11
deciders: owner (chat, 2026-10-11)
---
## Context
The owner wants the tool to "manage both library of object instances and manage library of traits with info on
them" (2026-10-11), as the way to extend it.

## Decision
- Traits and types are records the tool manages, with their description and history.
- **Base traits** ship with the tool and "cannot be removed or altered" (owner, 2026-10-11). They may carry behaviour
  written in code (e.g. `prioritized` derives priority from impact and urgency).
- **Custom traits** are added at runtime: new fields, each with a name and a field kind.
- **A field name is unique among all field names** (owner). Data is stored flat; a trait cannot be attached twice to
  one type, so a change uses `planned_window` and `actual_window`.
- **Removing a trait** removes it and clears its fields from every record (owner).
- The field kinds are a fixed set in code: text, markdown, number, bool, datetime, enum, user and record references,
  lists of these.

## Accepted proposals (owner, 2026-10-11 — "Those are all good")
- Before a removal, show its impact: the types using the trait, how many records hold values, which workflow rules
  name its fields.
- Keep removed values in the event log so that a removal can be undone.
- Allow only safe edits of a custom trait: add a field, change a label or a description; no rename, no kind change.

## Trade-offs
- Unique names give one meaning per field everywhere (search, API, agents) at the cost of a few more traits.
