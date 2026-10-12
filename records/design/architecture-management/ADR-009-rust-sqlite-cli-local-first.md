---
id: ADR-009
title: Rust + SQLite, a CLI first, local only; a central server with sync later
status: accepted
date: 2026-10-11
deciders: owner (chat, 2026-10-11 — "yes to sqlite"; "I was thinking rust"; "All sound good, proceed")
supersedes: ADR-001
---
## Context
The owner prefers "a standalone tool with permanent runtime" over a hosted server: "lightweight would be better, we
could introduce center as source of truth with sync in further releases" (2026-10-11). A CLI suits scripts and
automation better than an API, and "maybe mcp is completely redundant". The owner wants "a language that could be
specialized in making tools that properly compile into a binary. I was thinking rust."

## Decision
- **Rust (stable)**, a Cargo workspace of three crates: `kernel` (records, traits, types, validation, events; no IO),
  `storage` (SQLite), `cli` (the `itil` binary). The kernel depends on no other workspace crate.
- **CLI first:** `itil` with subcommands; every command can print JSON (`--json`), and types can be described as JSON
  Schema, so scripts and agents (through a shell) use it directly. No HTTP API and no MCP server in 0.1.
- **SQLite** compiled into the binary, in WAL mode with a busy timeout; trait fields as JSON; schema changes as
  numbered SQL applied on start. Default database `~/.local/share/itil-mngr/itil.db`; `--db` or `ITIL_DB` overrides.
  No daemon: each command opens the file and exits.
- **Local only:** no auth, no users. A central source of truth comes later, synced through the event log.
- **Packs and exports in TOML.**
- **Approved crates** (a worker may add these without asking): clap, rusqlite (bundled), rusqlite_migration, serde,
  serde_json, toml, jiff, thiserror, anyhow, uuid (ADR-010); for tests assert_cmd, predicates, tempfile. Anything
  else needs the owner (ADR-002). For the Markdown importer only (not the workspace): serde_norway, to read YAML
  front matter (owner, 2026-10-11: "a sounds good").
- Nix flake: a dev shell with the Rust toolchain, and a package build of `itil`. Python stays only for the tooling
  in `scripts/`.

## Trade-offs
- Lost against Python: speed of change while the metamodel moves; dynamic trait fields are handled as JSON values and
  checked by the kernel, which is more verbose in Rust. Compile time counts against the check budgets (ADR-008).
- Lost against Postgres: many writers over a network, push notifications, strict column types, users and roles —
  none needed while local. Automation polls the event log.
- Gained: millisecond start, one binary, compiler-held crate boundaries, and a kernel a future sync server (or a web
  UI through WebAssembly) can reuse.
