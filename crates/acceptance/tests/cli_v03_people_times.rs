//! TSK-060: times printed for people in the text output, `--utc`, `ITIL_UTC`, and the form pasted back.

mod v03_support;

use v03_support::*;

fn change(itil: &Itil) {
    let spec = "record|create|change|--title|c|--set|planned_start=2026-11-19T08:00:00Z";
    cli_ok(itil, &[], spec);
}

fn stored_json(itil: &Itil, key: &str) -> serde_json::Value {
    cli_ok(itil, &[], &format!("--json|record|show|{key}")).json()
}

#[test]
fn show_prints_every_time_for_people() {
    let itil = Itil::with_pack();
    change(&itil);
    let local = cli_ok(&itil, &[], "record|show|CHG-1").stdout;
    let wanted = "planned_start: 19.11.2026 09:00";
    assert_eq!(line_with(&local, "planned_start"), wanted);
    let created = stored_json(&itil, "CHG-1")["record"]["created_at"].clone();
    let created: jiff::Timestamp = created.as_str().unwrap().parse().unwrap();
    let text = kernel::write_time(created, &warsaw_zone());
    for name in ["created", "updated"] {
        assert_eq!(line_with(&local, name), format!("{name}: {text}"));
    }
}

#[test]
fn utc_flag_and_environment_print_the_same_utc_times() {
    let itil = Itil::with_pack();
    change(&itil);
    let flag = cli_ok(&itil, &[], "--utc|record|show|CHG-1").stdout;
    let env = cli_ok(&itil, &[("ITIL_UTC", "1")], "record|show|CHG-1").stdout;
    assert_eq!(flag, env);
    let wanted = "planned_start: 19.11.2026 08:00 UTC";
    assert_eq!(line_with(&flag, "planned_start"), wanted);
    assert!(line_with(&flag, "created").ends_with(" UTC"), "{flag}");
}

#[test]
fn json_keeps_the_stored_values_with_and_without_utc() {
    let itil = Itil::with_pack();
    change(&itil);
    reserved(
        &itil,
        "alice",
        "2026-11-19T08:00:00Z",
        "2026-11-19T09:00:00Z",
    );
    for spec in [
        "--json|record|show|CHG-1",
        "--json|record|list|--type|change",
        "--json|record|history|CHG-1",
        "--json|status",
    ] {
        let plain = cli_ok(&itil, &[], spec).stdout;
        assert_eq!(plain, cli_ok(&itil, &[("ITIL_UTC", "1")], spec).stdout);
        assert!(
            plain.contains("2026-11-") && !plain.contains("UTC"),
            "{plain}"
        );
        assert!(!plain.contains("19.11.2026"), "{spec}: {plain}");
    }
}

#[test]
fn history_lines_start_with_the_time_of_the_event_for_people() {
    let itil = Itil::with_pack();
    change(&itil);
    let at = cli_ok(&itil, &[], "--json|record|history|CHG-1").json()[0]["at"].clone();
    let at: jiff::Timestamp = at.as_str().unwrap().parse().unwrap();
    let local = cli_ok(&itil, &[], "record|history|CHG-1").stdout;
    assert!(
        local.starts_with(&kernel::write_time(at, &warsaw_zone())),
        "{local}"
    );
    let utc = cli_ok(&itil, &[], "--utc|record|history|CHG-1").stdout;
    assert!(utc.starts_with(&kernel::write_time_utc(at)), "{utc}");
}

/// The row of RSV-1 in the reserved view of `status`, on the real clock.
fn reserved_row(itil: &Itil, env: &[(&str, &str)], flags: &str) -> String {
    let env = [env, &[("ITIL_NOW", "")]].concat();
    let text = cli_ok(itil, &env, &format!("{flags}status")).stdout;
    let section = text.split("Reserved (reserved)").nth(1).expect("the view");
    section
        .lines()
        .find(|l| l.contains("RSV-1"))
        .unwrap()
        .into()
}

#[test]
fn status_row_of_a_running_reservation_prints_local_and_utc_times() {
    let itil = Itil::with_pack();
    let (start, end) = (stamp(-3600), stamp(3600));
    reserved(&itil, "alice", &start, &end);
    let (s, e) = (start.parse().unwrap(), end.parse().unwrap());
    let local = reserved_row(&itil, &[], "");
    let zone = warsaw_zone();
    for word in [
        "RES-1",
        "alice",
        &kernel::write_time(s, &zone),
        &kernel::write_time(e, &zone),
    ] {
        assert!(local.contains(word), "{word} in {local}");
    }
    assert!(!local.contains("UTC") && !local.contains('T'), "{local}");
    let utc_words = [kernel::write_time_utc(s), kernel::write_time_utc(e)];
    let by_env = reserved_row(&itil, &[("ITIL_UTC", "1")], "");
    let by_flag = reserved_row(&itil, &[], "--utc|");
    for row in [by_env, by_flag] {
        assert!(utc_words.iter().all(|w| row.contains(w)), "{row}");
    }
}

fn set_start(itil: &Itil, value: &str) -> Run {
    cli(
        itil,
        &[],
        &format!("record|set|CHG-1|--set|planned_start={value}"),
    )
}

fn stored_start(itil: &Itil) -> String {
    let field = stored_json(itil, "CHG-1")["record"]["fields"]["planned_start"].clone();
    field.as_str().unwrap().to_string()
}

#[test]
fn a_time_pasted_back_is_accepted_and_stored_as_the_instant() {
    let itil = Itil::with_pack();
    change(&itil);
    for (typed, stored) in [
        ("19.11.2026 09:00", "2026-11-19T08:00:00Z"),
        ("19.11.2026 09:00:30", "2026-11-19T08:00:30Z"),
        ("19.11.2026", "2026-11-18T23:00:00Z"),
        ("19.11.2026 09:00 UTC", "2026-11-19T09:00:00Z"),
    ] {
        assert_eq!(set_start(&itil, typed).code, 0, "{typed}");
        assert_eq!(stored_start(&itil), stored, "{typed}");
    }
    for bad in ["31.02.2026", "18.11.2026 25:00"] {
        let refused = set_start(&itil, bad);
        assert_eq!(refused.code, 1, "{bad}");
        assert!(refused.stderr.contains("planned_start") && refused.stderr.contains(bad));
    }
}

#[test]
fn the_repeated_autumn_hour_printed_by_show_pastes_back_to_the_same_instant() {
    let itil = Itil::with_pack();
    change(&itil);
    for instant in ["2026-10-25T00:30:00Z", "2026-10-25T01:30:00Z"] {
        assert_eq!(set_start(&itil, instant).code, 0);
        let shown = cli_ok(&itil, &[], "record|show|CHG-1").stdout;
        let text = line_with(&shown, "planned_start").trim_start_matches("planned_start: ");
        assert_eq!(set_start(&itil, "2026-11-19T00:00Z").code, 0);
        assert_eq!(set_start(&itil, text).code, 0, "{text}");
        assert_eq!(stored_start(&itil), instant, "{text}");
    }
}

fn listed(itil: &Itil, filter: &str) -> Vec<String> {
    listed_keys(&cli_ok(
        itil,
        &[],
        &format!("--json|record|list|--where|{filter}"),
    ))
}

#[test]
fn the_form_is_read_in_where_comparisons() {
    let itil = Itil::with_pack();
    change(&itil);
    assert_eq!(listed(&itil, "planned_start<19.11.2026 09:01"), ["CHG-1"]);
    assert!(listed(&itil, "planned_start<19.11.2026 09:00").is_empty());
    assert!(listed(&itil, "planned_start<19.11.2026 08:00 UTC").is_empty());
    assert_eq!(
        listed(&itil, "planned_start<19.11.2026 08:00:01 UTC"),
        ["CHG-1"]
    );
}

#[test]
fn the_form_is_read_in_due_and_due_before() {
    let itil = Itil::with_pack();
    cli_ok(
        &itil,
        &[],
        "record|create|incident|--title|i|--due|19.11.2026 12:00",
    );
    let shown = stored_json(&itil, "INC-1").to_string();
    assert!(shown.contains("2026-11-19T11:00:00Z"), "{shown}");
    let before = cli_ok(&itil, &[], "record|list|--due-before|19.11.2026 12:01");
    assert!(before.stdout.contains("INC-1"), "{}", before.stdout);
    let none = cli_ok(&itil, &[], "record|list|--due-before|19.11.2026 12:00");
    assert!(!none.stdout.contains("INC-1"), "{}", none.stdout);
}
