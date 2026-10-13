//! TSK-039: `itil status set` picks the views of the dashboard, which is kept (REQ-002 §2.6).

mod status_support;

use status_support::Status;

#[test]
fn a_dashboard_set_to_mine_and_urgent_shows_only_those_and_is_kept() {
    let status = Status::with_work_of_adam();

    let printed = status.succeeds(None, &["status", "set", "urgent", "mine"]);
    let views = status.views(Some("adam"));

    assert_eq!(printed, "the dashboard now shows urgent, mine\n");
    let keys: Vec<&str> = views
        .iter()
        .map(|view| view["key"].as_str().unwrap())
        .collect();
    assert_eq!(keys, ["urgent", "mine"]);
}

#[test]
fn a_dashboard_naming_an_unknown_view_or_one_twice_is_refused_and_nothing_changes() {
    let status = Status::with_pack();
    status.succeeds(None, &["status", "set", "recent"]);

    let output = status.run(None, &["status", "set", "mine", "colour", "mine"]);
    let stderr = String::from_utf8_lossy(&output.stderr);

    assert_eq!(output.status.code(), Some(1), "{stderr}");
    assert!(stderr.contains("there is no view \"colour\""), "{stderr}");
    assert!(stderr.contains("view \"mine\" is given twice"), "{stderr}");
    assert_eq!(status.views(None).len(), 1);
}

#[test]
fn a_view_removed_after_the_dashboard_was_set_is_noted_in_its_place() {
    let status = Status::with_pack();
    status.succeeds(None, &["status", "set", "stale", "recent"]);
    status.succeeds(None, &["view", "remove", "stale"]);

    let views = status.views(None);

    assert_eq!(views[0]["refused"], "there is no view \"stale\"");
    assert_eq!(views[1]["records"], serde_json::json!([]));
}
