#!/usr/bin/env python3
"""Fails when the kernel crate depends on an adapter (ADR-009, ADR-008 rule 13).

Reads the direct dependencies of `kernel` from `cargo metadata` and reports each forbidden one.
"""

import json
import subprocess
import sys

FORBIDDEN = ("storage", "cli", "rusqlite", "clap")


def kernel_dependency_names() -> list[str]:
    output = subprocess.run(
        ["cargo", "metadata", "--no-deps", "--format-version", "1", "--offline"],
        capture_output=True,
        check=True,
        text=True,
    ).stdout
    packages = json.loads(output)["packages"]
    kernel = next(package for package in packages if package["name"] == "kernel")
    return [dependency["name"] for dependency in kernel["dependencies"]]


def main() -> int:
    offenders = [name for name in kernel_dependency_names() if name in FORBIDDEN]
    for name in offenders:
        print(f"kernel must not depend on {name} (ADR-009: crates/kernel/Cargo.toml)")
    return 1 if offenders else 0


if __name__ == "__main__":
    sys.exit(main())
