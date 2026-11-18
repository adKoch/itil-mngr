mod support;

use support::Sandbox;

#[test]
fn help_lists_every_command_group() {
    let help = help_text();

    for group in [
        "db", "trait", "type", "record", "link", "pack", "reserve", "release", "extend",
    ] {
        let prefix = format!("{group} ");
        let listed = help
            .lines()
            .any(|line| line.trim_start().starts_with(&prefix));
        assert!(listed, "{group} is missing from:\n{help}");
    }
}

#[test]
fn help_marks_no_command_group_as_not_built() {
    let help = help_text();

    assert!(!help.contains("not built"), "a group is marked in:\n{help}");
}

fn help_text() -> String {
    let output = Sandbox::new().itil().arg("--help").assert().success();
    String::from_utf8_lossy(&output.get_output().stdout).into_owned()
}
