mod support;

use kernel::{
    BuiltinMode, BuiltinTrait, BuiltinValue, FieldDefinition, FieldKind, NewRecord, Operand, Query,
    RecordType, Test, Workflow,
};
use serde_json::{Value, json};
use storage::Database;
use support::{T0, open};
use tempfile::TempDir;

const ASSIGNEE: Operand = Operand::Builtin(BuiltinValue::Assignee);

/// Incidents with a list of services; assignment and due are on.
fn database(folder: &TempDir) -> Database {
    let mut database = open(folder);
    let services = FieldKind::List(Box::new(FieldKind::Text));
    let incident = RecordType::new("incident", "Incident", "INC", Workflow::chain(&["new"]))
        .with_field(FieldDefinition::new("services", services));
    database.add_type(incident, T0).unwrap();
    for builtin in [BuiltinTrait::Assignment, BuiltinTrait::Due] {
        database
            .set_builtin_mode(builtin, BuiltinMode::On, T0)
            .unwrap();
    }
    database
}

fn create(database: &mut Database, draft: NewRecord) -> String {
    database.create_record("incident", draft, T0).unwrap().key
}

fn incident() -> NewRecord {
    NewRecord::new("", 0, "Incident")
}

fn assigned(name: &str) -> NewRecord {
    incident().with_builtin(BuiltinValue::Assignee, name)
}

fn queried(database: &Database, query: Query) -> Vec<String> {
    let records = database.query_records(&query).unwrap();
    records.into_iter().map(|record| record.key).collect()
}

#[test]
fn records_are_queried_by_assignee() {
    let folder = TempDir::new().unwrap();
    let mut database = database(&folder);
    let adams = create(&mut database, assigned("adam"));
    create(&mut database, assigned("ben"));
    create(&mut database, incident());

    let query = Query::new().with(ASSIGNEE, Test::Eq(json!("adam")));

    assert_eq!(queried(&database, query), [adams]);
}

#[test]
fn records_without_an_assignee_are_queried_as_empty_and_as_not_anyones() {
    let folder = TempDir::new().unwrap();
    let mut database = database(&folder);
    create(&mut database, assigned("adam"));
    let bens = create(&mut database, assigned("ben"));
    let unassigned = create(&mut database, incident());

    let empty = Query::new().with(ASSIGNEE, Test::Empty);
    let not_adams = Query::new().with(ASSIGNEE, Test::Ne(json!("adam")));

    assert_eq!(queried(&database, empty), std::slice::from_ref(&unassigned));
    assert_eq!(queried(&database, not_adams), [bens, unassigned]);
}

/// The query's time is 2026-10-12T22:00:00Z.
#[test]
fn records_due_before_a_time_are_queried_by_instant() {
    let folder = TempDir::new().unwrap();
    let mut database = database(&folder);
    let due = |time: &str| incident().with_builtin(BuiltinValue::Due, time);
    let overdue = create(&mut database, due("2026-10-12T21:00:00Z"));
    create(&mut database, due("2026-10-12T23:00:00Z"));
    create(&mut database, incident());

    let due_before = Test::Lt(json!("2026-10-13T00:00:00+02:00"));
    let query = Query::new().with(Operand::Builtin(BuiltinValue::Due), due_before);

    assert_eq!(queried(&database, query), [overdue]);
}

#[test]
fn a_list_field_is_queried_by_the_items_it_holds() {
    let folder = TempDir::new().unwrap();
    let mut database = database(&folder);
    let serving = |services: Value| incident().with_field("services", services);
    let checkout = create(&mut database, serving(json!(["web", "checkout"])));
    let web = create(&mut database, serving(json!(["web"])));
    let none = create(&mut database, incident());

    let services = Operand::field("services");
    let holding = Query::new().with(services.clone(), Test::Eq(json!("checkout")));
    let not_holding = Query::new().with(services.clone(), Test::Ne(json!("checkout")));
    let empty = Query::new().with(services, Test::Empty);

    assert_eq!(queried(&database, holding), [checkout]);
    assert_eq!(queried(&database, not_holding), [web, none.clone()]);
    assert_eq!(queried(&database, empty), [none]);
}
