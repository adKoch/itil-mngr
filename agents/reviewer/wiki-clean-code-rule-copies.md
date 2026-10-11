# Clean-code rules restated in wiki pages (TSK-018 review, 2026-10-11)

- `wiki/pages/development/README.md` points to `.claude/rules/clean-code.md` instead of restating it. A page that
  describes a check enforcing one of those rules should name the check and link the rule (e.g. "rule 11"), not
  repeat its numbers or the owner's quote.
- The `wiki` group's rule-copy check only compares agent definitions against wiki rule lines; it does not catch a
  wiki page copying `.claude/rules/`. A reviewer has to look for it by hand.
- Task Must-read comments like "the style limits (200 soft, 300 hard)" can invite a worker to write the limits
  into the page.
- `python3` is not on the host; run `scripts/lib/*.py` directly with `nix develop -c python3 ...`.
