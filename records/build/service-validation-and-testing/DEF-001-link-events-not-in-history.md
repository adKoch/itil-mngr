---
id: DEF-001
title: Link events are not readable per record from the CLI
status: completed   # submitted → working → completed
found_in: M2 milestone test @ 5e8209a (tester)
task: TSK-013
requirement: REQ-001 §6
severity: minor
branch: task/DEF-001-link-history
scope: [crates/acceptance/tests/cli_records_links_ids.rs, crates/cli/src/commands/records/**, crates/cli/tests/records*.rs, wiki/pages/cli/records.md]
rounds: { review: 1/3, defect: 1/3 }
---
## Defect (tester, verbatim)
Defect: TSK-013 (found while testing TSK-012's history)
Scenario violated: "Links are kept and logged", observed from the CLI. REQ-001 §6 says "every change to records … readable per record".
Steps: in a database with types change and incident, create CHG-1 and INC-1, run `itil link add INC-1 caused_by CHG-1`, then `itil record history INC-1` (also with `--json`).
Expected: the link add and remove are readable per record from the CLI.
Actual: history lists only `created INC-1 …`; link events never appear. They are stored on the source record and readable only through the storage API `link_events_of`. `events_of` leaves them out by design, and the CLI offers no other way to read them. My storage-level test shows the events are written correctly, with the record ids.
Severity: minor. The stored events are correct, and the scenario as written is storage-level.
Evidence: manual run; test `links_are_kept_refer_to_ids_and_each_add_and_remove_is_an_event_of_the_source`.

## Log
- 2026-10-11 Leader: REQ-001 §6 requires the event log to be readable per record, so this is fixed in 0.1 (Leader
  decision within the requirement; it supersedes the "owner option" noted on TSK-013). Fix task on
  `itil record history`, scope: the records command group only (storage already offers `link_events_of`).
- 2026-10-11 Leader: worker Exception (fix @ 9b3b672): the M2 acceptance test
  `links_are_kept_refer_to_ids_and_each_add_and_remove_is_an_event_of_the_source` asserts the defective behaviour
  (history of INC-1 has 1 entry). Decision: option 1, the file is added to scope and only that assertion changes to
  the expected result; the reviewer checks nothing else in it changes, and the tester retests at the next checkpoint.
- 2026-10-11 Leader: worker submission @ 6353956 (on 9b3b672). Wiki lines (worker):
  Wiki: must-read wiki/pages/cli/records.md — history prints `time  change` per event; JSON is an array of `{"at", "kind", "event"}`; kept that shape for link events
  Wiki: must-read wiki/pages/metamodel/relations.md — link events are logged on the source record and are not `RecordEvent`s; `events_of` leaves them out, `link_events_of` returns them
  Wiki: must-read wiki/pages/storage/README.md — events_of and link_events_of are separate readers; history merges them
  Wiki: updated wiki/pages/cli/records.md
- 2026-10-11 Leader: review — PASS. Non-blocking: cli_records_links_ids.rs is 319 lines (over 300 already before the
  fix; the size limit is not checked by `scripts/check.sh`) → the tester splits it at the retest; lint gap → TSK-017
  planning. Nitpick: in JSON a link event's outer `kind` is link_added/link_removed, `event.kind` the relation kind
  → wiki note at TSK-017. Wiki lines (reviewer):
  Wiki: must-read wiki/pages/cli/records.md — history prints `time  change` per event, oldest first; JSON is an array of `{"at", "kind", "event"}`. The fix keeps both shapes and adds `linked/unlinked <kind> <key>` and `target_key`.
  Wiki: must-read wiki/pages/metamodel/relations.md — link events are not `RecordEvent`s: `events_of` does not return them, `link_events_of` does. That is why the CLI must combine both.
  Wiki: must-read wiki/pages/storage/README.md — storage offers `events_of` and `link_events_of` (in the merged tree, under storage/persisting.md "Links: add_link, remove_link, links_of, link_events_of"). The fix uses only these plus `record`, with no storage change.
  Wiki: also used .claude/rules/clean-code.md (rule 11 file limits, test module layout), wiki/pages/storage/persisting.md (merged tree)
- 2026-10-11 Leader: merged into release/0.1; `scripts/check.sh` all groups pass. Retest by the tester dispatched.
- 2026-10-11 Leader: retest PASS by the tester @ 2caa23d (test/M2-retest 56e703e merged; acceptance files over 300 lines split).
