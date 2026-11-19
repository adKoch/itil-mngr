---
covers: []
reviewed: 2026-10-12
---
# Wiki pages

The map of the wiki; how it works is in `../guidelines.md`. Cross-cutting pages first, then one folder per domain or
adapter.

| Item | What it covers |
|---|---|
| `architecture/` | The kernel and its adapters (HTTP API, storage); the dependency rules |
| `development/` | Rules for all code (`rust.md`), reviewing (`reviewing.md`), wiki pages (`wiki.md`) |
| `testing/` | Test layers, check groups and their budgets, concurrency, timing, load and old-database tests |
| `metamodel/` | The base record, traits, types and their rules (ADR-004 to ADR-006), and the built kernel code |
| `storage/` | The SQLite adapter: the database file, migrations, numbering, persisting changes |
| `cli/` | The `itil` binary: global options, JSON output, errors and exit codes, adding commands |
| `importers/` | Programs outside the workspace that import records through the `itil` binary |
| `glossary/` | Every term of the tool and the project: meaning, where defined, retired names |
