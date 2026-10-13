use super::*;

fn people_with_adam_and_dba() -> People {
    let mut people = People::default();
    people.add_user(User::new("adam", Some("Adam K"))).unwrap();
    people.add_group(Group::new("dba", None)).unwrap();
    people
}

#[test]
fn a_member_added_to_a_group_is_listed_in_it_and_named_in_the_event() {
    let mut people = people_with_adam_and_dba();

    let event = people.add_member("dba", "adam").unwrap();

    assert_eq!(people.group("dba").unwrap().members, ["adam"]);
    assert_eq!(people.groups_of("adam"), ["dba"]);
    assert_eq!((event.group.as_str(), event.user.as_str()), ("dba", "adam"));
}

#[test]
fn a_key_in_use_is_refused_naming_it() {
    let mut people = people_with_adam_and_dba();

    let user = people.add_user(User::new("adam", None)).unwrap_err();
    let group = people.add_group(Group::new("dba", None)).unwrap_err();

    assert_eq!(user.to_string(), "user \"adam\" already exists");
    assert_eq!(group.to_string(), "group \"dba\" already exists");
}

#[test]
fn a_user_and_a_group_may_share_a_key() {
    let mut people = people_with_adam_and_dba();

    assert_eq!(people.add_group(Group::new("adam", None)), Ok(()));
}

#[test]
fn an_unknown_user_or_group_is_refused_as_a_member_naming_it() {
    let mut people = people_with_adam_and_dba();

    let user = people.add_member("dba", "adma").unwrap_err();
    let group = people.add_member("dbx", "adam").unwrap_err();

    assert_eq!(user.to_string(), "there is no user \"adma\"");
    assert_eq!(group.to_string(), "there is no group \"dbx\"");
    assert!(people.group("dba").unwrap().members.is_empty());
}

#[test]
fn a_member_added_twice_is_refused() {
    let mut people = people_with_adam_and_dba();
    people.add_member("dba", "adam").unwrap();

    let refusal = people.add_member("dba", "adam").unwrap_err();

    assert_eq!(
        refusal.to_string(),
        "user \"adam\" is already a member of group \"dba\""
    );
}

#[test]
fn a_blank_key_is_refused() {
    let mut people = People::default();

    let refusal = people.add_user(User::new("  ", None)).unwrap_err();

    assert_eq!(refusal.to_string(), "a user needs a key that is not blank");
}

#[test]
fn stored_groups_are_checked_again_so_an_unknown_member_is_refused() {
    let mut group = Group::new("dba", None);
    group.members.push("ghost".to_owned());

    let refusal = People::from_stored(vec![User::new("adam", None)], vec![group]).unwrap_err();

    assert_eq!(
        refusal,
        PeopleError::UnknownUser {
            key: "ghost".into()
        }
    );
}

#[test]
fn users_and_groups_read_back_what_was_written_and_refuse_unknown_keys() {
    let mut group = Group::new("dba", Some("Database admins"));
    group.members.push("adam".to_owned());

    let written = serde_json::to_value(&group).unwrap();
    let read: Group = serde_json::from_value(written.clone()).unwrap();
    let mut extra = written;
    extra["password"] = "secret".into();

    assert_eq!(read, group);
    assert!(serde_json::from_value::<Group>(extra).is_err());
    assert!(serde_json::from_str::<User>(r#"{"key": "a", "token": "t"}"#).is_err());
}
