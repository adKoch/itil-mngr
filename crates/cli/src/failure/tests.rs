use kernel::{Problem, Reason, RecordError};
use serde_json::json;
use storage::StorageError;

use super::Failure;
use crate::report::Report;

fn invalid_record() -> Failure {
    let problems = vec![
        Problem::new("title", Reason::Required),
        Problem::new("severity", Reason::UnknownField),
    ];
    Failure::Refused(StorageError::Record(RecordError::Invalid { problems }))
}

#[test]
fn an_invalid_record_lists_every_problem_on_its_own_line() {
    let lines = invalid_record().human();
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
fn refusals_exit_with_1_and_groups_not_built_with_2() {
    assert_eq!(invalid_record().exit_code(), 1);
    assert_eq!(Failure::NotBuilt { group: "trait" }.exit_code(), 2);
}

#[test]
fn a_rejection_with_problems_lists_them_and_without_them_shows_its_message() {
    let listed = Failure::rejected("bad input", vec!["a".to_owned(), "b".to_owned()]);
    let single = Failure::rejected("unreadable file", Vec::new());

    assert_eq!(listed.problems(), vec!["a", "b"]);
    assert_eq!(listed.json()["error"], "bad input");
    assert_eq!(single.human(), "error: unreadable file");
    assert_eq!(single.exit_code(), 1);
}

#[test]
fn a_group_not_built_says_so_in_json_too() {
    let value = Failure::NotBuilt { group: "link" }.json();
    let expected = json!({
        "error": "`itil link` is not built yet",
        "problems": ["`itil link` is not built yet"],
    });
    assert_eq!(value, expected);
}
