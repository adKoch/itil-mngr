//! TSK-021: `itil pack import` skips what is already there and refuses a conflicting file whole.

mod packs_support;

use packs_support::{CUSTOM_TRAIT, Itil, SOURCE, text};
use serde_json::json;

const MISSPELT_KEY: &str = r#"
[[traits]]
key = "x"
name = "X"
version = 1
origin = "custom"
fields = []
feilds = []
"#;

#[test]
fn importing_what_is_already_there_reports_it_unchanged() {
    let itil = Itil::in_sandbox();
    let file = itil.exported_file();

    let output = itil.succeed(&itil.path(SOURCE), &["pack", "import", text(&file)]);

    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("unchanged trait vendor"), "{stdout}");
    assert!(stdout.contains("unchanged type change"), "{stdout}");
    assert!(!stdout.contains("added"), "{stdout}");
}

#[test]
fn a_conflicting_import_names_each_conflict_and_changes_nothing() {
    let itil = Itil::in_sandbox();
    let exported = std::fs::read_to_string(itil.exported_file()).unwrap();
    let file = itil.write(
        "renamed.toml",
        &exported.replace("name = \"Task\"", "name = \"Job\""),
    );
    let target = itil.path("target.db");
    itil.succeed(&target, &["db", "init"]);
    let supplier = itil.write(
        "supplier.toml",
        &CUSTOM_TRAIT.replace("\"vendor\"", "\"supplier\""),
    );
    itil.succeed(&target, &["trait", "add", text(&supplier)]);
    let before = itil.definitions(&target);

    let output = itil.run(&target, &["pack", "import", text(&file)]);

    assert_eq!(output.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&output.stderr);
    let field_in_use =
        stderr.contains("error: trait \"vendor\": ") && stderr.contains("vendor_name");
    assert!(field_in_use, "{stderr}");
    let different_type = stderr.contains("error: type \"task\": the key is in use");
    assert!(different_type, "{stderr}");
    assert_eq!(itil.definitions(&target), before);
}

#[test]
fn a_file_with_an_unknown_key_is_refused_naming_it() {
    let itil = Itil::in_sandbox();
    let file = itil.write("typo.toml", MISSPELT_KEY);
    let target = itil.empty_database("target.db");

    let output = itil.run(&target, &["pack", "import", text(&file)]);

    assert_eq!(output.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("feilds"), "{stderr}");
    let listed = itil.json(&target, &["trait", "list"]);
    assert_eq!(listed["traits"], json!([]));
}

#[test]
fn a_file_with_a_syntax_error_is_named_on_one_line_with_the_line_number() {
    let itil = Itil::in_sandbox();
    let file = itil.write("broken.toml", "[[traits]]\nkey = \n");
    let target = itil.empty_database("target.db");

    let output = itil.run(&target, &["pack", "import", text(&file)]);

    assert_eq!(output.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(stderr.lines().count(), 1, "{stderr}");
    assert!(
        stderr.starts_with(&format!("error: {} ", text(&file))),
        "{stderr}"
    );
    assert!(stderr.trim_end().ends_with("(line 2)"), "{stderr}");
}
