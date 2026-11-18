use kernel::{FieldDefinition, FieldKind, NewRecord, RecordType, Trait, Workflow};
use rusqlite::params_from_iter;
use serde_json::{Value, json};
use tempfile::TempDir;

use super::*;
use crate::Database;
use crate::definitions::{Definitions, load_definitions};

const AT: &str = "2026-11-18T09:00:00Z";

/// Bookings of a resource identified by a `key_kind` field "resource".
fn database_with_bookings(folder: &TempDir, key_kind: FieldKind) -> Database {
    let booking = Trait::new("booking", "Booking")
        .with_field(FieldDefinition::new("resource", key_kind))
        .with_field(FieldDefinition::new("start", FieldKind::Datetime))
        .with_field(FieldDefinition::new("end", FieldKind::Datetime))
        .with_exclusive(ExclusiveWindow::new(&["resource"], "start", "end"));
    let workflow = Workflow::chain(&["new", "done"]);
    let reservation =
        RecordType::new("reservation", "Reservation", "RSV", workflow).with_trait("booking");
    let mut database = Database::open(&folder.path().join("itil.db")).unwrap();
    database.add_trait(booking, AT).unwrap();
    database.add_type(reservation, AT).unwrap();
    database
}

fn reserve(database: &mut Database, resource: Value) -> Record {
    let draft = NewRecord::new("", 0, "Reserve")
        .with_field("resource", resource)
        .with_field("start", json!("2026-11-18T10:00:00Z"))
        .with_field("end", json!("2026-11-18T12:00:00Z"));
    database.create_record("reservation", draft, AT).unwrap()
}

fn rules(definitions: &Definitions) -> Rules<'_> {
    Rules {
        library: &definitions.library,
        catalog: &definitions.catalog,
    }
}

fn booking_rule(definitions: &Definitions) -> TraitRule<'_> {
    let rule = definitions
        .library
        .get("booking")
        .unwrap()
        .exclusive
        .as_ref();
    TraitRule {
        trait_key: "booking",
        rule: rule.unwrap(),
        holder_field: None,
    }
}

/// The details of SQLite's plan for the candidates' query, one line per step.
fn candidates_plan(database: &Database, record: &Record) -> String {
    let definitions = load_definitions(&database.connection).unwrap();
    let rules = rules(&definitions);
    let selection = rules
        .selection(&booking_rule(&definitions), record)
        .unwrap();
    let sql = format!(
        "EXPLAIN QUERY PLAN SELECT id FROM records {}",
        selection.sql
    );
    let mut statement = database.connection.prepare(&sql).unwrap();
    let steps = statement.query_map(params_from_iter(&selection.parameters), |row| row.get(3));
    let steps: Vec<String> = steps.unwrap().map(Result::unwrap).collect();
    steps.join("\n")
}

#[test]
fn an_index_on_the_key_field_serves_the_candidates_query() {
    let folder = TempDir::new().unwrap();
    let mut database = database_with_bookings(&folder, FieldKind::Text);
    let record = reserve(&mut database, json!("DB-3"));
    database.add_index("resource").unwrap();

    let plan = candidates_plan(&database, &record);

    assert!(
        plan.contains("USING INDEX records_by_field_resource"),
        "{plan}"
    );
}

#[test]
fn a_number_key_is_compared_as_sql_reads_it() {
    let folder = TempDir::new().unwrap();
    let mut database = database_with_bookings(&folder, FieldKind::Number);
    reserve(&mut database, json!(7));

    let draft = NewRecord::new("", 0, "Reserve")
        .with_field("resource", json!(7))
        .with_field("start", json!("2026-11-18T11:00:00Z"))
        .with_field("end", json!("2026-11-18T13:00:00Z"));
    let refused = database.create_record("reservation", draft, AT);

    assert!(
        matches!(refused, Err(StorageError::WindowConflict { .. })),
        "{refused:?}"
    );
}
