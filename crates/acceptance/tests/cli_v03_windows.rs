//! TSK-049/050/053: overlap, states, moves, exit code 3 and concurrent writers.

mod v03_support;

#[allow(unused_imports)]
use v03_support::*;

#[test]
fn overlap_is_half_open() {
    let itil = with_slots();
    key_of(&book(&itil, "DB-3", "10:00", "12:00"));
    assert_eq!(book(&itil, "DB-3", "11:00", "13:00").code, 3);
    assert_eq!(book(&itil, "DB-3", "12:00", "13:00").code, 0);
    assert_eq!(book(&itil, "DB-4", "11:00", "13:00").code, 0);
    assert_eq!(book(&itil, "DB-3", "09:00", "10:01").code, 3);
    assert_eq!(book(&itil, "DB-3", "09:00", "10:00").code, 0);
}

#[test]
fn a_refusal_writes_nothing_and_names_the_holder() {
    let itil = with_slots();
    let key = key_of(&book(&itil, "DB-3", "10:00", "12:00"));
    let events = itil.event_kinds().len();
    let taken = book(&itil, "DB-3", "11:00", "13:00");
    assert_eq!(taken.code, 3, "{}", taken.stderr);
    assert!(taken.stdout.is_empty());
    assert!(
        taken.stderr.contains(&key) && taken.stderr.contains("DB-3"),
        "{}",
        taken.stderr
    );
    assert_eq!(itil.event_kinds().len(), events, "no event logged");
    assert_eq!(itil.keys(&["--type", "booking"]).len(), 1);
}

#[test]
fn conflict_json_lists_each_conflicting_record() {
    let itil = with_slots();
    let a = key_of(&book(&itil, "DB-3", "10:00", "11:00"));
    let b = key_of(&book(&itil, "DB-3", "11:00", "12:00"));
    let sets = [
        ("resource", "DB-3"),
        ("starts", "2026-11-18T10:30Z"),
        ("ends", "2026-11-18T11:30Z"),
    ];
    let mut words = vec!["--json".to_string()];
    words.extend(["record", "create", "booking", "--title", "x"].map(String::from));
    for (name, value) in sets {
        words.extend(["--set".to_string(), format!("{name}={value}")]);
    }
    let run = itil.run(&words.iter().map(String::as_str).collect::<Vec<_>>());
    assert_eq!(run.code, 3, "{}", run.stderr);
    let error: serde_json::Value = serde_json::from_str(&run.stderr).unwrap();
    let list = error["conflicts"].as_array().expect("conflicts");
    let keys: Vec<&str> = list.iter().map(|c| c["key"].as_str().unwrap()).collect();
    assert!(
        keys.contains(&a.as_str()) && keys.contains(&b.as_str()),
        "{error}"
    );
    for conflict in list {
        let times = conflict["start"].is_string() && conflict["end"].is_string();
        assert!(times && conflict.get("holder").is_some(), "{error}");
    }
}

#[test]
fn done_and_cancelled_records_hold_nothing_and_reopening_is_checked() {
    let itil = with_slots();
    let a = key_of(&book(&itil, "DB-3", "10:00", "12:00"));
    itil.ok(&["record", "move", &a, "cancelled"]);
    let b = key_of(&book(&itil, "DB-3", "11:00", "13:00"));
    let reopen = itil.run(&["record", "move", &a, "open"]);
    assert_eq!(reopen.code, 3, "{}", reopen.stderr);
    assert!(reopen.stderr.contains(&b), "{}", reopen.stderr);
    assert_eq!(
        itil.ok_json(&["record", "show", &a])["record"]["state"],
        "cancelled"
    );
    let c = key_of(&book(&itil, "DB-5", "10:00", "12:00"));
    itil.ok(&["record", "move", &c, "done"]);
    assert_eq!(book(&itil, "DB-5", "11:00", "13:00").code, 0);
}

#[test]
fn moving_a_window_or_the_key_into_another_is_refused() {
    let itil = with_slots();
    let a = key_of(&book(&itil, "DB-3", "10:00", "12:00"));
    let b = key_of(&book(&itil, "DB-3", "12:00", "13:00"));
    let c = key_of(&book(&itil, "DB-4", "10:00", "12:00"));
    let set = |key: &str, change: &str| itil.run(&["record", "set", key, "--set", change]);
    let end = set(&a, "ends=2026-11-18T12:30Z");
    assert_eq!(end.code, 3, "{}", end.stderr);
    assert!(end.stderr.contains(&b), "{}", end.stderr);
    assert_eq!(set(&c, "resource=DB-3").code, 3);
    assert_eq!(set(&b, "starts=2026-11-18T11:00Z").code, 3);
    assert_eq!(set(&a, "ends=2026-11-18T11:59Z").code, 0);
}

#[test]
fn other_refusals_exit_1_and_usage_errors_2() {
    let itil = with_slots();
    let bad = plain_create(&itil, "booking", &[("starts", "soon")]);
    assert_eq!(bad.code, 1, "{}", bad.stderr);
    assert_eq!(
        itil.run(&["record", "create", "nonesuch", "--title", "x"])
            .code,
        1
    );
    assert_eq!(itil.run(&["record", "create"]).code, 2);
}

const RULED: &str = "key = \"ruled\"\nname = \"Ruled\"\n[[fields]]\nname = \"zone\"\nkind = \"text\"\n\
    [[fields]]\nname = \"zs\"\nkind = \"datetime\"\n[[fields]]\nname = \"ze\"\nkind = \"datetime\"\n\
    [exclusive]\non = [\"zone\"]\nstart = \"zs\"\nend = \"ze\"\n";

#[test]
fn rules_added_later_leave_overlapping_records_as_stored() {
    let itil = Itil::empty();
    let plain = SLOT.split("[exclusive]").next().unwrap();
    itil.ok(&[
        "trait",
        "add",
        &itil.file("p.toml", &plain.replace("\"slot\"", "\"plainslot\"")),
    ]);
    let booking = BOOKING.replace("[\"slot\"]", "[\"plainslot\"]");
    itil.ok(&["type", "add", &itil.file("b.toml", &booking)]);
    let a = key_of(&book(&itil, "DB-3", "10:00", "12:00"));
    let b = key_of(&book(&itil, "DB-3", "11:00", "13:00"));
    itil.ok(&["trait", "add", &itil.file("rule.toml", RULED)]);
    itil.ok(&["type", "edit", "booking", "--add-trait", "ruled"]);
    assert_eq!(itil.keys(&["--type", "booking"]).len(), 2);
    let set = |key: &str| {
        let window = ["zone=Z", "zs=2026-11-18T10:00Z", "ze=2026-11-18T12:00Z"];
        let mut words = vec!["record", "set", key];
        window.iter().for_each(|w| words.extend(["--set", w]));
        itil.run(&words)
    };
    assert_eq!(set(&a).code, 0);
    let run = set(&b);
    assert_eq!(run.code, 3, "{}", run.stderr);
    assert!(run.stderr.contains(&a), "{}", run.stderr);
}

fn create_in_thread(path: String, home: std::path::PathBuf, title: &'static str) -> i32 {
    let sets = [
        "resource=DB-3",
        "starts=2026-11-18T10:00Z",
        "ends=2026-11-18T12:00Z",
    ];
    let mut command = assert_cmd::Command::cargo_bin("itil").unwrap();
    command
        .env("HOME", home)
        .env_remove("ITIL_DB")
        .env_remove("ITIL_USER");
    command.args([
        "--db", &path, "record", "create", "booking", "--title", title,
    ]);
    sets.iter().for_each(|set| {
        command.args(["--set", set]);
    });
    command.output().unwrap().status.code().unwrap()
}

#[test]
fn two_writers_at_once_exactly_one_wins() {
    for round in 0..8 {
        let itil = with_slots();
        let (path, home) = (
            itil.db.display().to_string(),
            itil.folder.path().to_path_buf(),
        );
        let first = {
            let (path, home) = (path.clone(), home.clone());
            std::thread::spawn(move || create_in_thread(path, home, "x"))
        };
        let second = std::thread::spawn(move || create_in_thread(path, home, "y"));
        let mut codes = [first.join().unwrap(), second.join().unwrap()];
        codes.sort();
        assert_eq!(codes, [0, 3], "round {round}");
        assert_eq!(itil.keys(&["--type", "booking"]).len(), 1, "round {round}");
    }
}

#[test]
fn a_rule_with_two_key_fields_conflicts_only_when_both_match() {
    let itil = Itil::empty();
    let two = SLOT.replace("on = [\"resource\"]", "on = [\"resource\", \"site\"]");
    let two = two.replace(
        "[[fields]]\nname = \"starts\"",
        "[[fields]]\nname = \"site\"\nkind = \"text\"\n[[fields]]\nname = \"starts\"",
    );
    itil.ok(&["trait", "add", &itil.file("two.toml", &two)]);
    itil.ok(&["type", "add", &itil.file("b.toml", BOOKING)]);
    let make = |resource: &str, site: &str, from: &str| {
        let (start, end) = (format!("2026-11-18T{from}:00Z"), "2026-11-18T23:00:00Z");
        let sets = [
            ("resource", resource),
            ("site", site),
            ("starts", &start),
            ("ends", end),
        ];
        plain_create(&itil, "booking", &sets).code
    };
    assert_eq!(make("DB-3", "north", "10"), 0);
    assert_eq!(make("DB-3", "south", "11"), 0);
    assert_eq!(make("DB-4", "north", "11"), 0);
    assert_eq!(make("DB-3", "north", "12"), 3);
}
