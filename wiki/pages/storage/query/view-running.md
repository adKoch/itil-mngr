---
covers: [crates/kernel/src/query/resolve.rs, crates/kernel/src/query/resolve/**, crates/kernel/src/query/relative.rs, crates/kernel/src/query/relative/**, crates/kernel/src/query/bounds.rs, crates/kernel/src/query/bounds/**]
reviewed: 2026-10-13
---
# Running a view

Split from `views.md` (what a view is, its checks and storage). A view is saved once and run later by someone else,
so what depends on who runs it, and when, is resolved at run time.

## Running a view
Who runs a view, and when, is known only then. `Query::resolve(&Running { me, groups, now })` (`query/resolve.rs`)
gives the query as it runs. The CLI gives me (`../../cli/setup/me.md`), me's groups (`People::groups_of`) and its
clock's time; the kernel reads neither (ADR-008).
- `me` becomes `eq` with the user, in `conditions` and in `any_of`. Me is compared as stored (TSK-044).
- `my_groups` becomes an `any_of` group of one `eq` per group of me, or joins its group's alternatives. With me in
  no group it holds for no record: the query gets `limit: 0` (`plan` refuses an empty group).
- With nobody named, a query testing `me` or `my_groups` is refused (`QueryError::MeNotSet`).
- `{"now": "-24h"}` as the value of `lt`, `le`, `gt` or `ge` is that time (`query/relative.rs`): a jiff span,
  friendly (`7d`, `-24h`, `0s`) or ISO 8601 (`-P1D`), a day counted as 24 hours. Months, years or other keys are
  unreadable; `eq` and `ne` refuse it. `plan` refuses all three unresolved (`MeNotSet`, `NowNotGiven`).
- `Views::add` resolves with stand-ins: user `me`, in group `group`, at the Unix epoch. So it checks only what
  me's groups are compared with: `my_groups` on a datetime is `due: expected a value of kind datetime`.

## Bounds
A view file lacks the option bounds of `record list` (`../../cli/find/list.md`); SQLite fails on an expression over
1,000 terms deep. So `Query::plan` refuses, for every query, a part over its bound
(`query/bounds.rs`, TSK-038 review): at most 100 conditions, each `any_of` alternative counted (after resolving);
100 each of types, states, categories and tags; 10 sort keys; 1,000 title characters:
`view "big": a query holds at most 100 conditions`. The file's size has no bound (ADR-012).

## Bounds are counted after resolving
`Views::add` counts the bounds on the query resolved with its stand-ins: `my_groups` becomes one alternative there.
Run by a user in many groups it spreads into more,, and a large forward offset may leave
jiff's range from the real now but not from 1970. So a view can pass on add and be refused when it runs, by the
same check (TSK-047 review). The CLI passes the refusal on as is (`../../cli/find/views.md`).

## Tests
`crates/kernel/src/query/resolve/tests.rs`, `relative/tests.rs`, `bounds/tests.rs`. The binary reads the clock
(`context.rs`), so only kernel tests give a time.
