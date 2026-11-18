---
id: REL-v0.2.0-rc.1
release: 0.2.0
tag: v0.2.0-rc.1
branch: release/0.2
requirement: REQ-002
status: accepted
date: 2026-10-13
approved_by: owner (chat, 2026-11-18 — "release approved with all your suggestions")
---
# Release candidate v0.2.0-rc.1 — find and focus

`itil` 0.2 finds the records that matter without fetching everything:
- filters, sorting and limits run in the database, and any field can be indexed;
- records can carry a scope, an assignee and group from known users and groups, and a due date;
- every workflow state has a category;
- views are saved queries;
- `itil status` shows each person a dashboard you can configure;
- `itil record related` finds records to link.

It was built in 19 tasks (TSK-030 … TSK-048), each reviewed. TSK-047 and TSK-048 were added during the release. The
release plan is `v0.2-plan.md`.

Checks at the tag:
- `scripts/check.sh` passes all groups in about 1m45s.
- `nix build` → `./result/bin/itil --version` prints "itil 0.2.0".
- Milestone test: passed, no defects (59 acceptance tests). Final testing: passed, no defects.
- An upgrade from a real v0.1.0 database is tested.

## Acceptance checklist
Run from the repository. Every command uses a scratch database, never your real one.

```bash
nix build && export D=/tmp/itil-rc2 && rm -rf $D && mkdir -p $D && alias itil="./result/bin/itil --db $D/rc.db" && export ITIL_USER=adam
```

| # | Check | How | Expected |
|---|---|---|---|
| 1 | Install | `./result/bin/itil --version` | `itil 0.2.0` |
| 2 | Built-in traits | `itil builtin list` | scope off, assignment on, due on |
| 3 | Users and groups | `itil user add adam --name Adam` · `itil group add dba --name DBA` · `itil group add-member dba adam` | each saved; `group show dba` lists adam |
| 4 | Records with built-ins | `itil record create incident --title "DB slow" --set impact=2 --set priority=1 --set configuration_item=pg-main-01 --assignee adam --due 2026-10-10T12:00Z` · `itil record create incident --title "Replica lag" --set priority=3 --set configuration_item=pg-main-01 --group dba` · `itil record create change --title "Upgrade DB" --set change_type=normal --set configuration_item=pg-main-01 --set planned_start=<a time in 3 days>` | INC-1, INC-2, CHG-1 |
| 5 | Filters in the database | `itil record list --where priority<=2` · `itil record list --category new --sort -priority --limit 5` · `itil record list --where colour=red` | INC-1 only · in priority order · refused, naming `colour` |
| 6 | Related records | `itil record related CHG-1` | INC-1 and INC-2, each with `shares configuration_item=pg-main-01` |
| 7 | Dashboard | `itil status` | nine views; Mine shows INC-1, My group's queue shows INC-2, Urgent shows INC-1, Coming up shows CHG-1, Overdue shows INC-1 |
| 8 | Configurable | `itil status set mine urgent` · `itil status` | only Mine and Urgent |
| 9 | Without me | `unset ITIL_USER; itil status` | views that need me skipped, with how to set me |
| 10 | Your own view | write `hot.toml` (key `hot`, name, a query with `any_of` priority ≤ 2 or impact = 1, and `updated` ge `{now = "-24h"}`), `itil view add hot.toml`, `itil record list --view hot` | the matching records; the forms are in `wiki/pages/cli/find/view-files.md` |
| 11 | Indexes | `itil index add configuration_item` · `itil index list` | the field listed next to the four built-ins |
| 12 | Views in packs | `itil pack export $D/setup.toml` · `./result/bin/itil --db $D/e.db db init --empty` · `./result/bin/itil --db $D/e.db pack import $D/setup.toml` | `exported 5 traits, 6 types and 9 views`; the import adds them all; a second import says `unchanged` |
| 13 | 0.1 upgrade | `cp crates/acceptance/tests/fixtures/v01.db $D/old.db` · `./result/bin/itil --db $D/old.db db info` · `… builtin set assignment on` · `… record history <a record that had an assignee>` | schema version 5; all built-ins off at first; assignment on moves the old assignee values, and history shows it |
| 14 | Add a trait to a pack type | `itil type edit change --add-trait <your trait>` | saved; existing changes keep their values |

## Important decisions and trade-offs
- **Built-in traits** (scope, assignment, due) have their logic in code. Their values live in indexed columns, and
  each has the modes off / on / enforced. Scope cannot be enforced until 0.3. New pack databases have assignment and
  due on. A 0.1 database keeps everything off until you turn a trait on. Turning assignment on moves the old
  `assignment` trait's values, as one logged step that can be restored.
- **Scope** must name a known scope whenever scope is on, to catch typos. Assignee and group are checked against
  known users and groups only when the trait is enforced.
- **Turning a trait to enforced does not re-check stored values.** Only later changes are checked. A record
  assigned to an unknown user before keeps that value (seen in the milestone test; no criterion asks for a re-check).
- **Built-in values a record holds still count in searches when the trait is off.** Off stops setting and checking
  them, not reading them.
- **Queries run as one SQL statement with every value bound.** Field names reach the SQL only after the kernel
  accepts them, with quotes escaped. From 0.2, new field names must be lowercase letters, digits and `_`.
- **Every query has limits:** 100 conditions, 100 each of types, states, categories and tags, 10 sort keys, and
  1,000 title characters. A view over a limit is refused when added. The limits are counted after "my groups" is
  expanded, so a view can pass on add and be refused at run time when me is in very many groups.
- **"Me"** comes from `ITIL_USER` (which wins) or `itil db set me`. It need not be a known user.
- **Views** are stored in the database, logged, and travel in pack files. A stored view loads even if a field it
  names is removed later; it is refused when it runs.
- **Index changes are not logged.** Indexes live in SQLite's own schema.
- **The "watching" view was dropped**, because events record no actor in 0.2.
- **Version 0.2.0** was set by the Leader as a release step: the workspace version line and its `Cargo.lock`
  entries, with no code change.
- **Process:** the release took 19 tasks, 7 worker Exceptions (all decided within REQ-002), 0 defects, and at most
  3 review rounds per task (TSK-033).

## Decisions for you
I made these within REQ-002, several while you said "continue". Confirm each, or say what to change.
1. **`record list` order without `--sort`** is now key order (CHG-1, INC-1, INC-2). In 0.1 it was grouped by type.
2. **Default view definitions.** Each is a pack view file and can be edited, and a team can share its own through
   `pack export`.
   - **stale:** open and not updated in 14 days.
   - **coming up:** a planned window starting within 7 days (`due` does not count).
   - **my group's queue:** open records of my groups that are assigned to no one.
   - **urgent:** priority ≤ 2 or impact 1.
   - **open:** the categories new, active and waiting.
3. **Pack categories:** `resolved`, `fulfilled` and `deployed` count as done. Should `resolved` count as done? A 0.1
   database cannot take the new pack categories through `pack import`; its types get derived categories instead.
4. **Function length** (at most 20 lines, at most 30 with an exception comment) is checked only by reviewers, and it
   was missed twice in review (TSK-033). Recommended: add a lint for it as a small 0.3 task. Alternative: leave it to
   review.
5. **Librarian rule proposals:**
   - Make the "built-in values count when off" decision a rule line. Recommended: yes, as an ADR-012 note.
   - Narrow the wiki check's stale listing for `testing/README.md`, which flags the page on almost every commit.
     Recommended: yes, within TSK-wiki-F.
6. **Wiki investigations for 0.3** (`v0.3-wiki-investigations.md`, proposed):
   - D: subfolders for `storage/` and `metamodel/`, and splitting pages near 600 words;
   - E: design pages for the 0.3 server;
   - F: the testing pages;
   - G: a command index kept true by a check.
   Approve, change or drop each.

## Approval
Reply "accept" to merge `release/0.2` into `main` and tag `v0.2.0`, or name what to change for an `rc.2`.

## Owner decision (2026-11-18)
"release approved with all your suggestions" — accepted → merged into `main`, tagged `v0.2.0`. The decisions:
1. `record list` without `--sort` stays in key order.
2. The default view definitions are kept as listed.
3. The pack categories are kept (`resolved`, `fulfilled` and `deployed` count as done); a 0.1 database keeps its
   derived categories.
4. A function-length lint becomes a small 0.3 task.
5. Both librarian rule proposals are approved. "Built-in values count in searches when off" is ADR-012 rule 4; the
   narrower stale listing is done in TSK-wiki-F.
6. Wiki investigations D, E, F and G for 0.3 are approved.
