use super::*;

fn text_of<'a>(front_matter: &'a FrontMatter, key: &str) -> Option<&'a str> {
    front_matter.mapping.get(key)?.as_str()
}

#[test]
fn valid_yaml_is_read_strictly_and_no_line_is_loose() {
    let front_matter = FrontMatter::parse("id: TSK-1\nblocked_by: [A, B]\n").unwrap();

    assert!(front_matter.loose_lines.is_empty());
    assert_eq!(
        front_matter.mapping["blocked_by"]
            .as_sequence()
            .unwrap()
            .len(),
        2
    );
}

#[test]
fn a_line_that_is_not_yaml_keeps_the_text_after_its_first_colon_and_space() {
    let yaml = "id: TSK-1\nrequirement: REQ-001 (rules: REQ-001-A §1–§4)\ntitle: T\n";

    let front_matter = FrontMatter::parse(yaml).unwrap();

    assert_eq!(
        text_of(&front_matter, "requirement"),
        Some("REQ-001 (rules: REQ-001-A §1–§4)")
    );
    assert_eq!(text_of(&front_matter, "title"), Some("T"));
    assert_eq!(front_matter.loose_lines, [3]);
}

#[test]
fn the_other_entries_keep_their_yaml_lists_and_comments() {
    let yaml = "# a comment\nlinks:\n- A\n- B\nnote: a: b\n\n";

    let front_matter = FrontMatter::parse(yaml).unwrap();

    assert_eq!(
        front_matter.mapping["links"].as_sequence().unwrap().len(),
        2
    );
    assert_eq!(text_of(&front_matter, "note"), Some("a: b"));
    assert_eq!(front_matter.loose_lines, [6]);
}

#[test]
fn a_broken_value_over_several_lines_is_refused() {
    let error = FrontMatter::parse("note: a: b\n  more\n").err().unwrap();

    assert!(error.starts_with("unreadable front matter"), "{error}");
}

#[test]
fn a_key_repeated_beside_a_loose_line_is_refused_by_its_line_and_name() {
    let error = FrontMatter::parse("id: A\nnote: a: b\nid: B\n")
        .err()
        .unwrap();

    assert_eq!(
        error,
        "unreadable front matter: line 4 repeats the key `id`"
    );
}

#[test]
fn a_loose_line_repeating_a_key_is_named_too() {
    let error = FrontMatter::parse("note: x\nnote: a: b\n").err().unwrap();

    assert_eq!(
        error,
        "unreadable front matter: line 3 repeats the key `note`"
    );
}

#[test]
fn a_broken_line_without_a_colon_and_space_is_refused() {
    let error = FrontMatter::parse("id: A\n[unclosed\n").err().unwrap();

    assert!(error.starts_with("unreadable front matter"), "{error}");
}
