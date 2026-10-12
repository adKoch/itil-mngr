# Test plan, release 0.1 (final testing)

Commit under test: release/0.1 @ 71446a6. Branch `test/final`. Temporary databases only.

## Scope review: REQ-001 point by point
Covered already by M1-M3 tests (75 binary tests, 53+ kernel/storage tests): §2.1-2.3, 2.4 (create/show/set/move/list
filters), 2.5, 2.6 (record history), 2.7, 2.8 for the commands tested, 2.9 default path and ITIL_DB, §3 importer.

Gaps (point, what is missing):
1. §2.6 "every change to records, traits and types appended": trait/type events are never read through a test of the
   binary (only record history is). The CLI cannot read them, so the test reads the `events` table. -> part A
2. §2.8 "every command can print JSON": no test runs every command with `--json` and checks stdout is one JSON object
   (and stderr one JSON object on refusal). -> part B
3. §2.4 "update": `record set` changes fields only; title, description and tags cannot change after create (TSK-027
   notes it). Not a test: reported to the owner as a finding.
4. §2.2 removal over several types and many records, then restore, through the binary on the built ITIL pack: -> part C
5. §2.10 install: `nix build` -> `./result/bin/itil`: by hand (below), not a cargo test.
6. §3 acceptance "point it at the playground's records": by hand on a copy-free run of the real folder (below);
   a test of the pack's `REQ-` prefix going to `service_request` through the importer. -> part D
7. §2.7 export/import of the pack with records present, and the pack-loaded `change` flow: covered.

## Parts, ordered by risk (checkpoints after 1 and 3)
1. By hand: `scripts/check.sh`, `nix build`, the built binary end to end on a fresh database with every command and
   `--json`; the importer on the real playground records (done at checkpoint 1).
2. Part A, part B (new file `cli_final_events_json.rs`).
3. Part C, part D (new file `cli_final_removal_importer.rs`).
4. Scope review of existing tests (redundant ones merged or deleted, listed), final `scripts/check.sh`.

## Checkpoint 2 additions (TSK-028, TSK-029)
`cli_final_record_set_text.rs` (TSK-029, four scenarios) and `importer_lenient.rs` (TSK-028, four scenarios);
by hand: the importer on the playground records with a title fallback and status translations.
