---
covers: []
reviewed: 2026-10-13
---
# Terms of finding and focusing (0.2)

### built-in trait
- meaning: a trait whose logic is in code and whose values sit in the record's own indexed columns (scope, assignment, due); it has a mode and is not in a type's trait list.
- defined: REQ-002 §2.1
- retired: none

### mode
- meaning: the state of a built-in trait in one database: off (default), on (values set and checked) or enforced (names must be known); scope cannot be enforced in 0.2.
- defined: REQ-002 §2.1
- retired: none

### scope
- meaning: the built-in value that places a record in one scope or none; scopes are data the tool manages (`itil scope add|list`).
- defined: REQ-002 §2.1
- retired: none

### user and group
- meaning: the people and teams the built-in assignment names (assignee, assignment group); data the tool manages (`itil user …`, `itil group …`).
- defined: REQ-002 §2.1
- retired: none

### state category
- meaning: the class of a workflow state (new, active, waiting, done, cancelled) that filters and views use across types.
- defined: REQ-002 §2.4
- retired: none

### me
- meaning: the person running the command: `ITIL_USER`, else the stored setting (`itil db set me`); views such as "mine" use it.
- defined: REQ-002 §2.5
- retired: none

### index
- meaning: an SQLite index on a field, made on request (`itil index add <field>`); built-in values are indexed when their trait is on.
- defined: REQ-002 §2.3
- retired: none

### view
- meaning: a saved query (filters, sort, limit; may use me, me's groups and times relative to now), kept in the database and carried by packs; `record list --view` runs it.
- defined: REQ-002 §2.6
- retired: none

### dashboard
- meaning: the ordered list of views that `itil status` prints; chosen with `itil status set`.
- defined: REQ-002 §2.6
- retired: none
