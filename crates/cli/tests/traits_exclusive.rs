mod traits_exclusive_support;

use serde_json::json;
use traits_exclusive_support::{
    FIELDS, RULE, add_trait, new_sandbox, show_json, show_text, stderr,
};

fn refusal(text: &str) -> String {
    let sandbox = new_sandbox();
    stderr(add_trait(&sandbox, "booking.toml", text).code(1))
}

#[test]
fn a_trait_file_with_the_rule_is_added_and_shown_in_words() {
    let sandbox = new_sandbox();
    add_trait(&sandbox, "booking.toml", &format!("{FIELDS}{RULE}")).success();

    let text = show_text(&sandbox);
    assert!(
        text.contains(
            "exclusive: no two open records with the same resource overlap from start to end"
        ),
        "{text}"
    );
}

#[test]
fn trait_show_json_gives_the_rule_as_stored() {
    let sandbox = new_sandbox();
    add_trait(&sandbox, "booking.toml", &format!("{FIELDS}{RULE}")).success();

    let shown = show_json(&sandbox);
    assert_eq!(
        shown["exclusive"],
        json!({"on": ["resource"], "start": "start", "end": "end"})
    );
}

#[test]
fn a_json_trait_file_takes_the_rule_in_its_json_form() {
    let sandbox = new_sandbox();
    let text = json!({
        "key": "booking", "name": "Booking",
        "fields": [
            {"name": "resource", "kind": "text"},
            {"name": "start", "kind": "datetime"},
            {"name": "end", "kind": "datetime"}
        ],
        "exclusive": {"on": ["resource"], "start": "start", "end": "end"}
    });
    add_trait(&sandbox, "booking.json", &text.to_string()).success();

    let shown = show_json(&sandbox);
    assert_eq!(shown["exclusive"]["on"], json!(["resource"]));
}

#[test]
fn a_rule_naming_a_missing_field_is_refused_naming_the_rule_and_the_field() {
    let rule = RULE.replace(r#"on = ["resource"]"#, r#"on = ["room"]"#);
    let message = refusal(&format!("{FIELDS}{rule}"));
    assert!(
        message.contains("exclusive window") && message.contains("\"room\""),
        "{message}"
    );
}

#[test]
fn a_rule_whose_start_is_not_a_datetime_is_refused_naming_the_field() {
    let rule = RULE.replace(r#"start = "start""#, r#"start = "resource""#);
    let message = refusal(&format!("{FIELDS}{rule}"));
    assert!(
        message.contains("exclusive window") && message.contains("\"resource\" is text"),
        "{message}"
    );
}

#[test]
fn an_unknown_key_in_the_rule_is_refused() {
    let message = refusal(&format!("{FIELDS}{RULE}until = \"end\"\n"));
    assert!(message.contains("until"), "{message}");
}

#[test]
fn a_trait_file_without_the_rule_is_stored_without_one() {
    let sandbox = new_sandbox();
    add_trait(&sandbox, "booking.toml", FIELDS).success();

    let shown = show_json(&sandbox);
    assert!(shown.get("exclusive").is_none(), "{shown}");
    assert!(!show_text(&sandbox).contains("exclusive"));
}
