# Contributing to itil-mngr

Thank you for your interest in contributing to `itil-mngr`.

- **Questions & workflow discussions:** [GitHub Discussions](https://github.com/adKoch/itil-mngr/discussions)
- **Bug reports & feature requests:** [GitHub Issues](https://github.com/adKoch/itil-mngr/issues)
- **Security vulnerabilities:** see [SECURITY.md](SECURITY.md) (do not open a public issue)

## Development environment

All build and check tools (Rust, clippy, rustfmt, ruff, shellcheck, Python) come from `flake.nix`. See [docs/setup.md](docs/setup.md) for setup details.

```sh
nix develop
```

Every script in `scripts/` enters the pinned Nix dev shell automatically, so it can also be run from a plain shell.

## Checks before opening a pull request

Run the check suite before submitting changes:

```sh
scripts/check.sh
```

See [docs/checks.md](docs/checks.md) and [wiki/guidelines.md](wiki/guidelines.md) for the project's engineering conventions.

## Licensing

`itil-mngr` is licensed under the [Apache License, Version 2.0](LICENSE). Contributions are accepted under the same license.
