---
covers: [crates/cli/pack/types/**]
reviewed: 2026-10-12
---
# A type file

Example: the pack's change type, shortened (`crates/cli/pack/types/change.toml`), in the form of
`kernel::RecordType` (`own_fields` and `required_on` may be omitted; the first state is the initial one):
```yaml
key: change
name: Change
prefix: CHG
trait_keys: [assignment, prioritization, categorization, service_context, planned_window]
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
`categories` must give every state one; a file without them (the 0.1 form) gets them derived
(`types-and-records.md`, State categories).
