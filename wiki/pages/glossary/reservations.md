---
covers: []
reviewed: 2026-11-18
---
# Terms of reservations and times (0.3)

### exclusive window
- meaning: a trait rule: records of the trait with the same key values must not have overlapping start–end windows while open; windows are half-open, so one may end where the next starts.
- defined: REQ-003 §2.1
- retired: none

### conflict
- meaning: a write refused because its window overlaps an open record's; it exits with code 3 and names the holder, the window and the record.
- defined: REQ-003 §2.1
- retired: none

### reservation
- meaning: a record of the pack type `reservation` (prefix RSV) holding a resource for a holder over a start–end window; expiry needs no daemon, as an ended window blocks nothing.
- defined: REQ-003 §2.3
- retired: none

### resource
- meaning: a record of the pack type `resource` (prefix RES): a shared thing (database, environment, device) that reservations hold.
- defined: REQ-003 §2.3
- retired: none

### holder
- meaning: the user a reservation is for; `reserve` takes it from `--holder`, else from me.
- defined: REQ-003 §2.3
- retired: none

### typed time
- meaning: a time or length a person types (`now`, `+2h`, `tomorrow 09:00`, ISO 8601), read once against the given now and zone and stored as an exact UTC time, never relative.
- defined: REQ-003 §2.2
- retired: none

### times for people
- meaning: the text form of a stored time, `DD.MM.YYYY HH:MM[:SS]` in the local zone, or UTC with ` UTC` under `--utc` or `ITIL_UTC`; it reads back as a typed time; JSON keeps the stored value.
- defined: REQ-003 §6
- retired: none

### ITIL_NOW
- meaning: an environment variable fixing the time typed times are read at (an exact time); stored created and updated times still come from the clock. Tests use it.
- defined: REQ-003 §2.2
- retired: none
