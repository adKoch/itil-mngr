"""The Must read sections of open task items (ADR-007), for check_wiki.

A task item's `## Must read` section (CLAUDE.md task template) holds role groups like
`[worker, reviewer]`, each followed by page lines `- wiki/pages/<page>   # why`. A page line names
an existing Markdown file under wiki/pages/, below a role group of known roles, at most 4 pages per
role, a role counted in every group it is in. The section ends at the next heading. A finished
task item is history (wiki/pages/development/wiki.md): it may name pages archived since and is
not read.
"""

from __future__ import annotations

import re
from collections import Counter
from collections.abc import Sequence
from pathlib import Path, PurePosixPath

from wiki_form import relative
from wiki_references import is_finished

MUST_READ_HEADING = re.compile(r"^## Must read\s*$")
ROLE_GROUP = re.compile(r"^\[(.*)\](?:\s+#.*)?$")
ROLES = ("worker", "reviewer", "tester")
MUST_READ_LIMIT = 4
PAGES_FOLDER = ("wiki", "pages")


def must_read_problems(tasks: Sequence[Path], root: Path) -> list[str]:
    """Lines of open task items' Must read sections that break its rules, with line numbers."""
    problems = []
    for task in tasks:
        text = task.read_text()
        if is_finished(text):
            continue
        section = MustReadSection(root)
        problems.extend(
            f"{relative(task, root)}:{number}: Must read: {problem}"
            for number, line in must_read_lines(text)
            for problem in section.read(line)
        )
    return problems


def must_read_lines(text: str) -> list[tuple[int, str]]:
    """The numbered, stripped lines of the `## Must read` section, up to the next heading."""
    lines = text.splitlines()
    start = next((i for i, line in enumerate(lines) if MUST_READ_HEADING.match(line)), len(lines))
    section = []
    for index in range(start + 1, len(lines)):
        if lines[index].startswith("#"):
            break
        section.append((index + 1, lines[index].strip()))
    return section


class MustReadSection:
    """Reads a Must read section line by line: the role group in force and each role's pages."""

    def __init__(self, root: Path) -> None:
        self.root = root
        self.roles: list[str] | None = None
        self.pages_per_role: Counter[str] = Counter()

    def read(self, line: str) -> list[str]:
        """The rules `line` breaks; other lines (blank, prose) break none."""
        group = ROLE_GROUP.match(line)
        if group:
            return self.start_group(group[1])
        if line.startswith("- "):
            return self.add_page(line[2:].split()[0])
        return []

    def start_group(self, names: str) -> list[str]:
        self.roles = [name.strip() for name in names.split(",") if name.strip()]
        if not self.roles:
            return [f"the role group `[{names}]` names no role (roles: {', '.join(ROLES)})"]
        return [
            f"unknown role `{role}` (roles: {', '.join(ROLES)})"
            for role in self.roles
            if role not in ROLES
        ]

    def add_page(self, path: str) -> list[str]:
        problems = page_problems(self.root, path)
        if self.roles is None:
            return [*problems, f"`{path}` comes before any role group, like `[worker, reviewer]`"]
        for role in self.roles:
            self.pages_per_role[role] += 1
            count = self.pages_per_role[role]
            if role in ROLES and count > MUST_READ_LIMIT:
                problems.append(
                    f"`{role}` has {count} pages, more than the {MUST_READ_LIMIT} a role may have"
                )
        return problems


def page_problems(root: Path, path: str) -> list[str]:
    """The first rule a page line's `path` breaks: name an existing Markdown file in wiki/pages/."""
    parts = PurePosixPath(path).parts
    if path.startswith("/"):
        return [f"`{path}` is an absolute path, not a page `wiki/pages/<page>.md`"]
    if parts[:2] != PAGES_FOLDER or ".." in parts:
        return [f"`{path}` is outside wiki/pages/, not a wiki page"]
    target = root / path
    if not target.exists():
        return [f"`{path}` points to nothing"]
    if target.is_dir():
        return [f"`{path}` is a folder, not a page"]
    if target.suffix != ".md":
        return [f"`{path}` is not a Markdown page (`.md`)"]
    return []
