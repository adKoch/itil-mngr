---
covers: [pyproject.toml, flake.nix, src/itil_mngr/**, scripts/format.sh]
reviewed: 2026-10-11
---
# Python

## Toolchain
- Python 3.13 and every package come from the Nix flake (`flake.nix`); nothing is installed with pip.
- **Rule (ADR-002):** a new dependency is a change to `flake.nix`, approved by the owner.
- `pyproject.toml` holds the ruff and pytest settings only. `pytest` finds the package through `pythonpath = src`;
  `scripts/run-server.sh` passes `--app-dir src` to uvicorn.

## Layout
- The package is `src/itil_mngr/`; one subpackage per part of the hexagon (`../architecture/README.md`).
- Unit tests mirror it under `tests/unit/`.

## Style
- ruff lint (`E F W I B UP SIM`) and ruff format, line length 100: `scripts/lint.sh` checks, `scripts/format.sh`
  fixes.
- Type hints on every signature; pydantic models at the HTTP edge, dataclasses inside the kernel.
- FastAPI's `TestClient` drives the API in unit tests without a server (`tests/unit/test_health.py`).
