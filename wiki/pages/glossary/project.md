---
covers: []
reviewed: 2026-11-30
---
# Project terms

### REQ, ADR, TSK, DEF, CHG, REL
- meaning: requirement, architecture decision, task, defect, change, release record; they live in `records/`.
- defined: ADR-003
- retired: none

### release and milestone
- meaning: a SemVer version built on `release/<x.y>`; a milestone (M1, M2 …) is a merged part of it.
- defined: CLAUDE.md
- retired: none

### release candidate
- meaning: the tag `v<x.y.z>-rc.<n>` with its record and acceptance checklist, for the owner to approve.
- defined: CLAUDE.md
- retired: none

### check group
- meaning: a named set of checks (`lint`, `test`, `wiki`) with a 300 s budget, run by `scripts/check.sh`.
- defined: ADR-008
- retired: none

### Leader, worker, reviewer, librarian
- meaning: the main session that plans and dispatches, and the subagents that build, review and keep the wiki.
- defined: ADR-007; CLAUDE.md
- retired: none

### importer
- meaning: a program outside the workspace (`importers/`) that brings records into `itil` only by running the binary.
- defined: REQ-001 §3
- retired: none

### Must read
- meaning: the section of a task item, set by the librarian, naming per role at most 4 pages to read before starting.
- defined: ADR-007
- retired: none

### static binary
- meaning: the `itil` built against musl with no `/nix/store` path, so it runs on any Linux of its architecture; one per x86_64 and aarch64.
- defined: REQ-004
- retired: none

### release archive
- meaning: the `itil-<version>-<arch>-linux.tar.gz` of a static binary, published with checksums and the changelog notes as a GitHub release (a pre-release for an RC tag).
- defined: REQ-004
- retired: none

### changelog
- meaning: `CHANGELOG.md` at the root, Keep-a-Changelog form, `## [x.y.z] - YYYY-MM-DD` newest first; the single source of release notes.
- defined: REQ-004
- retired: none
