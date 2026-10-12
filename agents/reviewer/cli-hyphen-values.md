# Values starting with `-` passed to `itil` as separate arguments

Learned in the TSK-023 review (2026-10-12).

- `itil` (clap 4) treats an argument starting with `-` after an option such as `--title` or `--description` as an
  option of its own, not as the value: it prints `unexpected argument '- ' found` and exits with 2 (a usage error).
- A program that runs `itil` with text it read elsewhere (an importer, a script) must pass such values so that clap
  takes them as values: for example `--description=<text>`, or check them before running.
- Markdown bodies often begin with a list (`- item`), so a body passed as `--description <body>` hits this.
- Check for reviews: try a title and a description starting with `-` against any caller of `itil`.
- `--set name=value` is not affected: the argument starts with the field name.
