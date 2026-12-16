---
name: public-repo
description: How to keep a public repo readable by strangers - auditing the visible signals (unpushed work, tags that exist only locally, versions nothing resolves, a README first screen, a quickstart never run from a fresh clone, aging issues), running the stranger test in a temporary clone, and publishing a release whose tag reaches the remote. Use before any push that touches a README, docs, license or release, when a release is cut, and when asked whether a repo is actively maintained.
---
# Using public-repo

The rules are in `.gemini/rules/public-repo.md`. This is how to check them and what to do with what you find.

## 1. Audit the signals
Run these in the repo; read-only, safe at any time.

```sh
git log origin/main..main --oneline        # work a stranger cannot see yet
git tag | wc -l                            # versions on this machine
git ls-remote --tags origin | wc -l        # versions a stranger can see
comm -13 <(git ls-remote --tags origin | awk '{print $2}' | sed 's|refs/tags/||' | sort -u) \
         <(git tag | sort -u)              # tags that never reached the remote
gh repo view --json pushedAt,visibility,licenseInfo   # last push, visibility, license
gh issue list --state open --limit 50      # issues waiting for an answer
gh api "repos/{owner}/{repo}/private-vulnerability-reporting"   # must be enabled if SECURITY.md links advisories
gh api "repos/{owner}/{repo}" --jq '.security_and_analysis'     # secret_scanning & push_protection
gh api "repos/{owner}/{repo}/vulnerability-alerts" -i | head -1 # 204 = Dependabot alerts enabled
```

Then, for every version named in a template, README or doc: does its tag appear in `git ls-remote --tags origin`? A
version only in the local list is a broken reference for everyone else.

## 2. The stranger test
Before any push that touches a README, `docs/`, the license or a release:

1. Clone into a temporary directory: `git clone "$(git remote get-url origin)" /tmp/stranger-check`.
2. Run only the commands the README and `docs/` name, in the order a reader meets them. No shortcuts from the dev
   machine, no `target/`, no `.env`.
3. Read the first screen as someone who has never seen the repo: does it say what this is, for whom, how to run it?
4. Follow every relative link in the README and the docs it reaches.
5. Record what failed. A failure here blocks the push; fix the doc or the missing file, then rerun from step 1.

## 3. Generated tables
A table of versions, templates or releases is regenerated from its owner, never edited by hand. For a ctxm library:
`ctxm library status` (add `--porcelain` for scripts) lists never-released templates, templates changed since their
latest version, and links to older versions. Everything it prints is a fix.

## 4. Publishing a release
1. The release commit and its tag are created together, with the tag on the release commit.
2. Push both in one command: `git push --follow-tags origin main` (or `git push origin main <tag>`).
3. Verify on the remote, not locally: the tag appears in `git ls-remote --tags origin` and the release page shows it.
4. If a release was already pushed without its tag, push the tag now and say so in the release notes; do not rewrite
   history a stranger may already have.

## 5. Issues
Sweep them at every release and at every audit: answer, fix, or close with a one-line reason. Silence past 14 days is
the defect, whatever the repo's scope claims.

## 6. Reporting to the owner
One message, ordered by what a stranger sees first: the first screen, then releases and tags, then runnable docs, then
issues. For each: what a stranger sees, the fix, and the date the signal fell due. Never ask whether a signal should
be refreshed; it either has an owner decision behind it (archive, remove a claim, narrow scope) or it is a fix.
