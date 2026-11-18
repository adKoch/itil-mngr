use serde_json::json;

use crate::builtin::BuiltinValue;
use crate::field::{FieldDefinition, FieldKind};
use crate::fixtures::catalog_with_change;
use crate::traits::TraitLibrary;
use crate::types::{RecordType, StateCategory, TypeCatalog, Workflow};

use super::*;

/// The fixture's change, plus an incident (new, investigating, resolved) with a number and a list.
fn catalog() -> (TraitLibrary, TypeCatalog) {
    let (library, mut catalog) = catalog_with_change();
    let incident = RecordType::new(
        "incident",
        "Incident",
        "INC",
        Workflow::chain(&["new", "investigating", "resolved"]),
    )
    .with_field(FieldDefinition::new("priority", FieldKind::Number))
    .with_field(FieldDefinition::new(
        "services",
        FieldKind::List(Box::new(FieldKind::Text)),
    ));
    catalog.add(incident, &library).unwrap();
    (library, catalog)
}

fn planned(query: Query) -> Result<QueryPlan, QueryError> {
    let (library, catalog) = catalog();
    query.plan(&catalog, &library)
}

fn incidents_where(on: Operand, test: Test) -> Result<QueryPlan, QueryError> {
    planned(Query::new().of_type("incident").with(on, test))
}

#[test]
fn a_query_reads_back_what_was_written() {
    let query = Query::new()
        .of_type("incident")
        .in_category(StateCategory::Active)
        .with(Operand::field("priority"), Test::Le(json!(2)))
        .with(Operand::Builtin(BuiltinValue::Assignee), Test::Empty)
        .tagged("prod")
        .title_containing("checkout")
        .sorted_descending_by(Operand::Updated)
        .limited_to(10);

    let text = serde_json::to_string(&query).unwrap();

    assert_eq!(serde_json::from_str::<Query>(&text).unwrap(), query);
}

#[test]
fn a_stored_query_with_an_unknown_key_is_refused() {
    let error = serde_json::from_value::<Query>(json!({ "tag": ["prod"] })).unwrap_err();

    assert!(error.to_string().contains("tag"), "{error}");
}

#[test]
fn unknown_types_states_and_fields_are_refused_by_name() {
    let unknown_type = planned(Query::new().of_type("ticket"));
    let unknown_state = planned(Query::new().of_type("incident").in_state("assess"));
    let unknown_field = incidents_where(Operand::field("vendor"), Test::Present);

    assert_eq!(unknown_type, Err(QueryError::UnknownType("ticket".into())));
    assert_eq!(
        unknown_state,
        Err(QueryError::UnknownState("assess".into()))
    );
    assert_eq!(
        unknown_field,
        Err(QueryError::UnknownField("vendor".into()))
    );
}

#[test]
fn a_value_of_the_wrong_kind_is_refused_naming_the_field_and_kind() {
    let error = incidents_where(Operand::field("priority"), Test::Eq(json!("high"))).unwrap_err();

    let expected = FieldKind::Number;
    assert_eq!(
        error,
        QueryError::WrongKind {
            operand: "priority".into(),
            expected
        }
    );
}

#[test]
fn only_numbers_and_datetimes_compare_by_order() {
    let on_text = incidents_where(
        Operand::Builtin(BuiltinValue::Assignee),
        Test::Lt(json!("b")),
    );
    let on_list = incidents_where(Operand::field("services"), Test::Ge(json!("a")));

    assert!(
        matches!(on_text, Err(QueryError::NotOrdered { .. })),
        "{on_text:?}"
    );
    assert!(
        matches!(on_list, Err(QueryError::NotOrdered { .. })),
        "{on_list:?}"
    );
}

#[test]
fn a_field_only_types_not_queried_have_is_unknown() {
    let error = incidents_where(Operand::field("change_type"), Test::Present);

    assert_eq!(error, Err(QueryError::UnknownField("change_type".into())));
}

#[test]
fn sorting_by_a_list_is_refused() {
    let error = planned(Query::new().sorted_by(Operand::field("services"))).unwrap_err();

    assert!(matches!(error, QueryError::NotSortable { .. }), "{error:?}");
}

#[test]
fn categories_become_the_states_of_each_type_reached() {
    let plan = planned(Query::new().in_category(StateCategory::Active)).unwrap();

    let pairs: Vec<(String, String)> = plan
        .states
        .unwrap()
        .into_iter()
        .map(|pair| (pair.type_key, pair.state))
        .collect();
    let expected = [
        ("change", "assess"),
        ("change", "authorize"),
        ("incident", "investigating"),
    ];
    assert_eq!(
        pairs,
        expected.map(|(key, state)| (key.to_owned(), state.to_owned()))
    );
}

#[test]
fn a_datetime_is_compared_as_an_instant() {
    let local = planned(Query::new().with(
        Operand::field("planned_start"),
        Test::Lt(json!("2026-10-13T12:00:00+02:00")),
    ));
    let utc = planned(Query::new().with(
        Operand::field("planned_start"),
        Test::Lt(json!("2026-10-13T10:00:00Z")),
    ));

    let condition = local.unwrap().conditions.remove(0);
    assert!(condition.as_instant);
    assert_eq!(utc.unwrap().conditions[0].test, condition.test);
}

#[test]
fn equal_on_a_list_compares_its_items() {
    let plan = incidents_where(Operand::field("services"), Test::Eq(json!("checkout"))).unwrap();

    let condition = &plan.conditions[0];
    assert!(condition.in_list);
    let literal = Literal::Text("checkout".into());
    let comparison = Comparison::Eq;
    assert_eq!(
        condition.test,
        PlannedTest::Compare {
            comparison,
            literal
        }
    );
}

#[test]
fn an_any_of_group_is_planned_and_an_empty_one_refused() {
    let priority = Condition {
        on: Operand::field("priority"),
        test: Test::Le(json!(2)),
    };
    let grouped = incidents_with_any(vec![priority.clone(), priority]);
    let empty = incidents_with_any(Vec::new());

    assert_eq!(grouped.unwrap().any_of[0].len(), 2);
    assert_eq!(empty, Err(QueryError::EmptyAnyOf));
}

fn incidents_with_any(group: Vec<Condition>) -> Result<QueryPlan, QueryError> {
    planned(Query::new().of_type("incident").with_any(group))
}
