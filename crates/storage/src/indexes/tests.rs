use kernel::{FieldDefinition, FieldKind, RecordType, Workflow};
use tempfile::TempDir;

use super::*;

fn database_with_odd_field(folder: &TempDir, field: &str) -> Database {
    let mut database = Database::open(&folder.path().join("itil.db")).unwrap();
    let incident = RecordType::new("incident", "Incident", "INC", Workflow::chain(&["new"]))
        .with_field(FieldDefinition::new(field, FieldKind::Number));
    database.add_type(incident, "2026-10-13T09:00:00Z").unwrap();
    database
}

/// SQLite's plan for a test on the field's value, read the way `field_value_sql` gives it.
fn plan_of_test_on(database: &Database, field: &str) -> String {
    let sql = format!(
        "EXPLAIN QUERY PLAN SELECT id FROM records WHERE {} = 2",
        field_value_sql(field)
    );
    let mut statement = database.connection.prepare(&sql).unwrap();
    let steps = statement.query_map([], |row| row.get::<_, String>(3));
    let steps: Vec<String> = steps.unwrap().map(Result::unwrap).collect();
    steps.join("\n")
}

#[test]
fn a_field_name_with_quotes_gives_a_working_index_that_a_test_on_the_field_searches() {
    let folder = TempDir::new().unwrap();
    let field = "it's \"odd\"";
    let mut database = database_with_odd_field(&folder, field);

    database.add_index(field).unwrap();

    let plan = plan_of_test_on(&database, field);
    assert!(plan.contains("SEARCH records USING INDEX"), "{plan}");
    assert!(database.indexes().unwrap().contains(&field_of(field)));
    database.remove_index(field).unwrap();
    assert!(plan_of_test_on(&database, field).contains("SCAN records"));
}
