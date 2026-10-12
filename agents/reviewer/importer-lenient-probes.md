# Probes for the Markdown importer's loose records (TSK-028 review, 2026-10-12)

- Heading title fallback: put a fenced code block with a `# comment` line before the first heading. The importer
  takes the comment as the title (`first_heading` does not skip fences).
- Loose lines: `title: Fix: the thing`, a CRLF file, and a key given twice beside a loose line. A duplicate key
  shows the strict parser's error (`mapping values are not allowed`), not "key given twice".
- Status to state: check every pack workflow by hand. With the pack, the shortest path never goes through
  `cancelled`, and a change stops at `assess` because `backout_plan` is `required_on` authorize.
- TSK-028b (45fc369) fixed both. The heading fallback now skips lines inside ``` and ~~~ fences, and a repeated key
  reads `line N repeats the key `<key>``. Fences are found by a simple rule that is not exact CommonMark: a fence
  line may be indented and its length is not checked.
