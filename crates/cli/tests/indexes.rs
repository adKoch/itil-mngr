//! `itil index add|list|remove`: indexes on fields of the ITIL pack, kept in the database file.

mod support;

use std::path::PathBuf;

use assert_cmd::Command;
use kernel::{Operand, Query, Test};
use serde_json::{Value, json};
use storage::Database;
use support::Sandbox;

const BUILT_IN_LINES: &str =
    "scope  built-in\nassignee  built-in\nassignment_group  built-in\ndue  built-in";

/// The field the pack indexes in a new database (TSK-054).
const PACK_INDEX_LINE: &str = "resource  field";

/// A sandbox and a new database file, which the binary fills with the ITIL pack.
struct Itil {
    sandbox: Sandbox,
    database: PathBuf,
}

impl Itil {
    fn with_pack() -> Self {
        let sandbox = Sandbox::new();
        let database = sandbox.path("pack.db");
        Itil { sandbox, database }
    }

    fn command(&self, arguments: &[&str]) -> Command {
        let mut command = self.sandbox.itil();
        command.arg("--db").arg(&self.database).args(arguments);
        command
    }

    fn succeeds(&self, arguments: &[&str]) -> String {
        let output = self.command(arguments).assert().success().code(0);
        String::from_utf8(output.get_output().stdout.clone()).expect("stdout is UTF-8")
    }

    fn succeeds_with_json(&self, arguments: &[&str]) -> Value {
        let all = [&["--json"], arguments].concat();
        serde_json::from_str(&self.succeeds(&all)).expect("stdout is one JSON value")
    }

    fn refused(&self, arguments: &[&str], stderr: &str) {
        self.command(arguments)
            .assert()
            .code(1)
            .stdout("")
            .stderr(stderr.to_owned());
    }
}

fn builtin(name: &str) -> Value {
    json!({ "name": name, "builtin": true })
}

#[test]
fn a_new_database_lists_the_built_in_columns_as_indexed() {
    let itil = Itil::with_pack();

    let text = itil.succeeds(&["index", "list"]);
    let listed = itil.succeeds_with_json(&["index", "list"]);

    assert_eq!(text, format!("{BUILT_IN_LINES}\n{PACK_INDEX_LINE}\n"));
    let names = ["scope", "assignee", "assignment_group", "due"];
    let mut indexes = names.map(builtin).to_vec();
    indexes.push(json!({ "name": "resource", "builtin": false }));
    assert_eq!(listed, json!({ "indexes": indexes }));
}

#[test]
fn an_added_index_is_listed_after_the_built_ins() {
    let itil = Itil::with_pack();

    let text = itil.succeeds(&["index", "add", "configuration_item"]);
    let added = itil.succeeds_with_json(&["index", "add", "impact"]);

    assert_eq!(text, "indexed field configuration_item\n");
    assert_eq!(added, json!({ "indexed": "impact" }));
    let listed = itil.succeeds(&["index", "list"]);
    assert_eq!(
        listed,
        format!("{BUILT_IN_LINES}\nconfiguration_item  field\nimpact  field\n{PACK_INDEX_LINE}\n")
    );
}

#[test]
fn an_unknown_or_indexed_field_is_refused_naming_it() {
    let itil = Itil::with_pack();
    itil.succeeds(&["index", "add", "configuration_item"]);

    itil.refused(
        &["index", "add", "configuration_itme"],
        "error: no type has a field \"configuration_itme\"\n",
    );
    itil.refused(
        &["index", "add", "configuration_item"],
        "error: \"configuration_item\" is already indexed\n",
    );
}

#[test]
fn a_removed_index_is_gone_and_queries_on_the_field_still_work() {
    let itil = Itil::with_pack();
    itil.succeeds(&["record", "create", "incident", "--title", "Checkout down"]);
    itil.succeeds(&["index", "add", "configuration_item"]);

    let removed = itil.succeeds_with_json(&["index", "remove", "configuration_item"]);

    assert_eq!(removed, json!({ "removed": "configuration_item" }));
    assert_eq!(
        itil.succeeds(&["index", "list"]),
        format!("{BUILT_IN_LINES}\n{PACK_INDEX_LINE}\n")
    );
    let query = Query::new().with(Operand::field("configuration_item"), Test::Empty);
    let database = Database::open(&itil.database).expect("the database opens");
    assert_eq!(
        database.query_records(&query).map(|found| found.len()).ok(),
        Some(1)
    );
}

#[test]
fn removing_a_field_not_indexed_or_a_built_in_is_refused_naming_it() {
    let itil = Itil::with_pack();

    itil.refused(
        &["index", "remove", "configuration_item"],
        "error: \"configuration_item\" is not indexed\n",
    );
    itil.refused(
        &["index", "remove", "assignee"],
        "error: \"assignee\" is a built-in value; its index cannot be removed\n",
    );
}
