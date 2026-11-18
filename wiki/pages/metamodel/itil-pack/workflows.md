---
covers: [crates/cli/pack/**]
reviewed: 2026-11-18
---
# The ITIL pack: workflows and state categories

Split from `README.md` (the pack's traits and types).

## Workflows

- Each workflow moves from every listed state to the next one (incident: on_hold → resolved). Incident also has
  on_hold → in_progress, in_progress → resolved (skipping on_hold) and resolved → in_progress (reopen).
- Every type of work has a last state `cancelled`, reachable from each state before its final one (closed, or done
  for a task and a reservation). The plan says "where ITIL needs it"; the six ITIL types were given it, as each can
  be withdrawn. A reservation moves open → done (released, TSK-055) or open → cancelled. A `resource` is a thing,
  not work: available → retired, no `cancelled` (TSK-054, worker's reading).
- `change` requires `backout_plan` in authorize, scheduled and implement (`required_on`), so a change cannot reach
  authorize without one.
- The trait picks per type and the cancellation are the worker's reading of the list (TSK-024), not owner decisions.

## State categories
Each pack type gives every state a category (`[workflow.categories]`, REQ-002 §2.4). The first state is `new`,
`closed` (and task `done`) is `done`, `cancelled` is `cancelled`; the others:
- `incident`: in_progress active, on_hold waiting, resolved done.
- `problem`: assess, root_cause, fix_in_progress active; resolved done.
- `change`: assess active, authorize waiting (for the change authority), scheduled waiting (for its window),
  implement and review active.
- `service_request`: in_progress active, fulfilled done.
- `release`: built and tested active, deployed done.
- `task`: in_progress active.
- `reservation`: open new, done done, cancelled cancelled. An open reservation holds its window (the exclusive rule
  counts new and active) whether it has started or not; one whose end has passed stays open until released, and
  holds nothing (`../fields-and-traits/exclusive-windows.md`). Not active, so reservations stay out of `in_flight`.
- `resource`: available new, retired done. So an available resource is "open"; `stale` leaves resources out (they
  are not work; Leader, 2026-11-18), while an open reservation never released shows there after 14 days
  (`reservations.md`).

Resolved, fulfilled and deployed count as done: the work is finished and only the closure is left, so an "open"
filter leaves them out. This and the waiting states are the worker's reading of the states' meaning (TSK-030), not
owner decisions. A database made by 0.1 keeps its stored types, whose categories are derived instead
(`../types/type-example.md`): there on_hold, resolved, authorize and the like are active.
