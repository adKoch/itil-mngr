//! TSK-049/057: the exclusive-window rule in trait files, and traits stored by older releases.

mod v03_support;

#[allow(unused_imports)]
use v03_support::*;

#[test]
fn a_trait_file_with_the_rule_is_shown_in_words_and_in_json() {
    let itil = with_slots();
    let shown = itil.ok(&["trait", "show", "slot"]).stdout;
    assert!(
        shown.contains("exclusive") && shown.contains("resource") && shown.contains("overlap"),
        "{shown}"
    );
    let json = itil.ok_json(&["trait", "show", "slot"]);
    assert_eq!(
        json["exclusive"],
        serde_json::json!({"on": ["resource"], "start": "starts", "end": "ends"})
    );
}

fn refused_naming(itil: &Itil, text: &str, field: &str) {
    let file = itil.file("rule.toml", text);
    let run = itil.refused(&["trait", "add", &file]);
    assert!(
        run.stderr.contains("exclusive") && run.stderr.contains(field),
        "{}",
        run.stderr
    );
}

#[test]
fn a_rule_that_cannot_work_is_refused_naming_rule_and_field() {
    let itil = Itil::empty();
    refused_naming(
        &itil,
        &SLOT.replace("on = [\"resource\"]", "on = [\"ghost\"]"),
        "ghost",
    );
    refused_naming(
        &itil,
        &SLOT.replace("start = \"starts\"", "start = \"resource\""),
        "resource",
    );
    let file = itil.file(
        "u.toml",
        &SLOT.replace("[exclusive]", "[exclusive]\nbogus = 1"),
    );
    itil.refused(&["trait", "add", &file]);
}

#[test]
fn a_trait_file_without_the_rule_is_accepted_as_before() {
    let itil = Itil::empty();
    let text = "key = \"plain\"\nname = \"Plain\"\n[[fields]]\nname = \"x\"\nkind = \"text\"\n";
    itil.ok(&["trait", "add", &itil.file("p.toml", text)]);
    assert!(
        itil.ok_json(&["trait", "show", "plain"])
            .get("exclusive")
            .is_none()
    );
}

#[test]
fn traits_stored_by_an_older_release_load_with_no_rule() {
    let itil = Itil::from_v01();
    let list = itil.ok_json(&["trait", "list"]);
    for entry in list["traits"].as_array().unwrap() {
        let key = entry["key"].as_str().unwrap();
        let shown = itil.ok_json(&["trait", "show", key]);
        assert!(shown.get("exclusive").is_none(), "{key}: {shown}");
    }
}
