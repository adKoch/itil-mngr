//! TSK-013 through the binary: links, their refusals, their storage and their events.

mod cli_support;

use cli_support::{Itil, change};
use kernel::LinkEvent;
use storage::Database;

#[test]
fn two_links_show_as_outgoing_and_incoming_and_only_known_kinds_and_good_links_are_accepted() {
    let itil = Itil::with_types();
    change(&itil, "A");
    itil.ok(&["record", "create", "incident", "--title", "I"]);
    itil.ok(&["link", "add", "INC-1", "caused_by", "CHG-1"]);
    let out = itil.ok(&["link", "list", "INC-1"]).stdout;
    assert!(out.contains("outgoing:\n  caused_by CHG-1"), "{out}");
    let inc = itil.ok(&["link", "list", "CHG-1"]).stdout;
    assert!(inc.contains("incoming:\n  caused_by INC-1"), "{inc}");
    let json = itil.ok_json(&["link", "list", "INC-1"]);
    assert_eq!(json["outgoing"][0]["key"], "CHG-1");
    assert_eq!(json["outgoing"][0]["kind"], "caused_by");
    let json = itil.ok_json(&["link", "list", "CHG-1"]);
    assert_eq!(json["incoming"][0]["key"], "INC-1");

    let run = itil.refused(&["link", "add", "INC-1", "blames", "CHG-1"]);
    for kind in [
        "caused_by",
        "resolves",
        "depends_on",
        "affects",
        "duplicates",
        "relates_to",
    ] {
        assert!(run.stderr.contains(kind), "{kind}: {}", run.stderr);
    }
    itil.refused(&["link", "add", "INC-1", "caused_by", "CHG-99"]);
    itil.refused(&["link", "add", "INC-1", "relates_to", "INC-1"]);
    itil.refused(&["link", "add", "INC-1", "caused_by", "CHG-1"]);
    itil.refused(&["link", "remove", "INC-1", "resolves", "CHG-1"]);
    // none of the refusals changed anything
    assert_eq!(
        itil.ok_json(&["link", "list", "INC-1"])["outgoing"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
}

#[test]
fn links_can_name_records_by_id_and_removal_clears_both_sides() {
    let itil = Itil::with_types();
    change(&itil, "A");
    itil.ok(&["record", "create", "incident", "--title", "I"]);
    let inc_id = itil.ok_json(&["record", "show", "INC-1"])["id"]
        .as_str()
        .unwrap()
        .to_owned();
    itil.ok(&["link", "add", &inc_id, "caused_by", "CHG-1"]);
    itil.ok(&["link", "remove", "INC-1", "caused_by", "CHG-1"]);
    for key in ["INC-1", "CHG-1"] {
        let json = itil.ok_json(&["link", "list", key]);
        assert!(json["outgoing"].as_array().unwrap().is_empty());
        assert!(json["incoming"].as_array().unwrap().is_empty());
    }
}

#[test]
fn links_are_kept_refer_to_ids_and_each_add_and_remove_is_an_event_of_the_source() {
    let itil = Itil::with_types();
    change(&itil, "A");
    change(&itil, "B");
    itil.ok(&["record", "create", "incident", "--title", "I"]);
    itil.ok(&["link", "add", "INC-1", "caused_by", "CHG-1"]);
    itil.ok(&["link", "add", "INC-1", "relates_to", "CHG-2"]);
    itil.ok(&["link", "remove", "INC-1", "caused_by", "CHG-1"]);
    let id_of = |key: &str| {
        itil.ok_json(&["record", "show", key])["id"]
            .as_str()
            .unwrap()
            .to_owned()
    };
    let (inc, chg1, chg2) = (id_of("INC-1"), id_of("CHG-1"), id_of("CHG-2"));

    let database = Database::open(&itil.db).unwrap();
    let events = database.link_events_of("INC-1").unwrap();
    let described: Vec<(&str, String, String)> = events
        .iter()
        .map(|e| match e {
            LinkEvent::LinkAdded { id, target, .. } => ("added", id.clone(), target.clone()),
            LinkEvent::LinkRemoved { id, target, .. } => ("removed", id.clone(), target.clone()),
        })
        .collect();
    assert_eq!(
        described,
        [
            ("added", inc.clone(), chg1.clone()),
            ("added", inc.clone(), chg2.clone()),
            ("removed", inc.clone(), chg1)
        ]
    );
    assert!(
        database.link_events_of("CHG-2").unwrap().is_empty(),
        "events belong to the source record only"
    );
    let links = database.links_of("INC-1").unwrap();
    assert_eq!(links.outgoing.len(), 1);
    assert_eq!(links.outgoing[0].id, chg2);
    // the source record's history shows each link add and remove (DEF-001)
    let history = itil.ok_json(&["record", "history", "INC-1"]);
    let kinds: Vec<&str> = history
        .as_array()
        .unwrap()
        .iter()
        .map(|event| event["kind"].as_str().unwrap())
        .collect();
    assert_eq!(
        kinds,
        ["created", "link_added", "link_added", "link_removed"]
    );
}
