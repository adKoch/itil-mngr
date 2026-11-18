---
id: ADR-012
title: Rules from M2 — wiki truth over scope, shared crate roots, no input size bound yet
status: accepted
date: 2026-10-11
approved_by: owner (chat, 2026-10-11 — "sounds good", twice)
---
# ADR-012: Rules from M2

## Context
The librarian's maintenance batch after M2 (@ dcf26fa) proposed rule changes from the M2 reviews. Three were for the
owner.

## Decision
1. **A wiki page the change makes untrue may be corrected outside `scope`.** A worker whose change makes a wiki page
   untrue corrects it, even when the page is not in `scope`, and names the page in its submission. Rule lines still
   change only when the task item says so. Why: reviewers require that no change leaves the wiki untrue, while
   workers could not edit pages outside `scope`; that conflict came up in TSK-009, TSK-011 and TSK-013.
2. **Crate roots are shared like `Cargo.toml`.** A task that adds code other crates use gets that crate's root
   (`src/lib.rs`) in `scope:`, and changes only its own `mod` and `pub use` lines there. Concurrent tasks may share
   it, and the Leader resolves the merge. Why: TSK-008 had to export its new names outside its scope.
3. **No size bound on owner files for now.** `itil` reads trait and type files whole, with no size limit. The tool is
   local and reads only the owner's own files. Revisit when sync or a server arrives. Why: raised in the TSK-010 and
   TSK-011 reviews.
4. **Stored built-in values count in searches whatever the mode** (added 2026-11-18). A record's stored scope,
   assignee, group or due date is read by filters, views and related records even while that built-in trait is off;
   off stops setting and checking the value, not reading it. Why: decided by the Leader in TSK-040 and approved by
   the owner at the 0.2 release ("release approved with all your suggestions", 2026-11-18).

## Where they live
Rule 1 in `.claude/agents/worker.md` and `.claude/agents/reviewer.md`; rule 2 in CLAUDE.md (planning guidelines);
rule 3 here only; rule 4 here and in `wiki/pages/storage/builtin.md`.
