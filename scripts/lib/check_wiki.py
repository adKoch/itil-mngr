#!/usr/bin/env python3
"""Checks that the wiki keeps its own rules (the `wiki` group of scripts/check.sh; ADR-007).

The rules are those of wiki/guidelines.md; content is the librarian's to judge, not this check's.
- Limits: a page (every .md under wiki/) has at most 600 words, as `wc -w` counts them, front
  matter included; a folder under wiki/ has at most 10 items, its README.md included.
- Width: no wiki line is longer than 120 characters, except the front-matter `covers:` line and the
  glossary's one-line fields (ADR-011).
- Form: a page under wiki/pages/ starts with front matter giving `covers: [...]` and
  `reviewed: YYYY-MM-DD`; every folder of wiki/pages/ has a README.md naming each of its items.
- References: every relative Markdown link in the wiki points to something; so does every path in
  a task item's `wiki:` field and every page's `covers:` path or glob.
- Must read: an open task item's `## Must read` section names only existing Markdown pages under
  wiki/pages/, each below a role group of known roles (worker, reviewer, tester), at most 4 pages
  per role.
- Terms: no retired name of the glossary (wiki/pages/glossary/) in the wiki, the current
  requirements or docs/, outside lines that tell the history.
- Rule copies: no agent definition (.claude/agents/) repeats a sentence of a wiki rule line.
It also lists the pages that may be stale (a covered path changed after `reviewed:`); the list
never fails the check.

Usage: check_wiki.py [ROOT]   (ROOT: the repository to check, by default this one)
"""

from __future__ import annotations

import sys
from pathlib import Path

from wiki_form import (
    front_matter_problems,
    item_count_problems,
    readme_problems,
    word_count_problems,
)
from wiki_must_read import must_read_problems
from wiki_references import (
    covers_problems,
    link_problems,
    task_reference_problems,
)
from wiki_rule_copies import rule_copy_problems
from wiki_staleness import stale_pages
from wiki_terms import term_problems
from wiki_width import line_width_problems

REPOSITORY_ROOT = Path(__file__).resolve().parents[2]
TASKS_DIRECTORY = "records/build/software-development-and-management"


def main(arguments: list[str]) -> int:
    root = Path(arguments[0]).resolve() if arguments else REPOSITORY_ROOT
    print_stale_pages(root)
    problems = wiki_problems(root)
    for problem in problems:
        print(f"wiki: {problem}")
    if problems:
        print(f"wiki: FAILED: {len(problems)} problems (rules: wiki/guidelines.md)")
        return 1
    print("wiki: every page and folder keeps the limits, form and references; no rule is copied")
    return 0


def print_stale_pages(root: Path) -> None:
    """The pages whose covered code changed since their review: the librarian's to check."""
    notes = stale_pages(content_pages(root), root)
    for note in notes:
        print(f"wiki: may be stale: {note}")
    if notes:
        print(f"wiki: may be stale: {len(notes)} in all (a listing, no failure: the librarian's)")


def wiki_problems(root: Path) -> list[str]:
    """Every way the wiki under `root` breaks its rules, one line each."""
    wiki = root / "wiki"
    pages = sorted(wiki.rglob("*.md"))
    content_folders = folders(wiki / "pages")
    tasks = sorted((root / TASKS_DIRECTORY).glob("TSK-*.md"))
    return [
        *word_count_problems(pages, root),
        *line_width_problems(pages, root),
        *item_count_problems([wiki, *content_folders], root),
        *front_matter_problems(content_pages(root), root),
        *readme_problems(content_folders, root),
        *link_problems(pages, root),
        *task_reference_problems(tasks, root),
        *must_read_problems(tasks, root),
        *covers_problems(content_pages(root), root),
        *term_problems(root),
        *rule_copy_problems(pages, root),
    ]


def content_pages(root: Path) -> list[Path]:
    """The pages under wiki/pages/, which carry front matter."""
    return sorted((root / "wiki" / "pages").rglob("*.md"))


def folders(directory: Path) -> list[Path]:
    """`directory` and every folder below it."""
    return [directory, *sorted(path for path in directory.rglob("*") if path.is_dir())]


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
