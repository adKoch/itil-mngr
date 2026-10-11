---
id: ADR-004
title: A thin base record, composable traits and types
status: accepted
date: 2026-10-11
deciders: owner (chat, 2026-10-11)
---
## Context
Ticket types differ a lot: a change has a planned and an actual time window, a release a release time, an incident
impact and urgency. ServiceNow solves this with single inheritance: every type extends `task` and inherits all its
fields. The owner asked for "a base for ticket and then … a set of interfaces which might apply to tickets"
(2026-10-11).

## Decision
- **Base record:** only what every record has: `id`, `type`, `number`, `title`, `description`, `state`,
  `created_at`, `updated_at`, `tags`; plus relations, comments and the event log.
- **Trait:** a named bundle of fields with their validation, e.g. `planned_window` = `planned_start`, `planned_end`,
  end after start. Types pick the traits they need (composition, not inheritance).
- **Type:** a prefix, a workflow (states and transitions), its traits, `required_on` rules per state.
- **The prefix belongs to the type**, not to the record (owner, 2026-10-11). A record stores its type and a number
  counted per type; its key (`INC-142`) is derived.
- Queries and automation can target a trait: "everything with a planned window next week" spans every type that has
  it.

## Trade-offs
- More up-front design than a fixed schema; repaid by the change calendar, generic views and automation working on
  traits instead of types.
