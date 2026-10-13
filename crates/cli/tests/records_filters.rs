//! TSK-036: `record list` filters, sorts and limits in the database (REQ-002 §2.2).

mod records_filters_support;

use records_filters_support::Itil;

#[test]
fn field_filters_list_only_the_matching_records_in_text_and_json() {
    let itil = Itil::with_four_records();
    let options = [
        "--type",
        "incident",
        "--where",
        "configuration_item=pg-main-01",
        "--where",
        "priority<=2",
    ];

    let text = itil.succeeds(&[&["record", "list"], &options[..]].concat());

    assert_eq!(text, "INC-1  in_progress   Checkout down\n");
    assert_eq!(itil.keys_listed(&options), ["INC-1"]);
}

#[test]
fn each_category_tag_builtin_and_text_filter_narrows_alone() {
    let itil = Itil::with_four_records();
    let listed = |options: &[&str]| itil.keys_listed(options);

    assert_eq!(listed(&["--category", "active"]), ["INC-1"]);
    assert_eq!(listed(&["--tag", "prod"]), ["INC-1", "INC-3"]);
    assert_eq!(listed(&["--assignee", "adam"]), ["INC-1"]);
    assert_eq!(listed(&["--unassigned"]), ["INC-2", "INC-3", "PRB-1"]);
    assert_eq!(listed(&["--scope", "checkout"]), ["INC-1"]);
    assert_eq!(listed(&["--due-before", "2026-11-02T00:00Z"]), ["INC-1"]);
    assert_eq!(listed(&["--text", "checkout"]), ["INC-1", "INC-3"]);
}

#[test]
fn filters_given_together_must_all_hold() {
    let itil = Itil::with_four_records();

    let all_of_them = itil.keys_listed(&[
        "--category",
        "active",
        "--tag",
        "prod",
        "--assignee",
        "adam",
        "--scope",
        "checkout",
        "--due-before",
        "2026-11-02T00:00Z",
        "--text",
        "checkout",
    ]);
    let none_holds_both = itil.keys_listed(&["--tag", "prod", "--unassigned", "--text", "down"]);

    assert_eq!(all_of_them, ["INC-1"]);
    assert!(none_holds_both.is_empty());
}

#[test]
fn sort_keys_apply_in_order_and_the_limit_cuts_the_list() {
    let itil = Itil::with_four_records();
    let sorted = ["--sort", "priority", "--sort", "-updated"];

    let all = itil.keys_listed(&sorted);
    let first_three = itil.keys_listed(&[&sorted[..], &["--limit", "3"]].concat());

    assert_eq!(all, ["INC-1", "PRB-1", "INC-3", "INC-2"]);
    assert_eq!(first_three, ["INC-1", "PRB-1", "INC-3"]);
}

#[test]
fn a_field_filter_reaches_every_type_that_has_the_field() {
    let itil = Itil::with_four_records();

    let listed = itil.keys_listed(&["--where", "priority=2", "--where", "configuration_item!="]);

    assert_eq!(listed, ["INC-3", "PRB-1"]);
}
