//! TSK-054: the pack's resource and reservation types and the reserved view.

mod v03_support;

#[allow(unused_imports)]
use v03_support::*;

fn rfc(offset_seconds: i64) -> String {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap();
    let seconds = now.as_secs() as i64 + offset_seconds;
    jiff::Timestamp::from_second(seconds).unwrap().to_string()
}

fn reserve(itil: &Itil, resource: &str, from: i64, to: i64, holder: &str) -> Run {
    let (start, end) = (rfc(from), rfc(to));
    let sets = [
        ("resource", resource),
        ("holder", holder),
        ("start", &start),
        ("end", &end),
    ];
    plain_create(itil, "reservation", &sets)
}

#[test]
fn the_pack_has_the_types_and_the_rule() {
    let itil = Itil::with_pack();
    let types = itil.ok(&["type", "list"]).stdout;
    assert!(
        types.contains("resource (RES)") && types.contains("reservation (RSV)"),
        "{types}"
    );
    let rule = itil.ok(&["trait", "show", "reservation"]).stdout;
    assert!(rule.contains("exclusive"), "{rule}");
    assert_eq!(
        itil.create("resource", "test db", &["--set", "kind=database"]),
        "RES-1"
    );
}

#[test]
fn start_and_end_are_required() {
    let itil = Itil::with_pack();
    let (start, end) = (rfc(0), rfc(100));
    let base = [("resource", "RES-1"), ("holder", "bob")];
    let no_end = plain_create(&itil, "reservation", &[base[0], base[1], ("start", &start)]);
    assert_eq!(no_end.code, 1);
    assert!(no_end.stderr.contains("end"), "{}", no_end.stderr);
    let no_start = plain_create(&itil, "reservation", &[base[0], base[1], ("end", &end)]);
    assert_eq!(no_start.code, 1);
    assert!(no_start.stderr.contains("start"), "{}", no_start.stderr);
}

#[test]
fn overlap_is_refused_naming_the_holder_until_it_ends_or_is_done() {
    let itil = Itil::with_pack();
    assert_eq!(reserve(&itil, "RES-1", 0, 7200, "alice").code, 0);
    let second = reserve(&itil, "RES-1", 3600, 10800, "bob");
    assert_eq!(second.code, 3, "{}", second.stderr);
    assert!(
        second.stderr.contains("RSV-1") && second.stderr.contains("alice"),
        "{}",
        second.stderr
    );
    assert_eq!(reserve(&itil, "RES-1", 7200, 9000, "bob").code, 0);
    itil.ok(&["record", "move", "RSV-1", "done"]);
    assert_eq!(reserve(&itil, "RES-1", 0, 3600, "carol").code, 0);
}

fn reserved_records(itil: &Itil) -> Vec<serde_json::Value> {
    let status = itil.ok_json(&["status"]);
    let views = status["views"].as_array().unwrap();
    let view = views
        .iter()
        .find(|v| v["key"] == "reserved")
        .expect("reserved view");
    view["records"].as_array().unwrap().clone()
}

#[test]
fn the_reserved_view_shows_current_and_upcoming_within_a_day() {
    let itil = Itil::with_pack();
    let hour = 3600;
    reserve(&itil, "RES-1", -hour, hour, "alice");
    reserve(&itil, "RES-2", 3 * hour, 4 * hour, "bob");
    reserve(&itil, "RES-3", -3 * hour, -hour, "carol");
    reserve(&itil, "RES-4", 48 * hour, 50 * hour, "dave");
    let records = reserved_records(&itil);
    let keys: Vec<&str> = records.iter().map(|r| r["key"].as_str().unwrap()).collect();
    assert_eq!(keys, vec!["RSV-1", "RSV-2"]);
    assert_eq!(records[0]["fields"]["holder"], "alice");
    assert_eq!(records[0]["fields"]["resource"], "RES-1");
    assert!(records[1]["fields"]["start"].is_string() && records[1]["fields"]["end"].is_string());
    let text = itil.ok(&["status"]).stdout;
    assert!(text.contains("Reserved (reserved)"), "{text}");
}

#[test]
fn pack_export_carries_the_rule_and_a_second_import_is_unchanged() {
    let itil = Itil::with_pack();
    let file = itil.folder.path().join("p.toml").display().to_string();
    itil.ok(&["pack", "export", &file]);
    let text = std::fs::read_to_string(&file).unwrap();
    for part in [
        "[traits.exclusive]",
        "key = \"reserved\"",
        "prefix = \"RES\"",
        "prefix = \"RSV\"",
    ] {
        assert!(text.contains(part), "export lacks {part}");
    }
    let run = itil.ok(&["pack", "import", &file]);
    assert!(
        run.stdout.lines().all(|l| l.starts_with("unchanged")),
        "{}",
        run.stdout
    );
    let other = Itil::empty();
    other.ok(&["pack", "import", &file]);
    let second = other.folder.path().join("q.toml").display().to_string();
    other.ok(&["pack", "export", &second]);
    assert_eq!(std::fs::read_to_string(&second).unwrap(), text);
}
