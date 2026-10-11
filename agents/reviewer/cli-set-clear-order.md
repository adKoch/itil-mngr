# record set: order of --set and --clear (TSK-020 review, 2026-10-11)

- clap gives `--set` and `--clear` as two vectors, so `record set` applies every `--set` first, then every
  `--clear`. `--clear x --set x=v` therefore ends with x cleared, prints "updated" and logs two events.
  Documented in wiki/pages/cli/records.md; check it again if the argument parsing changes.
- Datetime values are not "unreadable" in the CLI (passed as text, the kernel refuses the kind); to exercise the
  unreadable path use a value without `=` or a bad bool/number.
