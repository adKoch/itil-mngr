"""The wiki's limits and form (wiki/guidelines.md "Layout", "Limits", "Pages"), for check_wiki.py.

Every function returns the problems it found, one line each, naming the page or folder by its path
from the repository root.
"""

from __future__ import annotations

import datetime
import re
from collections.abc import Sequence
from pathlib import Path

WORD_LIMIT = 600
ITEM_LIMIT = 10
README = "README.md"
FRONT_MATTER_FENCE = "---"
DATE = re.compile(r"\d{4}-\d{2}-\d{2}")


def word_count_problems(pages: Sequence[Path], root: Path) -> list[str]:
    """Pages with more than 600 words, counted as `wc -w` does, front matter included."""
    problems = []
    for page in pages:
        words = len(page.read_bytes().split())
        if words > WORD_LIMIT:
            problems.append(
                f"{relative(page, root)}: {words} words, more than {WORD_LIMIT} "
                "(a longer page becomes a folder of the same name)"
            )
    return problems


def item_count_problems(folders: Sequence[Path], root: Path) -> list[str]:
    """Folders with more than 10 items, their README.md included."""
    problems = []
    for folder in folders:
        count = len(items(folder))
        if count > ITEM_LIMIT:
            problems.append(
                f"{relative(folder, root)}/: {count} items, more than {ITEM_LIMIT} "
                "(more become subfolders)"
            )
    return problems


def readme_problems(folders: Sequence[Path], root: Path) -> list[str]:
    """Folders without a README.md, and items their README.md does not name."""
    problems = []
    for folder in folders:
        readme = folder / README
        if not readme.is_file():
            problems.append(f"{relative(folder, root)}/: no {README}")
            continue
        problems.extend(
            f"{relative(readme, root)}: does not list `{name}`"
            for name in unlisted_items(folder, readme.read_text())
        )
    return problems


def unlisted_items(folder: Path, readme_text: str) -> list[str]:
    """The items of `folder` (`page.md`, `subfolder/`) that its README text does not name."""
    names = [item.name + ("/" if item.is_dir() else "") for item in items(folder)]
    return [name for name in names if name != README and not names_item(readme_text, name)]


def names_item(text: str, name: str) -> bool:
    """Whether `text` names `name` on its own, not as part of a longer name or another path."""
    return re.search(rf"(?<![\w./-]){re.escape(name)}(?![\w-])", text) is not None


def front_matter_problems(pages: Sequence[Path], root: Path) -> list[str]:
    """Pages that do not open with front matter: `covers: [...]` and `reviewed: YYYY-MM-DD`."""
    problems = []
    for page in pages:
        lines = front_matter(page.read_text())
        name = relative(page, root)
        if lines is None:
            problems.append(f"{name}: no front matter (a `---` block at the top)")
            continue
        if parse_list(field(lines, "covers")) is None:
            problems.append(f"{name}: front matter lacks `covers: [paths or globs]`")
        if not is_date(field(lines, "reviewed")):
            problems.append(f"{name}: front matter lacks `reviewed: YYYY-MM-DD`")
    return problems


def front_matter(text: str) -> list[str] | None:
    """The lines between the `---` fences that open `text`, or None if it has none."""
    lines = text.splitlines()
    if not lines or lines[0].strip() != FRONT_MATTER_FENCE:
        return None
    for end, line in enumerate(lines[1:], start=1):
        if line.strip() == FRONT_MATTER_FENCE:
            return lines[1:end]
    return None


def field(lines: Sequence[str], key: str) -> str | None:
    """The value of a top-level `key:` line of front matter."""
    prefix = f"{key}:"
    return next((line[len(prefix) :].strip() for line in lines if line.startswith(prefix)), None)


def parse_list(value: str | None) -> list[str] | None:
    """The items of a one-line list `[a, "b"]`, unquoted, or None if `value` is not one."""
    if value is None or not (value.startswith("[") and value.endswith("]")):
        return None
    entries = (entry.strip() for entry in value[1:-1].split(","))
    return [entry.strip("\"'") for entry in entries if entry]


def is_date(value: str | None) -> bool:
    """Whether `value` is a real date written as YYYY-MM-DD."""
    if value is None or not DATE.fullmatch(value):
        return False
    try:
        datetime.date.fromisoformat(value)
    except ValueError:
        return False
    return True


def items(folder: Path) -> list[Path]:
    """The items of a folder; hidden files are not part of the wiki."""
    return sorted(item for item in folder.iterdir() if not item.name.startswith("."))


def relative(path: Path, root: Path) -> str:
    return path.relative_to(root).as_posix()
