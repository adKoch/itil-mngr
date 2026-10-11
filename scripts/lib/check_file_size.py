#!/usr/bin/env python3
"""Fails when a Rust source file is longer than the hard ceiling of 300 lines (ADR-008).

Walks `crates/` and `importers/` (a package's own build output, `<root>/<package>/target/`, is
skipped) and names each file over the ceiling with its line count. The soft limit of 200 lines stays
a review matter.
"""

import sys
from pathlib import Path

CEILING = 300
SOURCE_ROOTS = ("crates", "importers")


def is_build_output(relative: Path) -> bool:
    """True for files in `<root>/<package>/target/`, where cargo builds a package on its own."""
    return len(relative.parts) > 2 and relative.parts[2] == "target"


def rust_files(repo_root: Path) -> list[Path]:
    files = []
    for root in SOURCE_ROOTS:
        for path in (repo_root / root).rglob("*.rs"):
            if not is_build_output(path.relative_to(repo_root)):
                files.append(path)
    return sorted(files)


def line_count(path: Path) -> int:
    with path.open("rb") as file:
        return sum(1 for _ in file)


def main() -> int:
    repo_root = Path(__file__).resolve().parents[2]
    counted = [(path, line_count(path)) for path in rust_files(repo_root)]
    offenders = [(path, count) for path, count in counted if count > CEILING]
    for path, count in offenders:
        relative = path.relative_to(repo_root)
        print(f"{relative}: {count} lines, over the ceiling of {CEILING} (ADR-008: split it)")
    return 1 if offenders else 0


if __name__ == "__main__":
    sys.exit(main())
