---
id: ADR-002
title: Nix flake as the only toolchain; scripts as the only entry points
status: accepted
date: 2026-10-11
deciders: owner (chat, 2026-10-11; carried over from the gamedev playground's ADR-002)
---
## Context
The owner works on NixOS and wants every step reproducible, without manual setup.

## Decision
- `flake.nix` pins every tool (Python and its packages, Postgres, ruff, shellcheck); `flake.lock` pins versions.
- Every step is a script in `scripts/` or documented in `docs/`. Scripts re-enter `nix develop` when run from a plain
  shell (`scripts/lib/common.sh`), so they work the same from the host and inside the dev shell.
- The local database lives in `.cache/postgres` (gitignored), reached through a Unix socket (`scripts/db.sh`).

## Trade-offs
- Needs Nix with flakes on every machine that builds the project; a container image can come later for hosting.
