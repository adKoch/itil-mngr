use kernel::{
    BuiltinValue, FieldDefinition, FieldKind, NewRecord, Operand, Query, RecordType, Test, Workflow,
};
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

/// A name holding both quote characters: written into the SQL only after the plan accepted it, quotes escaped.
const QUOTED_FIELD: &str = "it's \"odd\"";
const AT: &str = "2026-10-13T09:00:00Z";

/// Incidents with one number field of the given name, and one incident holding 2 in it.
fn database_with_number_field(folder: &TempDir, field: &str) -> Database {
    let mut database = Database::open(&folder.path().join("itil.db")).unwrap();
    let incident = RecordType::new("incident", "Incident", "INC", Workflow::chain(&["new"]))
        .with_field(FieldDefinition::new(field, FieldKind::Number));
    database.add_type(incident, AT).unwrap();
    let draft = NewRecord::new("", 0, "Two").with_field(field, json!(2));
    database.create_record("incident", draft, AT).unwrap();
    database
}

/// The same with a name TSK-046 refuses on write: written plain, then renamed in the stored rows, the way a
/// database written before that rule holds it.
fn database_with_stored_number_field(folder: &TempDir, stored_name: &str) -> Database {
    let database = database_with_number_field(folder, "plain_name");
    let renamed = serde_json::to_string(stored_name).unwrap();
    for (table, column) in [("types", "definition"), ("records", "fields")] {
        let sql = format!("UPDATE {table} SET {column} = replace({column}, '\"plain_name\"', ?1)");
        database.connection.execute(&sql, [&renamed]).unwrap();
    }
    database
}

fn equal_to_two(field: &str) -> Query {
    Query::new().with(Operand::field(field), Test::Eq(json!(2)))
}

fn keys_found(database: &Database, query: &Query) -> Vec<String> {
    let records = database.query_records(query).unwrap();
    records.into_iter().map(|record| record.key).collect()
}

#[test]
fn a_query_on_an_indexed_field_searches_its_index_and_without_it_reads_every_record() {
    let folder = TempDir::new().unwrap();
    let mut database = database_with_stored_number_field(&folder, QUOTED_FIELD);
    database.add_index(QUOTED_FIELD).unwrap();

    let indexed = query_plan(&database, &equal_to_two(QUOTED_FIELD));
    database.remove_index(QUOTED_FIELD).unwrap();
    let unindexed = query_plan(&database, &equal_to_two(QUOTED_FIELD));

    assert!(indexed.contains("SEARCH records USING INDEX"), "{indexed}");
    assert!(unindexed.contains("SCAN records"), "{unindexed}");
}

#[test]
fn a_field_name_with_an_apostrophe_is_queried_by_its_value() {
    let folder = TempDir::new().unwrap();
    let database = database_with_stored_number_field(&folder, "it's");

    assert_eq!(keys_found(&database, &equal_to_two("it's")), ["INC-1"]);
}

/// SQLite ends a JSON path label at a `"`, so such a name reads no value (TSK-046 refuses it in new names).
#[test]
fn a_field_name_with_a_double_quote_is_queried_without_error_but_reads_no_value() {
    let folder = TempDir::new().unwrap();
    let database = database_with_stored_number_field(&folder, QUOTED_FIELD);

    assert!(keys_found(&database, &equal_to_two(QUOTED_FIELD)).is_empty());
}
