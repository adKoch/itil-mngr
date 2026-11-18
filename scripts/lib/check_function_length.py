#!/usr/bin/env python3
"""Fails when a Rust function is longer than rule 1 of the clean-code rules allows (ADR-008).

How a function is counted and what its limit is: rust_functions.py. Checks the Rust files given, or
else every file check_file_size.py walks, and names each function over its limit with its file, line
and length. The functions listed in the baseline file, `<file> <function> <length>`, were long
before this check came: they do not fail it while they grow no longer than the length listed.
"""

import sys
from dataclasses import dataclass
from pathlib import Path

from check_file_size import rust_files
from rust_functions import CEILING, EXCEPTION_MARK, Function, functions_in

BASELINE = Path("scripts/lib/function_length_baseline.txt")


@dataclass(frozen=True)
class LongFunction:
    path: Path
    function: Function

    def baseline_key(self) -> str:
        return f"{self.path.as_posix()} {self.function.name}"

    def describe(self) -> str:
        function = self.function
        return (
            f"{self.path}:{function.line}: fn {function.name} is {function.length} lines, over "
            f"the limit of {function.limit()}{self.limit_reason()} (clean-code rule 1: split it"
            f"{self.exception_hint()})"
        )

    def limit_reason(self) -> str:
        if self.function.has_exception:
            return ", even with the exception comment"
        return " for a test" if self.function.is_test else ""

    def exception_hint(self) -> str:
        if self.function.limit() == CEILING:
            return ""
        return f"; an exception, up to 30, has a `//` line with `{EXCEPTION_MARK}` above the `fn`"


def main() -> int:
    repo_root = Path(__file__).resolve().parents[2]
    paths = [Path(argument).resolve() for argument in sys.argv[1:]] or rust_files(repo_root)
    baseline = read_baseline(repo_root / BASELINE)
    found = [function for path in paths for function in long_functions(path, repo_root)]
    new = [function for function in found if not is_listed(function, baseline)]
    for function in new:
        print(function.describe())
    if len(sys.argv) == 1:
        report_baseline(found, new, baseline)
    return 1 if new else 0


def read_baseline(path: Path) -> dict[str, int]:
    """Each listed function (`<file> <function>`) with the length it had when it was listed."""
    lines = path.read_text(encoding="utf-8").splitlines() if path.exists() else []
    entries = [line.rsplit(" ", 1) for line in lines if line.strip() and not line.startswith("#")]
    return {key: int(length) for key, length in entries}


def long_functions(path: Path, repo_root: Path) -> list[LongFunction]:
    shown = path.relative_to(repo_root) if path.is_relative_to(repo_root) else path
    functions = functions_in(path.read_text(encoding="utf-8"))
    return [LongFunction(shown, function) for function in functions if function.is_too_long()]


def is_listed(found: LongFunction, baseline: dict[str, int]) -> bool:
    """A listed function passes while it grows no longer than its listed length."""
    return found.function.length <= baseline.get(found.baseline_key(), 0)


def report_baseline(found: list[LongFunction], new: list[LongFunction], baseline: dict[str, int]):
    """Notes, not failures: a task that splits a listed function may not have the file in scope."""
    print(f"{len(found) - len(new)} long functions listed in {BASELINE} are left for later")
    still_long = {function.baseline_key() for function in found}
    for key in sorted(baseline.keys() - still_long):
        print(f"{BASELINE}: {key} is no longer over its limit; remove its line")


if __name__ == "__main__":
    sys.exit(main())
