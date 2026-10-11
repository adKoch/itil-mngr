"""The wiki's references (wiki/guidelines.md "Pages"; wiki/pages/development/wiki.md "Using the
wiki in a task"), for check_wiki.

Every function returns the problems it found, one line each: a relative Markdown link that points
to nothing, a path in an open task item's `wiki:` field that does not exist, and a page's
`covers:` path or glob that matches no file. A finished task item is history
(wiki/pages/development/wiki.md): its `wiki:` paths may name pages archived since and are not
checked. The `## Must read` sections are wiki_must_read's.
"""

from __future__ import annotations

import itertools
import os
import re
from collections.abc import Iterator, Sequence
from pathlib import Path, PurePosixPath

from wiki_form import field, front_matter, parse_list, relative

# Fenced code blocks and inline code spans hold examples, not links.
CODE = re.compile(r"```.*?```|`[^`\n]*`", re.DOTALL)
LINK = re.compile(r"\[[^\]]*\]\(\s*<?([^)\s>]+)>?(?:\s+\"[^\"]*\")?\s*\)")
EXTERNAL = re.compile(r"^[a-zA-Z][a-zA-Z0-9+.-]*:")
GLOB_CHARACTERS = re.compile(r"[*?\[]")
# A task item with one of these statuses is finished; any other status (submitted, working,
# input-required, or none) is open, so a typo in a status never hides a broken path.
FINISHED_STATUSES = {"completed", "failed", "canceled"}
# Directories that hold build output or tool state, never code a page describes.
SKIPPED_DIRECTORIES = {"target", "node_modules", "__pycache__"}


def link_problems(pages: Sequence[Path], root: Path) -> list[str]:
    """Relative Markdown links in `pages` whose target does not exist."""
    problems = []
    for page in pages:
        problems.extend(
            f"{relative(page, root)}: the link `{target}` points to nothing"
            for target in relative_links(page.read_text())
            if not link_target(page, target, root).exists()
        )
    return problems


def relative_links(text: str) -> list[str]:
    """The targets of the Markdown links in `text` that point into the repository."""
    targets = LINK.findall(CODE.sub("", text))
    return [t for t in targets if not t.startswith("#") and not EXTERNAL.match(t)]


def link_target(page: Path, target: str, root: Path) -> Path:
    """Where a link points: from the repository root if it starts with `/`, else from the page."""
    path = target.split("#", 1)[0]
    if path.startswith("/"):
        return root / path.lstrip("/")
    return page.parent / path


def task_reference_problems(tasks: Sequence[Path], root: Path) -> list[str]:
    """Paths in the `wiki:` field of open task items that do not exist in the repository."""
    problems = []
    for task in tasks:
        text = task.read_text()
        if is_finished(text):
            continue
        problems.extend(
            f"{relative(task, root)}: wiki: `{path}` points to nothing"
            for path in wiki_field(text)
            if not (root / path).exists()
        )
    return problems


def is_finished(text: str) -> bool:
    """Whether a task item's `status:` (its comment aside) says the task is finished."""
    status = field(front_matter(text) or [], "status") or ""
    return status.split("#", 1)[0].strip() in FINISHED_STATUSES


def wiki_field(text: str) -> list[str]:
    """The paths listed under `wiki:` in a task item's front matter (`  - path — why`)."""
    lines = front_matter(text) or []
    start = next((i for i, line in enumerate(lines) if line.startswith("wiki:")), len(lines))
    paths = []
    for line in lines[start + 1 :]:
        if not line[:1].isspace():
            break
        entry = line.strip()
        if entry.startswith("- "):
            paths.append(entry[2:].split()[0])
    return paths


def covers_problems(pages: Sequence[Path], root: Path) -> list[str]:
    """Pages whose `covers:` lists a path or glob that matches no file or folder."""
    paths = RepositoryPaths(root)
    problems = []
    for page in pages:
        problems.extend(
            f"{relative(page, root)}: covers: `{pattern}` matches no file"
            for pattern in covers(page.read_text())
            if not paths.covers_something(pattern)
        )
    return problems


def covers(text: str) -> list[str]:
    """The paths and globs of a page's `covers:` (none if its front matter lacks them)."""
    lines = front_matter(text) or []
    return parse_list(field(lines, "covers")) or []


class RepositoryPaths:
    """The files and folders of the repository, as `covers:` globs match them.

    A glob is matched against the paths below the folder it starts with (`.claude/rules` of
    `.claude/rules/**`), read once per folder. Below it, hidden folders and build output are
    skipped; a glob that names a hidden folder, like that one, still matches in it.
    """

    def __init__(self, root: Path) -> None:
        self.root = root
        self.paths_below: dict[str, list[PurePosixPath]] = {}

    def covers_something(self, pattern: str) -> bool:
        if not GLOB_CHARACTERS.search(pattern):
            return (self.root / pattern).exists()
        return any(path.full_match(pattern) for path in self.below(literal_folder(pattern)))

    def below(self, folder: str) -> list[PurePosixPath]:
        if folder not in self.paths_below:
            self.paths_below[folder] = [PurePosixPath(path) for path in walk(self.root, folder)]
        return self.paths_below[folder]


def literal_folder(pattern: str) -> str:
    """The folders a glob starts with, before its first part with a glob character."""
    folders = PurePosixPath(pattern).parts[:-1]
    literal = itertools.takewhile(lambda part: not GLOB_CHARACTERS.search(part), folders)
    return "/".join(literal)


def walk(root: Path, folder: str) -> Iterator[str]:
    """The paths from `root` of every file and folder below `folder` (a path from `root`)."""
    for directory, subdirectories, files in os.walk(root / folder):
        subdirectories[:] = [d for d in subdirectories if not skipped(d)]
        base = Path(directory).relative_to(root).as_posix()
        for name in [*subdirectories, *files]:
            yield name if base == "." else f"{base}/{name}"


def skipped(directory: str) -> bool:
    return directory.startswith(".") or directory in SKIPPED_DIRECTORIES
