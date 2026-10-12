# TOML parse errors on one line (TSK-025 review, 2026-10-12)

- `toml::de::Error::message()` alone can span two lines ("invalid string\nexpected ..."); `to_string()` adds a
  source excerpt. `crates/cli/src/toml_problem.rs` joins the lines with "; " and adds "(line N)". Every TOML reader
  (`trait add|edit`, `type add`, `pack import`) should use it; check a new reader does too.
- Quick probe: a file `key = "v"\nname = \n` gives `invalid string; expected ... (line 2)`.
- `record set` refusals all use the heading `the changes cannot be made` (`SET_REFUSED`), including the kernel's
  `RecordError::Invalid` from `change_fields`; `record create` still says "the record is invalid".
