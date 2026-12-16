# Public Repo (rules a stranger could audit)

These rules assume the repo is public and read by people who will not run it first. Each one is checkable from outside
the machine; the commands are in the `public-repo` skill.

1. **The last commit is recent.** Work is pushed when it is finished, not batched for a later release. A repo whose
   local branch is ahead of its remote is showing a stranger a stale picture on purpose.
2. **A release is a pushed release.** The `Release <template>@<version>` commit (or `v<x.y.z>` tag) and its tag travel
   in one push. Verify the tag on the remote, not only locally: `git ls-remote --tags origin` lists it.
3. **Every version named anywhere resolves.** A `link = "name@0.2.0"`, a README badge or a doc that names a version must
   find that tag on the remote. A version that exists only locally is a broken reference for everyone else.
4. **The README's first screen does the work:** what this is, who it is for, how to run it — in that order, in the first
   screen, without scrolling. Nothing below it repairs a missing answer.
5. **Every documented command was run from a fresh clone**, in a temporary directory, with only what the docs assume
   installed. Never document a command that only works with the owner's environment.
6. **Every link resolves.** Relative links in the README and `docs/` resolve from the file that holds them; images and
   badges load. A dead link is a defect, not cosmetic.
7. **The tree is licensed.** A public repo carries its license file, unmodified, and the README names it. Public without
   a license means all rights reserved, which is never what the owner means.
8. **Generated content is regenerated, never hand-edited.** Version lists, template tables and release notes come from
   the tool that owns them (for a ctxm library, `ctxm library status`). A hand-edited table drifts on the next release.
9. **No claim that ages.** No "actively maintained", no dates, no roadmap, no "coming soon". The signals carry the
   claim. A claim already written is removed, not refreshed.
10. **A stale signal is reported, not discovered.** A signal past its maximum age goes to the owner with the fix and the
    date it fell due, in one message, at the next push that touches the repo.
11. **Nothing private enters the tree or its history.** A pushed commit is public forever; a secret found after the
    fact is rotated first and told to the owner immediately, then cleaned from the tree.
12. **Issues are answered or closed within 14 days,** including in a read-only repo: closing with a one-line reason is
    an answer, silence is not.
13. **One cadence, stated once.** Either a release at least every 90 days, or the repo is archived and says it is
    finished. Both are honest; a stale page is not.
14. **The set stays one set.** Repos that belong together name each other in one line, so a reader arriving at any one
    of them finds the rest.
15. **Public security hygiene is enabled, not assumed.** Keep `SECURITY.md` in the root; enable private vulnerability
    reporting (otherwise `.../security/advisories/new` links fail), secret scanning with push protection, and dependency
    vulnerability alerts; and set minimal `permissions:` in CI workflows.
