#!/usr/bin/env python3
"""Fails when a Rust function is longer than rule 1 of the clean-code rules allows (ADR-008).

A function counts from its `fn` line to its closing brace, every line included (blank and comment
lines, test functions too), as reviewers count by hand. The limit is 20 lines. A function marked
with the exception comment (a `//` line containing `clean-code exception` among the comments and
attributes directly above the `fn` line) may reach 30, and so may a `#[test]` function (rule 11).
A function without a body is not counted.

Checks the Rust files given, or else every file check_file_size.py walks, and names each function
over its limit with its file, line and length. The functions listed in the baseline file were long
before this check came: they are counted apart and do not fail it.
"""

import re
import sys
from dataclasses import dataclass
from pathlib import Path

from check_file_size import rust_files

LIMIT = 20
CEILING = 30
EXCEPTION_MARK = "clean-code exception"
TEST_ATTRIBUTE = "#[test]"
BASELINE = Path("scripts/lib/function_length_baseline.txt")
FUNCTION_START = re.compile(r"\bfn\s+(?:r#)?([A-Za-z_][A-Za-z0-9_]*)")
RAW_STRING_START = re.compile(r'[bc]?r(#*)"')


@dataclass(frozen=True)
class Function:
    name: str
    line: int
    length: int
    has_exception: bool
    is_test: bool

    def limit(self) -> int:
        return CEILING if self.has_exception or self.is_test else LIMIT

    def is_too_long(self) -> bool:
        return self.length > self.limit()


@dataclass(frozen=True)
class LongFunction:
    path: Path
    function: Function

    def baseline_entry(self) -> str:
        return f"{self.path.as_posix()} {self.function.name}"

    def describe(self) -> str:
        function = self.function
        marked = ", even with the exception comment" if function.has_exception else ""
        marked = marked or (" for a test" if function.is_test else "")
        return (
            f"{self.path}:{function.line}: fn {function.name} is {function.length} lines, over "
            f"the limit of {function.limit()}{marked} (clean-code rule 1: split it)"
        )


def main() -> int:
    repo_root = Path(__file__).resolve().parents[2]
    paths = [Path(argument).resolve() for argument in sys.argv[1:]] or rust_files(repo_root)
    baseline = read_baseline(repo_root / BASELINE)
    found = [function for path in paths for function in long_functions(path, repo_root)]
    new = [function for function in found if function.baseline_entry() not in baseline]
    for function in new:
        print(function.describe())
    known = len(found) - len(new)
    if known:
        print(f"{known} long functions listed in {BASELINE} are left for later")
    return 1 if new else 0


def read_baseline(path: Path) -> set[str]:
    lines = path.read_text(encoding="utf-8").splitlines() if path.exists() else []
    return {line.strip() for line in lines if line.strip() and not line.startswith("#")}


def long_functions(path: Path, repo_root: Path) -> list[LongFunction]:
    shown = path.relative_to(repo_root) if path.is_relative_to(repo_root) else path
    functions = functions_in(path.read_text(encoding="utf-8"))
    return [LongFunction(shown, function) for function in functions if function.is_too_long()]


def functions_in(source: str) -> list[Function]:
    """Every function with a body, measured from its `fn` line to its closing brace."""
    code = blank_out_literals(source)
    lines = source.splitlines()
    functions = []
    for match in FUNCTION_START.finditer(code):
        body_end = body_end_of(code, match.end())
        if body_end is not None:
            functions.append(measured(match, line_of(code, body_end), lines))
    return functions


def measured(start: re.Match[str], last_line: int, lines: list[str]) -> Function:
    first_line = line_of(start.string, start.start())
    above = lines_above(lines, first_line - 1)
    return Function(
        name=start.group(1),
        line=first_line,
        length=last_line - first_line + 1,
        has_exception=any(line.startswith("//") and EXCEPTION_MARK in line for line in above),
        is_test=TEST_ATTRIBUTE in above,
    )


def blank_out_literals(source: str) -> str:
    """The source with comments, strings and characters turned into spaces; lines stay in place.

    So a brace inside a string or a comment, or a `fn` in a doc comment, is not taken for code.
    """
    characters = list(source)
    index = 0
    while index < len(source):
        end = literal_end(source, index)
        if end is None:
            index += 1
            continue
        for position in range(index, end):
            if characters[position] != "\n":
                characters[position] = " "
        index = end
    return "".join(characters)


def literal_end(source: str, index: int) -> int | None:
    """Where the comment or literal starting at `index` ends, or None when none starts there."""
    if source.startswith("//", index):
        return line_end(source, index)
    if source.startswith("/*", index):
        return block_comment_end(source, index)
    if source[index] == "'":
        return character_end(source, index)
    raw_start = RAW_STRING_START.match(source, index)
    if raw_start and not follows_identifier(source, index):
        return raw_string_end(source, raw_start)
    if source[index] == '"':
        return string_end(source, index)
    return None


def line_end(source: str, index: int) -> int:
    end = source.find("\n", index)
    return len(source) if end < 0 else end


def block_comment_end(source: str, index: int) -> int:
    """Block comments nest in Rust."""
    depth = 0
    while index < len(source):
        if source.startswith("/*", index):
            depth += 1
            index += 2
        elif source.startswith("*/", index):
            depth -= 1
            index += 2
            if depth == 0:
                return index
        else:
            index += 1
    return len(source)


def character_end(source: str, index: int) -> int | None:
    """The end of a character literal; None for a lifetime (`'a`), which has no closing quote."""
    if source.startswith("\\", index + 1):
        closing = source.find("'", index + 3)
        return len(source) if closing < 0 else closing + 1
    if source.startswith("'", index + 2):
        return index + 3
    return None


def follows_identifier(source: str, index: int) -> bool:
    return index > 0 and (source[index - 1].isalnum() or source[index - 1] == "_")


def raw_string_end(source: str, start: re.Match[str]) -> int:
    closing = '"' + start.group(1)
    end = source.find(closing, start.end())
    return len(source) if end < 0 else end + len(closing)


def string_end(source: str, index: int) -> int:
    index += 1
    while index < len(source):
        if source[index] == "\\":
            index += 2
        elif source[index] == '"':
            return index + 1
        else:
            index += 1
    return len(source)


def body_end_of(code: str, signature_start: int) -> int | None:
    """The index of the body's closing brace; None for a declaration ending in `;`."""
    depth = 0
    for index in range(signature_start, len(code)):
        character = code[index]
        if character in "([":
            depth += 1
        elif character in ")]":
            depth -= 1
        elif depth == 0 and character == ";":
            return None
        elif depth == 0 and character == "{":
            return closing_brace(code, index)
    return None


def closing_brace(code: str, opening: int) -> int:
    depth = 0
    for index in range(opening, len(code)):
        if code[index] == "{":
            depth += 1
        elif code[index] == "}":
            depth -= 1
            if depth == 0:
                return index
    return len(code) - 1


def line_of(code: str, index: int) -> int:
    return code.count("\n", 0, index) + 1


def lines_above(lines: list[str], function_index: int) -> list[str]:
    """The comment and attribute lines right above the `fn` line, stripped."""
    above = []
    index = function_index - 1
    while index >= 0 and lines[index].strip().startswith(("//", "#[")):
        above.append(lines[index].strip())
        index -= 1
    return above


if __name__ == "__main__":
    sys.exit(main())
