# Several field changes in one command (from the TSK-012 review, 2026-10-11)

- Storage changes one field per call (`Database::change_field`, one transaction each); there is no call that takes
  several `FieldEdit`s. A command that loops over it (`itil record set --set a=.. --set b=..`) is not atomic: a
  refusal of the second edit exits 1 while the first stays saved, only the first refusal's problems are listed, and
  a pair that is valid only together (moving a planned window earlier, end first) is refused by the order alone.
- Wiki candidate: `wiki/pages/storage/README.md` (Persisting changes) says one change per call; a task that needs
  several changes at once needs a storage call that checks the final record once (kernel applies all edits, then
  `problems`), in one transaction.
- Kernel gap seen through the cli: `FieldEdit::clear` of a name the type does not have is accepted and logs a
  `field_changed` event `nope: (none) -> (none)`; clearing an empty field also logs a no-op event. Unknown names are
  refused only when a value is set (the record check finds the field).
- `record list` reads records by key `PREFIX-1..n` until one is unknown (no storage listing call yet); one query per
  record. Correct only while numbers have no gaps.
- Outcome (TSK-012 round 2, Leader decision): `itil record set` takes exactly one `--set` or `--clear`; more are
  refused before anything is written. A storage call for several edits would let it accept more again.
