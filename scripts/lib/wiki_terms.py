"""Retired names kept out of the wiki, the current requirements and the docs (ADR-007, glossary).

The glossary (wiki/pages/glossary/) is the one source: each `### term` has a `- retired:` line of
backticked names; the README's `history-words:` line lists the words that mark a line as history.
Every function returns the problems it found, one line each, for check_wiki.py.
"""

from __future__ import annotations

import re
from pathlib import Path

GLOSSARY = "wiki/pages/glossary"
REQUIREMENTS = "records/discover/business-analysis"
TERM = re.compile(r"^### (.+?)\s*$")
RETIRED = re.compile(r"^- retired:(.*)$")
NAME = re.compile(r"`([^`]+)`")
HISTORY_WORDS = re.compile(r"`history-words:`(.*?)(?:\n\s*\n|\Z)", re.DOTALL)
REQUIREMENT_NUMBER = re.compile(r"REQ-(\d+)")
FENCES = ("```", "~~~")
WORD_START = r"(?<!\w)"
NUMBER_START = r"(?<![\d.])"
WORD_END = r"(?!\w)(?!\.\d)"
NOTHING = r"(?!)"


def term_problems(root: Path) -> list[str]:
    """Each line of a covered file that uses a retired name outside the history."""
    retired = retired_names(root / GLOSSARY)
    history = history_pattern(history_words(root / GLOSSARY / "README.md"))
    problems = []
    for path in covered_files(root):
        for number, line in lines_outside_history(path.read_text(), history):
            place = f"{path.relative_to(root)}:{number}"
            problems += [f"{place}: {problem}" for problem in line_problems(line, retired)]
    return problems


def lines_outside_history(text: str, history: re.Pattern[str]) -> list[tuple[int, str]]:
    """The numbered lines with no history-word, in a section whose heading has none either.

    A line inside a fenced code block is never a heading, but is still checked as a line.
    """
    lines, in_fence, in_history = [], False, False
    for number, line in enumerate(text.split("\n"), 1):
        if line.lstrip().startswith(FENCES):
            in_fence = not in_fence
        elif line.startswith("#") and not in_fence:
            in_history = bool(history.search(line))
        if not in_history and not history.search(line):
            lines.append((number, line))
    return lines


def line_problems(line: str, retired: dict[str, str]) -> list[str]:
    """One problem for each retired name the line uses as a whole word."""
    return [
        f"retired name `{name}`, use the term `{term}` (wiki/pages/glossary/)"
        for name, term in retired.items()
        if re.search(rf"(?<![\w-]){re.escape(name)}(?![\w-])", line)
    ]


def history_pattern(words: list[str]) -> re.Pattern[str]:
    """Any history-word as a whole word, in any case: `0.2` matches neither `0.25` nor `10.2`."""
    return re.compile("|".join(map(whole_word, words)) or NOTHING, re.IGNORECASE)


def whole_word(word: str) -> str:
    """The word, not inside a longer word or number (`v0.2` still counts as `0.2`)."""
    start = WORD_START if word[0].isalpha() else NUMBER_START
    return f"{start}{re.escape(word)}{WORD_END}"


def retired_names(glossary: Path) -> dict[str, str]:
    """Every name on a `- retired:` line of the glossary, with the term that replaced it."""
    names: dict[str, str] = {}
    for page in sorted(glossary.glob("*.md")):
        term = ""
        for line in page.read_text().splitlines():
            if heading := TERM.match(line):
                term = heading.group(1)
            elif (retired := RETIRED.match(line)) and term:
                names.update({name: term for name in NAME.findall(retired.group(1))})
    return names


def history_words(readme: Path) -> list[str]:
    """The words that make a line history, from the glossary README's `history-words:` line."""
    found = HISTORY_WORDS.search(readme.read_text()) if readme.is_file() else None
    if not found:
        return []
    text = " ".join(found.group(1).split()).rstrip(".")
    return [word.strip() for word in text.split(",") if word.strip()]


def covered_files(root: Path) -> list[Path]:
    """The wiki outside the glossary, the current requirements, and docs/."""
    glossary = root / GLOSSARY
    wiki = [p for p in (root / "wiki").rglob("*.md") if glossary not in p.parents]
    docs = list((root / "docs").rglob("*.md"))
    return sorted(p for p in [*wiki, *current_requirements(root), *docs] if p.is_file())


def current_requirements(root: Path) -> list[Path]:
    """The files of the highest-numbered requirement (the current release's), appendices too."""
    files = list((root / REQUIREMENTS).glob("REQ-*.md"))
    numbers = [int(m.group(1)) for f in files if (m := REQUIREMENT_NUMBER.match(f.name))]
    if not numbers:
        return []
    return [f for f in files if f.name.startswith(f"REQ-{max(numbers):03d}")]
