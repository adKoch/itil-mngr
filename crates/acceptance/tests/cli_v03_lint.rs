//! TSK-056: the function-length lint on sample files.

fn lint(source: &str) -> (bool, String) {
    let folder = tempfile::TempDir::new().unwrap();
    let path = folder.path().join("sample.rs");
    std::fs::write(&path, source).unwrap();
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let output = std::process::Command::new("python3")
        .arg(root.join("scripts/lib/check_function_length.py"))
        .arg(&path)
        .current_dir(&root)
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&output.stdout).to_string()
        + &String::from_utf8_lossy(&output.stderr);
    (output.status.success(), text)
}

fn function(name: &str, lines: usize, comment: bool) -> String {
    // `lines` counts from the fn line to the closing brace
    let body = "    let _x = 1;\n".repeat(lines - 2);
    let mark = if comment {
        "// clean-code exception: test sample\n"
    } else {
        ""
    };
    format!("{mark}fn {name}() {{\n{body}}}\n")
}

#[test]
fn the_lint_counts_from_fn_line_to_closing_brace() {
    assert!(lint(&function("exactly_twenty", 20, false)).0);
    let (ok, text) = lint(&function("twenty_one", 21, false));
    assert!(!ok);
    assert!(
        text.contains("sample.rs") && text.contains("twenty_one") && text.contains("21"),
        "{text}"
    );
    assert!(lint(&function("twenty_eight", 28, true)).0);
    assert!(lint(&function("thirty", 30, true)).0);
    let (ok, text) = lint(&function("thirty_one", 31, true));
    assert!(
        !ok && text.contains("thirty_one") && text.contains("31"),
        "{text}"
    );
}
