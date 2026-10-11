mod support;

use std::path::{Path, PathBuf};

use assert_cmd::Command;
use kernel::{NewRecord, RecordType, Workflow};
use predicates::prelude::*;
use serde_json::{Value, json};
use storage::Database;
use support::Sandbox;

const AT: &str = "2026-10-11T09:00:00Z";

/// A database holding INC-1 and CHG-1; the test seeds it through storage so it does not depend on `record`.
fn seeded_database(sandbox: &Sandbox) -> PathBuf {
    let path = sandbox.path("links.db");
    let mut database = Database::open(&path).expect("the database opens");
    for (key, name, prefix) in [("incident", "Incident", "INC"), ("change", "Change", "CHG")] {
        let workflow = Workflow::chain(&["new", "closed"]);
        let record_type = RecordType::new(key, name, prefix, workflow);
        database
            .add_type(record_type, AT)
            .expect("the type is added");
        let draft = NewRecord::new("", 0, "a record");
        database
            .create_record(key, draft, AT)
            .expect("the record is created");
    }
    path
}

fn itil(sandbox: &Sandbox, database: &Path, args: &[&str]) -> Command {
    let mut command = sandbox.itil();
    command.arg("--db").arg(database).args(args);
    command
}

fn list_json(sandbox: &Sandbox, database: &Path, key: &str) -> Value {
    let output = itil(sandbox, database, &["--json", "link", "list", key])
        .assert()
        .success();
    serde_json::from_slice(&output.get_output().stdout).expect("stdout is one JSON object")
}

fn add_caused_by(sandbox: &Sandbox, database: &Path) {
    itil(
        sandbox,
        database,
        &["link", "add", "INC-1", "caused_by", "CHG-1"],
    )
    .assert()
    .success();
}

#[test]
fn a_link_is_listed_as_outgoing_from_its_source_and_incoming_to_its_target() {
    let sandbox = Sandbox::new();
    let database = seeded_database(&sandbox);

    itil(
        &sandbox,
        &database,
        &["link", "add", "INC-1", "caused_by", "CHG-1"],
    )
    .assert()
    .success()
    .stdout("link added: INC-1 caused_by CHG-1\n");

    let source = list_json(&sandbox, &database, "INC-1");
    let target = list_json(&sandbox, &database, "CHG-1");
    assert_eq!(source["outgoing"][0]["kind"], json!("caused_by"));
    assert_eq!(source["outgoing"][0]["key"], json!("CHG-1"));
    assert_eq!(source["incoming"], json!([]));
    assert_eq!(target["incoming"][0]["key"], json!("INC-1"));
    assert_eq!(target["outgoing"], json!([]));
}

#[test]
fn the_human_list_shows_both_directions() {
    let sandbox = Sandbox::new();
    let database = seeded_database(&sandbox);
    add_caused_by(&sandbox, &database);

    itil(&sandbox, &database, &["link", "list", "CHG-1"])
        .assert()
        .success()
        .stdout("CHG-1\noutgoing:\n  (none)\nincoming:\n  caused_by INC-1\n");
}

#[test]
fn an_unknown_kind_is_refused_listing_the_known_kinds() {
    let sandbox = Sandbox::new();
    let database = seeded_database(&sandbox);

    itil(
        &sandbox,
        &database,
        &["link", "add", "INC-1", "blames", "CHG-1"],
    )
    .assert()
    .code(1)
    .stderr(predicate::str::contains(
        "caused_by, resolves, depends_on, affects, duplicates, relates_to",
    ));
}

#[test]
fn unknown_records_self_links_and_duplicates_are_each_refused() {
    let sandbox = Sandbox::new();
    let database = seeded_database(&sandbox);
    add_caused_by(&sandbox, &database);

    let refused = [
        ["link", "add", "INC-1", "caused_by", "CHG-99"],
        ["link", "add", "INC-1", "caused_by", "INC-1"],
        ["link", "add", "INC-1", "caused_by", "CHG-1"],
    ];

    for args in refused {
        itil(&sandbox, &database, &args)
            .assert()
            .code(1)
            .stderr(predicate::str::starts_with("error: "));
    }
}

#[test]
fn a_removed_link_is_gone_from_both_records() {
    let sandbox = Sandbox::new();
    let database = seeded_database(&sandbox);
    add_caused_by(&sandbox, &database);
    let remove = ["link", "remove", "INC-1", "caused_by", "CHG-1"];

    itil(&sandbox, &database, &remove).assert().success();

    for key in ["INC-1", "CHG-1"] {
        let listed = list_json(&sandbox, &database, key);
        assert_eq!(listed["outgoing"], json!([]));
        assert_eq!(listed["incoming"], json!([]));
    }
    itil(&sandbox, &database, &remove).assert().code(1);
}
