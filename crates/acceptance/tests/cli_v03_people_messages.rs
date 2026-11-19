//! TSK-061: conflict, extend and release messages print times for people.

mod v03_support;

use v03_support::*;

fn held(itil: &Itil) {
    reserved(
        itil,
        "alice",
        "2026-11-18T09:00:00Z",
        "2026-11-18T13:30:00Z",
    );
}

#[test]
fn a_conflict_reads_for_people_in_local_time() {
    let itil = Itil::with_pack();
    held(&itil);
    let taken = cli(&itil, &[], "reserve|RES-1|--from|18.11.2026 11:00|--for|1h");
    assert_eq!(taken.code, 3);
    let wanted =
        "error: RES-1 is held by alice from 18.11.2026 10:00 until 18.11.2026 14:30 (RSV-1)";
    assert_eq!(taken.stderr.trim(), wanted);
}

#[test]
fn a_conflict_reads_in_utc_on_request() {
    let itil = Itil::with_pack();
    held(&itil);
    let utc = cli(&itil, &[("ITIL_UTC", "1")], "reserve|RES-1|--for|1h");
    assert_eq!(utc.code, 3);
    let wanted = "error: RES-1 is held by alice from 18.11.2026 09:00 UTC until 18.11.2026 13:30 UTC (RSV-1)";
    assert_eq!(utc.stderr.trim(), wanted);
}

#[test]
fn a_conflict_in_json_has_the_stored_times() {
    let itil = Itil::with_pack();
    held(&itil);
    let json = cli(&itil, &[], "--json|reserve|RES-1|--for|1h");
    assert_eq!(json.code, 3);
    let error: serde_json::Value = serde_json::from_str(&json.stderr).unwrap();
    let conflict = &error["conflicts"][0];
    assert_eq!(conflict["start"], "2026-11-18T09:00:00Z");
    assert_eq!(conflict["end"], "2026-11-18T13:30:00Z");
    assert_eq!(
        (&conflict["holder"], &conflict["key"]),
        (&"alice".into(), &"RSV-1".into())
    );
}

#[test]
fn extend_prints_the_new_end_for_people() {
    let itil = Itil::with_pack();
    held(&itil);
    let extend = cli_ok(&itil, &[], "extend|RSV-1|--for|1h");
    assert_eq!(extend.stdout.trim(), "RSV-1 ends at 18.11.2026 15:30");
    let spec = "extend|RSV-1|--until|18.11.2026 15:30";
    let utc = cli_ok(&itil, &[("ITIL_UTC", "1")], spec);
    assert_eq!(utc.stdout.trim(), "RSV-1 ends at 18.11.2026 14:30 UTC");
    let json = cli_ok(&itil, &[], "--json|extend|RSV-1|--for|1h").stdout;
    assert!(
        json.contains("2026-11-18T15:30:00Z") && !json.contains("18.11.2026"),
        "{json}"
    );
}

#[test]
fn release_prints_now_for_people_in_utc_and_local() {
    let itil = Itil::with_pack();
    reserved(&itil, "alice", &stamp(-3600), &stamp(7200));
    let live = [("ITIL_NOW", "")];
    let before: jiff::Timestamp = stamp(-1).parse().unwrap();
    let released = cli_ok(&itil, &[live[0], ("ITIL_UTC", "1")], "release|RSV-1");
    let after: jiff::Timestamp = stamp(1).parse().unwrap();
    let text = released
        .stdout
        .trim()
        .strip_prefix("RSV-1 released; it ends at ");
    let text = text.expect(&released.stdout);
    assert!(text.ends_with(" UTC"), "{text}");
    let now = NOW.parse().unwrap();
    let local = kernel::LocalNow {
        now,
        zone: warsaw_zone(),
    };
    let printed = kernel::read_time(text, &local).expect(text);
    assert!(printed >= before && printed <= after, "{text}");
}
