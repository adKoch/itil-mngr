"""The functions of a Rust source file and their lengths, for check_function_length.py.

A function counts from its `fn` line to its closing brace, every line included (blank and comment
lines, test functions too), as reviewers count by hand. The limit is 20 lines (clean-code rule 1). A
function marked with the exception comment (a `//` line containing `clean-code exception` among the
comments and attributes directly above the `fn` line) may reach 30, and so may a `#[test]` function
(rule 11). A function without a body is not counted.
"""

import re
from dataclasses import dataclass

from rust_literals import blank_out_literals

LIMIT = 20
CEILING = 30
EXCEPTION_MARK = "clean-code exception"
TEST_ATTRIBUTE = "#[test]"
FUNCTION_START = re.compile(r"\bfn\s+(?:r#)?([A-Za-z_][A-Za-z0-9_]*)")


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
