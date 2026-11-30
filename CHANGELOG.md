# Changelog

Every released version of `itil`: what it added, changed and fixed, and the important decisions and trade-offs
accepted with it. The form follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow
[Semantic Versioning](https://semver.org/).

## [0.3.1] - 2026-11-30

Release distribution: every version can be downloaded from GitHub. `itil` itself behaves as in 0.3.0.

### Added
- Static Linux binaries of `itil` for x86_64 and aarch64 that run without Nix, as
  `itil-<version>-<arch>-linux.tar.gz` with a `SHA256SUMS` file (`sha256sum -c SHA256SUMS` checks them).
- Each version is published as a GitHub release when its `v*` tag is pushed, with this changelog's section as its
  notes; release candidates (`v<x.y.z>-rc.<n>`) are pre-releases.
- `scripts/release.sh <tag>` prepares the same archives and notes locally, and `--publish` publishes them.
- This changelog, with the notes of 0.1.0, 0.2.0 and 0.3.0.

### Decisions and trade-offs
- The repository stays private: only people with access can download. Binaries are not signed; checksums only.
- Linux only (x86_64 and aarch64); macOS, Windows and distribution packages are not built.
- A release is published only after the tag's own checks pass, and only if this changelog has a section for its
  version and the binary reports that version.
- Versions before 0.3.1 are built with the 0.3.1 build recipe from their own tagged source.
- An older version published later is never marked GitHub's "latest" release.
- The aarch64 build compiles a cross toolchain on every CI run (no build cache yet), so a release takes longer.

## [0.3.0] - 2026-11-19

Resource reservation, and times for people.

### Added
- `itil reserve`, `itil release` and `itil extend` reserve shared resources for a time window
  (`itil reserve RES-1 --for 2h --purpose "load test"` prints the reservation key, e.g. `RSV-1`).
- New databases have the types resource (`RES`) and reservation (`RSV`), and a "reserved" view in `itil status`.
- A conflict exits with code 3 and names who holds the resource and until when; with `--json`, stderr has a
  `conflicts` list (key, holder, start, end, trait, on).
- Traits can declare an exclusive time window: no two open records with the same key may overlap. Pack files and
  trait files declare it (`[exclusive]` with `on`, `start`, `end`); `itil trait show` prints it as a sentence.
- Times can be typed as `now`, `+2h`, `-30m`, `today 14:00`, `tomorrow`, ISO 8601 or `18.11.2026 14:30` wherever a
  time is entered (`--set`, `--due`, `--due-before`, `--where`), read in local time.
- `itil status` shows each reservation's resource, holder and window; views can name up to 10 text columns for it.
- `--utc` (or `ITIL_UTC=1`) prints times in UTC.

### Changed
- Times print as `18.11.2026 14:30` in local time: seconds only when not zero, the date alone at midnight. Conflicts,
  `record show`, `record history` and `itil status` use this form. Stored values and `--json` stay RFC 3339 UTC.
- An unreadable typed time is refused with exit code 1, naming the field, the value and the forms that are read.

### Decisions and trade-offs
- Exclusive windows are a general trait rule, not code special to reservations. Windows are half-open (one may end
  at 14:00 and the next start at 14:00), and only records in a new or active state count. The check and the write
  are one transaction, so two processes cannot both get a resource.
- A reservation whose end has passed no longer blocks anything, without a background process. `itil release` sets
  the end and marks it done; one not yet started keeps its window and is only marked done.
- A rule added to a trait later does not re-check stored records; `itil trait edit` cannot change a stored rule.
- Exit code 3 means a conflict for every command (`record create`, `set`, `move`, `reserve`, `extend`). The holder
  named is the rule trait's user field, else the record's assignee.
- In the hour repeated when clocks go back, a printed time carries its offset (`25.10.2026 02:30 +01:00`). A typed
  year must have four digits; `20.11.26` is refused.
- `ITIL_NOW` fixes the "now" typed times are read against (for tests); the local zone comes from `TZ`, then
  `/etc/localtime`, then UTC.
- Existing databases get the new types through `itil pack import`; the index on `resource` comes only with new
  databases (`itil index add resource` adds it). Resources show in the "stale" view after 14 days without change.
- `itil reserve` checks the resource exists; `itil record create reservation` does not. A blank holder is accepted.
- The HTTP server, tokens and scope enforcement moved to a later version.

## [0.2.0] - 2026-11-18

Find and focus: the records that matter, without fetching everything.

### Added
- `itil record list` gains `--where`, `--category`, `--tag`, `--assignee`, `--scope`, `--due-before`, `--text`,
  `--sort` and `--limit`; filters run in the database.
- Workflow states have categories: new, active, waiting, done, cancelled.
- Built-in traits scope, assignment and due, each off or on, and assignment and due also enforced
  (`itil builtin list|set`), set on records with `--scope`, `--assignee`, `--group` and `--due`.
- `itil scope add|list`, `itil user add|list|show` and `itil group add|list|show|add-member`; enforced assignment
  checks assignees and groups against them.
- `ITIL_USER` or `itil db set me` tell the tool who you are.
- Saved views: `itil view list|show|add|remove` and `itil record list --view`. Views can say "within the last 24
  hours", "before now" and "my groups", and pack files carry them.
- `itil status` shows your work and what is urgent or in flight; `itil status set <view>...` chooses its views.
- `itil record related` finds open records to link: those sharing a service, configuration item or scope.
- `itil index add|list|remove` keep chosen fields fast.
- `itil type edit --add-trait` extends an existing type, pack types included.
- 0.1 databases keep their assignees when built-in assignment is turned on.

### Changed
- New field names must be lowercase letters, digits and underscores.
- `itil record list` without `--sort` lists in key order (`CHG-1`, `INC-1`, `INC-2`); 0.1 grouped by type.

### Decisions and trade-offs
- Built-in traits have their logic in code and their values in indexed columns. New pack databases have assignment
  and due on; a 0.1 database keeps everything off until you turn a trait on. Turning assignment on moves the old
  `assignment` trait's values in one logged step that can be restored.
- A scope must name a known scope whenever scope is on. Assignees and groups are checked only when enforced.
- Turning a trait to enforced does not re-check stored values; only later changes are checked.
- Built-in values a record holds still count in searches when the trait is off: off stops setting and checking
  them, not reading them.
- Every query has limits: 100 conditions, 100 each of types, states, categories and tags, 10 sort keys, 1,000 title
  characters. A view over a limit is refused when added.
- Default views: stale = open and not updated in 14 days; coming up = a planned window starting within 7 days;
  my group's queue = open, of my groups, unassigned; urgent = priority ≤ 2 or impact 1; open = new, active, waiting.
- Pack categories: `resolved`, `fulfilled` and `deployed` count as done. A 0.1 database keeps categories derived
  from its workflows.
- Index changes are not logged; the "watching" view was dropped, because events record no actor.

## [0.1.0] - 2026-10-12

The first release: a local ITSM tool with records of any type, types built from traits, and the ITIL defaults.

### Added
- An installable `itil` binary (`nix build`, then `./result/bin/itil`) over a local SQLite database, found and
  migrated automatically and safe for several processes at once; `--db` chooses the file.
- `--json` on every command, for scripts and agents; errors with clear exit codes.
- New databases start with the ITIL pack: six base traits and the types incident, problem, change, service request,
  release and task; `itil db init --empty` for a bare one.
- `itil trait list|show|add|edit|remove` manage the trait library; `itil trait restore` undoes a removal, values
  included.
- `itil type list|show|add|describe`; `itil type describe` prints a JSON Schema for scripts and agents.
- `itil record create|show|set|move|list|history` do the daily work. Fields are checked by kind and declared rules,
  workflows require fields per state, and every problem is reported at once.
- `itil record set` changes several fields at once, all or nothing, and a record's title, description and tags
  (`--title`, `--description`, `--tag`, `--untag`).
- `itil link add|remove|list` connect records with named relations.
- Every change is logged; `itil record history` shows it with times, old and new values.
- Records carry a permanent unique id beside their readable key (`INC-1`).
- `itil pack export|import` move traits and types between databases as TOML.
- `importers/markdown-records` imports Markdown records with front matter through the `itil` CLI: loose
  front-matter lines, a title fallback, and status carried over as state.

### Fixed
- `itil record history` shows link adds and removes on the source record (DEF-001).

### Decisions and trade-offs
- Rust, SQLite compiled in, CLI-first, local only. Records have a UUID v7 id next to the key, so a later sync needs
  no rewrite.
- Traits and types are data in the database. Base traits are fixed and field names unique. Removing a trait clears
  its values but keeps them in the log, and `itil trait restore` brings them back.
- New databases get the pack built under a draft name and published whole, so an interrupted first command leaves
  no half-made file.
- All or nothing: every change is checked once and saved in one transaction.
- Records hold each tag once; blank titles and tags are refused.
- Pack choices: every type can be `cancelled` before its last state; incidents can go on hold, be resolved directly
  and be reopened; a change needs `backout_plan` from authorize to implement; impact, urgency and priority are 1–4
  and priority is not calculated; `resolution_code` is free text; service requests have no resolution fields.
- The importer is its own program, talking to the tool only through `itil --json`; a changed file is not
  re-imported.

[0.3.1]: https://github.com/adKoch/itil-mngr/releases/tag/v0.3.1
[0.3.0]: https://github.com/adKoch/itil-mngr/releases/tag/v0.3.0
[0.2.0]: https://github.com/adKoch/itil-mngr/releases/tag/v0.2.0
[0.1.0]: https://github.com/adKoch/itil-mngr/releases/tag/v0.1.0
