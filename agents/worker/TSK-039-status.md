# TSK-039 status (worker)

- Complete, submitted for review (round 0): default views, `itil status`, `itil status set <view>...` (dashboard in
  the settings table via `Database::set_dashboard`, not a `Setting`), views tests rekeyed, wiki updated.
- db/settings.rs needed no change: the dashboard is not a `Setting` variant.
