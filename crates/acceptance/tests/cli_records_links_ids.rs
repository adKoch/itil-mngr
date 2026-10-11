//! TSK-007, TSK-012, TSK-013 through the binary: ids, records, workflow moves, listing, history, links.

mod cli_support;

use cli_support::Itil;
use kernel::LinkEvent;
use storage::Database;

const START: &str = "planned_start=2026-11-01T09:00Z";
const END_EARLY: &str = "planned_end=2026-10-30T09:00Z";

fn change(itil: &Itil, title: &str) {
    itil.ok(&[
        "record",
        "create",
        "change",
        "--title",
        title,
        "--set",
        "change_type=normal",
    ]);
}

fn is_uuid_v7(text: &str) -> bool {
    let parts: Vec<&str> = text.split('-').collect();
    let sizes: Vec<usize> = parts.iter().map(|p| p.len()).collect();
    sizes == [8, 4, 4, 4, 12]
        && text.chars().all(|c| c == '-' || c.is_ascii_hexdigit())
        && parts[2].starts_with('7')
        && "89abAB".contains(parts[3].chars().next().unwrap())
}

#[test]
fn a_new_record_has_a_uuid_v7_id_and_the_key_chg_1_and_both_read_back() {
    let itil = Itil::with_types();
    assert_eq!(
        itil.ok(&["record", "create", "change", "--title", "Upgrade DB"])
            .stdout
            .trim(),
        "CHG-1"
    );
    let created = itil.ok_json(&[
        "record",
        "create",
        "change",
        "--title",
        "Two",
        "--set",
        "change_type=normal",
    ]);
    assert_eq!(created["key"], "CHG-2");
    let id = created["id"].as_str().unwrap();
    assert!(is_uuid_v7(id), "{id}");
    assert_eq!(created["record"]["id"], id);
    assert_eq!(created["record"]["key"], "CHG-2");
    // each command is a new process: the reads below come from the reopened file
    let by_key = itil.ok_json(&["record", "show", "CHG-2"]);
    assert_eq!(by_key["id"], id);
    let first = itil.ok_json(&["record", "show", "CHG-1"]);
    assert!(is_uuid_v7(first["id"].as_str().unwrap()));
    assert_ne!(first["id"], by_key["id"]);
}

#[test]
fn a_record_is_found_by_key_or_by_id_and_unknown_ones_are_refused_naming_them() {
    let itil = Itil::with_types();
    change(&itil, "A");
    let by_key = itil.ok_json(&["record", "show", "CHG-1"]);
    let id = by_key["id"].as_str().unwrap().to_owned();
    assert_eq!(itil.ok_json(&["record", "show", &id]), by_key);
    let run = itil.refused(&["record", "show", "CHG-99"]);
    assert!(run.stderr.contains("CHG-99"), "{}", run.stderr);
    let unknown_id = "01a12bdf-0c76-75b1-b94f-2467e0927857";
    let run = itil.refused(&["record", "show", unknown_id]);
    assert!(run.stderr.contains(unknown_id), "{}", run.stderr);
    // other commands accept the id too
    itil.ok(&["record", "move", &id, "assess"]);
    assert!(
        itil.ok(&["record", "show", "CHG-1"])
            .stdout
            .contains("state: assess")
    );
}

#[test]
fn events_refer_to_the_id_and_history_by_key_or_id_is_the_same_three() {
    let itil = Itil::with_types();
    change(&itil, "A");
    itil.ok(&["record", "set", "CHG-1", "--set", START]);
    itil.ok(&["record", "move", "CHG-1", "assess"]);
    let id = itil.ok_json(&["record", "show", "CHG-1"])["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let by_key = itil.ok_json(&["record", "history", "CHG-1"]);
    let by_id = itil.ok_json(&["record", "history", &id]);
    assert_eq!(by_key, by_id);
    let events = by_key.as_array().unwrap();
    let kinds: Vec<&str> = events.iter().map(|e| e["kind"].as_str().unwrap()).collect();
    assert_eq!(kinds, ["created", "field_changed", "moved"]);
    assert_eq!(events[0]["event"]["record"]["id"], id.as_str());
    assert_eq!(events[1]["event"]["id"], id.as_str());
    assert_eq!(events[2]["event"]["id"], id.as_str());
    // old and new values, and times in order
    assert_eq!(events[1]["event"]["field"], "planned_start");
    assert_eq!(events[1]["event"]["from"], serde_json::Value::Null);
    assert_eq!(events[2]["event"]["from"], "new");
    assert_eq!(events[2]["event"]["to"], "assess");
    let times: Vec<&str> = events.iter().map(|e| e["at"].as_str().unwrap()).collect();
    assert!(times.windows(2).all(|w| w[0] <= w[1]), "{times:?}");
    let text = itil.ok(&["record", "history", "CHG-1"]).stdout;
    assert_eq!(text.lines().count(), 3, "{text}");
    assert!(text.contains("new -> assess"), "{text}");
}

#[test]
fn a_field_change_that_breaks_a_check_is_refused_with_every_problem_and_the_record_stays_as_it_was()
{
    let itil = Itil::with_types();
    change(&itil, "A");
    itil.ok(&["record", "set", "CHG-1", "--set", START]);
    let before = itil.ok_json(&["record", "show", "CHG-1"]);
    let run = itil.refused(&["record", "set", "CHG-1", "--set", END_EARLY]);
    assert!(run.stderr.contains("planned_end"), "{}", run.stderr);
    assert_eq!(itil.ok_json(&["record", "show", "CHG-1"]), before);
    assert_eq!(
        itil.ok_json(&["record", "history", "CHG-1"])
            .as_array()
            .unwrap()
            .len(),
        2
    );
    // a valid change is saved
    itil.ok(&[
        "record",
        "set",
        "CHG-1",
        "--set",
        "planned_end=2026-11-02T09:00Z",
    ]);
    assert!(
        itil.ok(&["record", "show", "CHG-1"])
            .stdout
            .contains("2026-11-02T09:00Z")
    );
    // an invalid value by kind
    itil.refused(&["record", "set", "CHG-1", "--set", "change_type=bogus"]);
    itil.refused(&["record", "set", "CHG-1", "--set", "nosuchfield=1"]);
}

#[test]
fn a_move_without_the_required_fields_is_refused_naming_them_and_saved_with_them() {
    let itil = Itil::with_types();
    change(&itil, "A");
    itil.ok(&["record", "move", "CHG-1", "assess"]);
    let run = itil.refused(&["record", "move", "CHG-1", "authorize"]);
    assert!(run.stderr.contains("backout_plan"), "{}", run.stderr);
    assert!(
        itil.ok(&["record", "show", "CHG-1"])
            .stdout
            .contains("state: assess")
    );
    itil.ok(&["record", "set", "CHG-1", "--set", "backout_plan=roll back"]);
    itil.ok(&["record", "set", "CHG-1", "--set", START]);
    itil.ok(&["record", "move", "CHG-1", "authorize"]);
    assert!(
        itil.ok(&["record", "show", "CHG-1"])
            .stdout
            .contains("state: authorize")
    );
    // a move the workflow does not allow
    itil.refused(&["record", "move", "CHG-1", "new"]);
}

#[test]
fn records_are_listed_with_type_state_and_trait_filters_and_json_gives_the_same() {
    let itil = Itil::with_types();
    change(&itil, "A");
    change(&itil, "B");
    itil.ok(&["record", "create", "incident", "--title", "I"]);
    itil.ok(&["record", "move", "CHG-2", "assess"]);
    let keys = |args: &[&str]| -> Vec<String> {
        let mut all = vec!["--json", "record", "list"];
        all.extend_from_slice(args);
        let json = itil.ok(&all).json();
        json.as_array()
            .expect("a JSON array")
            .iter()
            .map(|r| r["key"].as_str().unwrap().to_owned())
            .collect()
    };
    assert_eq!(keys(&["--type", "change", "--state", "assess"]), ["CHG-2"]);
    assert_eq!(keys(&["--type", "change"]), ["CHG-1", "CHG-2"]);
    assert_eq!(keys(&["--trait", "planned_window"]), ["CHG-1", "CHG-2"]);
    assert_eq!(keys(&["--type", "incident"]), ["INC-1"]);
    assert_eq!(keys(&["--state", "new"]), ["CHG-1", "INC-1"]);
    assert_eq!(keys(&["--trait", "vendor", "--state", "assess"]), ["CHG-2"]);
    let text = itil
        .ok(&["record", "list", "--type", "change", "--state", "assess"])
        .stdout;
    assert!(
        text.contains("CHG-2") && !text.contains("CHG-1") && !text.contains("INC-1"),
        "{text}"
    );
}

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
