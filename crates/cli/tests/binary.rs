use assert_cmd::Command;
use predicates::prelude::predicate;

fn itil() -> Command {
    Command::cargo_bin("itil").expect("the itil binary is built with the cli crate")
}

#[test]
fn version_prints_the_binary_name_and_the_workspace_version() {
    let expected = format!("itil {}\n", env!("CARGO_PKG_VERSION"));
    itil().arg("--version").assert().success().stdout(expected);
}

#[test]
fn help_describes_the_tool() {
    itil()
        .arg("--help")
        .assert()
        .success()
        .stdout(predicate::str::contains("ITSM"));
}
