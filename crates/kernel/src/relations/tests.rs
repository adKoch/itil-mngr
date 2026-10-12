use super::*;

fn caused_by(source: &str, target: &str) -> Link {
    Link::new(source, RelationKind::CausedBy, target)
}

#[test]
fn every_kind_is_found_by_its_name() {
    for kind in RelationKind::ALL {
        assert_eq!(kind.name().parse::<RelationKind>(), Ok(kind));
    }
}

#[test]
fn an_unknown_kind_is_refused_listing_the_known_ones() {
    let message = "blames".parse::<RelationKind>().unwrap_err().to_string();

    assert!(message.contains("\"blames\""));
    assert!(message.ends_with("caused_by, resolves, depends_on, affects, duplicates, relates_to"));
}

#[test]
fn a_record_cannot_be_linked_to_itself() {
    let refused = caused_by("a", "a").add_to(&[], "t");

    assert_eq!(refused, Err(RelationError::LinkToSelf));
}

#[test]
fn the_same_link_twice_is_refused() {
    let existing = [caused_by("a", "b")];

    let refused = caused_by("a", "b").add_to(&existing, "t");

    assert_eq!(refused, Err(RelationError::AlreadyLinked));
}

#[test]
fn the_same_records_may_be_linked_by_another_kind() {
    let existing = [caused_by("a", "b")];

    let accepted = Link::new("a", RelationKind::RelatesTo, "b").add_to(&existing, "t");

    assert_eq!(accepted.unwrap().kind(), "link_added");
}

#[test]
fn only_an_existing_link_can_be_removed() {
    let existing = [caused_by("a", "b")];

    let reverse = caused_by("b", "a").remove_from(&existing, "t");
    let same = caused_by("a", "b").remove_from(&existing, "t");

    assert_eq!(reverse, Err(RelationError::NotLinked));
    assert_eq!(same.unwrap().kind(), "link_removed");
}

#[test]
fn an_event_round_trips_through_json() {
    let event = caused_by("a", "b").add_to(&[], "t").unwrap();

    let json = serde_json::to_string(&event).unwrap();

    assert!(json.contains("\"event\":\"link_added\""));
    assert_eq!(serde_json::from_str::<LinkEvent>(&json).unwrap(), event);
}
