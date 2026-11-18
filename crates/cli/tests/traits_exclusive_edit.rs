mod traits_exclusive_support;

use serde_json::json;
use traits_exclusive_support::{FIELDS, RULE, booking_added, edit_trait, show_json, stderr};

const NOTE: &str = r#"
[[fields]]
name = "note"
kind = "text"
"#;

const SWAPPED_RULE: &str = r#"
[exclusive]
on = ["resource"]
start = "end"
end = "start"
"#;

fn assert_names_the_rule(message: &str) {
    assert!(
        message.contains("exclusive window") && message.contains("\"booking\""),
        "{message}"
    );
}

#[test]
fn an_edit_file_holding_the_stored_rule_is_accepted() {
    let sandbox = booking_added(&format!("{FIELDS}{RULE}"));
    edit_trait(&sandbox, &format!("{FIELDS}{NOTE}{RULE}")).success();

    let shown = show_json(&sandbox);
    assert_eq!(shown["fields"][3]["name"], "note");
    assert_eq!(shown["exclusive"]["start"], "start");
}

#[test]
fn an_edit_file_changing_the_rule_is_refused_and_the_rule_stays() {
    let sandbox = booking_added(&format!("{FIELDS}{RULE}"));
    let message = stderr(edit_trait(&sandbox, &format!("{FIELDS}{SWAPPED_RULE}")).code(1));
    assert_names_the_rule(&message);

    let shown = show_json(&sandbox);
    assert_eq!(
        shown["exclusive"],
        json!({"on": ["resource"], "start": "start", "end": "end"})
    );
}

#[test]
fn an_edit_file_without_the_stored_rule_is_refused() {
    let sandbox = booking_added(&format!("{FIELDS}{RULE}"));
    let message = stderr(edit_trait(&sandbox, FIELDS).code(1));
    assert_names_the_rule(&message);
    assert!(show_json(&sandbox).get("exclusive").is_some());
}

#[test]
fn an_edit_file_adding_a_rule_is_refused_and_none_is_stored() {
    let sandbox = booking_added(FIELDS);
    let message = stderr(edit_trait(&sandbox, &format!("{FIELDS}{RULE}")).code(1));
    assert_names_the_rule(&message);

    let shown = show_json(&sandbox);
    assert!(shown.get("exclusive").is_none(), "{shown}");
    assert_eq!(shown["version"], 1);
}
