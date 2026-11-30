---
covers: [records/**, CLAUDE.md]
reviewed: 2026-11-30
---
# Record conventions

The project's own records are Markdown files with YAML front matter (ADR-003). The task template is in `CLAUDE.md`;
this page is what agents meet in the files.

## IDs and folders
| Prefix | Record | Folder under `records/` |
|---|---|---|
| `REQ-nnn` | requirement | `discover/business-analysis/` |
| `ADR-nnn` | decision | `design/architecture-management/` |
| `TSK-nnn` | task item | `build/software-development-and-management/` |
| `DEF-nnn` | defect | `build/service-validation-and-testing/` |
| `CHG-nnn` | change | `transition/change-enablement/` |
| `REL-v<x.y.z>-rc.<n>` | release candidate; the plan is `v<x.y>-plan.md` | `transition/release-management/` |

- File name: `<ID>-<slug>.md`, numbers never reused. Refer to a record by its ID only.
- **Rule (ADR-003):** a record lives in the folder of its type, `records/<activity>/<practice>/`.

## A task item
- Front matter: `id`, `title`, `status`, `requirement`, `release`, `branch`, `depends_on`, `scope`, `wiki`, `rounds`,
  `approved_by`. `scope` is what the worker may change (files or tight globs); a change outside it is an Exception.
- Status: submitted, working, input-required, completed, failed or canceled (a proposed task awaits approval).
- `rounds: { review: n/3, defect: n/3 }` counts the review and defect rounds used; the third failed round goes to
  the owner.
- Sections, in order: Must read, Goal, Acceptance criteria (Gherkin, at most 5), Constraints, Out of scope, Testing
  notes, Release notes, Log. The Must read and `wiki:` come from the librarian (`wiki.md`).
- The branch is `task/TSK-nnn-<slug>`, cut from `release/<x.y>` and merged back after a review PASS.

## The Log
Only the Leader appends to it, one bullet per event, dated and starting `- YYYY-MM-DD Leader:`: referenced,
dispatched, a worker's submission with its commit, an Exception and the decision, the review result with its
non-blocking findings, the merge. The agents' `Wiki:` lines are copied in verbatim (`wiki.md`).

## Where agents' notes go
`agents/<role>/` holds private notes by keyword; temporary work goes in `agents/<role>/tmp-task/`. Lasting knowledge
is moved into the wiki by the librarian.
