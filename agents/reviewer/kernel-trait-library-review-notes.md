# Kernel trait library: review notes (TSK-003 review, 2026-10-11)

- rustfmt expands a `Display` match with long `write!` lines into three lines per arm, so an error enum with seven
  variants reaches the 20-line function limit without anyone noticing; the check groups do not measure function or
  file length, so the reviewer counts them (`awk` over the diff) and looks for the one-line exception comment.
- The library takes `Trait.version` as given on `add_base`/`add_custom` (needed for a restore in TSK-006) and adds 1
  on each edit with `+=`; a stored version of `u32::MAX` would panic in debug builds.
- `TraitEdit` lets an edit narrow an existing field (drop enum values, raise `min`, set `required`); the criteria
  only forbid rename and kind change. Whether narrowing counts as a "safe edit" (ADR-005) is open.

## For the librarian (outside TSK-003's scope)
- `wiki/pages/architecture/README.md` still says "Today the crates are empty shells" (also noted after TSK-002).
- `wiki/pages/metamodel/README.md` lines 2 and 7 now reach 190 and 133 characters; the wiki check still does not
  enforce the 120 width the rest of the wiki keeps.

## Round 1 (2026-10-11)
- Leader's decision on safe edits (within ADR-005): exactly name change, description change, adding a field that is
  not `required`; any other change to an existing field is refused. The kernel compares whole `FieldDefinition`s
  with `PartialEq`, so a field whose `min`/`max` is NaN (possible from TOML, not JSON) never compares equal and
  blocks every later field edit of its trait.
- `clean-code.md` is ambiguous on whether a marked exception may pass the hard ceiling ("never more than 30"):
  `Display for TraitError` is 48 lines with an exception comment. The rule should say whether the ceiling binds
  exceptions too.
- The worker reports that a `covers:` list wrapped over two lines fails the wiki check (not re-tried here). Page width and `covers:` width
  then conflict; `wiki/guidelines.md` could say a long `covers:` line is fine or allow a wrapped list.
