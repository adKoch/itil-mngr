//! TSK-041: `itil type edit --add-trait` extends a type that has records, a pack type among them.

mod support;

use std::process::Output;

use serde_json::Value;
use support::Sandbox;

const CAB_TOML: &str = r#"
key = "cab_approval"
name = "CAB approval"

[[fields]]
name = "cab_decision"
kind = "text"
required = true
"#;

/// A database the binary created, so it holds the ITIL pack, with the trait "cab_approval" and CHG-1.
struct Itil {
    sandbox: Sandbox,
    database: String,
}

impl Itil {
    fn new() -> Self {
        let sandbox = Sandbox::new();
        let database = sandbox.path("fresh.db").display().to_string();
        let itil = Itil { sandbox, database };
        let trait_file = itil.sandbox.path("cab.toml");
        std::fs::write(&trait_file, CAB_TOML).unwrap();
        itil.json(&["trait", "add", &trait_file.display().to_string()]);
        itil.json(&["record", "create", "change", "--title", "Upgrade"]);
        itil
    }

    fn run(&self, arguments: &[&str]) -> Output {
        let mut command = self.sandbox.itil();
        command.args(["--db", &self.database]).args(arguments);
        command.output().expect("the binary runs")
    }

    fn json(&self, arguments: &[&str]) -> Value {
        let output = self.run(&[&["--json"], arguments].concat());
        assert!(output.status.success(), "{output:?}");
        serde_json::from_slice(&output.stdout).expect("stdout is one JSON object")
    }

    /// The stderr of a refused command, which exits with 1.
    fn refusal(&self, arguments: &[&str]) -> String {
        let output = self.run(arguments);
        assert_eq!(output.status.code(), Some(1), "{output:?}");
        String::from_utf8_lossy(&output.stderr).into_owned()
    }
}

#[test]
fn a_trait_added_to_the_pack_type_change_is_listed_and_described() {
    let itil = Itil::new();
    let record_before = itil.json(&["record", "show", "CHG-1"]);

    let edited = itil.json(&["type", "edit", "change", "--add-trait", "cab_approval"]);

    let traits = edited["trait_keys"].as_array().unwrap();
    assert_eq!(traits.last().unwrap(), "cab_approval");
    assert_eq!(itil.json(&["type", "show", "change"]), edited);
    let schema = itil.json(&["type", "describe", "change"]);
    assert_eq!(schema["properties"]["cab_decision"]["type"], "string");
    assert_eq!(itil.json(&["record", "show", "CHG-1"]), record_before);
}

#[test]
fn a_new_record_of_the_extended_type_sets_the_added_field() {
    let itil = Itil::new();
    itil.json(&["type", "edit", "change", "--add-trait", "cab_approval"]);

    let created = itil.json(&[
        "record",
        "create",
        "change",
        "--title",
        "Second",
        "--set",
        "cab_decision=approved",
    ]);

    assert_eq!(created["record"]["fields"]["cab_decision"], "approved");
}

#[test]
fn an_unknown_or_repeated_trait_and_an_unknown_type_are_refused_naming_them() {
    let itil = Itil::new();
    let before = itil.json(&["type", "show", "change"]);

    let unknown = itil.refusal(&["type", "edit", "change", "--add-trait", "ghost"]);
    let repeated = itil.refusal(&["type", "edit", "change", "--add-trait", "prioritization"]);
    let no_type = itil.refusal(&["type", "edit", "ghost", "--add-trait", "cab_approval"]);

    assert!(unknown.contains("no trait \"ghost\""), "{unknown}");
    assert!(
        repeated.contains("type \"change\" already uses trait \"prioritization\""),
        "{repeated}"
    );
    assert!(no_type.contains("no type \"ghost\""), "{no_type}");
    assert_eq!(itil.json(&["type", "show", "change"]), before);
}
