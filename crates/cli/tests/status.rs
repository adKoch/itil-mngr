//! TSK-039: `itil status` prints the dashboard, and a new pack database ships the default views (REQ-002 §2.6).

mod status_support;

use serde_json::Value;
use status_support::{DEFAULT_VIEWS, Status, record_keys, view};

#[test]
fn the_dashboard_prints_each_view_with_the_records_it_finds() {
    let status = Status::with_work_of_adam();

    let printed = status.succeeds(Some("adam"), &["status"]);
    let views = status.views(Some("adam"));

    assert!(printed.contains("Mine (mine)\n  INC-1  new"), "{printed}");
    assert!(
        printed.contains("In flight (in_flight)\n  CHG-1"),
        "{printed}"
    );
    assert_eq!(record_keys(view(&views, "mine")), ["INC-1"]);
    assert_eq!(record_keys(view(&views, "urgent")), ["INC-1"]);
    assert_eq!(record_keys(view(&views, "in_flight")), ["CHG-1"]);
    assert_eq!(view(&views, "urgent")["name"], "Urgent");
}

#[test]
fn a_new_pack_database_has_the_default_views_and_the_dashboard_shows_them_in_order() {
    let status = Status::with_pack();

    let listed: Value = serde_json::from_str(&status.succeeds(None, &["--json", "view", "list"]))
        .expect("one JSON object");
    let views = status.views(Some("adam"));

    let keys_of = |views: &[Value]| -> Vec<String> {
        views
            .iter()
            .map(|view| view["key"].as_str().unwrap().to_owned())
            .collect()
    };
    assert_eq!(keys_of(listed["views"].as_array().unwrap()), DEFAULT_VIEWS);
    assert_eq!(keys_of(&views), DEFAULT_VIEWS);
}

#[test]
fn a_view_without_records_says_so_and_views_needing_me_are_skipped_without_me() {
    let status = Status::with_work_of_adam();

    let printed = status.succeeds(None, &["status"]);
    let views = status.views(None);

    assert!(
        printed.contains("Known errors (known_errors)\n  no records"),
        "{printed}"
    );
    assert!(
        printed.contains("Mine (mine)\n  skipped: it compares with me"),
        "{printed}"
    );
    assert!(
        printed.ends_with("set ITIL_USER or run `itil db set me <user>`\n"),
        "{printed}"
    );
    for needs_me in ["mine", "group_queue"] {
        let skipped = view(&views, needs_me);
        assert!(skipped["skipped"].is_string(), "{skipped}");
        assert!(skipped.get("records").is_none(), "{skipped}");
    }
    assert_eq!(
        record_keys(view(&views, "known_errors")),
        Vec::<&str>::new()
    );
}

#[test]
fn my_groups_queue_lists_the_unassigned_records_of_the_groups_of_me() {
    let status = Status::with_pack();
    status.succeeds(None, &["user", "add", "adam"]);
    status.succeeds(None, &["group", "add", "dba"]);
    status.succeeds(None, &["group", "add-member", "dba", "adam"]);
    let to_dba = ["--group", "dba"];
    let create = ["record", "create", "incident", "--title"];
    status.succeeds(None, &[&create[..], &["Disk full"], &to_dba].concat());
    status.succeeds(
        None,
        &[&create[..], &["Locks"], &to_dba, &["--assignee", "adam"]].concat(),
    );

    let views = status.views(Some("adam"));

    assert_eq!(record_keys(view(&views, "group_queue")), ["INC-1"]);
}

/// TSK-058: only the reserved view names columns; the others print the lines `record list` prints.
#[test]
fn a_view_without_columns_prints_the_rows_record_list_prints() {
    let status = Status::with_work_of_adam();

    let printed = status.succeeds(Some("adam"), &["status"]);
    let listed = status.succeeds(None, &["record", "list", "--type", "incident"]);

    let row = format!("Urgent (urgent)\n  {listed}");
    assert!(printed.contains(&row), "{printed}\n---\n{listed}");
}

#[test]
fn a_database_without_views_says_the_dashboard_is_empty() {
    let status = Status::empty();

    let printed = status.succeeds(None, &["status"]);

    assert_eq!(printed, "no views in the dashboard\n");
}
