//! Shared by the exclusive-rule binary tests: a trait file "booking" with and without the rule, and running
//! `itil trait add|edit|show` on it in a temporary database file.

#![allow(dead_code)] // each test file uses a part of it

#[path = "support/mod.rs"]
mod support;

use assert_cmd::assert::Assert;
use serde_json::Value;

use support::Sandbox;

pub const FIELDS: &str = r#"
key = "booking"
name = "Booking"

[[fields]]
name = "resource"
kind = "text"

[[fields]]
name = "start"
kind = "datetime"

[[fields]]
name = "end"
kind = "datetime"
"#;

pub const RULE: &str = r#"
[exclusive]
on = ["resource"]
start = "start"
end = "end"
"#;

/// A sandbox of its own, with a database file that does not exist yet.
pub fn new_sandbox() -> Sandbox {
    Sandbox::new()
}

/// A sandbox whose database holds the trait "booking", added from `text`.
pub fn booking_added(text: &str) -> Sandbox {
    let sandbox = new_sandbox();
    add_trait(&sandbox, "booking.toml", text).success();
    sandbox
}

pub fn add_trait(sandbox: &Sandbox, name: &str, text: &str) -> Assert {
    run_with_file(sandbox, &["trait", "add"], name, text)
}

pub fn edit_trait(sandbox: &Sandbox, text: &str) -> Assert {
    run_with_file(sandbox, &["trait", "edit"], "booking-edit.toml", text)
}

pub fn stderr(assert: Assert) -> String {
    String::from_utf8_lossy(&assert.get_output().stderr).into_owned()
}

pub fn show_text(sandbox: &Sandbox) -> String {
    show_with(sandbox, &[])
}

pub fn show_json(sandbox: &Sandbox) -> Value {
    serde_json::from_str(&show_with(sandbox, &["--json"])).expect("stdout is one JSON object")
}

fn run_with_file(sandbox: &Sandbox, command: &[&str], name: &str, text: &str) -> Assert {
    let path = sandbox.path(name);
    std::fs::write(&path, text).expect("the file is written");
    let database = database(sandbox);
    sandbox
        .itil()
        .args(["--db", &database])
        .args(command)
        .arg(&path)
        .assert()
}

fn show_with(sandbox: &Sandbox, options: &[&str]) -> String {
    let database = database(sandbox);
    let output = sandbox
        .itil()
        .args(["--db", &database])
        .args(options)
        .args(["trait", "show", "booking"])
        .assert()
        .success();
    String::from_utf8_lossy(&output.get_output().stdout).into_owned()
}

fn database(sandbox: &Sandbox) -> String {
    sandbox.path("itil.db").display().to_string()
}
