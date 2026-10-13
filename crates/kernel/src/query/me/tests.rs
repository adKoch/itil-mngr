use serde_json::json;

use crate::builtin::BuiltinValue;
use crate::fixtures::catalog_with_change;

use super::super::{Condition, Operand, Query, QueryError, Test};

fn assignee_is_me() -> Condition {
    Condition {
        on: Operand::Builtin(BuiltinValue::Assignee),
        test: Test::Me,
    }
}

#[test]
fn me_becomes_equal_to_the_user_in_conditions_and_groups() {
    let query = Query::new()
        .with(Operand::Builtin(BuiltinValue::Assignee), Test::Me)
        .with_any(vec![assignee_is_me()]);

    let resolved = query.resolve_me(Some("adam")).unwrap();

    let expected = Test::Eq(json!("adam"));
    assert_eq!(resolved.conditions[0].test, expected);
    assert_eq!(resolved.any_of[0][0].test, expected);
}

#[test]
fn a_query_testing_me_is_refused_when_nobody_is_named() {
    let query = Query::new().with_any(vec![assignee_is_me()]);

    assert_eq!(query.resolve_me(None), Err(QueryError::MeNotSet));
}

#[test]
fn a_query_without_me_needs_nobody() {
    let query = Query::new().with(Operand::Created, Test::Present);

    assert_eq!(query.resolve_me(None), Ok(query));
}

#[test]
fn me_left_in_a_query_is_refused_when_planned() {
    let (library, catalog) = catalog_with_change();
    let query = Query::new().with(Operand::Builtin(BuiltinValue::Assignee), Test::Me);

    assert_eq!(query.plan(&catalog, &library), Err(QueryError::MeNotSet));
}

#[test]
fn me_reads_back_as_a_word() {
    let query: Query = serde_json::from_value(json!({
        "conditions": [{ "on": { "builtin": "assignee" }, "test": "me" }]
    }))
    .unwrap();

    assert_eq!(query.conditions[0], assignee_is_me());
}
