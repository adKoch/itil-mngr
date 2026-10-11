//! TSK-007 through the binary: opaque ids, reading by key or id, events that refer to the id.

mod cli_support;

use cli_support::{Itil, change};

const START: &str = "planned_start=2026-11-01T09:00Z";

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
