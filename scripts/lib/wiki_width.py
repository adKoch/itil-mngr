"""The wiki's line width (wiki/guidelines.md "Pages", ADR-011 rule 4), for check_wiki.py.

Pages wrap at 120 characters. Exempt: the front-matter `covers:` line and the one-line fields of
the glossary (`- meaning:`, `- defined:`, `- retired:`), which stay on one line to be read by the
wiki check.
"""

from __future__ import annotations

from collections.abc import Sequence
from pathlib import Path

WIDTH_LIMIT = 120
FRONT_MATTER_FENCE = "---"
COVERS_FIELD = "covers:"
GLOSSARY_FIELDS = ("- meaning:", "- defined:", "- retired:")
GLOSSARY_FOLDER = ("wiki", "pages", "glossary")


def line_width_problems(pages: Sequence[Path], root: Path) -> list[str]:
    """Every line over 120 characters that is not exempt, named by page and line number."""
    problems = []
    for page in pages:
        relative = page.relative_to(root)
        problems.extend(
            f"{relative}:{number}: {len(line)} characters, more than {WIDTH_LIMIT} (wrap the line)"
            for number, line in enumerate(page.read_text().splitlines(), start=1)
            if len(line) > WIDTH_LIMIT and not is_exempt(line, relative)
        )
    return problems


def is_exempt(line: str, page: Path) -> bool:
    """The front-matter `covers:` line, and a glossary field line in the glossary folder."""
    if line.startswith(COVERS_FIELD):
        return True
    in_glossary = page.parts[: len(GLOSSARY_FOLDER)] == GLOSSARY_FOLDER
    return in_glossary and line.startswith(GLOSSARY_FIELDS)
