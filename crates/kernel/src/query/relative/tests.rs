use serde_json::{Value, json};

use crate::fixtures::catalog_with_change;

use super::super::{Operand, Query, QueryError, Running, Test};

/// Nobody named, on the given day at noon UTC.
fn noon_on(day: &str) -> Running {
    Running {
        me: None,
        groups: Vec::new(),
        now: format!("{day}T12:00:00Z").parse().unwrap(),
    }
}

fn updated_since(offset: &str) -> Query {
    Query::new().with(Operand::Updated, Test::Ge(json!({ "now": offset })))
}

fn first_test_on(day: &str, query: &Query) -> Test {
    let resolved = query.resolve(&noon_on(day)).unwrap();
    resolved.conditions[0].test.clone()
}

#[test]
fn a_relative_time_is_counted_from_when_the_query_runs() {
    let query = updated_since("-24h");

    let monday = first_test_on("2026-10-12", &query);
    let tuesday = first_test_on("2026-10-13", &query);

    assert_eq!(monday, Test::Ge(json!("2026-10-11T12:00:00Z")));
    assert_eq!(tuesday, Test::Ge(json!("2026-10-12T12:00:00Z")));
}

#[test]
fn days_count_24_hours_and_iso_spans_are_read() {
    let in_a_week = first_test_on("2026-10-13", &updated_since("7d"));
    let a_day_ago = first_test_on("2026-10-13", &updated_since("-P1D"));

    assert_eq!(in_a_week, Test::Ge(json!("2026-10-20T12:00:00Z")));
    assert_eq!(a_day_ago, Test::Ge(json!("2026-10-12T12:00:00Z")));
}

#[test]
fn an_unreadable_relative_time_is_refused_naming_it() {
    let given: [Value; 4] = [
        json!({ "now": "soon" }),
        json!({ "now": "1 month" }),
        json!({ "now": 24 }),
        json!({ "now": "1h", "zone": "UTC" }),
    ];
    for value in given {
        let query = Query::new().with(Operand::Updated, Test::Lt(value.clone()));

        let error = query.resolve(&noon_on("2026-10-13")).unwrap_err();

        let operand = "updated_at".to_owned();
        let given = value.to_string();
        assert_eq!(error, QueryError::UnreadableRelativeTime { operand, given });
    }
}

#[test]
fn a_relative_time_compared_for_equality_is_refused() {
    let query = Query::new().with(Operand::Created, Test::Eq(json!({ "now": "0s" })));

    let error = query.resolve(&noon_on("2026-10-13")).unwrap_err();

    let operand = "created_at".to_owned();
    assert_eq!(error, QueryError::RelativeEquality { operand });
}

#[test]
fn a_relative_time_left_in_a_query_is_refused_when_planned() {
    let (library, catalog) = catalog_with_change();

    let error = updated_since("-1h").plan(&catalog, &library).unwrap_err();

    let operand = "updated_at".to_owned();
    assert_eq!(error, QueryError::NowNotGiven { operand });
}
