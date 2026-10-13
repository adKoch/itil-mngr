# New wiki pages and scope (TSK-044, 2026-10-13)

- ADR-012 lets a worker correct a page the change made untrue outside `scope`; it does not cover a **new** page
  (and its folder `README.md` index line). Compare every added page under `wiki/` with `scope:` too.
- Look for pointers to sections that do not exist: `grep -n "^#"` on the page a new line refers to (TSK-044's
  `commands.md` pointed to `README.md, "Me"`, which had no such section).
