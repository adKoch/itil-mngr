"""Rules copied outside the wiki (wiki/pages/development/wiki.md; ADR-007).

The wiki is the one home of the engineering rules: an agent definition (.claude/agents/*.md)
points to a rule's page and never repeats it. A rule line is a bullet `- **Rule (source):** text`
with its indented continuation lines. A copy is a sentence of a rule's text, of at least
MINIMUM_WORDS words, that an agent definition repeats word for word, ignoring case, Markdown
marks, punctuation and line breaks. A link or a path to the page shares no such sentence.
Every function returns the problems it found, one line each, for check_wiki.py.
"""

from __future__ import annotations

import re
from collections.abc import Sequence
from dataclasses import dataclass
from pathlib import Path

from wiki_form import relative

AGENTS = ".claude/agents"
MINIMUM_WORDS = 6
RULE = re.compile(r"^(\s*)- \*\*Rule\b[^*]*\*\*(.*)$")
# A sentence ends at `.`, `;`, `!` or `?` before a space or the end: `practice.md` stays a word.
SENTENCE_END = re.compile(r"[.;!?](?:\s+|$)")
WORD = re.compile(r"\w+")


@dataclass(frozen=True)
class Rule:
    page: str
    line: int
    text: str


def rule_copy_problems(pages: Sequence[Path], root: Path) -> list[str]:
    """Each place an agent definition repeats a sentence of a wiki rule line."""
    sentences = [
        (rule, words)
        for page in pages
        for rule in rules(page, root)
        for words in sentence_words(rule.text)
        if len(words) >= MINIMUM_WORDS
    ]
    problems = []
    for agent in sorted((root / AGENTS).glob("*.md")):
        found = copied_lines(agent.read_text(), sentences)
        problems.extend(
            f"{relative(agent, root)}:{line}: repeats the rule at {rule.page}:{rule.line}"
            " (the wiki is the rule's one home: link to its page instead)"
            for line, rule in found
        )
    return problems


def rules(page: Path, root: Path) -> list[Rule]:
    """The rule lines of a page, each with its continuation lines joined to its text."""
    found: list[Rule] = []
    indent = None
    for number, line in enumerate(page.read_text().split("\n"), 1):
        if match := RULE.match(line):
            indent = len(match.group(1))
            found.append(Rule(relative(page, root), number, match.group(2)))
        elif indent is not None and continues(line, indent):
            last = found[-1]
            found[-1] = Rule(last.page, last.line, f"{last.text} {line.strip()}")
        else:
            indent = None
    return found


def continues(line: str, indent: int) -> bool:
    """Whether a line belongs to the bullet above it: indented deeper, and no bullet itself."""
    stripped = line.lstrip()
    return bool(stripped) and len(line) - len(stripped) > indent and not stripped.startswith("- ")


def sentence_words(text: str) -> list[list[str]]:
    """The words of each sentence of a rule, lowercased."""
    return [words(sentence) for sentence in SENTENCE_END.split(text)]


def words(text: str) -> list[str]:
    return WORD.findall(text.lower())


def copied_lines(text: str, sentences: Sequence[tuple[Rule, list[str]]]) -> list[tuple[int, Rule]]:
    """The line where each copied rule starts in `text`, once per rule and line."""
    stream, line_of = [], []
    for number, line in enumerate(text.split("\n"), 1):
        for word in words(line):
            stream.append(word)
            line_of.append(number)
    joined = f" {' '.join(stream)} "
    found: dict[tuple[int, str, int], tuple[int, Rule]] = {}
    for rule, sentence in sentences:
        start = joined.find(f" {' '.join(sentence)} ")
        if start >= 0:
            line = line_of[joined[:start].count(" ")]
            found.setdefault((line, rule.page, rule.line), (line, rule))
    return [found[key] for key in sorted(found)]
