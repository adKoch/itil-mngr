---
covers: []
reviewed: 2026-11-30
---
# Development

Rules and practice for changing the code base. The Clean Code rules are `.claude/rules/clean-code.md` (ADR-008);
they load when an agent opens code.

| Item | What it covers |
|---|---|
| `rust.md` | Rust in this project: toolchain, workspace layout, style, dependencies |
| `wiki.md` | Writing, using and keeping wiki pages; the librarian |
| `reviewing.md` | What no check catches, how to try a change by hand, merge and timing checks |
| `reviewing-probes.md` | Probes from the 0.2 reviews: merge results, wiki changes, old databases, SQL names |
| `reviewing-probes-0-3.md` | Probes from the 0.3 reviews: windows and trait rules, time input, reservations, the lint |
| `records.md` | Record IDs and folders, the task item's fields and sections, the Log |
| `defects.md` | The tester's milestone and final testing, checkpoints, defects and fix tasks |
| `reviewing-probes-release.md` | Probes from the 0.3.1 reviews: static binaries, the release script, the changelog |
| `releasing.md` | How the release binaries are built and published: the static packages, `scripts/release.sh`, CI |
