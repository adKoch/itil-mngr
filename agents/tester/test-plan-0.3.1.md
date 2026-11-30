# Test plan 0.3.1 (REQ-004), tester, release/0.3 @ a988fac

Parts by risk; each checkpoint returns the defects so far. No push, no real `gh`: scratch clones, stub `gh` first on PATH.
1. Release script (TSK-063/065): prepare v0.3.0 and a test tag v0.3.1 / v0.3.1-rc.1 in a scratch clone; archives,
   SHA256SUMS, notes exactly the section; failures (no section, version mismatch, failing check, latest undecidable)
   publish nothing and leave no dist/ or notes.md; stub gh sees --prerelease / --latest flags; v0.2.0 backfill. Checkpoint 1.
2. Static binaries (TSK-062): x86_64 in debian and alpine containers without /nix; aarch64 `file`, no interpreter,
   no /nix/store strings; `nix build` default unchanged. Checkpoint 2.
3. Changelog (TSK-064): headings and order, claims against records/ and the binary's real behaviour (commands typed).
4. Lint group and workflow (TSK-065, static): release_notes_tests in lint and a failing test fails it; workflow
   read statically (actionlint through nix if available). `scripts/check.sh`, acceptance suite.
