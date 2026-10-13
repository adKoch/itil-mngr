# Probing views that resolve at run time (TSK-047)

- `Views::add` resolves with stand-ins (user `me`, one group `group`, the Unix epoch) before `plan`; bounds are
  checked after resolving, so a view can pass on add and be refused at run time when `my_groups` spreads into more
  alternatives than the stand-in's one (a user in many groups), or when a large forward offset leaves jiff's range
  from the real now but not from 1970.
- Probes that took one `itil` database: `{ now = "1w" }` accepted; `-2y`, an extra key, `eq` with `now`, `now` on a
  number field, and an object without `now` are each refused on add naming the view.
- `my_groups` with me unknown or in no group lists nothing (`limit: 0`), exit 0; with me unset it is refused (exit 1).
- The binary has no clock override (context.rs `now()` reads the clock): binary tests write times relative to
  `Timestamp::now()`; time given only in kernel tests.
