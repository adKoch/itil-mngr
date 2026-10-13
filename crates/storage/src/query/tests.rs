use kernel::{BuiltinValue, Operand, Query, RecordType, Test, Workflow};
use serde_json::json;
use tempfile::TempDir;

use super::*;

fn database_with_incident_type(folder: &TempDir) -> Database {
    let mut database = Database::open(&folder.path().join("itil.db")).unwrap();
    let incident = RecordType::new("incident", "Incident", "INC", Workflow::chain(&["new"]));
    database.add_type(incident, "2026-10-13T09:00:00Z").unwrap();
    database
}

/// The details of SQLite's plan for the query, one line per step.
fn query_plan(database: &Database, query: &Query) -> String {
    let definitions = load_definitions(&database.connection).unwrap();
    let plan = query
        .plan(&definitions.catalog, &definitions.library)
        .unwrap();
    let selection = selection::of(&plan);
    let sql = format!(
        "EXPLAIN QUERY PLAN SELECT id FROM records {}",
        selection.sql
    );
    let mut statement = database.connection.prepare(&sql).unwrap();
    let parameters = params_from_iter(&selection.parameters);
    let steps = statement.query_map(parameters, |row| row.get::<_, String>(3));
    let steps: Vec<String> = steps.unwrap().map(Result::unwrap).collect();
    steps.join("\n")
}

#[test]
fn a_query_on_the_assignee_searches_its_index_instead_of_reading_every_record() {
    let folder = TempDir::new().unwrap();
    let database = database_with_incident_type(&folder);
    let query = Query::new().with(
        Operand::Builtin(BuiltinValue::Assignee),
        Test::Eq(json!("adam")),
    );

    let plan = query_plan(&database, &query);

    assert!(
        plan.contains("SEARCH records USING INDEX records_by_assignee"),
        "{plan}"
    );
}

#[test]
fn a_query_of_one_type_searches_by_type_instead_of_reading_every_record() {
    let folder = TempDir::new().unwrap();
    let database = database_with_incident_type(&folder);

    let plan = query_plan(&database, &Query::new().of_type("incident"));

    assert!(plan.contains("SEARCH records USING INDEX"), "{plan}");
    assert!(plan.contains("(type=?)"), "{plan}");
}
