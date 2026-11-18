//! TSK-036: a `record list` filter the tool cannot answer is refused with exit code 1, naming it.

mod records_filters_support;

use records_filters_support::Itil;

fn refusal_of(options: &[&str]) -> (Option<i32>, String) {
    let itil = Itil::with_four_records();
    itil.refusal(&[&["record", "list"], options].concat())
}

#[test]
fn an_unknown_field_is_named() {
    let refused = refusal_of(&["--where", "colour=red"]);

    assert_eq!(
        refused,
        (
            Some(1),
            "error: no type queried has a field \"colour\"\n".to_owned()
        )
    );
}

#[test]
fn a_field_of_a_type_not_listed_is_unknown() {
    let refused = refusal_of(&["--type", "incident", "--where", "known_error=true"]);

    assert_eq!(refused.0, Some(1));
    assert!(refused.1.contains("field \"known_error\""));
}

#[test]
fn an_unknown_category_is_named_with_the_known_ones() {
    let (code, stderr) = refusal_of(&["--category", "busy"]);

    assert_eq!(code, Some(1));
    assert!(stderr.contains("there is no category \"busy\"; the categories are new, active"));
}

#[test]
fn a_value_of_the_wrong_kind_is_named() {
    let number = refusal_of(&["--where", "priority<=high"]);
    let time = refusal_of(&["--due-before", "soon"]);
    let unordered = refusal_of(&["--where", "configuration_item<x"]);

    assert_eq!(
        number,
        (
            Some(1),
            "error: priority: \"high\" is not a number\n".to_owned()
        )
    );
    assert_eq!(
        time,
        (
            Some(1),
            "error: --due-before: cannot read time \"soon\": give now, +2h, -30m, +1d (s, m, h, d, w), \
             today or tomorrow with an optional HH:MM, DD.MM.YYYY with an optional HH:MM or HH:MM:SS \
             and an optional UTC (18.11.2026 14:30, 18.11.2026 14:30:15, 18.11.2026), \
             or ISO 8601 (2026-11-20T08:00Z, \
             2026-11-20T09:00+01:00, 2026-11-20)\n"
                .to_owned()
        )
    );
    assert_eq!(unordered.0, Some(1));
    assert!(
        unordered
            .1
            .contains("configuration_item: a text has no order")
    );
}

#[test]
fn too_many_tags_are_refused_naming_the_limit() {
    let tags: Vec<&str> = (0..51).flat_map(|_| ["--tag", "prod"]).collect();

    let refused = refusal_of(&tags);

    assert_eq!(
        refused,
        (
            Some(1),
            "error: --tag can be given at most 50 times\n".to_owned()
        )
    );
}
