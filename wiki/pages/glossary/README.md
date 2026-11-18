---
covers: []
reviewed: 2026-10-13
---
# Glossary

Every term of the tool and the project, as the requirements and decisions define it; the librarian keeps it and
checks that the wiki, the current requirements and `docs/` use each term as defined. Use the term, not a retired
name, except in a line that tells what replaced what.

- `metamodel.md`: Record, trait, base trait, custom trait, field, field kind, type, prefix and key,
  record id, event log, workflow, `required_on`, pack, link
- `find.md`: Built-in trait, mode, scope, user and group, state category, me, index, view, dashboard
- `reservations.md`: Exclusive window, conflict, reservation, resource, holder, typed time, `ITIL_NOW`
- `project.md`: Process and wiki terms: records, releases, check groups, agents, importers

## Form (read by the `wiki` check)
Each term is a `### term` heading followed by a list. The first three lines are always there, in this order:
- `meaning:` one line.
- `defined:` where the term is defined (REQ, ADR, record ID).
- `retired:` the names it replaced, each in backticks, separated by commas; `none` when there are none.

A retired name in backticks is matched case-sensitively, as whole words, anywhere in the wiki (outside `glossary/`),
the current requirements (the highest `REQ-nnn*.md`) and `docs/`. A line is history, and passes, when it has one of
these words (whole words, any case): `history-words:` replaced, replaces, replacing, became, instead of, in place
of, supersedes, superseded, retired, renamed.

A whole section passes when its heading has one of them, up to the next heading. A `#` line inside a fenced code
block is not a heading.
