---
id: TSK-014
title: "Wiki check: 120-character lines"
status: completed
requirement: REQ-001
release: 0.1
branch: task/TSK-014-wiki-width
depends_on: []
scope: [scripts/lib/check_wiki.py, scripts/lib/wiki_form.py, scripts/lib/wiki_width.py, wiki/**, docs/checks.md]
wiki:
  - wiki/pages/glossary/README.md   # glossary one-line fields are exempt from the width: their form
  - wiki/pages/development/rust.md   # ruff settings and the Python tooling in scripts/
rounds: { review: 0/3, defect: 0/3 }
approved_by: owner (chat, 2026-10-11 — "2. all", ADR-011 rule 4)
---
## Must read
[worker, reviewer]
- wiki/pages/development/wiki.md   # the practice of pages and the wiki check this task extends
- wiki/pages/testing/README.md   # check groups, their 300 s budget, how a check fails

[tester]
- wiki/pages/development/wiki.md   # what the wiki check enforces

## Goal
The `wiki` check enforces ADR-011 rule 4: wiki pages wrap at 120 characters, so the width stops depending on
reviewers noticing it.

## Acceptance criteria
```gherkin
Scenario: A long line fails the check
  Given a wiki page with a line of 121 characters
  When the wiki group runs
  Then it fails and names the page and the line number

Scenario: Exempt lines pass
  Given a front-matter `covers:` line, or a glossary one-line field (`- meaning:`, `- defined:`, `- retired:`), longer
    than 120 characters
  Then the wiki group passes

Scenario: The wiki keeps the rule
  Given the release branch after this change
  Then `scripts/check.sh --group wiki` passes, with every existing long line rewrapped
```

## Constraints
- Python in `scripts/lib/` follows the clean-code rule and ruff; the check stays within its 300 s budget.
- Other tasks edit wiki pages at the same time: only rewrap lines, never change their meaning; on a merge conflict
  keep both sides' meaning.
- Lines inside fenced code blocks and table rows count too, unless the rewrap would break them; then say so in the
  submission and keep the line (the Leader decides).

## Out of scope
- Any other wiki rule.

## Testing notes
- Run the wiki group on a temporary copy with a long line added; `docs/checks.md` describes the new check.

## Release notes
- The wiki check holds pages to 120-character lines.

## Log
- 2026-10-11 Leader: created from ADR-011 rule 4.
- 2026-10-11 Leader: worker submission @ 7e4475e. Leader decision on the judgement call: converting the 7 over-long
  table rows (architecture, testing, glossary READMEs) into list items with unchanged wording is accepted. Wiki
  lines (worker):
  Wiki: must-read wiki/pages/development/wiki.md — the wiki check is check_wiki.py, which has a 600-word page limit, and I extended it
  Wiki: must-read wiki/pages/testing/README.md — the wiki group has a 300 s budget and runs `scripts/check.sh --group wiki`
  Wiki: read wiki/pages/glossary/README.md (glossary form), wiki/guidelines.md (rule ADR-011)
  Wiki: updated wiki/pages/development/wiki.md (width check, `wiki_width.py` added to `covers:`), docs/checks.md
- 2026-10-11 Leader: review — PASS (round 1). Wiki lines (reviewer):
  Wiki: must-read wiki/pages/development/wiki.md — the wiki check is check_wiki.py, which has a 600-word page limit, and the new width check extends it (that page stays under the limit)
  Wiki: must-read wiki/pages/testing/README.md — the wiki group has a 300 s budget and runs `scripts/check.sh --group wiki`
  Wiki: read wiki/guidelines.md (rule ADR-011 line 20: 120 characters, `covers:` and glossary one-line fields exempt), wiki/pages/glossary/README.md
- 2026-10-11 Leader: merged into release/0.1. Non-blocking left: `covers:` is exempt anywhere in a page, not only in
  the front matter (unused FRONT_MATTER_FENCE constant).
