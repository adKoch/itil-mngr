//! TSK-058: the reserved view in plain `itil status`.

mod v03_support;

#[allow(unused_imports)]
use v03_support::*;

type Window = (String, String);

fn four_resources(itil: &Itil) {
    for _ in 0..4 {
        itil.ok(&["record", "create", "resource", "--title", "db"]);
    }
}

/// Four reservations: open now, in 3 h, ended 1 h ago (never released), in 2 days.
fn four_reservations(itil: &Itil) -> Vec<Window> {
    four_resources(itil);
    let hour = 3600;
    let cases = [
        ("RES-1", "alice", -hour, 2 * hour),
        ("RES-2", "bob", 3 * hour, 4 * hour),
        ("RES-3", "carol", -3 * hour, -hour),
        ("RES-4", "dave", 48 * hour, 49 * hour),
    ];
    let mut windows = vec![];
    for (resource, holder, from, to) in cases {
        let (start, end) = (stamp(from), stamp(to));
        let sets = [("resource", resource), ("holder", holder)];
        let times = [("start", start.as_str()), ("end", end.as_str())];
        key_of(&plain_create(itil, "reservation", &[sets, times].concat()));
        windows.push((start, end));
    }
    windows
}

fn reserved_section(itil: &Itil) -> String {
    let status = itil.run_as(Some("adam"), &["status", "--utc"]).stdout;
    let section = status.split("Reserved (reserved)").nth(1);
    section
        .expect("the reserved view")
        .split("\n\n")
        .next()
        .unwrap()
        .to_string()
}

/// A stored time as `--utc` text output writes it (TSK-060).
fn in_utc(stored: &str) -> String {
    kernel::write_time_utc(stored.parse().expect("a stored time"))
}

fn assert_row(section: &str, key: &str, words: [&str; 4]) {
    let line = section.lines().find(|l| l.contains(key));
    let line = line.unwrap_or_else(|| panic!("{key} in {section}"));
    for word in words {
        assert!(line.contains(word), "{word} in {line}");
    }
}

#[test]
fn plain_status_shows_resource_holder_and_window_of_the_reserved_view() {
    let itil = Itil::with_pack();
    let windows = four_reservations(&itil);
    let section = reserved_section(&itil);
    let (first, second) = (&windows[0], &windows[1]);
    let first = (in_utc(&first.0), in_utc(&first.1));
    let second = (in_utc(&second.0), in_utc(&second.1));
    assert_row(&section, "RSV-1", ["RES-1", "alice", &first.0, &first.1]);
    assert_row(&section, "RSV-2", ["RES-2", "bob", &second.0, &second.1]);
    assert!(
        !section.contains("RSV-3") && !section.contains("RSV-4"),
        "{section}"
    );
}

#[test]
fn list_view_and_json_status_still_print_as_before() {
    let itil = Itil::with_pack();
    let windows = four_reservations(&itil);
    let listed = itil.ok(&["record", "list", "--view", "reserved"]).stdout;
    let row = listed.lines().find(|l| l.contains("RSV-1")).expect(&listed);
    let words: Vec<&str> = row.split_whitespace().collect();
    assert_eq!(words[..2], ["RSV-1", "open"], "{row}");
    assert!(
        !row.contains("alice") && !row.contains(":"),
        "no columns, as in 0.2: {row}"
    );
    let _ = &windows;
    let json = itil.run_as(Some("adam"), &["--json", "status"]);
    assert_eq!(json.code, 0);
    assert!(json.stdout.contains("RSV-1") && json.stdout.contains("RSV-2"));
}
