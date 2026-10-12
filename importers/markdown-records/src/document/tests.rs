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
fn the_first_heading_is_the_first_line_opening_with_a_hash_and_a_space() {
    let text = "---\nid: X-1\n---\nIntro.\n## Section\n# The title \n# Another\n";

    let document = Document::parse(text).unwrap().unwrap();

    assert_eq!(document.first_heading().as_deref(), Some("The title"));
}

#[test]
fn a_comment_in_a_fenced_code_block_is_no_heading() {
    let text = "---\nid: X-1\n---\n```sh\n# a comment\n~~~\n# still code\n```\n# Real heading\n";

    let document = Document::parse(text).unwrap().unwrap();

    assert_eq!(document.first_heading().as_deref(), Some("Real heading"));
}

#[test]
fn a_heading_inside_a_tilde_fence_is_skipped_too() {
    let text = "---\nid: X-1\n---\n~~~\n# code\n~~~\n";

    let document = Document::parse(text).unwrap().unwrap();

    assert_eq!(document.first_heading(), None);
}

#[test]
fn a_body_without_a_heading_has_none() {
    let document = Document::parse("---\nid: X-1\n---\n## Only a section\n")
        .unwrap()
        .unwrap();

    assert_eq!(document.first_heading(), None);
}

#[test]
fn windows_line_ends_are_read() {
    let document = Document::parse("---\r\nid: X-1\r\n---\r\nbody\r\n")
        .unwrap()
        .unwrap();

    assert_eq!(document.value("id").unwrap().as_str(), Some("X-1"));
}
