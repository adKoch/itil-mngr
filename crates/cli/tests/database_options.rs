mod support;

use predicates::prelude::predicate;
use serde_json::{Value, json};
use support::Sandbox;

#[test]
fn db_info_creates_and_migrates_the_file_and_names_its_path_and_schema_version() {
    let sandbox = Sandbox::new();
    let path = sandbox.path("new.db");

    sandbox
        .itil()
        .arg("--db")
        .arg(&path)
        .args(["db", "info"])
        .assert()
        .success()
        .stdout(predicate::str::contains(path.display().to_string()))
        .stdout(predicate::str::contains("schema version: 3"));

    assert!(path.exists());
}

#[test]
fn itil_db_is_used_without_the_option() {
    let sandbox = Sandbox::new();
    let path = sandbox.path("from-environment.db");

    sandbox
        .itil()
        .env("ITIL_DB", &path)
        .args(["db", "info"])
        .assert()
        .success();

    assert!(path.exists());
}

#[test]
fn the_option_wins_over_itil_db() {
    let sandbox = Sandbox::new();
    let chosen = sandbox.path("chosen.db");
    let ignored = sandbox.path("ignored.db");

    sandbox
        .itil()
        .env("ITIL_DB", &ignored)
        .arg("--db")
        .arg(&chosen)
        .args(["db", "info"])
        .assert()
        .success();

    assert!(chosen.exists() && !ignored.exists());
}

#[test]
fn without_both_the_default_path_under_the_data_folder_is_used() {
    let sandbox = Sandbox::new();

    sandbox
        .itil()
        .env("XDG_DATA_HOME", sandbox.path("data"))
        .args(["db", "info"])
        .assert()
        .success();

    assert!(sandbox.path("data/itil-mngr/itil.db").exists());
}

#[test]
fn json_prints_one_object_with_the_path_and_the_schema_version_and_nothing_else() {
    let sandbox = Sandbox::new();
    let path = sandbox.path("json.db");

    let output = sandbox
        .itil()
        .arg("--json")
        .arg("--db")
        .arg(&path)
        .args(["db", "info"])
        .assert()
        .success()
        .stderr("")
        .get_output()
        .stdout
        .clone();

    let value: Value = serde_json::from_slice(&output).expect("stdout is one JSON object");
    assert_eq!(
        value,
        json!({ "path": path.display().to_string(), "schema_version": 3 })
    );
}
