---
id: ADR-008
title: Clean code rules and a 5-minute budget per check group
status: accepted
date: 2026-10-11
deciders: owner (chat, 2026-10-11; carried over from the gamedev playground, ADR-005 and ADR-019 there)
---
## Decision
- Code follows `.claude/rules/clean-code.md` (functions, names, file sizes, comments that say why); the reviewer
  checks it.
- Checks are grouped (`lint`, `test`, `wiki`; `docs/checks.md`). Every group runs within 300 s; `scripts/check.sh`
  stops a group that runs longer.

## Trade-offs
- Groups are run whole for now; selective runs by changed files come when a group gets slow.
