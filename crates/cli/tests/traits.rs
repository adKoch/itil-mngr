mod support;

use serde_json::Value;
use support::Sandbox;

const VENDOR: &str = r#"
key = "vendor"
name = "Vendor"

[[fields]]
name = "vendor_name"
kind = "text"
"#;

fn write_file(sandbox: &Sandbox, name: &str, text: &str) -> String {
    let path = sandbox.path(name);
    std::fs::write(&path, text).expect("the file is written");
    path.display().to_string()
}

fn database(sandbox: &Sandbox) -> String {
    sandbox.path("itil.db").display().to_string()
}

fn add_vendor(sandbox: &Sandbox) {
    let file = write_file(sandbox, "vendor.toml", VENDOR);
    let database = database(sandbox);
    sandbox
        .itil()
        .args(["--db", &database, "trait", "add", &file])
        .assert()
        .success();
}

fn stdout_json(sandbox: &Sandbox, arguments: &[&str]) -> Value {
    let database = database(sandbox);
    let output = sandbox
        .itil()
        .args(["--db", &database, "--json"])
        .args(arguments)
        .assert()
        .success();
    serde_json::from_slice(&output.get_output().stdout).expect("stdout is one JSON object")
}

fn stdout_text(sandbox: &Sandbox, arguments: &[&str]) -> String {
    let database = database(sandbox);
    let output = sandbox
        .itil()
        .args(["--db", &database])
        .args(arguments)
        .assert()
        .success();
    String::from_utf8_lossy(&output.get_output().stdout).into_owned()
}

#[test]
fn an_added_trait_is_listed_as_custom() {
    let sandbox = Sandbox::new();
    add_vendor(&sandbox);

    let text = stdout_text(&sandbox, &["trait", "list"]);
    assert!(
        text.contains("vendor") && text.contains("(custom)"),
        "{text}"
    );

    let listed = stdout_json(&sandbox, &["trait", "list"]);
    assert_eq!(listed["traits"][0]["key"], "vendor");
    assert_eq!(listed["traits"][0]["origin"], "custom");
}

#[test]
fn showing_a_trait_prints_its_fields_and_json_prints_it_as_stored() {
    let sandbox = Sandbox::new();
    add_vendor(&sandbox);

    let text = stdout_text(&sandbox, &["trait", "show", "vendor"]);
    assert!(text.contains("vendor_name: text"), "{text}");

    let stored = stdout_json(&sandbox, &["trait", "show", "vendor"]);
    assert_eq!(stored["fields"][0]["name"], "vendor_name");
    assert_eq!(stored["origin"], "custom");
    assert_eq!(stored["version"], 1);
}

#[test]
fn showing_an_unknown_trait_exits_with_1() {
    let sandbox = Sandbox::new();
    let database = database(&sandbox);
    sandbox
        .itil()
        .args(["--db", &database, "trait", "show", "ghost"])
        .assert()
        .code(1)
        .stderr("error: there is no trait \"ghost\"\n");
}

#[test]
fn a_field_name_already_taken_is_refused_naming_field_and_owner() {
    let sandbox = Sandbox::new();
    add_vendor(&sandbox);
    let other = VENDOR.replace("\"vendor\"", "\"supplier\"");
    let file = write_file(&sandbox, "supplier.toml", &other);

    let database = database(&sandbox);
    let output = sandbox
        .itil()
        .args(["--db", &database, "trait", "add", &file])
        .assert()
        .code(1);
    let message = String::from_utf8_lossy(&output.get_output().stderr).into_owned();
    assert!(
        message.contains("vendor_name") && message.contains("vendor"),
        "{message}"
    );
}

#[test]
fn a_file_with_an_unknown_key_is_refused() {
    let sandbox = Sandbox::new();
    let file = write_file(&sandbox, "typo.toml", &format!("{VENDOR}\nversoin = 2\n"));

    let database = database(&sandbox);
    sandbox
        .itil()
        .args(["--db", &database, "trait", "add", &file])
        .assert()
        .code(1)
        .stderr(predicates::str::contains("versoin"));
}

#[test]
fn a_file_with_a_syntax_error_is_named_on_one_line_with_the_line_number() {
    let sandbox = Sandbox::new();
    let file = write_file(&sandbox, "broken.toml", "key = \"vendor\"\nname = \n");

    let database = database(&sandbox);
    let refused = sandbox
        .itil()
        .args(["--db", &database, "trait", "add", &file])
        .assert()
        .code(1);

    let stderr = String::from_utf8_lossy(&refused.get_output().stderr).into_owned();
    assert_eq!(stderr.lines().count(), 1, "{stderr}");
    assert!(
        stderr.starts_with(&format!("error: cannot read {file}: ")),
        "{stderr}"
    );
    assert!(stderr.trim_end().ends_with("(line 2)"), "{stderr}");
}

#[test]
fn a_json_file_is_accepted() {
    let sandbox = Sandbox::new();
    let text =
        r#"{"key":"vendor","name":"Vendor","fields":[{"name":"vendor_name","kind":"text"}]}"#;
    let file = write_file(&sandbox, "vendor.json", text);

    let database = database(&sandbox);
    sandbox
        .itil()
        .args(["--db", &database, "trait", "add", &file])
        .assert()
        .success();
}

#[test]
fn an_edit_adding_an_optional_field_is_accepted() {
    let sandbox = Sandbox::new();
    add_vendor(&sandbox);
    let extended = format!("{VENDOR}\n[[fields]]\nname = \"contract\"\nkind = \"text\"\n");
    let file = write_file(&sandbox, "vendor.toml", &extended);

    let database = database(&sandbox);
    sandbox
        .itil()
        .args(["--db", &database, "trait", "edit", &file])
        .assert()
        .success();

    let stored = stdout_json(&sandbox, &["trait", "show", "vendor"]);
    assert_eq!(stored["fields"].as_array().map(Vec::len), Some(2));
    assert_eq!(stored["version"], 2);
}

#[test]
fn an_edit_renaming_a_field_or_changing_its_kind_is_refused() {
    let sandbox = Sandbox::new();
    add_vendor(&sandbox);
    let database = database(&sandbox);
    for changed in [
        VENDOR.replace("vendor_name", "supplier_name"),
        VENDOR.replace("\"text\"", "\"number\""),
    ] {
        let file = write_file(&sandbox, "changed.toml", &changed);
        sandbox
            .itil()
            .args(["--db", &database, "trait", "edit", &file])
            .assert()
            .code(1)
            .stderr(predicates::str::starts_with("error: "));
    }
}
