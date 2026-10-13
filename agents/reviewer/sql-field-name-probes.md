# Probing a field name that reaches SQL text (TSK-037)

- Since TSK-037 a field name is written into SQL twice: as a quoted index name (`"records_by_field_<f>"`, `"`
  doubled) and as a literal JSON path in a string (`json_extract(fields, '$."<f>"')`, `'` doubled).
- Probe by hand: a trait TOML with fields named `q') OR 1=1; DROP TABLE records; --`, `d"); DROP TABLE records; --`
  and `$.a[0]`, a type using it, then `index add`, `record create --set`, `index list`, `index remove`. All passed in
  round 1: names listed whole, records kept.
- A `"` in a name ends SQLite's JSON path label: the value reads as NULL (no error, also on insert under an index).
- A NUL in a name (TOML `\u0000`) cannot be passed on the command line; SQLite stops SQL text at NUL, so a literal
  path holding one gives a syntax error, not injection. TSK-046 restricts the characters.
- `cli.rs` `use` lines of parallel groups conflict on merge (adjacent lines); resolve by keeping both (ADR-012).
