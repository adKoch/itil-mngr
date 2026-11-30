# itil-mngr

A lightweight, local ITSM tool: the `itil` command line. Every record sits on a thin base record; types compose
**traits** (bundles of fields and their validation), and traits and types are data the tool manages itself. The ITIL
types (incident, problem, change, request, release …) ship as defaults; agents can extend and automate it. Rust +
SQLite, developed by an owner with a team of agents.

## Quick start

Needs only Nix with flakes enabled; every tool comes from the flake.

```sh
scripts/check.sh          # lint, tests and the wiki check
nix build                 # the itil binary in ./result/bin/itil
```

## Documentation

- [docs/setup.md](docs/setup.md): prerequisites and first run
- [docs/scripts.md](docs/scripts.md): every script and its options
- [docs/checks.md](docs/checks.md): check groups and budgets
- [docs/release.md](docs/release.md): release binaries, and publishing a release from a tag
- [wiki/](wiki/guidelines.md): engineering rules and knowledge
- [records/](records/): requirements, decisions, tasks and releases, by ITIL 5 activity and practice
