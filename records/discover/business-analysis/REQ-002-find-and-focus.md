---
id: REQ-002
title: Find and focus — built-in traits, indexed filters, state categories, views and `itil status`
status: approved
release: 0.2
approved_by: owner (chat, 2026-10-13 — "approved")
---
# REQ-002 — Find and focus

## 1. Goal
People, scripts and agents find the records that matter without fetching everything: the tool filters in the
database with indexes, records can carry a scope, an assignee from known users and a due date, and a configurable
`itil status` shows each person their work. Local only; the server, tokens and scope enforcement follow in 0.3.

## 2. Scope
1. **Built-in traits.** Traits whose logic is in code: values in their own indexed columns, rules the tool can
   enforce. Each is off until a database turns it on; modes **off / on / enforced**. 0.1 databases behave as before.
   - **scope**: a record belongs to one scope or none. Scopes are data the tool manages (`itil scope add|list`).
     In 0.2 the modes are off and on; enforcement (tokens limited to scopes; unscoped records visible to everyone)
     is 0.3.
   - **assignment**: assignee and group. Users and groups are data the tool manages (`itil user …`,
     `itil group …`); when enforced, an assignee or group must be a known one.
   - **due**: a due date per record; gives "overdue" and sorting. No SLA timers.
2. **Filters in the tool.** `record list` filters in the database: any field (`--where name=value`, and comparisons
   for numbers and dates), tag, scope, assignee, group, state category, text in the title; sort and limit.
3. **Indexes on request.** `itil index add <field>` indexes any field, also of custom traits; built-in traits are
   indexed when turned on.
4. **State categories.** Every workflow state has a category: new, active, waiting, done or cancelled. The pack sets
   them for its six types; filters and views use them across types.
5. **"Me".** The person running the command (a local setting or `ITIL_USER`), used by views such as "mine".
6. **Views and `itil status`.** A view is a saved query (filters, sort, limit); a dashboard is a list of views. Views
   are data in the database, managed like traits (`itil view add|list|show|remove`) and exported in packs.
   `itil status` prints the dashboard (and `--json`); `record list --view <name>` runs one view. The pack ships
   default views: mine, my group's queue, urgent (priority ≤ 2 or impact 1, open), in flight, coming up (window in
   7 days), stale, overdue, recent (24 h), known errors.
7. **Related records.** `itil record related <record>` lists open records that share its service, configuration
   item or scope.
8. **Type editing.** A trait can be added to an existing type, including a pack type (e.g. a CAB trait on
   `change`); the same safe-edit idea as traits.
9. **Wiki.** The approved investigations (`v0.2-wiki-investigations.md`).

## 3. Owner's answers (2026-10-12/13)
- Filtering "should be done by a tool. Fetching everything and then running filtering by ourselves will be
  outscaled very fast." (2026-10-12)
- Scope as an optional built-in: "Could we maybe create optional base traits? … always have it in the background
  and have logic prepared for it, but we need to enable it to enforce it. I also think it should be fine to have
  tickets which do not have assigned scope." (2026-10-12)
- Status: "a configurable status command … assigned ticket to given person doing the querry, but also high
  priority or high severity stuff along with maybe ongoing stuff." (2026-10-12)
- "1a 2 0.2 3a 4 yes 5a" (2026-10-13): unscoped records visible to everyone when enforced; scope, assignment and
  due in 0.2; views in the database; priority 1 is highest; 0.2 local, 0.3 server and enforcement.

## 4. Assumptions (the owner may veto)
- Related records (§2.7) and type editing (§2.8) are in 0.2; a "what changed" feed waits for the server.
- No full-text search over descriptions in 0.2 (title text only).
- A backed-out change needing a reason is already possible with `required_on` and needs no feature.

## 5. Out
HTTP server, tokens, sync, scope enforcement (0.3), notifications, automation rules, SLA timers, full-text search,
removing types, re-importing changed Markdown files, export of records.
- 2026-10-13 Leader: the "watching" default view dropped (events record no actor in 0.2); see v0.2-plan.md.
