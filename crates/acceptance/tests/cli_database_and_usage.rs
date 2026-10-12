//! TSK-009 and TSK-015: database choice, JSON, refusals, usage errors, the command groups.

mod cli_support;

use cli_support::Itil;

#[test]
fn db_info_creates_the_file_and_names_path_and_schema_version() {
    let itil = Itil::new();
    assert!(!itil.db.exists());
    let run = itil.ok(&["db", "info"]);
    assert!(itil.db.is_file());
    assert!(
        run.stdout.contains(&itil.db.display().to_string()),
        "{}",
        run.stdout
    );
    assert!(run.stdout.contains("schema version"), "{}", run.stdout);
}

#[test]
fn json_db_info_is_one_object_with_path_and_schema_version_and_nothing_else() {
    let itil = Itil::new();
    let run = itil.ok(&["--json", "db", "info"]);
    assert!(run.stderr.is_empty(), "{}", run.stderr);
    assert!(run.stdout.trim_end().lines().count() == 1, "{}", run.stdout);
    let json = run.json();
    assert_eq!(json.as_object().unwrap().len(), 2);
    assert_eq!(json["path"], itil.db.display().to_string());
    assert!(json["schema_version"].as_u64().unwrap() >= 3);
}

#[test]
fn without_db_the_itil_db_variable_is_used_and_then_the_default_path_under_home() {
    let itil = Itil::new();
    let from_env = itil.folder.path().join("from-env.db");
    let out = itil
        .bare()
        .env("ITIL_DB", &from_env)
        .args(["--json", "db", "info"])
        .output()
        .unwrap();
    let json: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(json["path"], from_env.display().to_string());
    assert!(from_env.is_file());
    // --db beats ITIL_DB
    let explicit = itil.folder.path().join("explicit.db");
    let out = itil
        .bare()
        .env("ITIL_DB", &from_env)
        .arg("--db")
        .arg(&explicit)
        .args(["--json", "db", "info"])
        .output()
        .unwrap();
    let json: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(json["path"], explicit.display().to_string());
    // neither: the default path, which here is under the temporary HOME
    let out = itil.bare().args(["--json", "db", "info"]).output().unwrap();
    let json: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    let path = json["path"].as_str().unwrap();
    assert!(
        path.starts_with(itil.folder.path().to_str().unwrap()),
        "{path}"
    );
    assert!(std::path::Path::new(path).is_file());
}

#[test]
fn a_refusal_goes_to_stderr_one_problem_per_line_with_exit_code_1() {
    let itil = Itil::with_types();
    itil.ok(&["record", "create", "change", "--title", "T"]);
    itil.ok(&["record", "move", "CHG-1", "assess"]);
    let run = itil.refused(&["record", "move", "CHG-1", "authorize"]);
    let lines: Vec<&str> = run.stderr.lines().collect();
    assert_eq!(lines.len(), 2, "{}", run.stderr);
    assert!(
        lines.iter().all(|l| l.starts_with("error: ")),
        "{}",
        run.stderr
    );
    assert!(run.stderr.contains("backout_plan") && run.stderr.contains("planned_start"));

    let json = itil
        .refused(&["--json", "record", "move", "CHG-1", "authorize"])
        .error_json();
    assert!(json["error"].is_string());
    assert_eq!(json["problems"].as_array().unwrap().len(), 2);
}

#[test]
fn a_broken_database_file_is_refused_with_exit_code_1() {
    let itil = Itil::new();
    std::fs::write(&itil.db, "this is not a database file at all").unwrap();
    let run = itil.refused(&["db", "info"]);
    assert!(!run.stderr.is_empty());
}

#[test]
fn usage_errors_exit_with_2_and_show_the_usage() {
    let itil = Itil::new();
    for arguments in [
        vec!["bogus"],
        vec!["db", "info", "--bogus"],
        vec!["record", "nothing"],
        vec![],
    ] {
        let run = itil.run(&arguments);
        assert_eq!(run.code, 2, "{arguments:?}");
        assert!(
            run.stderr.contains("Usage"),
            "{arguments:?}: {}",
            run.stderr
        );
    }
}

#[test]
fn help_lists_every_group_and_none_is_marked_not_built() {
    let itil = Itil::new();
    let help = itil.ok(&["--help"]).stdout;
    for group in ["db", "trait", "type", "record", "link"] {
        assert!(
            help.lines().any(|l| l.trim_start().starts_with(group)),
            "{group}: {help}"
        );
    }
    assert!(!help.to_lowercase().contains("not built"), "{help}");
    for group in ["trait", "type", "record", "link"] {
        let run = itil.run(&[group, "--help"]);
        assert_eq!(run.code, 0);
        assert!(!run.stdout.to_lowercase().contains("not built"));
    }
    // a built group without a subcommand is a usage error, not a "not built" notice
    let run = itil.run(&["link"]);
    assert_eq!(run.code, 2);
    assert!(
        !run.stderr.to_lowercase().contains("not built"),
        "{}",
        run.stderr
    );
}
