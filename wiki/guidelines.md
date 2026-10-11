# Wiki guidelines

The wiki holds the project's current engineering rules and knowledge: what code must do, how it is built, and how
to work on it. Requirements and decisions, with their reasons, stay in `records/` (REQ, ADR); commands stay in
`docs/` and `scripts/`. Pages link to them, never copy them (ADR-007). How to write, use and keep a page is in
`pages/development/wiki.md`.

## Layout
- `wiki/guidelines.md` is this page, `wiki/pages/` the wiki, and `wiki/archive.md` the list of pages taken out.
- `pages/` follows the architecture. The cross-cutting pages sit at its root: `architecture/`, `development/` and
  `testing/` (folders, each with a `README.md`).
- **Rule (ADR-011):** a built domain or adapter (`metamodel/`, `storage/`, later `cli/`, `api/` …) has a folder
  holding a `README.md` (its model or design, and an index), one page per subject, and an optional `development.md`
  (how to change it safely). Testing knowledge stays in `pages/testing/`. A domain that is only planned has a
  `README.md` with its approved design until a task builds it.
- `pages/glossary/` holds the project's terms and their retired names; the `wiki` check reads its form, so keep that
  form (see its README).
- Every folder has a `README.md`: what the folder covers, and one line per item in it, naming it in backticks.
- Names: lowercase words joined by hyphens, `.md`.
- **Rule (ADR-011):** wiki pages wrap at 120 characters. The front-matter `covers:` line and the one-line fields of
  the glossary are exempt. The `wiki` check enforces it.

## Limits
- A page has at most 600 words (`wc -w`, front matter included). A longer page becomes a folder of the same name:
  `development/rust.md` becomes `development/rust/README.md` (the overview) and one page per subsection.
- A folder has at most 10 items, its `README.md` included. More become subfolders.

## Pages
Each page starts with:
```
---
covers: [the code paths or globs the page describes]
reviewed: YYYY-MM-DD
---
```
- What code must do is written as a rule line with its source:
  `- **Rule (ADR-005):** a field name is unique among all field names.`
  Everything else is description.
- A rule is added, changed or removed only with the owner's approval (a requirement, an ADR, or the owner's word
  in a task's Log), and its source names it. Moving or rewording a rule without changing what it requires is fine.
- The reviewer changes no page; the wiki is never evidence that a change works.

## Finished tasks
A finished task item (completed, failed or canceled) is history. Its `wiki:` paths are not edited when a page is
archived or moved; the `wiki` check group reads only the `wiki:` of tasks still open.

## Checks
The `wiki` check group (`docs/checks.md`) checks the limits, the front matter, the READMEs and the links, that no
retired glossary name is used outside a line that tells the history (`pages/glossary/README.md`), and that no agent
definition repeats a sentence of a rule line. It also lists the pages whose `covers:` changed after their
`reviewed:` date; that listing never fails it.
