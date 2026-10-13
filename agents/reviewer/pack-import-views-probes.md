# Probes for pack import with views (TSK-045)

- The view example in `wiki/pages/metamodel/writing-a-pack.md` works when appended to its trait/type example:
  `added view expiring`, then `unchanged` on a second import, `record list --view expiring` runs.
- Export then `pack import -` into `db init --empty`: `view list --json` diff is empty.
- Unknown key in `[[views]]` gives `unknown field ... (line N)` via toml_problem; a view on an unknown type gives
  `view "x": there is no type "nosuch"`. A bad key still repeats itself:
  `view "two words": view key "two words" cannot hold spaces` (only `ViewError::Query` is unwrapped).
- The glossary entry `pack` (`wiki/pages/glossary/metamodel.md`) still says export/import moves traits and types
  only.
