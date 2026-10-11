---
id: ADR-006
title: Traits hold shape and validation; automation is a separate layer
status: accepted
date: 2026-10-11
deciders: owner (chat, 2026-10-11 — "all that sounds good", on the v1 design)
---
## Context
Dynamic traits raised the question of which behaviour they need. Three kinds were found: validation, derived values,
and reactions to changes (timestamps, cascades over relations, SLA clocks, notifications, agents).

## Decision
- **Validation** belongs to traits and types, declared, not scripted: the field kind, `required`, `required_on`
  (states), `min`/`max`, `after: <field>`, enum values. No expression language (CEL was considered and dropped).
- **Derived values** only in base traits, written in code.
- **Reactions** are not part of traits. Every change is an event in an append-only log; automation subscribes to it:
  webhooks first, a rules engine or agents later.

## Trade-offs
- Custom traits cannot compute values; a need for that becomes a new base trait or an automation.
