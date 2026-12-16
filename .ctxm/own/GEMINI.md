## This repository: itil-mngr

- **Goal:** A lightweight, local ITSM CLI (`itil`, Rust + SQLite). Every record sits on a thin base record; types compose **traits** (bundles of fields + validation), and traits and types are data the tool manages itself.
- **Stack:** Rust workspace (`crates/kernel`, `crates/storage`, `crates/cli`, `crates/acceptance`) with bundled SQLite. All toolchain dependencies come from `flake.nix`.
- **Commands:** `scripts/check.sh` (lint, tests, wiki check), `scripts/test.sh`, `scripts/lint.sh`, `scripts/format.sh`, `nix build` (`./result/bin/itil`).
- **Layout:** `crates/` · `importers/` · `scripts/` · `docs/` · `wiki/` (engineering rules and knowledge; index at `wiki/guidelines.md`) · `records/` (requirements, ADRs, tasks, defects, releases).
- **Remote:** Public GitHub repository `https://github.com/adKoch/itil-mngr` (part of the `ctxm` / `ctxm-templates` / `itil-mngr` workflow set).
