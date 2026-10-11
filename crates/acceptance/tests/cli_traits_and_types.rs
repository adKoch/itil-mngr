//! TSK-008, TSK-010, TSK-011, TSK-016 through the binary: trait and type commands, JSON Schema, refusals.

mod cli_support;

use cli_support::{CHANGE, Itil, PLANNED_WINDOW, VENDOR};

fn trait_file(key: &str, fields: &str) -> String {
    format!("key = \"{key}\"\nname = \"{key}\"\n{fields}")
}

fn field(name: &str, kind: &str, extra: &str) -> String {
    format!("[[fields]]\nname = \"{name}\"\nkind = \"{kind}\"\n{extra}\n")
}

#[test]
fn a_trait_is_added_listed_as_custom_and_shown() {
    let itil = Itil::new();
    let file = itil.file("vendor.toml", VENDOR);
    itil.ok(&["trait", "add", &file]);
    let list = itil.ok(&["trait", "list"]).stdout;
    assert!(list.contains("vendor") && list.contains("custom"), "{list}");
    let json = itil.ok_json(&["trait", "list"]);
    let entry = &json["traits"][0];
    assert_eq!(entry["key"], "vendor");
    assert_eq!(entry["origin"], "custom");
    let shown = itil.ok(&["trait", "show", "vendor"]).stdout;
    assert!(
        shown.contains("vendor_name") && shown.contains("text"),
        "{shown}"
    );
    let stored = itil.ok_json(&["trait", "show", "vendor"]);
    assert_eq!(stored["fields"][0]["name"], "vendor_name");
    assert_eq!(stored["fields"][0]["kind"], "text");
}

#[test]
fn a_declared_check_is_printed_by_trait_show() {
    let itil = Itil::new();
    let file = itil.file("pw.toml", PLANNED_WINDOW);
    itil.ok(&["trait", "add", &file]);
    let shown = itil.ok(&["trait", "show", "planned_window"]).stdout;
    assert!(shown.contains("after planned_start"), "{shown}");
}

#[test]
fn a_trait_field_taking_a_name_in_use_is_refused_naming_field_and_owner() {
    let itil = Itil::new();
    let file = itil.file("vendor.toml", VENDOR);
    itil.ok(&["trait", "add", &file]);
    let dup = itil.file(
        "dup.toml",
        &trait_file("dup", &field("vendor_name", "text", "")),
    );
    let run = itil.refused(&["trait", "add", &dup]);
    assert!(
        run.stderr.contains("vendor_name") && run.stderr.contains("vendor"),
        "{}",
        run.stderr
    );
}

#[test]
fn every_base_record_field_name_is_refused_in_a_trait_and_in_an_edit_and_in_a_type() {
    let itil = Itil::new();
    let file = itil.file("vendor.toml", VENDOR);
    itil.ok(&["trait", "add", &file]);
    for name in [
        "id",
        "key",
        "type",
        "number",
        "title",
        "description",
        "state",
        "created_at",
        "updated_at",
        "tags",
    ] {
        let added = itil.file("t.toml", &trait_file("other", &field(name, "text", "")));
        let run = itil.refused(&["trait", "add", &added]);
        assert!(
            run.stderr.contains(name) && run.stderr.contains("base record"),
            "{name}: {}",
            run.stderr
        );

        let edited = format!("{VENDOR}{}", field(name, "text", ""));
        let edited = itil.file("e.toml", &edited);
        let run = itil.refused(&["trait", "edit", &edited]);
        assert!(
            run.stderr.contains(name) && run.stderr.contains("base record"),
            "{name}: {}",
            run.stderr
        );

        let own = format!(
            "key = \"x\"\nname = \"X\"\nprefix = \"XXX\"\ntrait_keys = []\n[[own_fields]]\nname = \"{name}\"\nkind = \"text\"\n\
             [workflow]\nstates = [\"a\"]\ntransitions = []\n"
        );
        let own = itil.file("x.toml", &own);
        let run = itil.refused(&["type", "add", &own]);
        assert!(
            run.stderr.contains(name) && run.stderr.contains("base record"),
            "{name}: {}",
            run.stderr
        );
    }
}

#[test]
fn an_edit_adding_an_optional_field_is_accepted_but_renaming_or_retyping_is_refused() {
    let itil = Itil::new();
    let file = itil.file("vendor.toml", VENDOR);
    itil.ok(&["trait", "add", &file]);
    let more = itil.file(
        "v2.toml",
        &format!("{VENDOR}{}", field("vendor_note", "text", "")),
    );
    itil.ok(&["trait", "edit", &more]);
    let shown = itil.ok(&["trait", "show", "vendor"]).stdout;
    assert!(shown.contains("vendor_note"), "{shown}");

    let retyped = itil.file(
        "v3.toml",
        &trait_file("vendor", &field("vendor_name", "number", "")),
    );
    itil.refused(&["trait", "edit", &retyped]);
    let renamed = itil.file(
        "v4.toml",
        &trait_file(
            "vendor",
            &(field("vendor_label", "text", "") + &field("vendor_note", "text", "")),
        ),
    );
    let run = itil.refused(&["trait", "edit", &renamed]);
    assert!(run.stderr.contains("vendor_name"), "{}", run.stderr);
    // nothing changed
    let shown = itil.ok(&["trait", "show", "vendor"]).stdout;
    assert!(
        shown.contains("vendor_name") && !shown.contains("vendor_label"),
        "{shown}"
    );
}

#[test]
fn a_non_finite_min_or_max_is_refused_in_traits_edits_and_type_own_fields_but_finite_limits_work() {
    let itil = Itil::new();
    for (extra, what) in [
        ("min = nan", "min"),
        ("max = inf", "max"),
        ("min = -inf", "min"),
    ] {
        let text = trait_file("n", &field("x", "number", extra));
        let file = itil.file("n.toml", &text);
        let run = itil.refused(&["trait", "add", &file]);
        assert!(
            run.stderr.contains("\"x\"")
                && run.stderr.contains(what)
                && run.stderr.contains("finite"),
            "{}",
            run.stderr
        );
    }
    let file = itil.file("vendor.toml", VENDOR);
    itil.ok(&["trait", "add", &file]);
    let edit = itil.file(
        "e.toml",
        &format!("{VENDOR}{}", field("limit", "number", "min = nan")),
    );
    let run = itil.refused(&["trait", "edit", &edit]);
    assert!(
        run.stderr.contains("limit") && run.stderr.contains("finite"),
        "{}",
        run.stderr
    );

    let own = "key = \"x\"\nname = \"X\"\nprefix = \"XXX\"\ntrait_keys = []\n[[own_fields]]\nname = \"n\"\nkind = \"number\"\n\
               min = nan\n[workflow]\nstates = [\"a\"]\ntransitions = []\n";
    let own = itil.file("x.toml", own);
    let run = itil.refused(&["type", "add", &own]);
    assert!(
        run.stderr.contains("\"n\"") && run.stderr.contains("finite"),
        "{}",
        run.stderr
    );

    // finite limits still validate values
    let file = itil.file("pw.toml", PLANNED_WINDOW);
    itil.ok(&["trait", "add", &file]);
    let change = itil.file("change.toml", CHANGE);
    itil.ok(&["type", "add", &change]);
    itil.ok(&[
        "record", "create", "change", "--title", "T", "--set", "score=3",
    ]);
    itil.ok(&[
        "record", "create", "change", "--title", "T", "--set", "score=1",
    ]);
    itil.ok(&[
        "record", "create", "change", "--title", "T", "--set", "score=5",
    ]);
    itil.refused(&[
        "record", "create", "change", "--title", "T", "--set", "score=6",
    ]);
    itil.refused(&[
        "record", "create", "change", "--title", "T", "--set", "score=0",
    ]);
}

#[test]
fn removal_shows_its_impact_first_and_changes_nothing_until_yes() {
    let itil = Itil::with_types();
    itil.ok(&[
        "record",
        "create",
        "change",
        "--title",
        "A",
        "--set",
        "vendor_name=Acme",
    ]);
    itil.ok(&["record", "create", "change", "--title", "B"]);
    let preview = itil.ok(&["trait", "remove", "vendor"]).stdout;
    assert!(
        preview.contains("change") && preview.contains("vendor_name"),
        "{preview}"
    );
    assert!(preview.contains("--yes"), "{preview}");
    let json = itil.ok_json(&["trait", "remove", "vendor"]);
    assert_eq!(json["removed"], false);
    assert_eq!(json["types"][0], "change");
    assert_eq!(json["records_holding_values"][0]["records"], 1);
    // still there
    assert!(itil.ok(&["trait", "list"]).stdout.contains("vendor"));
    assert!(
        itil.ok(&["record", "show", "CHG-1"])
            .stdout
            .contains("Acme")
    );

    itil.ok(&["trait", "remove", "vendor", "--yes"]);
    assert!(!itil.ok(&["trait", "list"]).stdout.contains("vendor"));
    let record = itil.ok(&["record", "show", "CHG-1"]).stdout;
    assert!(
        !record.contains("Acme") && !record.contains("vendor_name"),
        "{record}"
    );
    let shown = itil.ok(&["type", "show", "change"]).stdout;
    assert!(!shown.contains("vendor"), "{shown}");
}

#[test]
fn removing_a_trait_that_a_required_on_rule_uses_shows_the_rule_in_the_impact() {
    let itil = Itil::with_types();
    let json = itil.ok_json(&["trait", "remove", "planned_window"]);
    let rules = json["rules"].to_string();
    assert!(
        rules.contains("backout_plan") && rules.contains("authorize"),
        "{rules}"
    );
}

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
