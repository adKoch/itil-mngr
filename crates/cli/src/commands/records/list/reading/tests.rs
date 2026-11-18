use kernel::{BuiltinValue, FieldDefinition, FieldKind, Operand, Sort, Test};
use serde_json::json;

use super::{read_filter, sort_of};
use crate::commands::records::values::test_clock::warsaw_morning;

fn fields() -> Vec<FieldDefinition> {
    vec![
        FieldDefinition::new("priority", FieldKind::Number),
        FieldDefinition::new("known_error", FieldKind::Bool),
        FieldDefinition::new("labels", FieldKind::List(Box::new(FieldKind::Number))),
        FieldDefinition::new("configuration_item", FieldKind::Text),
        FieldDefinition::new("planned_start", FieldKind::Datetime),
    ]
}

fn test_of(text: &str) -> Test {
    read_filter(text, &fields(), &warsaw_morning())
        .expect("the filter is read")
        .test
}

#[test]
fn every_operator_is_read_with_the_value_of_the_fields_kind() {
    assert_eq!(test_of("priority=2"), Test::Eq(json!(2)));
    assert_eq!(test_of("priority!=2"), Test::Ne(json!(2)));
    assert_eq!(test_of("priority<2"), Test::Lt(json!(2)));
    assert_eq!(test_of("priority<=2"), Test::Le(json!(2)));
    assert_eq!(test_of("priority>2.5"), Test::Gt(json!(2.5)));
    assert_eq!(test_of("priority>=2"), Test::Ge(json!(2)));
    assert_eq!(test_of("known_error=true"), Test::Eq(json!(true)));
}

#[test]
fn a_value_after_the_first_operator_keeps_its_own_operator_characters() {
    assert_eq!(test_of("configuration_item=a<=b"), Test::Eq(json!("a<=b")));
}

#[test]
fn a_list_is_tested_by_one_item_of_its_item_kind() {
    assert_eq!(test_of("labels=3"), Test::Eq(json!(3)));
}

#[test]
fn an_empty_value_tests_whether_a_value_is_held() {
    assert_eq!(test_of("configuration_item="), Test::Empty);
    assert_eq!(test_of("configuration_item!="), Test::Present);
}

#[test]
fn an_unreadable_filter_or_value_is_named() {
    let problem =
        |text| read_filter(text, &fields(), &warsaw_morning()).expect_err("the filter is refused");

    assert!(problem("priority").contains("\"priority\" is not a filter"));
    assert!(problem("=2").contains("\"=2\" is not a filter"));
    assert!(problem("priority!2").contains("is not a filter"));
    assert_eq!(
        problem("priority<=high"),
        "priority: \"high\" is not a number"
    );
}

#[test]
fn a_name_no_field_has_is_a_builtin_value_a_time_or_an_unknown_field() {
    let operand = |text| {
        read_filter(text, &fields(), &warsaw_morning())
            .expect("read")
            .on
    };

    assert_eq!(
        operand("assignee=adam"),
        Operand::Builtin(BuiltinValue::Assignee)
    );
    assert_eq!(operand("created>2026-01-01T00:00Z"), Operand::Created);
    assert_eq!(operand("updated_at>2026-01-01T00:00Z"), Operand::Updated);
    assert_eq!(operand("colour=red"), Operand::field("colour"));
}

#[test]
fn a_leading_dash_sorts_descending() {
    let sort = |key| sort_of(key, &fields());

    assert_eq!(
        sort("-updated"),
        Sort {
            by: Operand::Updated,
            descending: true
        }
    );
    assert_eq!(
        sort("priority"),
        Sort {
            by: Operand::field("priority"),
            descending: false
        }
    );
}

#[test]
fn a_typed_time_compares_with_the_utc_time_it_names() {
    let at = |text| Test::Lt(json!(text));

    assert_eq!(
        test_of("planned_start<today 18:00"),
        at("2026-11-18T17:00:00Z")
    );
    assert_eq!(test_of("due<+2h"), at("2026-11-18T11:15:00Z"));
    assert_eq!(test_of("created<-1d"), at("2026-11-17T09:15:00Z"));
    assert_eq!(
        test_of("updated<2026-01-01T00:00Z"),
        at("2026-01-01T00:00Z")
    );
}

#[test]
fn an_unreadable_time_names_the_name_and_the_input() {
    let problem = read_filter("due<soon", &fields(), &warsaw_morning()).expect_err("refused");

    assert!(problem.starts_with("due: cannot read time \"soon\": give now"));
}
