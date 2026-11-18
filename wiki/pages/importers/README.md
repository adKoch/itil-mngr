---
covers: [importers/*/Cargo.toml, scripts/lib/groups.sh]
reviewed: 2026-11-18
---
# Importers

Programs that bring records from elsewhere into `itil`. Each is a Cargo project of its own under `importers/`, not
a member of the workspace, and reaches the tool only by running the `itil` binary with `--json`: it shares no crate
with it, so the CLI's commands and JSON (`../cli/README.md`) are all it relies on (REQ-001 §3, TSK-023).

## How an importer is built and checked
- A `[workspace]` table of its own in its `Cargo.toml`, so Cargo does not take it for a part of the root workspace,
  and its own `Cargo.lock` (committed) and `target/` (ignored by its `.gitignore`).
- Crates come from ADR-009's list; `serde_norway` is approved for the Markdown importer only.
- `scripts/lib/groups.sh` names its manifest: the `lint` group runs `cargo fmt --check` and clippy on it, the
  `test` group runs its tests after the workspace's, with `ITIL_BIN` naming the `itil` those built
  (`../testing/README.md`). `scripts/format.sh` formats it too.
- `check_file_size.py` counts its `.rs` files and skips its `target/`.

## Items
| Item | What it covers |
|---|---|
| `markdown-records.md` | Markdown files with front matter to records and links: mapping, re-runs, problems |
| `markdown-loose-records.md` | The same importer on loose records: non-YAML lines, title fallback, status to state |
