---
covers: [crates/storage/src/**]
reviewed: 2026-11-18
---
# Persisting changes

Storage never validates: each `Database` method loads the library and catalog (re-added through the kernel, so what is
read is checked again, except the write-only rule of plain field names: `add_stored`,
`../../metamodel/fields-and-traits/README.md`; stored JSON with unknown keys is refused), asks the kernel to accept the
change and only then writes the result and its events in **one immediate transaction** (`Database::write`; a
refusal rolls back, so no row, event or taken number is left). Times (`at`) are given by the caller. One exception:
for exclusive windows storage decides when a record is checked and which records it is compared with, and the
kernel decides the overlap (`exclusive-windows.md`).

- Every accepted change appends its event(s) in the same transaction as the change (ADR-006).
- Traits and types: `add_trait` (origin decides base or custom), `edit_trait`, `add_type`, `add_trait_to_type`
  (logs the edited type as `type_edited`; records are not touched), `trait_library`, `type_catalog`.
- Packs: `load_pack(&Pack { traits, types }, at)` adds the traits as base traits (whatever their `origin`), then the
  types, each with its `trait_added` / `type_added` event, in one immediate transaction. The first trait or type
  the kernel refuses (invalid, or its key already present) is named in `PackError::Trait` / `PackError::Type` and
  nothing of the pack is kept. It runs its own transaction: `Database::write` bodies fail only with a
  `StorageError`, which has no variant naming the item. Base traits then refuse `edit_trait` and `remove_trait`
  (`TraitError::BaseTraitsAreFixed`, "base traits are fixed").
- Imports: `import_pack(&Pack, at)` and, with views, `import_pack_with_views(&Pack, &[View], at)`, all or nothing,
  in its own transaction like `load_pack`; see `../../cli/packs/README.md`.
- Links: `add_link`, `remove_link`, `links_of`, `link_events_of`; see `../../metamodel/relations.md`.
- Built-in traits: `builtin_modes`, `set_builtin_mode`; record changes get the stored modes and known names
  (`../builtin.md`).
- Scopes: `scopes`, `add_scope` (`ScopesError`, its own type like `BuiltinModeError`); see
  `../../cli/setup/directory.md`.
- Users and groups: `people`, `add_user`, `add_group`, `add_group_member` (`PeopleChangeError`; `people.rs`).
- Views: `views`, `add_view`, `remove_view` (`ViewsError`; `../query/views.md`). Indexes: `indexes`, `add_index`,
  `remove_index` (`IndexError`; `../indexes.md`). Settings and the dashboard: `settings`, `set_setting`,
  `set_dashboard` (no event). Queries: `query_records` (`../query/README.md`), `related_records`
  (`../../cli/find/related.md`).

A caller that opens a file and loads the pack only when `created_file()` is true never repairs a file whose creating
process stopped before the pack was committed; the CLI avoids it by building the file whole
(`../../cli/packs/new-file.md`).

## Items
| Item | What it covers |
|---|---|
| `records.md` | Creating, changing, moving and listing records; several edits as one change |
| `exclusive-windows.md` | Refusing a record whose exclusive window overlaps an open one: when, the error, the query |
| `removal.md` | Removing a trait and restoring it: the impact, the events, the order that restore relies on |
