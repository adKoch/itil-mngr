//! TSK-007: a database written at schema version 2 is migrated when the binary opens it.

mod cli_support;

use cli_support::Itil;
use rusqlite::{Connection, params};

const CREATED: &str = r#"{"event":"created","record":{"id":"CHG-12","type":"change","number":12,"title":"Old","description":"","state":"new","created_at":"2026-01-01T08:00:00Z","updated_at":"2026-01-01T08:00:00Z","tags":[],"fields":{}}}"#;
const MOVED: &str =
    r#"{"event":"moved","id":"CHG-12","from":"new","to":"assess","at":"2026-01-02T08:00:00Z"}"#;
const TRAIT_EVENT: &str = r#"{"event":"trait_added","name":"x"}"#;

fn schema_two_database(itil: &Itil) {
    let connection = Connection::open(&itil.db).unwrap();
    for sql in [
        include_str!("../../storage/src/migrations/0001_initial.sql"),
        include_str!("../../storage/src/migrations/0002_text_record_ids.sql"),
    ] {
        connection.execute_batch(sql).unwrap();
    }
    connection.pragma_update(None, "user_version", 2).unwrap();
    connection
        .execute(
            "INSERT INTO records (id, type, number, title, state, created_at, updated_at, fields)
             VALUES ('CHG-12', 'change', 12, 'Old', 'new', '2026-01-01T08:00:00Z', '2026-01-02T08:00:00Z', '{}')",
            [],
        )
        .unwrap();
    connection
        .execute(
            "UPDATE records SET state = 'assess' WHERE id = 'CHG-12'",
            [],
        )
        .unwrap();
    connection
        .execute(
            "INSERT INTO type_counters (type, last_number) VALUES ('change', 12)",
            [],
        )
        .unwrap();
    for (record, kind, payload, at) in [
        (Some("CHG-12"), "created", CREATED, "2026-01-01T08:00:00Z"),
        (Some("CHG-12"), "moved", MOVED, "2026-01-02T08:00:00Z"),
        (None, "trait_added", TRAIT_EVENT, "2026-01-01T07:00:00Z"),
    ] {
        connection
            .execute(
                "INSERT INTO events (record_id, kind, payload, happened_at) VALUES (?1, ?2, ?3, ?4)",
                params![record, kind, payload, at],
            )
            .unwrap();
    }
}

#[test]
fn a_schema_2_database_keeps_keys_gets_ids_and_its_events_refer_to_them() {
    let itil = Itil::new();
    schema_two_database(&itil);
    let info = itil.ok_json(&["db", "info"]);
    assert!(info["schema_version"].as_u64().unwrap() >= 3);

    let shown = itil.ok_json(&["record", "show", "CHG-12"]);
    let id = shown["id"].as_str().unwrap().to_owned();
    assert_ne!(id, "CHG-12");
    assert_eq!(id.len(), 36);
    assert_eq!(shown["key"], "CHG-12");
    assert_eq!(shown["record"]["title"], "Old");
    assert_eq!(shown["record"]["state"], "assess");
    assert_eq!(shown["record"]["number"], 12);
    assert_eq!(shown["record"]["created_at"], "2026-01-01T08:00:00Z");
    assert_eq!(itil.ok_json(&["record", "show", &id]), shown);

    let history = itil.ok_json(&["record", "history", "CHG-12"]);
    let events = history.as_array().unwrap();
    assert_eq!(events.len(), 2);
    assert_eq!(events[0]["event"]["record"]["id"], id.as_str());
    assert_eq!(events[0]["event"]["record"]["key"], "CHG-12");
    assert_eq!(events[1]["event"]["id"], id.as_str());
    assert_eq!(events[1]["event"]["to"], "assess");
    assert_eq!(itil.ok_json(&["record", "history", &id]), history);

    // the id is stable across further opens
    assert_eq!(
        itil.ok_json(&["record", "show", "CHG-12"])["id"],
        id.as_str()
    );
    let connection = Connection::open(&itil.db).unwrap();
    let kept: i64 = connection
        .query_row(
            "SELECT count(*) FROM events WHERE record_id IS NULL AND kind = 'trait_added'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(kept, 1, "events of no record stay as they were");
}
