## ctxm
- Files ctxm manages (`ctxm status`) are read-only for every agent. A hook refuses edits to them and reports at once
  when any of them changed.
- A managed file is written by the project's templates, in the order they were added, and by the project's own layer
  (its project-specific files and sections, applied last). A change to a template's part goes to the template; a
  change to the project's own part goes into a draft (`ctxm draft add-file`). Both go to the owner.
- `.ctxm/` is ctxm's own state: never touch it. `ctxm/` is the agents' folder.
- Only main runs ctxm commands that write (`apply`, `update`, `unapply`, `resolve`, `draft`), always after showing the
  owner the plan or the draft; every other role only reads (`status`, `diff`, `draft show`). How: the `ctxm` skill.
- `ctxm` is maintained in a dedicated public repository (`https://github.com/adKoch/ctxm`; template library at
  `https://github.com/adKoch/ctxm-templates`). If you hit a bug or missing behavior in `ctxm` itself, do not silently
  work around it: report it at `https://github.com/adKoch/ctxm/issues` (workflow questions at `.../discussions`,
  security issues privately at `.../security/advisories/new`).

## Public presence
- Strangers read this repo: colleagues, friends, and people deciding whether to trust or hire the owner. What they can
  check without running anything is the first impression, and it is the owner's way of working being judged with the
  code, not only the code.
- A public repo is **alive** by what a stranger can see, not by intent. Every signal has a maximum age; past it, the
  signal is a defect to report to the owner, not a matter of taste.

  | Signal | Where a stranger sees it | What keeps it true | Max age |
  |---|---|---|---|
  | Last commit | the repo's home page | any pushed work | 90 days |
  | Release and its tag | the Releases page, `git tag` | the release pushed with its tag | 90 days |
  | README first screen | the top of the page | says what this is, for whom, how to run it | every release |
  | Quickstart | the README, `docs/` | run from a fresh clone with the documented commands | every release |
  | Docs links | `docs/` | checked on every rename | on rename |
  | Issues | the Issues tab | answered or closed with a reason | 14 days |
  | License | the repo root | written before the repo is public | never |

- **A release is not released while its tag is local.** The release commit and its tag are pushed together, in the same
  push. A version that only exists on one machine breaks every file, template or document that names it.
- **The README's first screen** answers what this is, who it is for and how to run it. Nothing further down repairs a
  first screen that does not.
- **No claim that ages:** "actively maintained" is shown by the signals, never written. No roadmap, no dates, no
  "coming soon". A finished repo says so and is archived.
- **A public tree without a license is all rights reserved.** The license is present before the repo is flipped, and the
  README names it.
- **Public security hygiene:** keep `SECURITY.md` in the root, enable private vulnerability reporting (so advisory links
  work), secret scanning with push protection, and dependency vulnerability alerts, and use minimal `permissions:` in CI
  workflows.
- **The stranger test** precedes any push that touches a README, docs, a release or the license: a fresh clone in a
  temporary directory, only the documented commands, then the first screen read as someone who has never seen the repo.
- Full rules: `.gemini/rules/public-repo.md`. Procedure and commands: the `public-repo` skill.

## This repository: itil-mngr

- **Goal:** A lightweight, local ITSM CLI (`itil`, Rust + SQLite). Every record sits on a thin base record; types compose **traits** (bundles of fields + validation), and traits and types are data the tool manages itself.
- **Stack:** Rust workspace (`crates/kernel`, `crates/storage`, `crates/cli`, `crates/acceptance`) with bundled SQLite. All toolchain dependencies come from `flake.nix`.
- **Commands:** `scripts/check.sh` (lint, tests, wiki check), `scripts/test.sh`, `scripts/lint.sh`, `scripts/format.sh`, `nix build` (`./result/bin/itil`).
- **Layout:** `crates/` · `importers/` · `scripts/` · `docs/` · `wiki/` (engineering rules and knowledge; index at `wiki/guidelines.md`) · `records/` (requirements, ADRs, tasks, defects, releases).
- **Remote:** Public GitHub repository `https://github.com/adKoch/itil-mngr` (part of the `ctxm` / `ctxm-templates` / `itil-mngr` workflow set).
