use super::*;

#[test]
fn front_matter_and_body_are_read_apart() {
    let text = "---\nid: TSK-1\ntitle: Fix it\n---\n\n# Fix it\n\nSome text.\n";

    let document = Document::parse(text).unwrap().unwrap();

    assert_eq!(document.value("id").unwrap().as_str(), Some("TSK-1"));
    assert_eq!(document.body, "# Fix it\n\nSome text.");
}

#[test]
fn a_file_without_front_matter_is_no_document() {
    assert!(Document::parse("# Notes\n\n---\n").unwrap().is_none());
    assert!(Document::parse("---\nid: TSK-1\n").unwrap().is_none());
}

#[test]
fn an_empty_front_matter_has_no_keys() {
    let document = Document::parse("---\n---\nbody").unwrap().unwrap();

    assert!(document.front_matter.is_empty());
}

#[test]
fn front_matter_that_is_not_a_mapping_is_refused() {
    let error = Document::parse("---\n- a\n- b\n---\n").err().unwrap();

    assert!(error.contains("not a mapping"), "{error}");
}

#[test]
fn windows_line_ends_are_read() {
    let document = Document::parse("---\r\nid: X-1\r\n---\r\nbody\r\n")
        .unwrap()
        .unwrap();

    assert_eq!(document.value("id").unwrap().as_str(), Some("X-1"));
}
