use serde_json::json;

use crate::builtin::BuiltinValue;
use crate::fixtures::catalog_with_change;
use crate::query::{Operand, Query, QueryError, Test};
use crate::types::StateCategory;

use super::*;

fn added(views: &mut Views, view: View) -> Result<View, ViewError> {
    let (library, catalog) = catalog_with_change();
    views.add(view, &catalog, &library).cloned()
}

fn active_changes() -> View {
    View::new(
        "active",
        "Active changes",
        Query::new().in_category(StateCategory::Active),
    )
}

#[test]
fn a_view_is_kept_and_found_by_its_key() {
    let mut views = Views::new();

    added(&mut views, active_changes()).unwrap();

    assert_eq!(views.get("active"), Some(&active_changes()));
}

#[test]
fn a_view_naming_an_unknown_field_is_refused_naming_view_and_field() {
    let query = Query::new().with(Operand::field("colour"), Test::Present);

    let error = added(&mut Views::new(), View::new("odd", "Odd", query)).unwrap_err();

    let expected = QueryError::UnknownField("colour".into());
    assert_eq!(
        error,
        ViewError::Query {
            key: "odd".into(),
            error: expected
        }
    );
}

#[test]
fn a_view_comparing_with_me_is_checked_without_me() {
    let query = Query::new().with(Operand::Builtin(BuiltinValue::Assignee), Test::Me);

    let kept = added(&mut Views::new(), View::new("mine", "Mine", query));

    assert!(kept.is_ok(), "{kept:?}");
}

#[test]
fn a_view_with_relative_times_and_my_groups_is_checked_without_a_clock_or_me() {
    let coming_up = Query::new()
        .with(
            Operand::field("planned_start"),
            Test::Ge(json!({ "now": "0s" })),
        )
        .with(
            Operand::field("planned_start"),
            Test::Lt(json!({ "now": "7d" })),
        )
        .with(Operand::Builtin(BuiltinValue::Group), Test::MyGroups);

    let kept = added(&mut Views::new(), View::new("soon", "Soon", coming_up));

    assert!(kept.is_ok(), "{kept:?}");
}

#[test]
fn a_view_with_an_unreadable_relative_time_is_refused_naming_it() {
    let query = Query::new().with(Operand::Updated, Test::Ge(json!({ "now": "yesterday" })));

    let error = added(&mut Views::new(), View::new("recent", "Recent", query)).unwrap_err();

    let operand = "updated_at".to_owned();
    let given = r#"{"now":"yesterday"}"#.to_owned();
    let error_of_query = QueryError::UnreadableRelativeTime { operand, given };
    let key = "recent".to_owned();
    assert_eq!(
        error,
        ViewError::Query {
            key,
            error: error_of_query
        }
    );
}

#[test]
fn a_view_testing_my_groups_on_a_datetime_is_refused_naming_it() {
    let query = Query::new().with(Operand::field("planned_start"), Test::MyGroups);

    let error = added(&mut Views::new(), View::new("odd", "Odd", query)).unwrap_err();

    assert_eq!(
        error.to_string(),
        "view \"odd\": planned_start: expected a value of kind datetime"
    );
}

#[test]
fn keys_in_use_with_spaces_or_blank_names_are_refused() {
    let mut views = Views::new();
    added(&mut views, active_changes()).unwrap();
    let spaced = View::new("my view", "Mine", Query::new());
    let unnamed = View::new("unnamed", " ", Query::new());

    assert!(matches!(
        added(&mut views, active_changes()),
        Err(ViewError::KeyInUse { .. })
    ));
    assert!(matches!(
        added(&mut views, spaced),
        Err(ViewError::KeyWithSpace { .. })
    ));
    assert!(matches!(
        added(&mut views, unnamed),
        Err(ViewError::BlankName { .. })
    ));
}

#[test]
fn a_removed_view_is_gone_and_an_unknown_one_refused() {
    let mut views = Views::new();
    added(&mut views, active_changes()).unwrap();

    assert_eq!(views.remove("active"), Ok(active_changes()));
    assert_eq!(views.get("active"), None);
    assert!(matches!(
        views.remove("active"),
        Err(ViewError::Unknown { .. })
    ));
}

#[test]
fn a_stored_view_with_an_unknown_key_is_refused() {
    let stored = json!({ "key": "a", "name": "A", "query": {}, "colour": "red" });

    let error = serde_json::from_value::<View>(stored).unwrap_err();

    assert!(error.to_string().contains("colour"), "{error}");
}

#[test]
fn a_view_showing_values_of_its_types_is_kept_with_its_columns() {
    let columns = vec![Operand::field("planned_start"), Operand::Updated];
    let view = active_changes().showing(columns.clone());

    let kept = added(&mut Views::new(), view).unwrap();

    assert_eq!(kept.columns, columns);
}

#[test]
fn a_column_no_queried_type_has_is_refused_naming_view_and_field() {
    let view = active_changes().showing(vec![Operand::field("colour")]);

    let error = added(&mut Views::new(), view).unwrap_err();

    assert_eq!(
        error.to_string(),
        "view \"active\", column: no type queried has a field \"colour\""
    );
}

#[test]
fn a_view_with_more_columns_than_the_bound_is_refused_naming_view_and_bound() {
    let at_bound = vec![Operand::Updated; MOST_COLUMNS];
    let over = vec![Operand::Updated; MOST_COLUMNS + 1];

    let kept = added(&mut Views::new(), active_changes().showing(at_bound));
    let error = added(&mut Views::new(), active_changes().showing(over)).unwrap_err();

    assert!(kept.is_ok(), "{kept:?}");
    assert_eq!(
        error.to_string(),
        "view \"active\" shows at most 10 columns"
    );
}

#[test]
fn a_view_stored_before_columns_reads_back_without_any_and_is_written_the_same() {
    let stored = json!({ "key": "a", "name": "A", "description": "", "query": {} });

    let view = serde_json::from_value::<View>(stored.clone()).unwrap();

    assert!(view.columns.is_empty());
    assert_eq!(serde_json::to_value(&view).unwrap(), stored);
}
