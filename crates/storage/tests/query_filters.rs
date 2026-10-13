mod support;

use kernel::{
    FieldDefinition, FieldKind, NewRecord, Operand, Query, QueryError, Record, RecordType,
    StateCategory, Test, Workflow,
};
use serde_json::{Value, json};
use storage::{Database, RecordQueryError};
use support::{T0, T1, open};
use tempfile::TempDir;

/// Incidents (new, investigating, resolved) with impact and priority; changes with a planned start.
fn database(folder: &TempDir) -> Database {
    let mut database = open(folder);
    let incident = RecordType::new(
        "incident",
        "Incident",
        "INC",
        Workflow::chain(&["new", "investigating", "resolved"]),
    )
    .with_field(FieldDefinition::new("impact", FieldKind::Number))
    .with_field(FieldDefinition::new("priority", FieldKind::Number));
    let change = RecordType::new(
        "change",
        "Change",
        "CHG",
        Workflow::chain(&["new", "closed"]),
    )
    .with_field(FieldDefinition::new("planned_start", FieldKind::Datetime));
    database.add_type(incident, T0).unwrap();
    database.add_type(change, T0).unwrap();
    database
}

fn draft(title: &str, tags: &[&str]) -> NewRecord {
    let mut draft = NewRecord::new("", 0, title);
    draft.tags = tags.iter().map(|tag| (*tag).to_owned()).collect();
    draft
}

fn create(database: &mut Database, type_key: &str, draft: NewRecord) -> String {
    database.create_record(type_key, draft, T0).unwrap().key
}

/// An incident moved to investigating, which is in the active category.
fn create_active(database: &mut Database, draft: NewRecord) -> String {
    let key = create(database, "incident", draft);
    database.move_record(&key, "investigating", T1).unwrap();
    key
}

fn keys(records: Vec<Record>) -> Vec<String> {
    records.into_iter().map(|record| record.key).collect()
}

fn queried(database: &Database, query: Query) -> Vec<String> {
    keys(database.query_records(&query).unwrap())
}

fn impact_one(title: &str, tags: &[&str]) -> NewRecord {
    draft(title, tags).with_field("impact", json!(1))
}

/// Records that each miss one filter: the tag, the title, the impact, the category, the type.
fn create_near_misses(database: &mut Database) {
    create_active(database, impact_one("Checkout slow", &["test"]));
    create_active(database, impact_one("Login down", &["prod"]));
    let impact_two = draft("Checkout errors", &["prod"]).with_field("impact", json!(2));
    create_active(database, impact_two);
    create(database, "incident", impact_one("Checkout new", &["prod"]));
    create(database, "change", draft("Checkout release", &["prod"]));
}

#[test]
fn filters_on_type_category_field_tag_and_title_combine() {
    let folder = TempDir::new().unwrap();
    let mut database = database(&folder);
    let checkout_down = create_active(&mut database, impact_one("Checkout down", &["prod"]));
    create_near_misses(&mut database);
    let payment = create_active(
        &mut database,
        impact_one("Payment via CHECKOUT", &["prod", "eu"]),
    );

    let query = Query::new()
        .of_type("incident")
        .in_category(StateCategory::Active)
        .with(Operand::field("impact"), Test::Eq(json!(1)))
        .tagged("prod")
        .title_containing("checkout");

    assert_eq!(queried(&database, query), [checkout_down, payment]);
}

#[test]
fn numbers_compare_as_numbers_not_as_text() {
    let folder = TempDir::new().unwrap();
    let mut database = database(&folder);
    let with_priority = |priority: Value| draft("Incident", &[]).with_field("priority", priority);
    let one = create(&mut database, "incident", with_priority(json!(1)));
    let two = create(&mut database, "incident", with_priority(json!(2)));
    create(&mut database, "incident", with_priority(json!(10)));

    let query = Query::new().with(Operand::field("priority"), Test::Le(json!(2)));

    assert_eq!(queried(&database, query), [one, two]);
}

/// The query's time is 10:00 UTC. Compared as text, 11:00Z would come before it and 13:00+05:00 after it.
#[test]
fn datetimes_compare_as_instants_not_as_text() {
    let folder = TempDir::new().unwrap();
    let mut database = database(&folder);
    let starting = |start: &str| draft("Change", &[]).with_field("planned_start", json!(start));
    let early_in_another_zone = create(
        &mut database,
        "change",
        starting("2026-10-13T13:00:00+05:00"),
    );
    create(&mut database, "change", starting("2026-10-13T11:00:00Z"));
    let early = create(&mut database, "change", starting("2026-10-13T09:59:59Z"));

    let query = Query::new().with(
        Operand::field("planned_start"),
        Test::Lt(json!("2026-10-13T12:00:00+02:00")),
    );

    assert_eq!(queried(&database, query), [early_in_another_zone, early]);
}

#[test]
fn title_text_matches_percent_and_underscore_as_themselves() {
    let folder = TempDir::new().unwrap();
    let mut database = database(&folder);
    let percent = create(&mut database, "incident", draft("Disk 100% full", &[]));
    create(&mut database, "incident", draft("Disk 1000 full", &[]));

    assert_eq!(
        queried(&database, Query::new().title_containing("0% f")),
        [percent]
    );
}

#[test]
fn an_unknown_field_or_a_value_of_the_wrong_kind_is_refused_naming_it() {
    let folder = TempDir::new().unwrap();
    let database = database(&folder);
    let unknown = Query::new()
        .of_type("change")
        .with(Operand::field("impact"), Test::Present);
    let wrong_kind = Query::new().with(Operand::field("priority"), Test::Eq(json!("high")));

    let unknown = database.query_records(&unknown).unwrap_err();
    let wrong_kind = database.query_records(&wrong_kind).unwrap_err();

    let expected = QueryError::UnknownField("impact".into());
    assert!(matches!(unknown, RecordQueryError::Refused(error) if error == expected));
    assert_eq!(
        wrong_kind.to_string(),
        "priority: expected a value of kind number"
    );
}
