---
id: ADR-007
title: Leader, worker, reviewer and librarian from the start; tester later
status: accepted
date: 2026-10-11
deciders: owner (chat, 2026-10-11 — "lets use librarian from the start")
---
## Context
The gamedev playground's agent process works; this project takes its parts as it needs them.

## Decision
- The main session is the **Leader** (CLAUDE.md). Subagents: **worker**, **reviewer**, **librarian**
  (`.claude/agents/`).
- The **wiki** (`wiki/`, rules in `wiki/guidelines.md`) holds the engineering rules and knowledge from the start; the
  librarian keeps it and sets each task's `wiki:` and Must read before work starts. The `wiki` check group holds its
  limits, form and references (`scripts/lib/check_wiki.py`, taken from the playground).
- The **tester** joins at the first milestone with an API to test black-box.
- Deferred: the Planner session, contract tasks, proposed corrections, timings.

## Trade-offs
- The librarian costs tokens while the wiki is small; it is kept so that knowledge is in place before the code grows.
