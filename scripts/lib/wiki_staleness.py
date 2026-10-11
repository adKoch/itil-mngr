"""Pages that may be stale (wiki/pages/development/wiki.md; ADR-007).

A page may be stale when a commit changed a path its `covers:` names after the day of its
`reviewed:` date: its code moved on since someone last checked the page against it. This is a
listing for the librarian, never a failure, so a code change never waits for a page review.
The commits are read once from git (`git log --no-merges`, committer dates; a merge changes no
covered file of its own). A root that is no git repository lists nothing.
"""

from __future__ import annotations

import subprocess
from collections.abc import Sequence
from dataclasses import dataclass
from pathlib import Path, PurePosixPath

from wiki_form import field, front_matter, is_date, relative
from wiki_references import covers

COMMIT_MARK = "\x1e"
# Paths as they are (no octal quoting); a renamed file under its old and its new path.
GIT_LOG = ["git", "-c", "core.quotePath=off", "log", "--no-merges", "--no-renames"]


@dataclass(frozen=True)
class Commit:
    date: str
    paths: tuple[PurePosixPath, ...]


def stale_pages(pages: Sequence[Path], root: Path) -> list[str]:
    """Each page whose covered paths have commits after its reviewed date, with their count."""
    commits = covered_history(root)
    notes = []
    for page in pages:
        text = page.read_text()
        reviewed = field(front_matter(text) or [], "reviewed")
        if not is_date(reviewed):
            continue  # wiki_form names the missing date
        count = commits_after(commits, reviewed, covers(text))
        if count:
            noun = "commit" if count == 1 else "commits"
            place = relative(page, root)
            notes.append(f"{place}: {count} {noun} on its covers: after reviewed {reviewed}")
    return notes


def commits_after(commits: Sequence[Commit], day: str, patterns: Sequence[str]) -> int:
    """How many commits dated after `day` changed a path of `patterns`."""
    return sum(commit.date > day and touches(commit, patterns) for commit in commits)


def touches(commit: Commit, patterns: Sequence[str]) -> bool:
    """Whether a commit changed a path or glob of `covers:` (a folder covers what is below it)."""
    return any(covered(path, pattern) for path in commit.paths for pattern in patterns)


def covered(path: PurePosixPath, pattern: str) -> bool:
    pattern = pattern.rstrip("/")
    return path.full_match(pattern) or PurePosixPath(pattern) in path.parents


def covered_history(root: Path) -> list[Commit]:
    """Every commit that is no merge, newest first, with its date and the paths it changed."""
    if not (root / ".git").exists():
        return []  # not a repository of its own: git would read the history of a folder above
    result = subprocess.run(
        [*GIT_LOG, f"--format={COMMIT_MARK}%cs", "--name-only"],
        cwd=root,
        capture_output=True,
        text=True,
        check=False,
    )
    if result.returncode != 0:
        return []
    commits = []
    for entry in result.stdout.split(COMMIT_MARK)[1:]:
        date, *paths = [line for line in entry.split("\n") if line]
        commits.append(Commit(date, tuple(PurePosixPath(path) for path in paths)))
    return commits
