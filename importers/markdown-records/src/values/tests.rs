use super::*;

fn yaml(text: &str) -> Value {
    serde_norway::from_str(text).unwrap()
}

#[test]
fn scalars_keep_their_text() {
    assert_eq!(set_text(&yaml("3")).unwrap().as_deref(), Some("3"));
    assert_eq!(set_text(&yaml("2.5")).unwrap().as_deref(), Some("2.5"));
    assert_eq!(set_text(&yaml("true")).unwrap().as_deref(), Some("true"));
    assert_eq!(
        set_text(&yaml("normal")).unwrap().as_deref(),
        Some("normal")
    );
}

#[test]
fn a_date_stays_the_text_it_was_written_as() {
    assert_eq!(
        set_text(&yaml("2026-10-11")).unwrap().as_deref(),
        Some("2026-10-11")
    );
}

#[test]
fn a_list_becomes_comma_separated_items() {
    assert_eq!(
        set_text(&yaml("[a, 2, true]")).unwrap().as_deref(),
        Some("a,2,true")
    );
}

#[test]
fn an_empty_value_sets_nothing() {
    assert_eq!(set_text(&yaml("~")).unwrap(), None);
}

#[test]
fn a_nested_value_is_refused() {
    assert!(set_text(&yaml("{a: 1}")).is_err());
    assert!(set_text(&yaml("[[a]]")).is_err());
}

#[test]
fn a_reference_names_one_id_or_a_list_of_them() {
    assert_eq!(ids(&yaml("REQ-001")).unwrap(), ["REQ-001"]);
    assert_eq!(ids(&yaml("[TSK-1, TSK-2]")).unwrap(), ["TSK-1", "TSK-2"]);
    assert!(ids(&yaml("~")).unwrap().is_empty());
}

#[test]
fn a_list_item_holding_a_comma_is_refused() {
    let problem = set_text(&yaml("[a, \"b,c\"]")).unwrap_err();

    assert!(problem.contains("\"b,c\""), "{problem}");
}
