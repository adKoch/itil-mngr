mod support;

use support::Sandbox;

#[test]
fn help_lists_every_command_group() {
    let output = Sandbox::new().itil().arg("--help").assert().success();
    let help = String::from_utf8_lossy(&output.get_output().stdout).into_owned();

    for group in ["db", "trait", "type", "record", "link"] {
        let prefix = format!("{group} ");
        let listed = help
            .lines()
            .any(|line| line.trim_start().starts_with(&prefix));
        assert!(listed, "{group} is missing from:\n{help}");
    }
}

#[test]
fn groups_not_built_yet_say_so_and_exit_with_2() {
    for group in ["trait", "type", "record", "link"] {
        Sandbox::new()
            .itil()
            .args([group, "list"])
            .assert()
            .code(2)
            .stderr(format!("error: `itil {group}` is not built yet\n"));
    }
}
