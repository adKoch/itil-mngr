use jiff::Timestamp;
use serde_json::json;

use crate::builtin::BuiltinValue;
use crate::fixtures::catalog_with_change;

use super::super::{Condition, Operand, Query, QueryError, Test};
use super::Running;

fn assignee_is_me() -> Condition {
    Condition {
        on: Operand::Builtin(BuiltinValue::Assignee),
        test: Test::Me,
    }
}

fn group_is_mine() -> Condition {
    Condition {
        on: Operand::Builtin(BuiltinValue::Group),
        test: Test::MyGroups,
    }
}

/// Adam, a member of dba and ops, on the given day at noon UTC.
fn adam_on(day: &str) -> Running {
    Running {
        me: Some("adam".into()),
        groups: vec!["dba".into(), "ops".into()],
        now: format!("{day}T12:00:00Z").parse().unwrap(),
    }
}

fn nobody() -> Running {
    Running {
        me: None,
        groups: Vec::new(),
        now: Timestamp::UNIX_EPOCH,
    }
}

fn group_equal_to(group: &str) -> Condition {
    let test = Test::Eq(json!(group));
    let on = Operand::Builtin(BuiltinValue::Group);
    Condition { on, test }
}

#[test]
fn me_becomes_equal_to_the_user_in_conditions_and_groups() {
    let query = Query::new()
        .with(Operand::Builtin(BuiltinValue::Assignee), Test::Me)
        .with_any(vec![assignee_is_me()]);

    let resolved = query.resolve(&adam_on("2026-10-13")).unwrap();

    let expected = Test::Eq(json!("adam"));
    assert_eq!(resolved.conditions[0].test, expected);
    assert_eq!(resolved.any_of[0][0].test, expected);
}

#[test]
fn a_query_testing_me_or_my_groups_is_refused_when_nobody_is_named() {
    let by_me = Query::new().with_any(vec![assignee_is_me()]);
    let by_my_groups = Query::new().with_any(vec![group_is_mine()]);

    assert_eq!(by_me.resolve(&nobody()), Err(QueryError::MeNotSet));
    assert_eq!(by_my_groups.resolve(&nobody()), Err(QueryError::MeNotSet));
}

#[test]
fn a_query_without_me_or_relative_times_runs_as_given() {
    let query = Query::new().with(Operand::Created, Test::Present);

    assert_eq!(query.resolve(&nobody()), Ok(query));
}

#[test]
fn me_left_in_a_query_is_refused_when_planned() {
    let (library, catalog) = catalog_with_change();
    let query = Query::new().with(Operand::Builtin(BuiltinValue::Assignee), Test::Me);

    assert_eq!(query.plan(&catalog, &library), Err(QueryError::MeNotSet));
}

#[test]
fn me_and_my_groups_read_back_as_words() {
    let query: Query = serde_json::from_value(json!({
        "conditions": [{ "on": { "builtin": "assignee" }, "test": "me" }],
        "any_of": [[{ "on": { "builtin": "assignment_group" }, "test": "my_groups" }]]
    }))
    .unwrap();

    assert_eq!(query.conditions[0], assignee_is_me());
    assert_eq!(query.any_of[0][0], group_is_mine());
}

#[test]
fn my_groups_becomes_a_group_with_one_alternative_per_group_of_me() {
    let query = Query::new().with(Operand::Builtin(BuiltinValue::Group), Test::MyGroups);

    let resolved = query.resolve(&adam_on("2026-10-13")).unwrap();

    assert!(resolved.conditions.is_empty());
    assert_eq!(
        resolved.any_of,
        [vec![group_equal_to("dba"), group_equal_to("ops")]]
    );
}

#[test]
fn my_groups_among_alternatives_is_spread_into_them() {
    let query = Query::new().with_any(vec![assignee_is_me(), group_is_mine()]);

    let resolved = query.resolve(&adam_on("2026-10-13")).unwrap();

    let alternatives = &resolved.any_of[0];
    assert_eq!(alternatives.len(), 3);
    assert_eq!(
        alternatives[1..],
        [group_equal_to("dba"), group_equal_to("ops")]
    );
}

#[test]
fn my_groups_of_me_in_no_group_holds_for_no_record() {
    let alone = Running {
        groups: Vec::new(),
        ..adam_on("2026-10-13")
    };
    let required = Query::new().with(Operand::Builtin(BuiltinValue::Group), Test::MyGroups);
    let alternative = Query::new().with_any(vec![group_is_mine()]);

    for query in [required, alternative] {
        let resolved = query.resolve(&alone).unwrap();

        assert_eq!(resolved.limit, Some(0));
        assert!(resolved.any_of.is_empty());
    }
}

#[test]
fn an_any_of_group_given_empty_is_still_refused_when_planned() {
    let (library, catalog) = catalog_with_change();
    let query = Query::new().with_any(Vec::new());

    let resolved = query.resolve(&adam_on("2026-10-13")).unwrap();

    assert_eq!(
        resolved.plan(&catalog, &library),
        Err(QueryError::EmptyAnyOf)
    );
}
