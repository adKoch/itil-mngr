//! Users and groups in storage: kept after reopening, logged as schema events, refused when in use or unknown,
//! and checked as the known names when assignment is enforced.

mod support;

use kernel::{
    BuiltinEdit, BuiltinMode, BuiltinTrait, BuiltinValue, Group, NewRecord, RecordEdit, User,
};
use rusqlite::Connection;
use storage::Database;
use support::*;
use tempfile::TempDir;

fn database_with_adam_in_dba(folder: &TempDir) -> Database {
    let mut database = database_with_change_type(folder);
    database
        .add_user(User::new("adam", Some("Adam K")), T1)
        .unwrap();
    database.add_group(Group::new("dba", None), T1).unwrap();
    database.add_group_member("dba", "adam", T1).unwrap();
    database
}

fn schema_events(folder: &TempDir) -> Vec<(String, String)> {
    let connection = Connection::open(folder.path().join("itil.db")).unwrap();
    let mut statement = connection
        .prepare("SELECT kind, payload FROM events WHERE record_id IS NULL ORDER BY rowid")
        .unwrap();
    let rows = statement
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
        .unwrap();
    rows.map(Result::unwrap).collect()
}

#[test]
fn users_groups_and_members_are_kept_after_reopening() {
    let folder = TempDir::new().unwrap();
    drop(database_with_adam_in_dba(&folder));

    let people = open(&folder).people().unwrap();

    assert_eq!(people.users(), [User::new("adam", Some("Adam K"))]);
    let dba = people.group("dba").unwrap();
    assert_eq!(
        (dba.name.as_deref(), dba.members.as_slice()),
        (None, &["adam".to_owned()][..])
    );
}

#[test]
fn each_addition_is_a_schema_event_in_the_log() {
    let folder = TempDir::new().unwrap();
    drop(database_with_adam_in_dba(&folder));

    let events = schema_events(&folder);
    let people_events: Vec<_> = events.iter().skip(2).collect();

    let kinds: Vec<_> = people_events
        .iter()
        .map(|(kind, _)| kind.as_str())
        .collect();
    assert_eq!(kinds, ["user_added", "group_added", "group_member_added"]);
    assert_eq!(people_events[2].1, r#"{"group":"dba","user":"adam"}"#);
}

#[test]
fn a_refused_addition_keeps_no_row_and_no_event() {
    let folder = TempDir::new().unwrap();
    let mut database = database_with_adam_in_dba(&folder);
    let before = schema_events(&folder).len();

    let user = database.add_user(User::new("adam", None), T2).unwrap_err();
    let group = database.add_group(Group::new("dba", None), T2).unwrap_err();
    let member = database.add_group_member("dba", "adma", T2).unwrap_err();

    assert_eq!(user.to_string(), "user \"adam\" already exists");
    assert_eq!(group.to_string(), "group \"dba\" already exists");
    assert_eq!(member.to_string(), "there is no user \"adma\"");
    assert_eq!(schema_events(&folder).len(), before);
    assert_eq!(database.people().unwrap().users().len(), 1);
}

#[test]
fn with_assignment_enforced_an_unknown_assignee_or_group_is_refused_naming_it() {
    let folder = TempDir::new().unwrap();
    let mut database = database_with_adam_in_dba(&folder);
    database
        .set_builtin_mode(BuiltinTrait::Assignment, BuiltinMode::Enforced, T1)
        .unwrap();
    database
        .create_record("change", NewRecord::new("", 0, "Upgrade"), T1)
        .unwrap();

    let refusal = database
        .change_record(
            "CHG-1",
            vec![
                assign(BuiltinValue::Assignee, "adma"),
                assign(BuiltinValue::Group, "dbx"),
            ],
            T2,
        )
        .unwrap_err()
        .to_string();

    assert!(
        refusal.contains("\"adma\" is not a known user"),
        "{refusal}"
    );
    assert!(
        refusal.contains("\"dbx\" is not a known group"),
        "{refusal}"
    );
}

#[test]
fn with_assignment_enforced_a_known_assignee_and_group_are_kept() {
    let folder = TempDir::new().unwrap();
    let mut database = database_with_adam_in_dba(&folder);
    database
        .set_builtin_mode(BuiltinTrait::Assignment, BuiltinMode::Enforced, T1)
        .unwrap();
    let draft = NewRecord::new("", 0, "Upgrade").with_builtin(BuiltinValue::Assignee, "adam");
    database.create_record("change", draft, T1).unwrap();

    let changed = database.change_record("CHG-1", vec![assign(BuiltinValue::Group, "dba")], T2);

    assert!(changed.is_ok(), "{changed:?}");
}

fn assign(value: BuiltinValue, text: &str) -> RecordEdit {
    RecordEdit::Builtin(BuiltinEdit::set(value, text))
}
