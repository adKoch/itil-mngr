# Probes for pack import with views (TSK-045)

- The view example in `wiki/pages/metamodel/writing-a-pack.md` works when appended to its trait/type example:
  `added view expiring`, then `unchanged` on a second import, `record list --view expiring` runs.
- Export then `pack import -` into `db init --empty`: `view list --json` diff is empty.
- Unknown key in `[[views]]` gives `unknown field ... (line N)` via toml_problem; a view on an unknown type gives
  `view "x": there is no type "nosuch"`. A bad key still repeats itself:
  `view "two words": view key "two words" cannot hold spaces` (only `ViewError::Query` is unwrapped).
- The glossary entry `pack` (`wiki/pages/glossary/metamodel.md`) still says export/import moves traits and types
  only.

## Since TSK-048 (2026-10-13)
- A bad key is now named once: `view "two words": the key cannot hold spaces`; a blank name `view "n": it needs a
  name` (`view_problem` in `crates/storage/src/pack_import/import.rs`). The line above about the repeat is history.
- Row parity probe: `diff <(itil status | sed -n '/^Recent/,/^$/p' | sed '1d;/^$/d;s/^  //') <(itil record list
  --view recent)` on a database with keys of two lengths (INC-1..INC-11) prints nothing.
