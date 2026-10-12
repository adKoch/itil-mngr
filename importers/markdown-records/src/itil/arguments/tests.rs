use super::*;

fn argument_of_length(option: &str, length: usize) -> String {
    format!("{option}{}", "x".repeat(length - option.len()))
}

#[test]
fn an_argument_at_the_limit_passes() {
    let arguments = [argument_of_length("--description=", MAX_ARGUMENT_BYTES)];

    assert!(oversized_arguments(&arguments).is_empty());
}

#[test]
fn an_argument_over_the_limit_is_named_by_its_option() {
    let arguments = [
        "--title=Short".to_owned(),
        argument_of_length("--description=", MAX_ARGUMENT_BYTES + 1),
        argument_of_length("--set=impact=", 200_000),
    ];

    let problems = oversized_arguments(&arguments);

    assert_eq!(problems.len(), 2);
    assert!(
        problems[0].starts_with("--description is 131072 bytes"),
        "{}",
        problems[0]
    );
    assert!(
        problems[1].starts_with("--set=impact is 200000 bytes"),
        "{}",
        problems[1]
    );
}
