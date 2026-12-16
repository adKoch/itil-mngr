# itil-mngr

A lightweight, local ITSM tool: the `itil` command line (Rust + SQLite). Every record sits on a thin base record; types compose **traits** (bundles of fields and their validation), and traits and types are data the tool manages itself. Standard ITIL types (incident, problem, change, request, release, ...) and shared-resource reservations ship as defaults, designed for solo developers and AI-assisted agent teams who want structured work tracking in a local database.

Part of a three-repo workflow set: [`ctxm`](https://github.com/adKoch/ctxm) (template manager CLI & Web UI) · [`ctxm-templates`](https://github.com/adKoch/ctxm-templates) (public template & preset library, including the `*-itil` workflow templates) · **`itil-mngr`** (this repo).

## Install

### Prebuilt static Linux binaries (GitHub Releases)

Download the archive for your architecture (`x86_64` or `aarch64`) and `SHA256SUMS` from [GitHub Releases](https://github.com/adKoch/itil-mngr/releases):

```sh
sha256sum -c --ignore-missing SHA256SUMS
tar -xzf itil-0.3.1-x86_64-linux.tar.gz
install -Dm755 itil-0.3.1-x86_64-linux/itil ~/.local/bin/itil
```

### From source (requires Nix with flakes enabled)

```sh
git clone https://github.com/adKoch/itil-mngr.git
cd itil-mngr
nix build                 # builds ./result/bin/itil
./result/bin/itil --version
```

## Quickstart

Initialize a local SQLite database and check its status:

```sh
itil --db /tmp/demo.db db init
itil --db /tmp/demo.db status
```

To run the full local check suite from a checkout (lint, tests, and wiki check):

```sh
scripts/check.sh
```

## Documentation

- [Setup](docs/setup.md) — prerequisites and first run
- [Scripts](docs/scripts.md) — every script and its options
- [Checks](docs/checks.md) — check groups and budgets
- [Releases](docs/release.md) — static release binaries and publishing from a tag
- [Changelog](CHANGELOG.md)
- [Engineering wiki](wiki/guidelines.md) — rules and architecture knowledge
- [Records](records/) — requirements, decisions, tasks, and releases
- [Contributing](CONTRIBUTING.md)
- [Security policy](SECURITY.md)

## Discussions & issues

- **Questions, workflow showcases & ideas:** [GitHub Discussions](https://github.com/adKoch/itil-mngr/discussions)
- **Bug reports & feature requests:** [GitHub Issues](https://github.com/adKoch/itil-mngr/issues)

## License

Licensed under the [Apache License, Version 2.0](LICENSE).
