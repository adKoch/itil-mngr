# Non-finite min and max from a TOML type file (from TSK-011 review, 2026-10-11)

- TSK-011 is the first path that reads owner TOML into kernel types (`itil type add`). TOML allows `nan` and `inf`;
  `FieldDefinition.min`/`max` take them and `TypeCatalog::add` does not refuse them.
- Storage keeps types as JSON, where a non-finite float becomes `null`, so `min = nan` or `max = inf` is accepted and
  then silently dropped: `itil type show --json` returns the field without it. What is stored differs from what was
  written (metamodel/development.md), and nothing told the owner.
- Fix belongs in the kernel (refuse a non-finite `min`/`max` when a trait or type is added), not in the cli. Wiki
  candidate: a rule line in `wiki/pages/metamodel/development.md` next to the NaN note.
- Also reached by `itil trait add` (TSK-010 review): `max = inf` in a trait file is accepted, `add` prints
  `max inf` (it echoes the parsed trait), and `itil trait show --json` returns the field without `max`.
