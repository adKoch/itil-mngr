---
covers: [crates/cli/pack/**]
reviewed: 2026-11-18
---
# The ITIL pack (built)

The base traits and types every new database starts with (REQ-001 §2.7); the content is the owner's list in the
v0.1 release plan ("M3 decisions", item 2). The files are `crates/cli/pack/traits/*.toml` and
`crates/cli/pack/types/*.toml`, in the form `itil trait add` and `itil type add` read; how they are loaded is in
`../../cli/packs/new-file.md`.

## Base traits
- `prioritization`: `impact`, `urgency`, `priority`, numbers from 1 to 4. Priority is set, not derived.
- `categorization`: `category`, `subcategory` (text).
- `service_context`: `service`, `configuration_item` (text).
- `planned_window`: `planned_start`, `planned_end` (datetime, after the start), `backout_plan` (markdown).
- `resolution`: `resolution_code` (text), `resolution_notes` (markdown), `resolved_at` (datetime, not stamped).
- `reservation` (0.3): `resource`, `holder`, `start`, `end`, `purpose`, with an exclusive window on `resource`
  (`reservations.md`).

## Built-in traits
Who works on a record and when it is due are not a trait of the pack: a new database with the pack turns the
built-in traits assignment and due on, and scope stays off (`../builtin-traits/README.md`,
`../../cli/setup/builtin.md`). Until 0.2 the pack had an `assignment` trait (`assignee`, `assignment_group`) used by
every type; the built-in replaces
it, so no type lists it and field names stay unique (ADR-005; Leader, 2026-10-13). A 0.1 database keeps its trait
until assignment is turned on, which moves its values to the built-in ones (`../builtin-traits/README.md`).

## Default views
Ten views in `crates/cli/pack/views/` (REQ-002 §2.6; `reserved` from 0.3, REQ-003 §2.6); what each finds is in
`../../cli/find/status.md`.

## Types
Each entry: prefix; traits; own fields; workflow states in order.
- `incident` INC: prioritization, categorization, service_context, resolution; new, in_progress,
  on_hold, resolved, closed.
- `problem` PRB: the traits of incident; `known_error` (bool), `workaround` (markdown); new, assess, root_cause,
  fix_in_progress, resolved, closed.
- `change` CHG: prioritization, categorization, service_context, planned_window; `change_type` (enum:
  standard, normal, emergency); new, assess, authorize, scheduled, implement, review, closed.
- `service_request` REQ: prioritization, categorization, service_context; new, in_progress, fulfilled,
  closed.
- `release` REL: service_context, planned_window; `release_date` (datetime), `version` (text); planned,
  built, tested, deployed, closed.
- `task` TSK: prioritization; open, in_progress, done.
- `resource` RES (0.3): no trait; `kind` (text, required); available, retired.
- `reservation` RSV (0.3): reservation; open, done (released), cancelled.

## Items
- `workflows.md`: the moves between states, `required_on`, and the state categories.
- `reservations.md`: resources and reservations (0.3), why `stale` leaves resources out, and how a database made
  before 0.3 gets them.
