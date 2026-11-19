use jiff::tz::TimeZone;
use kernel::{BuiltinValue, FieldKind};
use serde_json::json;

use super::{builtin_text, cell_text, shown_field, shown_value};
use crate::context::TimeWriter;

fn warsaw() -> TimeWriter {
    TimeWriter::local(
        TimeZone::posix("CET-1CEST,M3.5.0,M10.5.0/3").expect("the Warsaw rule is POSIX"),
    )
}

#[test]
fn a_stored_time_is_shown_for_people_in_the_local_zone() {
    let shown = shown_value(&json!("2026-11-19T08:00:00Z"), &warsaw());

    assert_eq!(shown, "19.11.2026 09:00");
}

#[test]
fn a_stored_time_is_shown_in_utc_when_asked() {
    let shown = shown_value(&json!("2026-11-18T09:15:00Z"), &TimeWriter::utc());

    assert_eq!(shown, "18.11.2026 09:15 UTC");
}

#[test]
fn values_that_are_no_time_are_shown_as_json() {
    let times = warsaw();

    assert_eq!(shown_value(&json!("tomorrow"), &times), "\"tomorrow\"");
    assert_eq!(shown_value(&json!(["a", "b"]), &times), "[\"a\",\"b\"]");
    assert_eq!(shown_value(&json!(3), &times), "3");
}

#[test]
fn each_time_of_a_list_is_shown_for_people() {
    let list = json!(["2026-11-19T08:00:00Z", "2026-11-19T09:30:00Z"]);

    assert_eq!(
        shown_value(&list, &warsaw()),
        "[19.11.2026 09:00,19.11.2026 10:30]"
    );
}

#[test]
fn only_the_due_of_the_builtin_values_is_a_time() {
    let times = warsaw();

    let due = builtin_text(BuiltinValue::Due, "2026-11-19T08:00:00Z", &times);
    let assignee = builtin_text(BuiltinValue::Assignee, "2026-11-19T08:00:00Z", &times);

    assert_eq!(due, "19.11.2026 09:00");
    assert_eq!(assignee, "2026-11-19T08:00:00Z");
}

#[test]
fn a_cell_writes_times_for_people_and_texts_without_quotes() {
    let times = warsaw();

    assert_eq!(
        cell_text(&json!("2026-11-18T09:15:00Z"), &times),
        "18.11.2026 10:15"
    );
    assert_eq!(cell_text(&json!(["db-1", "db-2"]), &times), "db-1, db-2");
    assert_eq!(cell_text(&json!(null), &times), "-");
}

#[test]
fn record_show_writes_a_datetime_field_for_people_by_its_kind() {
    let times = warsaw();
    let list = FieldKind::List(Box::new(FieldKind::Datetime));

    let single = shown_field(
        &json!("2026-11-19T08:00:00Z"),
        Some(&FieldKind::Datetime),
        &times,
    );
    let items = shown_field(&json!(["2026-11-19T08:00:00Z"]), Some(&list), &times);

    assert_eq!(single, "19.11.2026 09:00");
    assert_eq!(items, "[19.11.2026 09:00]");
}

#[test]
fn record_show_keeps_a_text_field_holding_a_time_as_quoted_text() {
    let stored = json!("2026-11-19T08:00:00Z");

    let text = shown_field(&stored, Some(&FieldKind::Text), &warsaw());
    let unknown = shown_field(&stored, None, &warsaw());

    assert_eq!(text, "\"2026-11-19T08:00:00Z\"");
    assert_eq!(unknown, "\"2026-11-19T08:00:00Z\"");
}
