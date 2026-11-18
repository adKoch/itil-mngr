//! The default view `stale` on a new pack database, run a month after its records were written (TSK-054).

use jiff::{SignedDuration, Timestamp};
use kernel::{NewRecord, Query, Running};
use serde_json::json;
use storage::Database;
use tempfile::TempDir;

use crate::pack::{Contents, create_database, itil_views};

/// A new pack database with RES-1 (a database) and INC-1, both written now.
fn database_with_a_resource_and_an_incident(folder: &TempDir) -> Database {
    let path = folder.path().join("stale.db");
    let now = Timestamp::now().to_string();
    create_database(&path, Contents::ItilPack, &now).expect("the database is created");
    let mut database = Database::open(&path).expect("the database opens");
    let resource = NewRecord::new("", 0, "Test database").with_field("kind", json!("database"));
    database
        .create_record("resource", resource, &now)
        .expect("RES-1");
    let incident = NewRecord::new("", 0, "Mail is down");
    database
        .create_record("incident", incident, &now)
        .expect("INC-1");
    database
}

fn stale_query_a_month_on() -> Query {
    let stale = itil_views().into_iter().find(|view| view.key == "stale");
    let month_on = Timestamp::now().checked_add(SignedDuration::from_hours(30 * 24));
    let running = Running {
        me: None,
        groups: Vec::new(),
        now: month_on.expect("a month on is a time"),
    };
    stale
        .expect("the pack has stale")
        .query
        .resolve(&running)
        .expect("stale resolves")
}

#[test]
fn stale_lists_open_work_not_updated_for_14_days_but_leaves_out_resources() {
    let folder = TempDir::new().expect("a temporary folder");
    let database = database_with_a_resource_and_an_incident(&folder);

    let found = database
        .query_records(&stale_query_a_month_on())
        .expect("stale runs");

    let keys: Vec<&str> = found.iter().map(|record| record.key.as_str()).collect();
    assert_eq!(keys, ["INC-1"]);
}
