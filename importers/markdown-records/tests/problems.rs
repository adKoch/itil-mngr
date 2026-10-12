//! Problems the importer finds itself, before or after the tool answers.

mod support;

use std::fs;
use std::path::PathBuf;

use support::Sandbox;

fn folder_with(sandbox: &Sandbox, files: &[(&str, &str)]) -> PathBuf {
    let folder = sandbox.path().join("records");
    fs::create_dir(&folder).unwrap();
    for (name, text) in files {
        fs::write(folder.join(name), text).unwrap();
    }
    folder
}

#[test]
fn a_reference_to_an_id_no_file_has_is_reported_and_the_record_stays() {
    let sandbox = Sandbox::new();
    let folder = folder_with(
        &sandbox,
        &[(
            "TSK-001.md",
            "---\nid: TSK-001\ntitle: T\ndepends_on: TSK-404\n---\n",
        )],
    );

    let imported = sandbox.import(&folder);

    assert_eq!(imported.code, Some(1));
    assert!(
        imported
            .stderr
            .contains("depends_on TSK-404: no imported file has this id"),
        "{}",
        imported.stderr
    );
    assert!(imported.line_of("TSK-001").ends_with("created TSK-1"));
}

#[test]
fn a_second_file_with_the_same_id_is_refused() {
    let sandbox = Sandbox::new();
    let task = "---\nid: TSK-001\ntitle: T\n---\n";
    let folder = folder_with(&sandbox, &[("a.md", task), ("b.md", task)]);

    let imported = sandbox.import(&folder);

    assert_eq!(imported.code, Some(1));
    assert!(
        imported.stderr.contains("b.md: refused"),
        "{}",
        imported.stderr
    );
    assert!(
        imported.stderr.contains("the id TSK-001 is also in"),
        "{}",
        imported.stderr
    );
    assert_eq!(
        sandbox.itil(&["record", "list"]).as_array().unwrap().len(),
        1
    );
}

#[test]
fn a_file_without_a_title_is_refused_before_the_tool_is_asked() {
    let sandbox = Sandbox::new();
    let folder = folder_with(&sandbox, &[("TSK-001.md", "---\nid: TSK-001\n---\n")]);

    let imported = sandbox.import(&folder);

    assert_eq!(imported.code, Some(1));
    assert!(
        imported.stderr.contains("`title`: a title is needed"),
        "{}",
        imported.stderr
    );
    assert!(
        sandbox
            .itil(&["record", "list"])
            .as_array()
            .unwrap()
            .is_empty()
    );
}

#[test]
fn a_title_and_a_body_starting_with_a_dash_are_imported_and_the_run_goes_on() {
    let sandbox = Sandbox::new();
    let dashed = "---\nid: TSK-001\ntitle: \"-dash title\"\n---\n- first item\n";
    let plain = "---\nid: TSK-002\ntitle: Plain\n---\n";
    let folder = folder_with(&sandbox, &[("a.md", dashed), ("b.md", plain)]);

    let imported = sandbox.import(&folder);

    assert_eq!(imported.code, Some(0), "{}", imported.stderr);
    let record = &sandbox.itil(&["record", "show", "TSK-1"])["record"];
    assert_eq!(record["title"], "-dash title");
    assert_eq!(record["description"], "- first item");
    assert!(imported.line_of("b.md").ends_with("created TSK-2"));
}

#[test]
fn a_body_too_long_for_one_argument_is_refused_and_the_other_files_are_imported() {
    let sandbox = Sandbox::new();
    let body = "x".repeat(200 * 1024);
    let large = format!("---\nid: TSK-001\ntitle: Large\n---\n{body}\n");
    let plain = "---\nid: TSK-002\ntitle: Plain\n---\n";
    let folder = folder_with(&sandbox, &[("a.md", &large), ("b.md", plain)]);

    let imported = sandbox.import(&folder);

    assert_eq!(imported.code, Some(1), "{}", imported.stderr);
    let expected = "a.md: refused\n  error: --description is 204814 bytes";
    assert!(imported.stderr.contains(expected), "{}", imported.stderr);
    assert!(imported.line_of("b.md").ends_with("created TSK-1"));
}

#[test]
fn an_empty_title_is_refused_by_the_tool_and_the_other_files_are_imported() {
    let sandbox = Sandbox::new();
    let untitled = "---\nid: TSK-001\ntitle: \"\"\n---\n";
    let plain = "---\nid: TSK-002\ntitle: Plain\n---\n";
    let folder = folder_with(&sandbox, &[("a.md", untitled), ("b.md", plain)]);

    let imported = sandbox.import(&folder);

    assert_eq!(imported.code, Some(1), "{}", imported.stderr);
    let expected = "a.md: refused\n  error: title: is required";
    assert!(imported.stderr.contains(expected), "{}", imported.stderr);
    assert!(imported.line_of("b.md").ends_with("created TSK-1"));
}
