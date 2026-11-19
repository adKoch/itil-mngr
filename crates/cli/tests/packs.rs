//! TSK-021, TSK-045 and TSK-054: `itil pack export`, and a round trip into an empty database.

mod packs_support;

use packs_support::{Itil, SOURCE, text};
use serde_json::Value;

#[test]
fn export_writes_every_trait_with_its_origin_every_type_and_every_view() {
    let itil = Itil::in_sandbox();
    let database = itil.source_database();
    let file = itil.path("setup.toml");

    let report = itil.json(&database, &["pack", "export", text(&file)]);

    let written = std::fs::read_to_string(&file).expect("the export is written");
    let parsed: Value = toml::from_str(&written).expect("the export is TOML");
    let origins: Vec<&str> = parsed["traits"]
        .as_array()
        .unwrap()
        .iter()
        .map(|exported| exported["origin"].as_str().unwrap())
        .collect();
    let mut expected = vec!["base"; 6];
    expected.push("custom");
    assert_eq!(origins, expected);
    assert_eq!(parsed["types"].as_array().unwrap().len(), 8);
    assert_eq!(parsed["views"].as_array().unwrap().len(), 10);
    assert_eq!(report["views"].as_array().unwrap().len(), 10);
    assert_eq!(report["traits"].as_array().unwrap().len(), 7);
}

#[test]
fn export_to_a_dash_prints_the_same_text_on_stdout() {
    let itil = Itil::in_sandbox();
    let file = itil.exported_file();

    let printed = itil.succeed(&itil.path(SOURCE), &["pack", "export", "-"]);

    let written = std::fs::read_to_string(&file).unwrap();
    assert_eq!(String::from_utf8_lossy(&printed.stdout), written);
}

#[test]
fn an_import_into_an_empty_database_gives_the_same_traits_types_and_views() {
    let itil = Itil::in_sandbox();
    let file = itil.exported_file();
    let target = itil.empty_database("target.db");

    let imported = itil.json(&target, &["pack", "import", text(&file)]);

    assert_eq!(imported["added"]["traits"].as_array().unwrap().len(), 7);
    assert_eq!(imported["added"]["types"].as_array().unwrap().len(), 8);
    assert_eq!(imported["added"]["views"].as_array().unwrap().len(), 10);
    let views = &["view", "list"];
    assert_eq!(
        itil.json(&target, views),
        itil.json(&itil.path(SOURCE), views)
    );
    assert_eq!(
        itil.definitions(&target),
        itil.definitions(&itil.path(SOURCE))
    );
}

#[test]
fn an_import_from_a_dash_reads_stdin() {
    let itil = Itil::in_sandbox();
    let exported = std::fs::read_to_string(itil.exported_file()).unwrap();
    let target = itil.empty_database("target.db");

    let output = itil
        .sandbox
        .itil()
        .arg("--db")
        .arg(&target)
        .args(["pack", "import", "-"])
        .write_stdin(exported)
        .output()
        .expect("the binary runs");

    assert!(output.status.success(), "{output:?}");
    assert_eq!(
        itil.definitions(&target),
        itil.definitions(&itil.path(SOURCE))
    );
}

#[test]
fn export_carries_the_reservation_types_trait_rule_and_view_and_a_second_import_keeps_them() {
    let itil = Itil::in_sandbox();
    let file = itil.exported_file();
    let target = itil.empty_database("target.db");
    itil.succeed(&target, &["pack", "import", text(&file)]);

    let again = itil.succeed(&target, &["pack", "import", text(&file)]);

    let written = std::fs::read_to_string(&file).unwrap();
    let rule = "[traits.exclusive]\non = [\"resource\"]";
    assert!(written.contains(rule), "{written}");
    let stdout = String::from_utf8_lossy(&again.stdout);
    let kept = [
        "trait reservation",
        "type resource",
        "type reservation",
        "view reserved",
    ];
    for item in kept {
        assert!(stdout.contains(&format!("unchanged {item}")), "{stdout}");
    }
    assert!(!stdout.contains("added"), "{stdout}");
}
