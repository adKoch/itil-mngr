---
covers: [crates/acceptance/tests/cli_support/**, crates/acceptance/tests/m3_support/**, crates/acceptance/tests/cli_final_*.rs, crates/acceptance/Cargo.toml]
reviewed: 2026-11-18
---
# Acceptance tests

The tester's black-box tests (`crates/acceptance/tests/`): `kernel_*.rs`, `storage_*.rs`, `cli_*.rs`, `importer_*.rs`;
see `README.md` for the layers.

- `crates/acceptance/tests/cli_support/` runs `itil` with `HOME` in a temporary folder and `--db` on a file of its own.
  `Command::cargo_bin` finds the binary only if `cli` is built: run `cargo test --workspace` (as `scripts/test.sh`
  does), or `cargo build -p cli` before `cargo test -p acceptance`.
- A file the binary creates gets the ITIL pack. So that tests keep their own traits and types, `Itil::run` first runs
  `db init --empty` when no file is there and the command is not a `db` one, and the binary tests' `Sandbox::new()`
  holds an empty `itil.db` (made with `storage::Database::open`). Pack tests use a file of another name.
- A schema-2 database is built by running `0001_initial.sql` and `0002_text_record_ids.sql` through `rusqlite` and
  setting `user_version` to 2; the binary then migrates it on first use.
- M3 (`storage_*.rs`, `cli_*_m3.rs`, `importer_markdown.rs`): `m3_support/` makes the test's own database (with
  the pack); `importer_markdown.rs` builds the importer and runs it.
- Final (0.1): `cli_final_*.rs`; trait and type events are read from the `events` table
  (plan: `crates/acceptance/test-plan-0.1.md`).
- 0.2 (`cli_v02_*.rs`): `acceptance-0-2.md`.
- 0.3 (`cli_v03_*.rs`, `kernel_v03_*.rs`): `acceptance-0-3.md`.
