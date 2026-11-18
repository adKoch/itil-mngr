//! Local settings in storage: unset at first, read back as written, replaced, and an unknown stored name refused.

mod support;

use rusqlite::Connection;
use storage::{Setting, Settings, StorageError};
use support::*;
use tempfile::TempDir;

#[test]
fn a_new_database_has_no_me() {
    let folder = TempDir::new().unwrap();

    assert_eq!(open(&folder).settings().unwrap(), Settings::default());
}

#[test]
fn me_reads_back_as_written_after_reopening() {
    let folder = TempDir::new().unwrap();
    open(&folder).set_setting(Setting::Me, " Adam K ").unwrap();

    assert_eq!(
        open(&folder).settings().unwrap().me.as_deref(),
        Some(" Adam K ")
    );
}

#[test]
fn setting_me_again_replaces_the_value() {
    let folder = TempDir::new().unwrap();
    let mut database = open(&folder);
    database.set_setting(Setting::Me, "adam").unwrap();
    database.set_setting(Setting::Me, "eve").unwrap();

    assert_eq!(database.settings().unwrap().me.as_deref(), Some("eve"));
}

#[test]
fn a_stored_setting_the_tool_does_not_know_is_refused() {
    let folder = TempDir::new().unwrap();
    let database = open(&folder);
    let raw = Connection::open(folder.path().join("itil.db")).unwrap();
    raw.execute(
        "INSERT INTO settings (name, value) VALUES ('colour', 'red')",
        [],
    )
    .unwrap();

    let refusal = database.settings().unwrap_err();

    assert!(matches!(refusal, StorageError::Json(_)), "{refusal}");
    assert!(refusal.to_string().contains("colour"), "{refusal}");
}

#[test]
fn the_dashboard_reads_back_in_its_order_after_reopening_beside_me() {
    let folder = TempDir::new().unwrap();
    let mut database = open(&folder);
    database.set_setting(Setting::Me, "adam").unwrap();
    database
        .set_dashboard(&["urgent".into(), "mine".into()])
        .unwrap();
    database
        .set_dashboard(&["recent".into(), "mine".into()])
        .unwrap();

    let settings = open(&folder).settings().unwrap();

    let expected = vec!["recent".to_owned(), "mine".to_owned()];
    assert_eq!(settings.dashboard, Some(expected));
    assert_eq!(settings.me.as_deref(), Some("adam"));
}

#[test]
fn the_dashboard_is_not_a_setting_db_set_takes() {
    assert_eq!(Setting::named("dashboard"), None);
}

#[test]
fn settings_are_named_by_their_word() {
    assert_eq!(Setting::named("me"), Some(Setting::Me));
    assert_eq!(Setting::named("you"), None);
}
