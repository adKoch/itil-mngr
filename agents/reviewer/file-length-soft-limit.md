# File length soft limit is not checked by lint

- `scripts/check.sh` (lint) does not fail on a file over 200 lines (clean-code rule 11); only the reviewer catches it.
  Run `wc -l` on every touched `.rs` file; over 200 without a one-line exception comment is a finding.
- Seen in TSK-027: `importers/markdown-records/src/itil.rs` went from 161 to 204 lines, checks all green.
