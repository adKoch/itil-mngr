---
covers: [wiki/**, .claude/agents/librarian.md, scripts/lib/check_wiki.py, scripts/lib/wiki_width.py]
reviewed: 2026-10-11
---
# Writing, using and keeping wiki pages

The wiki's rules (layout, limits, front matter, rule lines) are in `../../guidelines.md`. This page is the practice.

## Writing a page
- One topic per page. Each fact once, linked elsewhere. Short sentences, examples, no history.
- Workers add or correct descriptions within their task.
- The reviewer changes nothing: it leaves what it learned in its notes, and the librarian moves it into the wiki.
- Set `reviewed:` to the date you checked the page against the code it covers.
- A page over about 550 words: split it before adding to it, or a one-line edit fails the `wiki` group. Check
  `wc -w` after every edit.

## Using the wiki in a task
- A task item's **Must read** lists, per role, the pages to read before starting; its `wiki:` lists the pages most
  likely needed, most needed first, each with a short reason. The librarian sets both before work starts.
- Not enough? Search the wiki for a similar page before writing a new one. Extend the similar page if the topic
  fits; otherwise create a page where its topic belongs.
- Report it in your message, one line each: `Wiki: must-read <path> — <a fact you used>`, `Wiki: read <paths>`,
  `Wiki: also used <paths>`, `Wiki: created <paths>`, `Wiki: updated <paths>`, `Wiki: missing <topic>`. The Leader
  adds these lines to the task's Log; the librarian learns from them what is read.

## The librarian
The librarian (`.claude/agents/librarian.md`) runs at a release's start, between its milestones and at its end:
- at the start, it sets Must read and `wiki:` on the release's tasks;
- after a milestone, when no task is changing the wiki, it reviews new pages and those the `wiki` group lists as may
  be stale, moves the agents' notes into the wiki, keeps the limits, merges duplicates, splits what grew and keeps
  the links true;
- it archives pages no longer true or read: it removes them from `pages/` and lists them in `../../archive.md` with
  the reason and the last commit that has them;
- at the end, it reads the finished scope and returns wiki investigation tasks for the next release;
- it proposes rule changes; it never makes them.

## The check
`scripts/check.sh --group wiki` runs `scripts/lib/check_wiki.py`, taken from the gamedev playground. Its Must read
check knows the roles worker, reviewer and tester.
It also fails a line over 120 characters (`scripts/lib/wiki_width.py`), except the `covers:` line and the glossary's
`- meaning:`, `- defined:` and `- retired:` lines. Wrap a table row as a list item: a table cannot wrap.
