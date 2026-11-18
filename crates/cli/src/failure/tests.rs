use jiff::tz::TimeZone;
use kernel::{Problem, Reason, RecordError, ViewError};
use serde_json::json;
use storage::{HeldWindow, StorageError, ViewsError};

use super::Failure;
use crate::context::TimeWriter;
use crate::report::Report;

/// The text of a failure, its times in UTC.
fn shown(failure: &Failure) -> String {
    failure.for_people(&TimeWriter::utc()).human()
}

fn invalid_record() -> Failure {
    let problems = vec![
        Problem::new("title", Reason::Required),
        Problem::new("severity", Reason::UnknownField),
    ];
    Failure::Refused(StorageError::Record(RecordError::Invalid { problems }))
}

#[test]
fn an_invalid_record_lists_every_problem_on_its_own_line() {
    let lines = shown(&invalid_record());
    assert_eq!(lines.lines().count(), 2);
    assert!(lines.lines().all(|line| line.starts_with("error: ")));
}

#[test]
fn json_holds_the_summary_and_the_list_of_problems() {
    let value = invalid_record().json();
    assert_eq!(value["error"], "the record is invalid");
    assert_eq!(value["problems"].as_array().map(Vec::len), Some(2));
}

#[test]
fn a_refusal_with_one_cause_is_one_problem() {
    let failure = Failure::Refused(StorageError::UnknownType("change".to_owned()));
    assert_eq!(failure.problems(), vec!["there is no type \"change\""]);
}

#[test]
fn a_view_the_kernel_refuses_is_one_line_with_its_text() {
    let refusal = ViewError::Unknown {
        key: "x".to_owned(),
    };
    let failure = Failure::from(ViewsError::from(refusal));

    assert_eq!(shown(&failure), "error: there is no view \"x\"");
    assert_eq!(failure.json()["error"], "there is no view \"x\"");
    assert_eq!(failure.exit_code(), 1);
}

#[test]
fn a_storage_failure_of_the_views_stays_a_storage_refusal() {
    let cause = StorageError::UnknownType("change".to_owned());
    let failure = Failure::from(ViewsError::Storage(cause));

    assert!(matches!(
        failure,
        Failure::Refused(StorageError::UnknownType(_))
    ));
}

#[test]
fn refusals_exit_with_1() {
    assert_eq!(invalid_record().exit_code(), 1);
}

#[test]
fn a_rejection_with_problems_lists_them_and_without_them_shows_its_message() {
    let listed = Failure::rejected("bad input", vec!["a".to_owned(), "b".to_owned()]);
    let single = Failure::rejected("unreadable file", Vec::new());

    assert_eq!(listed.problems(), vec!["a", "b"]);
    assert_eq!(listed.json()["error"], "bad input");
    assert_eq!(shown(&single), "error: unreadable file");
    assert_eq!(single.exit_code(), 1);
}

fn conflict() -> Failure {
    let on = json!({ "resource": "DB-3" });
    let held = HeldWindow {
        id: "r5".to_owned(),
        key: "RSV-5".to_owned(),
        trait_key: "booking".to_owned(),
        on: on.as_object().cloned().unwrap_or_default(),
        start: "2026-11-18T10:00:00Z".to_owned(),
        end: "2026-11-18T14:30:00Z".to_owned(),
        holder: Some("alice".to_owned()),
    };
    Failure::Refused(StorageError::WindowConflict { held: vec![held] })
}

#[test]
fn a_conflict_exits_with_3_and_names_what_is_held_by_whom_until_when() {
    let failure = conflict();

    assert_eq!(failure.exit_code(), 3);
    assert_eq!(
        shown(&failure),
        "error: DB-3 is held by alice from 18.11.2026 10:00 UTC until 18.11.2026 14:30 UTC (RSV-5)"
    );
}

#[test]
fn a_conflict_names_its_times_in_the_local_zone() {
    let warsaw = TimeZone::posix("CET-1CEST,M3.5.0,M10.5.0/3").expect("a valid POSIX rule");
    let times = TimeWriter::local(warsaw);

    assert_eq!(
        conflict().for_people(&times).human(),
        "error: DB-3 is held by alice from 18.11.2026 11:00 until 18.11.2026 15:30 (RSV-5)"
    );
}

#[test]
fn a_conflict_in_json_lists_each_record_with_its_holder_and_window() {
    let value = conflict().json();

    assert_eq!(
        value["error"],
        "the window overlaps open records with the same key"
    );
    assert_eq!(
        value["problems"][0],
        "DB-3 is held by alice from 2026-11-18T10:00:00Z until 2026-11-18T14:30:00Z (RSV-5)"
    );
    assert_eq!(value["conflicts"][0]["key"], "RSV-5");
    assert_eq!(value["conflicts"][0]["holder"], "alice");
    assert_eq!(value["conflicts"][0]["end"], "2026-11-18T14:30:00Z");
}
