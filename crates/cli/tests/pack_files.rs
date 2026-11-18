//! TSK-024, TSK-054: the compiled-in pack files are in the form `itil trait add`, `type add` and `view add` read.

mod support;

use std::path::Path;

use support::Sandbox;

/// In the order they can be added: the types use the traits.
const TRAIT_KEYS: [&str; 6] = [
    "prioritization",
    "categorization",
    "service_context",
    "planned_window",
    "resolution",
    "reservation",
];

const TYPE_KEYS: [&str; 8] = [
    "incident",
    "problem",
    "change",
    "service_request",
    "release",
    "task",
    "resource",
    "reservation",
];

#[test]
fn the_pack_files_are_in_the_form_trait_add_type_add_and_view_add_read() {
    let sandbox = Sandbox::new();
    let empty_database = sandbox.path("itil.db").display().to_string();
    let pack = Path::new(env!("CARGO_MANIFEST_DIR")).join("pack");
    let traits = TRAIT_KEYS.map(|key| ("trait", pack.join(format!("traits/{key}.toml"))));
    let types = TYPE_KEYS.map(|key| ("type", pack.join(format!("types/{key}.toml"))));
    let view_files = std::fs::read_dir(pack.join("views")).expect("the pack has views");
    let views: Vec<_> = view_files
        .map(|file| ("view", file.unwrap().path()))
        .collect();

    for (group, file) in traits.iter().chain(&types).chain(&views) {
        sandbox
            .itil()
            .args(["--db", &empty_database, group, "add"])
            .arg(file)
            .assert()
            .success();
    }
}

#[test]
fn the_reservation_trait_file_adds_its_exclusive_rule() {
    let sandbox = Sandbox::new();
    let empty_database = sandbox.path("itil.db").display().to_string();
    let file = Path::new(env!("CARGO_MANIFEST_DIR")).join("pack/traits/reservation.toml");
    let itil = |arguments: &[&str]| {
        sandbox
            .itil()
            .args(["--db", &empty_database])
            .args(arguments)
            .output()
    };
    itil(&["trait", "add", file.to_str().unwrap()]).expect("the binary runs");

    let shown = itil(&["--json", "trait", "show", "reservation"]).expect("the binary runs");

    let shown: serde_json::Value = serde_json::from_slice(&shown.stdout).expect("one JSON object");
    let rule = serde_json::json!({"on": ["resource"], "start": "start", "end": "end"});
    assert_eq!(shown["exclusive"], rule);
}
