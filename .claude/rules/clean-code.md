---
paths:
  - "crates/**/*.rs"
  - "importers/**/*.rs"
  - "scripts/**/*.py"
  - "scripts/**/*.sh"
---
# Clean code (owner rule, 2026-10-11, ADR-008)

Write code the owner can read top to bottom like prose: "make Uncle Bob proud" (Robert C. Martin, *Clean Code*).
These rules apply to product code and test code alike.

## Functions
1. Small: at most 20 lines, never more than 30.
2. One thing, at one level of detail. If a function needs a comment to separate its sections, each section becomes a
   function named after that comment.
3. Step-down order: a public function first, then the functions it calls, in the order they are called.
4. At most 3 arguments; the receiver (`self`) does not count. More means a missing type: group them.
5. No flag arguments: a `bool` that picks behaviour becomes two functions.
6. Command–query separation: a function changes state or answers a question, not both.
7. Error handling is its own function, apart from the happy path. No `unwrap`/`expect` in product code outside
   `main` and invariants stated in the message.

## Names
8. Names say why the thing exists. No abbreviations (`rec`, `tmp`, `cfg`) and no noise words (`data`, `info`,
   `manager`, `util`).
9. Types are nouns, functions are verbs. One word per concept across the code base (the glossary,
   `wiki/pages/glossary/`, names the concepts).

## Types and modules
10. One responsibility per type or module: one reason to change. Test support never lives in product code.
11. At most 200 lines per file, never more than 300 — product and test files alike. Rust unit tests live in a child
    module in its own file (`mod tests;` → `<module>/tests.rs`), never inline. Test functions may reach 30 lines;
    long setups become named builders. Data files (packs, fixtures) are exempt.
12. Data that belongs together travels in a type, not in parallel vectors or loose tuples.
13. Dependencies point inward: `kernel` depends on no other workspace crate and does no IO (no files, no SQL, no
    clock read directly); `storage` and `cli` are adapters. See `wiki/pages/architecture/`.

## Comments
14. Comments say why, never what. Code that needs a "what" comment gets a better name or its own function. Keep doc
    comments on public items, links to records (`ADR-005`), and reasons for non-obvious choices.

## Tests
15. F.I.R.S.T.: fast, independent, repeatable, self-validating, timely. One concept per test. Test names are
    sentences (`removing_a_trait_clears_its_fields_from_every_record`).

## Habits
16. Leave the campground cleaner than you found it: whatever you touch, leave a little better — only inside your
    task's scope, and never a change in behaviour.
17. Don't repeat logic.

## Exceptions
A limit may be broken only where the alternative reads worse (for example one `match` over every field kind). Mark it
in the code with a one-line comment saying why; the reviewer checks it. An exception never passes the hard
ceilings: 30 lines per function, 300 lines per file (owner, 2026-10-11: "no, split it").
