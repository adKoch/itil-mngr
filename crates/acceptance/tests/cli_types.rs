//! TSK-011 and the type side of TSK-008 and TSK-016 through the binary: type commands and JSON Schema.

mod cli_support;

use cli_support::{CHANGE, Itil, VENDOR, field, trait_file};

#[test]
fn types_are_added_listed_and_shown() {
    let itil = Itil::with_types();
    let list = itil.ok(&["type", "list"]).stdout;
    assert!(list.contains("change (CHG)"), "{list}");
    let json = itil.ok_json(&["type", "list"]).to_string();
    assert!(json.contains("CHG") && json.contains("change"), "{json}");
    let shown = itil.ok(&["type", "show", "change"]).stdout;
    for needle in [
        "planned_window",
        "change_type",
        "score",
        "assess",
        "new -> assess",
        "authorize",
        "backout_plan",
    ] {
        assert!(shown.contains(needle), "{needle}: {shown}");
    }
    let stored = itil.ok_json(&["type", "show", "change"]);
    assert_eq!(stored["prefix"], "CHG");
    assert!(
        stored["workflow"]["states"].as_array().unwrap().len() == 4,
        "{stored}"
    );
}

#[test]
fn describe_prints_a_json_schema_with_every_field_its_limits_and_the_workflow() {
    let itil = Itil::with_types();
    let schema = itil.ok(&["type", "describe", "change"]).json();
    let props = schema["properties"].as_object().unwrap();
    for name in [
        "planned_start",
        "planned_end",
        "backout_plan",
        "vendor_name",
        "change_type",
        "score",
    ] {
        assert!(props.contains_key(name), "{name}");
        assert!(props[name]["x-itil-kind"].is_string(), "{name}");
    }
    assert_eq!(props.len(), 6);
    assert_eq!(
        props["change_type"]["enum"],
        serde_json::json!(["standard", "normal", "emergency"])
    );
    assert_eq!(props["score"]["minimum"], 1.0);
    assert_eq!(props["score"]["maximum"], 5.0);
    assert!(props["planned_end"]["x-itil-after"] == "planned_start");
    let text = schema.to_string();
    for needle in ["authorize", "backout_plan", "transitions", "required_on"] {
        assert!(text.contains(needle), "{needle}");
    }
    assert!(
        schema["x-itil"]["workflow"]["transitions"]
            .as_array()
            .unwrap()
            .len()
            == 3
    );
    assert_eq!(
        schema["x-itil"]["required_on"]["authorize"],
        serde_json::json!(["backout_plan", "planned_start"])
    );
}

#[test]
fn describe_lists_required_fields() {
    let itil = Itil::new();
    let text = trait_file("req", &field("must", "text", "required = true"));
    let file = itil.file("req.toml", &text);
    itil.ok(&["trait", "add", &file]);
    let ty = "key = \"thing\"\nname = \"Thing\"\nprefix = \"THG\"\ntrait_keys = [\"req\"]\n\
              [workflow]\nstates = [\"a\"]\ntransitions = []\n";
    let ty = itil.file("thing.toml", ty);
    itil.ok(&["type", "add", &ty]);
    let schema = itil.ok(&["type", "describe", "thing"]).json();
    assert_eq!(schema["required"], serde_json::json!(["must"]));
}

#[test]
fn a_type_with_an_unknown_trait_or_an_unknown_key_is_refused_naming_it() {
    let itil = Itil::new();
    let ghost = CHANGE.replace("[\"planned_window\", \"vendor\"]", "[\"ghost\"]");
    let file = itil.file("c.toml", &ghost);
    let run = itil.refused(&["type", "add", &file]);
    assert!(run.stderr.contains("ghost"), "{}", run.stderr);
    let odd = format!("bogus_key = 1\n{CHANGE}");
    let file = itil.file("c2.toml", &odd);
    let run = itil.refused(&["type", "add", &file]);
    assert!(run.stderr.contains("bogus_key"), "{}", run.stderr);
    // an unknown key in a trait file is refused too
    let odd = format!("surprise = 1\n{VENDOR}");
    let file = itil.file("v.toml", &odd);
    let run = itil.refused(&["trait", "add", &file]);
    assert!(run.stderr.contains("surprise"), "{}", run.stderr);
}
