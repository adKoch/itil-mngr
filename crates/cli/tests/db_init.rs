//! TSK-024: `itil db init [--empty]`, and files that exist are left without a pack added.

mod support;

use std::path::Path;
use std::process::Output;

use serde_json::Value;
use support::Sandbox;

fn run(sandbox: &Sandbox, database: &Path, arguments: &[&str]) -> Output {
    sandbox
        .itil()
        .arg("--db")
        .arg(database)
        .args(arguments)
        .output()
        .expect("the binary runs")
}

fn json(sandbox: &Sandbox, database: &Path, arguments: &[&str]) -> Value {
    let output = run(sandbox, database, &[&["--json"], arguments].concat());
    assert!(output.status.success(), "{arguments:?}: {output:?}");
    serde_json::from_slice(&output.stdout).expect("stdout is one JSON object")
}

fn count(sandbox: &Sandbox, database: &Path, group: &str) -> usize {
    let listed = json(sandbox, database, &[group, "list"]);
    let plural = format!("{group}s");
    listed[plural.as_str()].as_array().expect("a list").len()
}

#[test]
fn init_empty_creates_a_file_without_traits_and_types() {
    let sandbox = Sandbox::new();
    let database = sandbox.path("bare.db");

    let created = json(&sandbox, &database, &["db", "init", "--empty"]);

    assert_eq!(created["pack"], false);
    assert_eq!(created["path"], database.display().to_string());
    assert_eq!(count(&sandbox, &database, "trait"), 0);
    assert_eq!(count(&sandbox, &database, "type"), 0);
}

#[test]
fn init_creates_the_file_with_the_pack() {
    let sandbox = Sandbox::new();
    let database = sandbox.path("packed.db");

    let output = run(&sandbox, &database, &["db", "init"]);

    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("with the ITIL pack"), "{output:?}");
    assert_eq!(count(&sandbox, &database, "trait"), 6);
    assert_eq!(count(&sandbox, &database, "type"), 8);
}

#[test]
fn init_with_or_without_empty_is_refused_naming_a_file_that_exists() {
    let sandbox = Sandbox::new();
    let database = sandbox.path("itil.db");

    for arguments in [&["db", "init"][..], &["db", "init", "--empty"]] {
        let output = run(&sandbox, &database, arguments);
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert_eq!(output.status.code(), Some(1), "{output:?}");
        assert!(stderr.contains(&database.display().to_string()), "{stderr}");
    }
    assert_eq!(count(&sandbox, &database, "type"), 0);
}

#[test]
fn a_file_without_the_pack_gets_no_trait_or_type_when_commands_open_it() {
    let sandbox = Sandbox::new();
    let database = sandbox.path("itil.db");

    json(&sandbox, &database, &["db", "info"]);

    assert_eq!(count(&sandbox, &database, "trait"), 0);
    assert_eq!(count(&sandbox, &database, "type"), 0);
}

#[test]
fn a_file_with_the_pack_gets_nothing_more_when_commands_open_it_again() {
    let sandbox = Sandbox::new();
    let database = sandbox.path("packed.db");
    json(&sandbox, &database, &["db", "info"]);

    json(&sandbox, &database, &["db", "info"]);

    assert_eq!(count(&sandbox, &database, "trait"), 6);
    assert_eq!(count(&sandbox, &database, "type"), 8);
}

#[test]
fn creating_a_file_leaves_nothing_else_beside_it() {
    let sandbox = Sandbox::new();
    let folder = sandbox.path("nested");
    let database = folder.join("new.db");

    json(&sandbox, &database, &["db", "init"]);

    let names: Vec<String> = std::fs::read_dir(&folder)
        .expect("the folder was created")
        .map(|entry| {
            entry
                .expect("an entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    assert_eq!(names, ["new.db"]);
}

#[test]
fn a_creation_interrupted_before_the_pack_leaves_no_file_that_counts_as_finished() {
    let sandbox = Sandbox::new();
    let database = sandbox.path("fresh.db");
    let interrupted_draft = sandbox.path("fresh.db.creating-1");
    storage::Database::open(&interrupted_draft).expect("a draft without the pack");

    assert!(!database.exists());
    assert_eq!(count(&sandbox, &database, "type"), 8);
}
