# Record tags are held once (TSK-029, 2026-10-12)

- Leader decision (TSK-029 review 1): a record holds each tag once everywhere. `Schema::create` keeps the first
  copy of a repeated `--tag` (`base_rules::each_tag_once`), and `Tagged` skips a tag the record already has.
- Records stored earlier with a repeated tag still load, because storage only parses the `tags` JSON on read.
  `Untagged` removes every copy and logs one event.
- Probe: run `record create <type> --title T --tag a --tag a --tag b`, then `record show`. Expect `a, b`.
- The host and the dev shell have no `sqlite3`. To fake a legacy row, use a kernel test with a hand-built `Record`.
