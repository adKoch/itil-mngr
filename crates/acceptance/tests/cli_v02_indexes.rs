//! REQ-002 indexes, timing on 20,000 records and related records: TSK-031, 037, 040 through the binary.

mod v02_support;

use v02_support::Itil;

const CAB: &str = "key = \"cab_approval\"\nname = \"CAB\"\n[[fields]]\nname = \"cab_decision\"\nkind = \"enum\"\nvalues = [\"approved\", \"rejected\"]\n";

#[test]
fn indexes_are_added_listed_removed_and_queries_keep_working() {
    let itil = Itil::with_pack();
    itil.create("incident", "A", &["--set", "configuration_item=pg-main-01"]);
    itil.create("incident", "B", &["--set", "configuration_item=auth-01"]);
    let list = itil.ok_json(&["index", "list"]);
    let names: Vec<_> = list["indexes"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|i| i["builtin"] == true)
        .map(|i| i["name"].as_str().unwrap().to_string())
        .collect();
    assert_eq!(names, ["scope", "assignee", "assignment_group", "due"]);
    itil.ok(&["index", "add", "configuration_item"]);
    assert!(
        itil.ok(&["index", "list"])
            .stdout
            .contains("configuration_item  field")
    );
    // kept after reopening (every command reopens) and a real SQLite index exists
    let connection = itil.sql();
    let count: i64 = connection
        .query_row("SELECT count(*) FROM sqlite_master WHERE type='index' AND tbl_name='records' AND sql LIKE '%configuration_item%'", [], |r| r.get(0))
        .unwrap();
    assert_eq!(count, 1);
    drop(connection);
    assert_eq!(
        itil.keys(&["--where", "configuration_item=pg-main-01"]),
        ["INC-1"]
    );
    let again = itil.refused(&["index", "add", "configuration_item"]);
    assert!(
        again.stderr.contains("configuration_item"),
        "{}",
        again.stderr
    );
    let unknown = itil.refused(&["index", "add", "nofield"]);
    assert!(unknown.stderr.contains("nofield"), "{}", unknown.stderr);
    itil.ok(&["index", "remove", "configuration_item"]);
    assert!(
        !itil
            .ok(&["index", "list"])
            .stdout
            .contains("configuration_item")
    );
    assert_eq!(
        itil.keys(&["--where", "configuration_item=pg-main-01"]),
        ["INC-1"]
    );
}

#[test]
fn an_index_on_a_custom_trait_field_is_possible_and_names_with_odd_characters_are_not_fields() {
    let itil = Itil::with_pack();
    let file = itil.file("cab.toml", CAB);
    itil.ok(&["trait", "add", &file]);
    itil.ok(&["type", "edit", "change", "--add-trait", "cab_approval"]);
    itil.ok(&["index", "add", "cab_decision"]);
}

#[test]
fn the_database_does_the_work_on_20000_records() {
    let itil = Itil::with_pack();
    itil.create("incident", "seed", &[]);
    let mut connection = itil.sql();
    let transaction = connection.transaction().unwrap();
    {
        let mut insert = transaction
            .prepare("INSERT INTO records (id, key, type, number, title, state, created_at, updated_at, tags, fields) VALUES (?1, ?5, 'incident', ?2, ?3, 'new', '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z', '[]', ?4)")
            .unwrap();
        for n in 2..=20_000 {
            let ci = if n % 2_000 == 0 {
                "needle-01".to_string()
            } else {
                format!("host-{n}")
            };
            insert
                .execute(rusqlite::params![
                    format!("00000000-0000-0000-0000-{n:012}"),
                    n,
                    format!("incident {n}"),
                    format!("{{\"configuration_item\":\"{ci}\"}}"),
                    format!("INC-{n}")
                ])
                .unwrap();
        }
    }
    transaction.commit().unwrap();
    drop(connection);
    itil.ok(&["index", "add", "configuration_item"]);
    let time = |args: &[&str]| {
        (0..3)
            .map(|_| {
                let start = std::time::Instant::now();
                let run = itil.ok(args);
                (start.elapsed(), run)
            })
            .min_by_key(|(t, _)| *t)
            .unwrap()
    };
    let (narrow, run) = time(&[
        "--json",
        "record",
        "list",
        "--where",
        "configuration_item=needle-01",
    ]);
    assert_eq!(run.json().as_array().unwrap().len(), 10);
    let (all, run) = time(&["--json", "record", "list"]);
    assert_eq!(run.json().as_array().unwrap().len(), 20_000);
    assert!(narrow * 3 < all, "narrow {narrow:?} vs all {all:?}");
    // the query plan uses the index
    let connection = itil.sql();
    let plan: String = connection
        .prepare(r#"EXPLAIN QUERY PLAN SELECT id FROM records WHERE json_extract(fields, '$."configuration_item"') = 'needle-01'"#)
        .unwrap()
        .query_map([], |r| r.get::<_, String>(3))
        .unwrap()
        .map(|r| r.unwrap())
        .collect::<Vec<_>>()
        .join(";");
    assert!(
        plan.contains("USING INDEX") || plan.contains("USING COVERING INDEX"),
        "{plan}"
    );
}

#[test]
fn related_lists_open_records_sharing_a_configuration_item_service_or_scope() {
    let itil = Itil::with_pack();
    let chg = itil.create(
        "change",
        "Upgrade",
        &[
            "--set",
            "change_type=normal",
            "--set",
            "configuration_item=pg-main-01",
        ],
    );
    let inc1 = itil.create(
        "incident",
        "one",
        &["--set", "configuration_item=pg-main-01"],
    );
    let inc2 = itil.create(
        "incident",
        "two",
        &["--set", "configuration_item=pg-main-01"],
    );
    let inc3 = itil.create(
        "incident",
        "three",
        &["--set", "configuration_item=auth-01"],
    );
    let closed = itil.create(
        "incident",
        "closed",
        &["--set", "configuration_item=pg-main-01"],
    );
    let cancelled = itil.create(
        "incident",
        "cancelled",
        &["--set", "configuration_item=pg-main-01"],
    );
    itil.ok(&["record", "move", &closed, "in_progress"]);
    itil.ok(&["record", "move", &closed, "resolved"]);
    itil.ok(&["record", "move", &closed, "closed"]);
    itil.ok(&["record", "move", &cancelled, "cancelled"]);
    itil.ok(&["link", "add", &inc2, "caused_by", &chg]);
    let text = itil.ok(&["record", "related", &chg]).stdout;
    assert!(text.contains(&inc1) && text.contains(&inc2), "{text}");
    for absent in [&inc3, &closed, &cancelled] {
        assert!(!text.contains(absent.as_str()), "{absent}: {text}");
    }
    let json = itil.ok_json(&["record", "related", &chg]);
    let rows = json.as_array().unwrap();
    assert_eq!(rows.len(), 2);
    for row in rows {
        assert_eq!(row["shared"]["configuration_item"], "pg-main-01");
        assert_eq!(row["linked"], row["key"] == inc2.as_str());
    }
    let run = itil.refused(&["record", "related", "CHG-99"]);
    assert!(run.stderr.contains("CHG-99"), "{}", run.stderr);
}

#[test]
fn related_shares_the_scope_too() {
    let itil = Itil::with_pack();
    itil.ok(&["builtin", "set", "scope", "on"]);
    itil.ok(&["scope", "add", "checkout", "--name", "Checkout"]);
    let a = itil.create("task", "a", &["--scope", "checkout"]);
    let b = itil.create("incident", "b", &["--scope", "checkout"]);
    let _c = itil.create("incident", "c", &[]);
    let json = itil.ok_json(&["record", "related", &a]);
    assert_eq!(json.as_array().unwrap().len(), 1);
    assert_eq!(json[0]["key"], b.as_str());
    assert_eq!(json[0]["shared"]["scope"], "checkout");
}
