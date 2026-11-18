---
id: REL-v0.3.0-rc.1
release: 0.3.0
tag: v0.3.0-rc.1
branch: release/0.3
requirement: REQ-003
status: superseded   # by rc.2 (REQ-003 §6, owner 2026-11-18: "agree, do it")
date: 2026-11-18
approved_by:
---
# Release candidate v0.3.0-rc.1 — resource reservation

`itil` 0.3 lets testers, scripts and agents reserve a shared resource for a time window, as Jenkins' lockable
resources do, but every reservation is a record you can audit:
- `itil reserve RES-1 --for 2h` prints the new reservation key. A taken resource exits with **code 3** and names
  who holds it and until when.
- `itil release` ends a reservation early, and `itil extend` moves its end. A reservation whose end has passed no
  longer blocks anything, without any background process.
- `itil status` has a "reserved" view: what is held now or starts within 24 h, with resource, holder and window, so
  a reservation nobody released stays visible.
- The rule behind it is general. Any trait can declare "no two open records with the same key may overlap in
  time", in pack files and trait files.
- Times can be typed as `now`, `+2h`, `-30m`, `today 14:00`, `tomorrow` or ISO 8601 wherever a time is entered
  (`--set`, `--due`, `--due-before`, `--where`). They are read in local time and stored as UTC.
- The lint now refuses functions over 20 lines (30 with a marked exception).

It was built in 10 tasks (TSK-049 … TSK-058), each reviewed. TSK-057 and TSK-058 were added during the release.
The release plan is `v0.3-plan.md`.

Checks at the tag:
- `scripts/check.sh` passes all groups.
- `cargo run -p cli -- --version` prints "itil 0.3.0" (`nix build` gives the same binary).
- Milestone test M1: passed, no defects. M2 and final testing: passed, no defects.
- Two and three `reserve` processes at once on one database file: exactly one wins per resource, every round.
- A real 0.2.0 database takes the 0.3 pack import and gains the new types and view.

## Acceptance checklist
Run from the repository. Every command uses a scratch database, never your real one.

```bash
nix build && export D=/tmp/itil-rc3 && rm -rf $D && mkdir -p $D && alias itil="./result/bin/itil --db $D/rc.db" && export ITIL_USER=adam
```

| # | Check | How | Expected |
|---|---|---|---|
| 1 | Install | `./result/bin/itil --version` | `itil 0.3.0` |
| 2 | Types | `itil type list` · `itil trait show reservation` | resource (RES) and reservation (RSV); the last line `exclusive: no two open records with the same resource overlap from start to end` |
| 3 | A resource | `itil record create resource --title "Test DB 1" --set kind=database` | `RES-1` |
| 4 | Reserve | `itil reserve RES-1 --for 2h --purpose "load test"` | `RSV-1`, exit 0 |
| 5 | Taken | `ITIL_USER=alice itil reserve RES-1 --from +1h --for 1h; echo $?` | `error: RES-1 is held by adam from … until … (RSV-1)`, then `3` |
| 6 | Taken, for scripts | the same with `--json` | stderr JSON with a `conflicts` list: key, holder, start, end, trait, on |
| 7 | An end is required | `itil reserve RES-1; echo $?` | a usage error naming `--for` and `--until`, then `2` |
| 8 | Extend | `itil extend RSV-1 --for 30m` | `RSV-1 ends at …` 30 minutes later |
| 9 | Visible in status | `itil status` | a "Reserved" section: `RSV-1  open  RES-1  adam  <start>  <end>  RES-1 for adam` |
| 10 | Release | `itil release RSV-1` · `ITIL_USER=alice itil reserve RES-1 --for 1h` | `RSV-1 released; it ends at <now>`, then `RSV-2` |
| 11 | Typed times | `itil record create change --title x --set change_type=normal --set planned_start="tomorrow 09:00" --set planned_end=+2d` · `itil record show CHG-1` | `planned_start` is tomorrow 09:00 local time, in UTC |
| 12 | Unreadable time | `itil record set CHG-1 --set planned_start=soon; echo $?` | names the field, "soon" and the forms that are read, then `1` |
| 13 | Your own rule | a trait file with `[exclusive]` `on = ["room"]`, `start = "from"`, `end = "to"` and those fields; `itil trait add <file>` · `itil trait show <key>` | the rule printed as a sentence; a rule naming a missing field is refused |
| 14 | Upgrade | `cp crates/acceptance/tests/fixtures/v01.db $D/old.db` · `./result/bin/itil --db $D/old.db pack import <a 0.3 pack export>` | the reservation trait, the two types and the reserved view added; the rest unchanged |

## Important decisions and trade-offs
- **One general rule.** "Exclusive windows" are a trait rule, not code special to reservations. Windows are
  half-open (one may end at 14:00 and the next start at 14:00), and only records in a new or active state count.
  The check and the write are one SQLite write transaction, so two processes cannot both get the resource.
- **A rule added later does not re-check stored records.** Only later changes are checked, as with enforced
  built-in traits in 0.2.
- **Exit code 3** means a conflict, for every command (`record create`, `set`, `move`, `reserve`, `extend`). The
  conflict names the holder: the rule's trait's user field, else the record's assignee.
- **Times in output are as stored** (RFC 3339 UTC). A time typed relative to now keeps nanoseconds
  (`2026-11-18T12:18:02.320467147Z`); conflicts and `status` print it so. An exact time typed as in 0.2 (with an
  offset) is stored as typed.
- **An unreadable typed time exits with code 1**, like an unreadable number in 0.2. The task first said 2; the
  Leader changed it, because code 2 is only for command-line usage errors today.
- **`ITIL_NOW`** (an exact RFC 3339 time) fixes the "now" that typed times are read against, for tests. It does not
  change `created`/`updated` stamps or views, which run on the real clock. The local zone comes from `TZ`, then
  `/etc/localtime`, then UTC; a `TZ` naming a zone that is not found falls back to `/etc/localtime`.
- **Resources show in the "stale" view** after 14 days without change. Changing `stale` would have made every 0.2
  database refuse the 0.3 pack import (a view with the same key and different content), and a view has no "not this
  type" test yet.
- **Existing databases** get the new types through `pack import`; the index on `resource` comes only with new
  databases (`itil index add resource` adds it).
- **`reserve` checks the resource exists; `record create reservation` does not** (references are not checked on
  create). A blank holder (`--holder ""`) is accepted, because a required text field accepts an empty value.
- **`release`** is two writes (set the end, then move to done). A reservation not yet started keeps its window and
  is only marked done.
- **Views may name up to 10 text columns** for `itil status`; `record list --view` and JSON are unchanged.
- **Trait edits cannot change the rule.** `trait edit` refuses a file whose rule differs from the stored one.
- **The function-length lint** keeps a baseline of 74 functions that were already too long; a listed function may
  not grow, and new long functions fail.
- **The server moved to 0.4** (Leader, at planning): no requirement was written for it, and REQ-003 is local only.
- **Process:** 10 tasks, 7 worker Exceptions (all decided within REQ-003), 1 merge failure caught before push
  (TSK-054, a test made fragile by TSK-050), 0 defects, at most 3 review rounds per task (TSK-056).

## Decisions for you
1. **The server in 0.4.** Confirm that the HTTP server, tokens and scope enforcement (REQ-002 §5) become REQ-004 for
   0.4. Alternative: write it into a 0.3.x.
2. **Follow-ups from review** (not in 0.3; recommended as one small 0.4 clean-up task unless you say otherwise):
   - a required text field accepts an empty value (blank holder);
   - typed times relative to now keep nanoseconds (store whole seconds);
   - a view cannot leave out a type, so resources sit in "stale";
   - `--for -1h` gives clap's confusing message;
   - pack import names a view twice in a column refusal;
   - repeated code: the offset conversion (views and typed times), "is open" (kernel and storage), an error
     mapping (indexes and the pack);
   - the 31 non-test functions in the lint baseline.
3. **Rule proposals:**
   - (librarian) every list in a stored definition has a count limit. Recommended: yes, as an ADR-012 note.
   - (librarian) the 200-line file limit covers `scripts/**/*.py` but nothing checks it. Recommended: extend the
     file-size check to Python.
   - (librarian, from 0.2) a wiki check that the CLI command table in `cli/README.md` matches the real commands.
     Recommended: yes, as a small 0.4 task.
   - (librarian, release review) a process page's `covers:` names the files it describes, never a record folder,
     so the "may be stale" listing means something again. Recommended: yes (`wiki/guidelines.md`).
   - (librarian) run the lint on each merge result. The Leader already runs `scripts/check.sh` on every merge;
     recommended: write it into the Leader's merge step and add nothing else.
4. **Wiki investigations for 0.4** (`v0.4-wiki-investigations.md`, proposed):
   - H: room in `cli/` and splitting the seven pages at 570 words or more;
   - I: time and the clock described in one place (`ITIL_NOW`, real-clock tests);
   - J: narrower `covers:` on busy process and testing pages;
   - K: server design pages (carried from E), only once REQ-004 exists.
   Approve, change or drop each.
5. **Leftover note files.** The librarian folded 11 untracked notes into the wiki (10 reviewer probe notes and
   `agents/reviewer/function-length-lint.md`) plus `agents/tester/test-plan-0.2.md`, but deleting them was blocked by
   the permission check. Delete them, or keep them.

## Approval
Reply "accept" to merge `release/0.3` into `main` and tag `v0.3.0`, or name what to change for an `rc.2`.
