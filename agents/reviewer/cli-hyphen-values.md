# Values starting with `-` passed to `itil` as separate arguments

Learned in the TSK-023 review (2026-10-12).

- `itil` (clap 4) treats an argument starting with `-` after an option such as `--title` or `--description` as an
  option of its own, not as the value: it prints `unexpected argument '- ' found` and exits with 2 (a usage error).
- A program that runs `itil` with text it read elsewhere (an importer, a script) must pass such values so that clap
  takes them as values: for example `--description=<text>`, or check them before running.
- Markdown bodies often begin with a list (`- item`), so a body passed as `--description <body>` hits this.
- Check for reviews: try a title and a description starting with `-` against any caller of `itil`.
- `--set name=value` is not affected: the argument starts with the field name.

## Argument size (TSK-023 round 2)
- Linux caps one argument at 128 KiB (`MAX_ARG_STRLEN`). A Markdown body over that, passed as `--description=`,
  makes spawning `itil` fail with "Argument list too long (os error 7)". `itil` sets no size limit on titles or
  descriptions itself.
- `itil record create task --title ""` is accepted: the tool does not refuse an empty title.
