"""Rust source with its comments and literals blanked out, for rust_functions.py.

A brace inside a string, a character or a comment, or a `fn` in a doc comment, is then not taken for
code. Lines stay in place, so a position in the blanked text has the line it had in the source.
"""

import re

RAW_STRING_START = re.compile(r'[bc]?r(#*)"')


def blank_out_literals(source: str) -> str:
    """The source with comments, strings and characters turned into spaces; lines stay in place."""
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
