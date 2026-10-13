//! TSK-030: every workflow state has a category; `type show` and `type describe` print it.

mod support;

use std::process::Output;

use serde_json::Value;
use support::Sandbox;

const TICKET_TOML: &str = r#"
key = "ticket"
name = "Ticket"
prefix = "TKT"

[workflow]
states = ["open", "parked", "closed"]
transitions = [{ from = "open", to = "parked" }, { from = "parked", to = "closed" }]

[workflow.categories]
open = "new"
parked = "waiting"
closed = "done"
"#;

/// A sandbox and the database the commands use.
struct Itil {
    sandbox: Sandbox,
    database: String,
}

impl Itil {
    /// `itil.db` is empty; `fresh.db` is created by the binary, so it holds the ITIL pack.
    fn new(file: &str) -> Self {
        let sandbox = Sandbox::new();
        let database = sandbox.path(file).display().to_string();
        Itil { sandbox, database }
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

    fn add_type(&self, text: &str) -> Output {
        let path = self.sandbox.path("type.toml");
        std::fs::write(&path, text).unwrap();
        self.run(&["type", "add", &path.display().to_string()])
    }
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

#[test]
fn the_categories_of_an_added_type_are_shown_and_described() {
    let itil = Itil::new("itil.db");
    assert!(itil.add_type(TICKET_TOML).status.success());

    let shown = itil.run(&["type", "show", "ticket"]);
    let text = String::from_utf8_lossy(&shown.stdout).into_owned();
    let schema = itil.json(&["type", "describe", "ticket"]);

    assert!(
        text.contains("open (new), parked (waiting), closed (done)"),
        "{text}"
    );
    let categories = &schema["x-itil"]["workflow"]["categories"];
    assert_eq!(categories["parked"], "waiting");
    assert_eq!(
        itil.json(&["type", "show", "ticket"])["workflow"]["categories"]["closed"],
        "done"
    );
}

#[test]
fn a_state_left_without_a_category_is_refused_naming_it() {
    let itil = Itil::new("itil.db");

    let refused = itil.add_type(&TICKET_TOML.replace("parked = \"waiting\"\n", ""));

    assert_eq!(refused.status.code(), Some(1));
    assert!(
        stderr(&refused).contains("state \"parked\" has no category"),
        "{}",
        stderr(&refused)
    );
}

#[test]
fn an_unknown_category_is_refused_naming_the_state() {
    let itil = Itil::new("itil.db");

    let refused = itil.add_type(&TICKET_TOML.replace("\"waiting\"", "\"paused\""));

    assert_eq!(refused.status.code(), Some(1));
    let message = stderr(&refused);
    assert!(
        message.contains("state \"parked\": no category \"paused\""),
        "{message}"
    );
}

#[test]
fn every_state_of_the_pack_types_has_the_category_its_meaning_gives() {
    let itil = Itil::new("fresh.db");
    let expected = [
        (
            "incident",
            "in_progress active, on_hold waiting, resolved done, closed done",
        ),
        (
            "problem",
            "assess active, root_cause active, fix_in_progress active, resolved done",
        ),
        (
            "change",
            "assess active, authorize waiting, scheduled waiting, implement active, review active",
        ),
        (
            "service_request",
            "in_progress active, fulfilled done, closed done",
        ),
        (
            "release",
            "planned new, built active, tested active, deployed done, closed done",
        ),
        ("task", "open new, in_progress active, done done"),
    ];

    for (type_key, pairs) in expected {
        let workflow = &itil.json(&["type", "show", type_key])["workflow"];
        let categories = &workflow["categories"];
        for pair in pairs.split(", ").chain(["cancelled cancelled"]) {
            let (state, category) = pair.split_once(' ').unwrap();
            assert_eq!(categories[state], category, "{type_key} {state}");
        }
        let initial = workflow["states"][0].as_str().unwrap();
        assert_eq!(categories[initial], "new", "{type_key}");
    }
}
