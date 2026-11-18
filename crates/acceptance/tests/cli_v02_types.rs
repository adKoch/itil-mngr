//! REQ-002 state categories, type editing and field names: TSK-030, 041, 046 through the binary.

mod v02_support;

use v02_support::Itil;

const CAB: &str = "key = \"cab_approval\"\nname = \"CAB\"\n[[fields]]\nname = \"cab_decision\"\nkind = \"enum\"\nvalues = [\"approved\", \"rejected\"]\n";

fn type_file(states: &str, categories: &str) -> String {
    format!(
        "key = \"widget\"\nname = \"Widget\"\nprefix = \"WDG\"\ntrait_keys = []\n[workflow]\nstates = {states}\ntransitions = [{{ from = \"a\", to = \"b\" }}]\n[workflow.categories]\n{categories}\n"
    )
}

#[test]
fn a_type_declares_categories_and_shows_them() {
    let itil = Itil::empty();
    let file = itil.file(
        "w.toml",
        &type_file("[\"a\", \"b\"]", "a = \"new\"\nb = \"waiting\""),
    );
    itil.ok(&["type", "add", &file]);
    let show = itil.ok(&["type", "show", "widget"]).stdout;
    assert!(
        show.contains("a (new)") && show.contains("b (waiting)"),
        "{show}"
    );
    let described = itil.ok_json(&["type", "describe", "widget"]);
    assert_eq!(
        described["x-itil"]["workflow"]["categories"]["b"],
        "waiting"
    );
}

#[test]
fn a_state_without_or_with_an_unknown_category_is_refused_naming_the_state() {
    let itil = Itil::empty();
    let missing = itil.file("m.toml", &type_file("[\"a\", \"b\"]", "a = \"new\""));
    let run = itil.refused(&["type", "add", &missing]);
    assert!(run.stderr.contains("b"), "{}", run.stderr);
    let unknown = itil.file(
        "u.toml",
        &type_file("[\"a\", \"b\"]", "a = \"new\"\nb = \"sleeping\""),
    );
    let run = itil.refused(&["type", "add", &unknown]);
    assert!(
        run.stderr.contains("sleeping") || run.stderr.contains("b"),
        "{}",
        run.stderr
    );
    assert!(!itil.ok(&["type", "list"]).stdout.contains("widget"));
}

#[test]
fn the_pack_types_have_the_categories_their_meaning_gives() {
    let itil = Itil::with_pack();
    let cat = |ty: &str, state: &str| -> String {
        itil.ok_json(&["type", "show", ty])["workflow"]["categories"][state]
            .as_str()
            .unwrap_or_else(|| panic!("{ty} {state}"))
            .to_string()
    };
    assert_eq!(cat("change", "implement"), "active");
    assert_eq!(cat("change", "new"), "new");
    assert_eq!(cat("incident", "on_hold"), "waiting");
    assert_eq!(cat("incident", "closed"), "done");
    assert_eq!(cat("incident", "cancelled"), "cancelled");
    assert_eq!(cat("problem", "root_cause"), "active");
    assert_eq!(cat("service_request", "fulfilled"), "done");
    assert_eq!(cat("release", "planned"), "new");
    assert_eq!(cat("release", "deployed"), "done");
    assert_eq!(cat("task", "in_progress"), "active");
    assert_eq!(cat("task", "done"), "done");
    for ty in [
        "incident",
        "problem",
        "change",
        "service_request",
        "release",
        "task",
    ] {
        let json = itil.ok_json(&["type", "show", ty]);
        let states = json["workflow"]["states"].as_array().unwrap().len();
        assert_eq!(
            json["workflow"]["categories"].as_object().unwrap().len(),
            states,
            "{ty}"
        );
    }
}

#[test]
fn a_trait_is_added_to_a_pack_type_with_records_and_kept() {
    let itil = Itil::with_pack();
    let file = itil.file("cab.toml", CAB);
    itil.ok(&["trait", "add", &file]);
    let before = itil.create("change", "old", &["--set", "change_type=normal"]);
    itil.ok(&["type", "edit", "change", "--add-trait", "cab_approval"]);
    assert!(
        itil.ok(&["type", "show", "change"])
            .stdout
            .contains("cab_approval")
    );
    let described = itil.ok_json(&["type", "describe", "change"]);
    assert!(
        described["properties"]["cab_decision"].is_object(),
        "{described}"
    );
    itil.ok(&["record", "set", &before, "--title", "still valid"]);
    itil.ok(&["record", "set", &before, "--set", "cab_decision=approved"]);
    itil.create(
        "change",
        "new",
        &[
            "--set",
            "change_type=normal",
            "--set",
            "cab_decision=rejected",
        ],
    );
    assert!(
        itil.event_kinds().iter().any(|k| k.contains("type")),
        "{:?}",
        itil.event_kinds()
    );
    // refusals change nothing
    let events = itil.event_kinds().len();
    for (args, needle) in [
        (
            vec!["type", "edit", "change", "--add-trait", "cab_approval"],
            "cab_approval",
        ),
        (
            vec!["type", "edit", "change", "--add-trait", "nope"],
            "nope",
        ),
    ] {
        let run = itil.refused(&args);
        assert!(run.stderr.contains(needle), "{}", run.stderr);
    }
    assert_eq!(itil.event_kinds().len(), events);
}

#[test]
fn a_trait_whose_field_clashes_with_a_type_field_is_refused() {
    let itil = Itil::with_pack();
    // change has the own field change_type; a trait with the same field name is refused when the trait is added
    // or when it is put on the type, and in both cases nothing is stored
    let file = itil.file(
        "clash.toml",
        "key = \"clash\"\nname = \"Clash\"\n[[fields]]\nname = \"change_type\"\nkind = \"text\"\n",
    );
    let added = itil.run(&["trait", "add", &file]);
    if added.code == 0 {
        let run = itil.refused(&["type", "edit", "change", "--add-trait", "clash"]);
        assert!(run.stderr.contains("change_type"), "{}", run.stderr);
        let shown = itil.ok(&["type", "show", "change"]).stdout;
        assert!(!shown.contains("clash"), "{shown}");
    } else {
        assert!(added.stderr.contains("change_type"), "{}", added.stderr);
    }
}

#[test]
fn field_names_are_plain() {
    let itil = Itil::empty();
    for name in ["planned_start", "cab2_decision"] {
        let file = itil.file(
            "ok.toml",
            &format!(
                "key = \"t_{name}\"\nname = \"T\"\n[[fields]]\nname = \"{name}\"\nkind = \"text\"\n"
            ),
        );
        itil.ok(&["trait", "add", &file]);
    }
    for name in ["Planned", "plan-start", "a b", "2fa", "a\\\"b"] {
        let file = itil.file(
            "bad.toml",
            &format!(
                "key = \"bad\"\nname = \"T\"\n[[fields]]\nname = \"{name}\"\nkind = \"text\"\n"
            ),
        );
        let run = itil.refused(&["trait", "add", &file]);
        assert!(run.stderr.contains("lowercase"), "{name}: {}", run.stderr);
    }
    // a type's own field
    let ty = itil.file("t.toml", "key = \"thing\"\nname = \"Thing\"\nprefix = \"THG\"\ntrait_keys = []\n[[own_fields]]\nname = \"Bad-Name\"\nkind = \"text\"\n[workflow]\nstates = [\"a\", \"b\"]\ntransitions = [{ from = \"a\", to = \"b\" }]\n[workflow.categories]\na = \"new\"\nb = \"done\"\n");
    let run = itil.refused(&["type", "add", &ty]);
    assert!(run.stderr.contains("Bad-Name"), "{}", run.stderr);
}

#[test]
fn field_names_stored_by_an_older_database_still_load() {
    let itil = Itil::empty();
    let file = itil.file(
        "old.toml",
        "key = \"old\"\nname = \"Old\"\n[[fields]]\nname = \"plan_start\"\nkind = \"text\"\n",
    );
    itil.ok(&["trait", "add", &file]);
    let connection = itil.sql();
    let definition: String = connection
        .query_row(
            "SELECT definition FROM traits WHERE name = 'old'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert!(definition.contains("plan_start"));
    connection
        .execute(
            "UPDATE traits SET definition = replace(definition, 'plan_start', 'Plan-Start') WHERE name = 'old'",
            [],
        )
        .unwrap();
    drop(connection);
    assert!(
        itil.ok(&["trait", "show", "old"])
            .stdout
            .contains("Plan-Start")
    );
    assert!(itil.ok(&["db", "info"]).code == 0);
}
