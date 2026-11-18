---
covers: [crates/cli/pack/types/**, crates/kernel/src/types/workflow/category.rs]
reviewed: 2026-10-13
---
# A type file and its state categories

Example: the pack's change type, shortened (`crates/cli/pack/types/change.toml`), in the form of
`kernel::RecordType` (`own_fields` and `required_on` may be omitted; the first state is the initial one):
```yaml
key: change
name: Change
prefix: CHG
trait_keys: [prioritization, categorization, service_context, planned_window]
own_fields:
  - { name: change_type, kind: enum, values: [standard, normal, emergency] }
required_on:
  authorize: [backout_plan]
  scheduled: [backout_plan]
  implement: [backout_plan]
workflow:
  states: [new, assess, authorize, scheduled, implement, review, closed, cancelled]
  transitions:
    - { from: new, to: assess }
    - { from: assess, to: authorize }
    # ... and each state to cancelled
  categories: { new: new, assess: active, authorize: waiting, scheduled: waiting, implement: active,
                review: active, closed: done, cancelled: cancelled }
```
In TOML the categories are a `[workflow.categories]` table, one `state = "category"` line each. A file that gives
`categories` must give every state one; a file without them (the 0.1 form) gets them derived (State categories, below).

## State categories
Every workflow state has a `StateCategory` (REQ-002 §2.4): `new`, `active`, `waiting`, `done` or `cancelled`, kept
in `Workflow::categories` (state name to category; `category_of(state)`), so filters can ask across types whose
state names differ. Code: `types/workflow/category.rs`. A workflow read with `categories` must give a known one
for every state: an unknown name is refused when read (`UnknownCategory`, naming the state), a missing state when
added. A workflow read without the key (a type 0.1 stored, or a 0.1 type file) gets them derived from its shape
(Leader, TSK-030): the first state is new, a state named `cancelled` (or `canceled`) is cancelled, a state with no
transition out is done, every other one is active. Storage keeps a 0.1 type's row as it is and derives again on
each load (an edit writes them); a type added now is stored with its categories. `Workflow::chain` derives them
the same way; `with_category` sets one.

