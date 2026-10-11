---
covers: [crates/cli/pack/**]
reviewed: 2026-10-11
---
# The ITIL pack (built)

The base traits and types every new database starts with (REQ-001 §2.7); the content is the owner's list in the
v0.1 release plan ("M3 decisions", item 2). The files are `crates/cli/pack/traits/*.toml` and
`crates/cli/pack/types/*.toml`, in the form `itil trait add` and `itil type add` read; how they are loaded is in
`../cli/pack.md`.

## Base traits
- `assignment`: `assignee` (user reference), `assignment_group` (text).
- `prioritization`: `impact`, `urgency`, `priority`, numbers from 1 to 4. Priority is set, not derived.
- `categorization`: `category`, `subcategory` (text).
- `service_context`: `service`, `configuration_item` (text).
- `planned_window`: `planned_start`, `planned_end` (datetime, after the start), `backout_plan` (markdown).
- `resolution`: `resolution_code` (text), `resolution_notes` (markdown), `resolved_at` (datetime, not stamped).

## Types
Each entry: prefix; traits; own fields; workflow states in order.
- `incident` INC: assignment, prioritization, categorization, service_context, resolution; new, in_progress,
  on_hold, resolved, closed.
- `problem` PRB: the traits of incident; `known_error` (bool), `workaround` (markdown); new, assess, root_cause,
  fix_in_progress, resolved, closed.
- `change` CHG: assignment, prioritization, categorization, service_context, planned_window; `change_type` (enum:
  standard, normal, emergency); new, assess, authorize, scheduled, implement, review, closed.
- `service_request` REQ: assignment, prioritization, categorization, service_context; new, in_progress, fulfilled,
  closed.
- `release` REL: assignment, service_context, planned_window; `release_date` (datetime), `version` (text); planned,
  built, tested, deployed, closed.
- `task` TSK: assignment, prioritization; open, in_progress, done.

## Workflows

- Each workflow moves from every listed state to the next one (incident: on_hold → resolved). Incident also has
  on_hold → in_progress, in_progress → resolved (skipping on_hold) and resolved → in_progress (reopen).
- Every type has a last state `cancelled`, reachable from each state before its final one (closed, or done for a
  task). The plan says "where ITIL needs it"; all six were given it, as each can be withdrawn.
- `change` requires `backout_plan` in authorize, scheduled and implement (`required_on`), so a change cannot reach
  authorize without one.
- The trait picks per type and the cancellation are the worker's reading of the list (TSK-024), not owner decisions.
