//! TSK-029 through the binary: `record set` changes title, description and tags, logged, all or nothing.

mod m3_support;

use m3_support::Itil;

fn change(itil: &Itil) {
    itil.ok(&[
        "record", "create", "change", "--title", "Old", "--tag", "old", "--tag", "keep",
    ]);
}

fn history(itil: &Itil) -> String {
    itil.ok(&["--json", "record", "history", "CHG-1"]).stdout
}

#[test]
fn title_description_and_tags_change_and_each_change_is_in_the_history() {
    let itil = Itil::with_pack();
    change(&itil);
    itil.ok(&[
        "record",
        "set",
        "CHG-1",
        "--title",
        "New",
        "--description",
        "Text",
        "--tag",
        "urgent",
        "--untag",
        "old",
    ]);
    let shown = itil.ok_json(&["record", "show", "CHG-1"]);
    let record = &shown["record"];
    assert_eq!(record["title"], "New");
    assert_eq!(record["description"], "Text");
    let mut tags: Vec<&str> = record["tags"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t.as_str().unwrap())
        .collect();
    tags.sort();
    assert_eq!(tags, ["keep", "urgent"]);
    let human = itil.ok(&["record", "history", "CHG-1"]).stdout;
    for needle in [
        "\"Old\" -> \"New\"",
        "\"Text\"",
        "tagged urgent",
        "untagged old",
    ] {
        assert!(human.contains(needle), "{needle}: {human}");
    }
    let json = history(&itil);
    for kind in ["title_changed", "description_changed", "tagged", "untagged"] {
        assert!(json.contains(kind), "{kind}: {json}");
    }
}

#[test]
fn a_blank_title_is_refused_naming_title_and_nothing_changes() {
    let itil = Itil::with_pack();
    change(&itil);
    let before = history(&itil);
    for title in ["", "   "] {
        let run = itil.refused(&[
            "record",
            "set",
            "CHG-1",
            "--title",
            title,
            "--description",
            "x",
        ]);
        assert!(run.stderr.contains("title"), "{}", run.stderr);
    }
    assert_eq!(
        itil.ok_json(&["record", "show", "CHG-1"])["record"]["title"],
        "Old"
    );
    assert_eq!(history(&itil), before);
}

#[test]
fn a_refused_field_change_saves_no_title_and_lists_every_problem() {
    let itil = Itil::with_pack();
    change(&itil);
    let before = history(&itil);
    let run = itil.refused(&[
        "record",
        "set",
        "CHG-1",
        "--title",
        "New",
        "--set",
        "change_type=bogus",
        "--set",
        "nope=1",
    ]);
    assert!(
        run.stderr.contains("change_type") && run.stderr.contains("nope"),
        "{}",
        run.stderr
    );
    let record = itil.ok_json(&["record", "show", "CHG-1"]);
    assert_eq!(record["record"]["title"], "Old");
    assert_eq!(history(&itil), before);
}

#[test]
fn the_changes_read_back_in_a_new_process_and_in_json() {
    let itil = Itil::with_pack();
    change(&itil);
    itil.ok(&[
        "--json",
        "record",
        "set",
        "CHG-1",
        "--title",
        "Kept",
        "--description",
        "D",
        "--untag",
        "old",
    ]);
    let listed = itil.ok_json(&["record", "list"]);
    assert_eq!(listed[0]["title"], "Kept");
    assert_eq!(listed[0]["description"], "D");
    assert_eq!(listed[0]["tags"], serde_json::json!(["keep"]));
    let events = itil.ok_json(&["record", "history", "CHG-1"]);
    let kinds: Vec<&str> = events
        .as_array()
        .unwrap()
        .iter()
        .map(|e| e["kind"].as_str().unwrap())
        .collect();
    assert!(
        kinds.contains(&"title_changed") && kinds.contains(&"untagged"),
        "{kinds:?}"
    );
    let again = itil.ok(&["record", "set", "CHG-1", "--title", "Kept"]);
    assert!(again.stdout.contains("unchanged"), "{}", again.stdout);
}
