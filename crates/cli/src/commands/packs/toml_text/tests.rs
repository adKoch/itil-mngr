use kernel::{FieldDefinition, FieldKind, RecordType, Trait, Workflow};
use serde_json::{Value, json};
use storage::Pack;

use super::document;
use crate::commands::packs::file::{pack_text, parse_pack};
use crate::pack::itil_pack;

fn read_back(value: &Value) -> Value {
    let text = document(value.as_object().unwrap());
    let parsed: toml::Value =
        toml::from_str(&text).unwrap_or_else(|error| panic!("{error}\n{text}"));
    serde_json::to_value(parsed).unwrap()
}

#[test]
fn the_itil_pack_reads_back_unchanged() {
    let pack = itil_pack();

    let read = parse_pack(&pack_text(&pack)).unwrap();

    assert_eq!(read, pack);
}

#[test]
fn strings_that_need_escapes_read_back_unchanged() {
    let awkward = "a \"quote\", a \\ backslash,\nnew line, tab\t, delete \u{7f}, bell \u{7}, ü";
    let value = json!({ "items": [{ "key": "k", "text": awkward }] });

    assert_eq!(read_back(&value), value);
}

#[test]
fn keys_that_are_not_bare_are_quoted() {
    let value =
        json!({ "items": [{ "key": "k", "rules": { "in review": ["a"], "": ["b"], "x.y": [] } }] });

    assert_eq!(read_back(&value), value);
}

#[test]
fn nested_lists_tables_and_numbers_read_back_unchanged() {
    let value = json!({
        "items": [{
            "key": "k",
            "kind": { "list": "text" },
            "limits": [1.5, -2.0, 1e300],
            "count": 3,
            "flag": true,
            "pairs": [{ "from": "a", "to": "b" }],
            "empty_list": [],
            "empty_table": {},
            "rows": [{ "name": "n", "deep": { "list": { "list": "text" } } }]
        }]
    });

    assert_eq!(read_back(&value), value);
}

#[test]
fn a_trait_with_every_field_option_reads_back_unchanged() {
    let field = FieldDefinition {
        required: true,
        min: Some(0.5),
        max: Some(10.0),
        values: vec!["low".to_owned(), "high".to_owned()],
        ..FieldDefinition::new("level", FieldKind::List(Box::new(FieldKind::Enum)))
    };
    let workflow = Workflow::chain(&["new", "done"]);
    let pack = Pack {
        traits: vec![Trait::new("rated", "Rated").with_field(field)],
        types: vec![
            RecordType::new("item", "Item", "ITM", workflow).requiring_on("done", &["level"]),
        ],
    };

    assert_eq!(parse_pack(&pack_text(&pack)).unwrap(), pack);
}

#[test]
fn each_item_starts_with_its_key() {
    let text = pack_text(&itil_pack());

    let first_lines: Vec<&str> = text
        .split("\n[[traits]]\n")
        .skip(1)
        .map(|item| item.lines().next().unwrap())
        .collect();

    assert!(
        first_lines.iter().all(|line| line.starts_with("key = ")),
        "{text}"
    );
}
