---
id: ADR-011
title: Five rules learned in the M1 reviews
status: accepted
date: 2026-10-11
deciders: owner (chat, 2026-10-11 — "2. all", on the librarian's rule proposals after M1)
---
## Context
The M1 reviews found defects and gaps that the rules did not cover; the librarian proposed rules for them in its
maintenance batch (b57fa7e).

## Decision
1. **Kernel dependencies without IO.** A dependency of `kernel` is declared without default features that do IO
   (e.g. `jiff` without its system time-zone features); `cargo tree -p kernel -e features` shows them.
2. **Stored and exchanged data refuses unknown keys.** Every kernel type that is stored, exported or imported refuses
   unknown keys when read (a misspelt `traits` was silently dropped in TSK-005).
3. **Write/read symmetry.** A rule checked when stored data is read back is also checked when the data is written
   (TSK-006: a trait saved past a check that only ran on reading made the database unusable).
4. **Wiki line width.** Wiki pages wrap at 120 characters; the front-matter `covers:` line and glossary one-line
   fields are exempt. The `wiki` check enforces it.
5. **Wiki folders of built domains and adapters.** A built domain or adapter folder holds a `README.md` (its model or
   design and an index), one page per subject, and an optional `development.md` (how to change it safely). Testing
   knowledge stays in `wiki/pages/testing/`. This replaces the fixed architecture/development/testing trio.

## Where they live
Rules 1 to 3 as rule lines in the wiki (`development/rust.md`, `metamodel/development.md`); rules 4 and 5 in
`wiki/guidelines.md`; rule 4's check in `scripts/lib/` (TSK-014).
