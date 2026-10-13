//! TSK-040: `itil record related` lists the open records sharing a record's service, item or scope (REQ-002 §2.7).

#[path = "support/mod.rs"]
mod support;

use std::path::PathBuf;
use std::process::Output;

use serde_json::{Value, json};
use support::Sandbox;

struct Itil {
    sandbox: Sandbox,
    database: PathBuf,
}

impl Itil {
    /// A pack database: CHG-1 on pg-main-01; open incidents INC-1, INC-2 on pg-main-01 and INC-3 on auth-01;
    /// INC-4 (cancelled) and INC-5 (resolved, category done) on pg-main-01; INC-1 is linked to CHG-1.
    fn with_change_and_incidents() -> Self {
        let sandbox = Sandbox::new();
        let database = sandbox.path("related.db");
        let itil = Itil { sandbox, database };
        itil.succeeds(&["db", "init"]);
        itil.create("change", "Upgrade Postgres", "pg-main-01");
        itil.create("incident", "Checkout down", "pg-main-01");
        itil.create("incident", "Slow queries", "pg-main-01");
        itil.create("incident", "Login fails", "auth-01");
        itil.create("incident", "Withdrawn", "pg-main-01");
        itil.create("incident", "Fixed", "pg-main-01");
        itil.succeeds(&["record", "move", "INC-4", "cancelled"]);
        itil.succeeds(&["record", "move", "INC-5", "in_progress"]);
        itil.succeeds(&["record", "move", "INC-5", "resolved"]);
        itil.succeeds(&["link", "add", "INC-1", "caused_by", "CHG-1"]);
        itil
    }

    fn create(&self, type_key: &str, title: &str, item: &str) {
        let item = format!("configuration_item={item}");
        let command = [
            "record", "create", type_key, "--title", title, "--set", &item,
        ];
        self.succeeds(&command);
    }

    fn run(&self, arguments: &[&str]) -> Output {
        let mut command = self.sandbox.itil();
        let command = command.arg("--db").arg(&self.database).args(arguments);
        command.output().expect("the binary runs")
    }

    fn succeeds(&self, arguments: &[&str]) -> String {
        let output = self.run(arguments);
        assert!(output.status.success(), "{arguments:?}: {output:?}");
        String::from_utf8(output.stdout).expect("stdout is text")
    }
}

#[test]
fn open_records_on_the_same_item_are_listed_with_what_they_share() {
    let itil = Itil::with_change_and_incidents();

    let text = itil.succeeds(&["record", "related", "CHG-1"]);

    let expected = "INC-1  new           Checkout down  shares configuration_item=pg-main-01, linked\n\
                    INC-2  new           Slow queries  shares configuration_item=pg-main-01\n";
    assert_eq!(text, expected);
}

#[test]
fn json_gives_each_record_with_the_shared_values_and_whether_it_is_linked() {
    let itil = Itil::with_change_and_incidents();

    let text = itil.succeeds(&["--json", "record", "related", "CHG-1"]);

    let related: Value = serde_json::from_str(&text).expect("one JSON value");
    let summary: Vec<Value> = related
        .as_array()
        .expect("an array")
        .iter()
        .map(|found| {
            json!([
                found["key"],
                found["record"]["title"],
                found["shared"],
                found["linked"]
            ])
        })
        .collect();
    let shared = json!({ "configuration_item": "pg-main-01" });
    let expected = [
        json!(["INC-1", "Checkout down", shared, true]),
        json!(["INC-2", "Slow queries", shared, false]),
    ];
    assert_eq!(summary, expected);
}

#[test]
fn a_record_with_nothing_related_says_so_and_an_unknown_one_is_refused() {
    let itil = Itil::with_change_and_incidents();

    let text = itil.succeeds(&["record", "related", "INC-3"]);
    let unknown = itil.run(&["record", "related", "CHG-9"]);

    assert_eq!(text, "no related records\n");
    assert_eq!(unknown.status.code(), Some(1));
    let stderr = String::from_utf8(unknown.stderr).expect("stderr is text");
    assert!(stderr.contains("there is no record \"CHG-9\""), "{stderr}");
}
