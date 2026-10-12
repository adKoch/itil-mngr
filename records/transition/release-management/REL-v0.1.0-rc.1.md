---
id: REL-v0.1.0-rc.1
release: 0.1.0
tag: v0.1.0-rc.1
branch: release/0.1
requirement: REQ-001
status: accepted
date: 2026-10-12
approved_by: owner (chat, 2026-10-12 — "1. keep 2a 3 approve, accept")
---
# Release candidate v0.1.0-rc.1 — the `itil` CLI

`itil` is a local ITSM tool: records of any type on a thin base record, types built from traits, the ITIL defaults
in every new database, everything scriptable with `--json`. Built in 29 tasks over three milestones (M1 kernel and
storage, M2 the CLI, M3 pack, undo and importer), each reviewed, plus milestone and final testing (release plan:
`v0.1-plan.md`).

Checks at the tag: `scripts/check.sh` all groups pass; `nix build` → `./result/bin/itil --version` prints
"itil 0.1.0"; the tester's final testing passed with no open defect (one defect in the whole release, DEF-001, fixed).

## Acceptance checklist
Run from the repository; every command uses a scratch database, never your real one.

```bash
nix build && export D=/tmp/itil-rc && rm -rf $D && mkdir -p $D && alias itil="./result/bin/itil --db $D/rc.db"
```

| # | Check | How | Expected |
|---|---|---|---|
| 1 | Install | `./result/bin/itil --version` | `itil 0.1.0` |
| 2 | ITIL pack in a new database | `itil type list` · `itil trait list` | six types (INC, PRB, CHG, REQ, REL, TSK); six base traits |
| 3 | Pack content | read `wiki/pages/metamodel/itil-pack.md` | matches your approved list plus the choices below |
| 4 | Create and move | `itil record create incident --title "DB slow" --set impact=2` · `itil record move INC-1 in_progress` · `itil record move INC-1 resolved` | `INC-1`, then each move saved |
| 5 | Workflow rule | `itil record create change --title "Upgrade DB" --set change_type=normal` · `itil record move CHG-1 assess` · `itil record move CHG-1 authorize` | the last is refused: `backout_plan: is required in state "authorize"` |
| 6 | Checks on change, all or nothing | `itil record set CHG-1 --set backout_plan=x --set planned_start=2026-11-02T08:00Z --set planned_end=2026-11-02T07:00Z` | refused (`planned_end: must be after planned_start`), nothing saved |
| 7 | Change title, tags, fields | `itil record set CHG-1 --set backout_plan="restore snapshot" --title "Upgrade DB to 17" --tag db` · `itil record move CHG-1 authorize` | `CHG-1 updated`, then moved |
| 8 | Links | `itil link add INC-1 caused_by CHG-1` · `itil link list CHG-1` | INC-1 incoming as caused_by |
| 9 | History | `itil record history CHG-1` · `itil record history INC-1` | every change in order with times, old and new values; INC-1 shows the link |
| 10 | Lists and JSON | `itil record list --type change` · `itil --json record list --state authorize` | the matching records; JSON array |
| 11 | JSON Schema | `itil --json type describe change` | a JSON Schema of the change record's fields |
| 12 | Custom trait, removal and undo | write `vendor.toml` (key, name, one text field `vendor_name`), `itil trait add vendor.toml`, add it to a type with `itil type add`, set a value, then `itil trait remove vendor` · `--yes` · `itil trait restore vendor --yes` | impact shown first; values cleared; restore brings them back (history shows it) |
| 13 | Base traits fixed | `itil trait remove resolution --yes` | refused: base traits are fixed |
| 14 | Export and import | `itil pack export $D/setup.toml` · `./result/bin/itil --db $D/empty.db db init --empty` · `./result/bin/itil --db $D/empty.db pack import $D/setup.toml` | the same traits and types in both databases |
| 15 | Markdown importer | `cargo build --manifest-path importers/markdown-records/Cargo.toml` (in `nix develop`), then `importers/markdown-records/target/debug/markdown-records <records-folder> --mapping <mapping.toml> --db $D/import.db --itil ./result/bin/itil`; mapping keys in `importers/markdown-records/README.md` and `samples/` | records, links and states; refused files named with reasons; a second run adds nothing |

On the playground's records the tester's mapping gave 203 records, 170 links and 22 refused files: 2 with a broken
multi-line value, 19 with a free-text status no mapping line translated (e.g. "released 2026-10-02"; the record is
made and stays in its first state), and 1 link to a non-record ("the v0.3 plan").

## Important decisions and trade-offs
- **Stack:** Rust, SQLite compiled in, CLI-first, local only (ADR-009); records have a UUID v7 id next to the key
  (ADR-010) so a later sync needs no rewrite.
- **Traits and types are data** in the database; base traits are fixed; field names are unique; removing a trait
  clears its values but keeps them in the log, and `itil trait restore` undoes it (ADR-004, ADR-005).
- **New databases get the pack**, built under a draft name and published whole, so an interrupted first command
  leaves no half-made file; `db init --empty` for a bare one.
- **All or nothing:** every change (several fields, title, tags) is checked once and saved in one transaction.
- **Records hold each tag once; blank titles and tags are refused** (Leader decisions within REQ-001). A record
  stored with a blank title earlier stays editable.
- **Link events** are logged on the source record only and shown in its history (DEF-001).
- **Importer** is its own Cargo project and talks to the tool only through `itil --json`; it reads one-line
  front-matter entries that are not YAML as text; a changed file is not re-imported.
- **Limits:** no size limit on owner files (ADR-012 rule 3); the 128 KiB per-argument limit is Linux's.
- **Process rules added in 0.1:** ADR-011 (five rules from M1), ADR-012 (wiki truth over scope, shared crate roots,
  no input size bound); lint fails files over 300 lines.

## Decisions for you
1. **Pack choices beyond your approved list** (worker choices, accepted as within REQ-001): every type can be
   `cancelled` from any state before its last; incident can go on hold and back, straight to resolved, and be
   reopened from resolved; change requires `backout_plan` in authorize, scheduled and implement; impact, urgency
   and priority are numbers 1–4 and priority is not calculated; `resolution_code` is free text; service requests
   have no resolution fields. Keep, or say what to change.
2. **The 200-line soft limit** on files is checked only by reviewers (lint stops at 300). Recommended: leave it to
   review. Alternative: lint also fails a file over 200 lines that has no exception comment.
3. **Wiki work for 0.2** proposed by the librarian (`v0.2-wiki-investigations.md`): three investigation tasks and
   one rule change to the wiki check. Approve, change or drop.

## Approval
Reply "accept" to merge `release/0.1` into `main` and tag `v0.1.0`, or name what to change for an `rc.2`.

## Owner decision (2026-10-12)
"1. keep 2a 3 approve, accept" — pack choices kept; the 200-line soft limit stays with reviewers; the 0.2 wiki
investigations are approved; the release is accepted → merged into `main`, tagged `v0.1.0`.
