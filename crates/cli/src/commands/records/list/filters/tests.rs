use clap::Parser;
use kernel::{BuiltinValue, Operand, Query, StateCategory, Test};
use serde_json::json;

use super::{FilterArgs, MAX_REPEATED, MAX_SORT_KEYS, MAX_TEXT};
use crate::commands::records::values::test_clock::warsaw_morning;

#[derive(Parser)]
struct Options {
    #[command(flatten)]
    filters: FilterArgs,
}

fn filters(arguments: &[&str]) -> FilterArgs {
    let all = [&["list"], arguments].concat();
    Options::try_parse_from(all)
        .expect("the options parse")
        .filters
}

fn repeated(option: &str, value: &str, times: usize) -> Vec<String> {
    (0..times)
        .flat_map(|_| [option.to_owned(), value.to_owned()])
        .collect()
}

fn bound_problem(arguments: &[String]) -> Option<String> {
    let arguments: Vec<&str> = arguments.iter().map(String::as_str).collect();
    let refused = filters(&arguments).check_bounds().err()?;
    Some(refused.to_string())
}

#[test]
fn each_repeated_option_is_refused_over_its_limit_naming_it() {
    let at_limit = repeated("--tag", "prod", MAX_REPEATED);
    let over = repeated("--where", "a=1", MAX_REPEATED + 1);
    let sorts = repeated("--sort", "priority", MAX_SORT_KEYS + 1);

    assert_eq!(bound_problem(&at_limit), None);
    assert_eq!(
        bound_problem(&over).as_deref(),
        Some("--where can be given at most 50 times")
    );
    assert!(bound_problem(&sorts).is_some_and(|problem| problem.starts_with("--sort")));
}

#[test]
fn a_text_over_its_limit_is_refused() {
    let long = "x".repeat(MAX_TEXT + 1);
    let refused = bound_problem(&["--text".to_owned(), long]);

    assert_eq!(
        refused.as_deref(),
        Some("--text can be at most 1000 characters long")
    );
}

/// The query the options build, with no fields, at the test time.
fn narrowed(given: &FilterArgs) -> Query {
    given
        .narrow(Query::new(), &[], &warsaw_morning())
        .expect("the query is built")
}

#[test]
fn the_builtin_options_become_conditions_on_the_builtin_values() {
    let given = filters(&[
        "--unassigned",
        "--scope",
        "checkout",
        "--due-before",
        "2026-11-01T00:00Z",
    ]);

    let query = narrowed(&given);

    let tests: Vec<(Operand, Test)> = query
        .conditions
        .into_iter()
        .map(|c| (c.on, c.test))
        .collect();
    assert_eq!(
        tests,
        [
            (Operand::Builtin(BuiltinValue::Assignee), Test::Empty),
            (
                Operand::Builtin(BuiltinValue::Scope),
                Test::Eq(json!("checkout"))
            ),
            (
                Operand::Builtin(BuiltinValue::Due),
                Test::Lt(json!("2026-11-01T00:00Z"))
            ),
        ]
    );
}

#[test]
fn due_before_reads_a_typed_time_and_names_one_it_cannot_read() {
    let typed = filters(&["--due-before", "tomorrow"]);
    let unreadable = filters(&["--due-before", "soon"]);

    let mut query = narrowed(&typed);
    let refused = unreadable.narrow(Query::new(), &[], &warsaw_morning());

    let due = query.conditions.remove(0).test;
    assert_eq!(due, Test::Lt(json!("2026-11-18T23:00:00Z")));
    let refused = refused.expect_err("refused").to_string();
    assert!(refused.starts_with("--due-before: cannot read time \"soon\""));
}

#[test]
fn categories_are_read_and_an_unknown_one_is_named() {
    let known = filters(&["--category", "active", "--category", "done"]);
    let unknown = filters(&["--category", "busy"]);

    let query = narrowed(&known);
    let refused = unknown
        .narrow(Query::new(), &[], &warsaw_morning())
        .expect_err("refused");

    assert_eq!(
        query.categories,
        [StateCategory::Active, StateCategory::Done]
    );
    assert!(refused.problems()[0].starts_with("there is no category \"busy\""));
}

#[test]
fn a_sort_key_may_start_with_a_dash() {
    let given = filters(&["--sort", "-updated", "--limit", "5"]);

    let query = narrowed(&given);

    assert!(query.sort[0].descending);
    assert_eq!(query.limit, Some(5));
}
