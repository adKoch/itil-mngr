---
id: REQ-003
title: Resource reservation — exclusive time windows, relative time input, reservations in `itil status`
status: approved
release: 0.3
approved_by: owner (chat, 2026-11-18 — "Approved")
---
# REQ-003 — Resource reservation

## 1. Goal
Testers, scripts and agents reserve a shared resource (a test database, an environment, a device) for a time window,
in the way Jenkins' lockable resources work, but every reservation is a record you can audit. The tool refuses a
reservation that overlaps an active one for the same resource, with its own exit code, and names who holds it.
`itil status` lists the current reservations, so one nobody released is still visible. Local only: people share one
host (a test box, a CI runner, agents on one machine).

## 2. Scope
1. **Exclusive windows: a general rule.** A trait can declare that records with the same value in its key field(s)
   must not have overlapping time windows (a start and an end field) while they are in state category new or active.
   The rule is data, like other trait checks, and works for any type that has the trait. It is not special to
   reservations. A refused write is a **conflict**: its own exit code (3), different from a refusal (1) or a usage
   error (2), and the message and `--json` output name the conflicting records, their holder and their window. Two
   people reserving at the same moment cannot both get the resource.
2. **Relative time input.** Every place that takes a date and time (fields, `--where` filters, the new commands)
   also accepts `now`, offsets (`+2h`, `-30m`, `+1d`), `today` / `tomorrow` with an optional `HH:MM`, and ISO 8601.
   Durations (`2h`, `90m`) are allowed where a command takes a length. Input is read in local time. The tool
   resolves it when the command runs and stores UTC, so no stored value is ever relative.
3. **Pack types.**
   - `resource` (prefix `RES`): name, kind (e.g. database, environment, device) and description.
   - `reservation` (prefix `RSV`): resource (a record reference), holder (a user, by default "me"), start, end
     (both required) and purpose. Exclusive windows are keyed on resource.
4. **Commands.** These are shortcuts over the record commands, so scripts and agents get `--json` as usual.
   - `itil reserve <resource> [--from <time>] (--for <duration> | --until <time>)`: `--from` defaults to now.
     It prints the new RSV key, or exits with code 3 and names the reservation already holding the resource.
   - `itil release <reservation>`: ends it now, and the resource is free.
   - `itil extend <reservation> (--for <duration> | --until <time>)`: moves the end, checked again for conflicts.
5. **Expiry without a daemon.** A reservation whose end has passed no longer blocks anything. The tool checks this
   when it reads, and no process has to run in the background.
6. **Seen in `itil status`.** The pack's dashboard gets a default view "reserved": every reservation active now or
   starting in the next 24 h, with resource, holder and window, so reservations nobody released stay visible.

## 3. Owner's answers (2026-11-18)
- Asked whether reservations make sense: "Would it be possible to enable our tool to create a resource-reservation
  similar to jenkins, so that if e.g. we have multiple testers that want to reserve a database for themselves they
  could make a request for resource(database) which could return fail or smth if this resource is already reserved
  in requested time with referencial descriptions like \"now\"?"
- "1. local only for now 2. Record 3. refuse with a clear exit code 4. yes, it should also print to status the list
  of reserved resources currently with their timeframe so that in case something is abandoned it is not completely
  silently left 5. general"
  (1 shared host, no server; 2 a reservation is a record; 3 refuse on conflict, no queue; 4 an end time is required,
  and `itil status` lists the reservations; 5 a general rule, not one special to reservations.)

## 4. Assumptions (the owner may veto)
- Windows are half-open: one reservation may end at 14:00 and the next may start at 14:00.
- There is no longest allowed length for a reservation. A limit could be added later as a trait check.
- The pack does **not** turn exclusive windows on for `change`. Change collisions on the same configuration item
  could use the same rule later, but they would be refused rather than warned about, and that needs its own
  decision.
- Anyone can release or extend any reservation. Who may do it is checked only when the server and its tokens come.
- Any record can be the resource, not only `RES` records (e.g. a service).

## 5. Out
Waiting for a resource or queueing (`--wait`), a server or sharing across machines, notifications when a reservation
ends, repeating reservations, reserving several resources at once, reserving "any free database of this kind",
warnings instead of refusals.
