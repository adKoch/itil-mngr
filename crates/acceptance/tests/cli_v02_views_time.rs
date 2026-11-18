//! REQ-002 views relative to now (TSK-047) through the binary.

mod v02_support;

use v02_support::Itil;

fn backdate(itil: &Itil, key: &str, hours_ago: i64) {
    let connection = itil.sql();
    connection
        .execute(
            "UPDATE records SET updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now', ?1) WHERE key = ?2",
            rusqlite::params![format!("-{hours_ago} hours"), key],
        )
        .unwrap();
}

#[test]
fn relative_times_follow_the_clock_of_each_run() {
    let itil = Itil::with_pack();
    itil.create("incident", "fresh", &[]); // INC-1
    itil.create("incident", "day old", &[]); // INC-2
    itil.create("incident", "very old", &[]); // INC-3
    backdate(&itil, "INC-2", 23);
    backdate(&itil, "INC-3", 25 * 24);
    let recent = itil.keys(&["--view", "recent"]);
    assert!(
        recent.contains(&"INC-1".to_string())
            && recent.contains(&"INC-2".to_string())
            && !recent.contains(&"INC-3".to_string()),
        "{recent:?}"
    );
    // "later": the 23 hour old record leaves the window
    backdate(&itil, "INC-2", 25);
    let recent = itil.keys(&["--view", "recent"]);
    assert_eq!(recent, ["INC-1"]);
    // stale: not updated in 14 days (open)
    assert_eq!(itil.keys(&["--view", "stale"]), ["INC-3"]);
}

#[test]
fn overdue_and_coming_up_use_the_time_of_the_run() {
    let itil = Itil::with_pack();
    itil.create("incident", "late", &["--due", "2020-01-01T00:00Z"]); // INC-1
    itil.create("incident", "future", &["--due", "2099-01-01T00:00Z"]); // INC-2
    itil.create("incident", "none", &[]); // INC-3
    let done = itil.create(
        "incident",
        "late but cancelled",
        &["--due", "2020-01-01T00:00Z"],
    ); // INC-4
    itil.ok(&["record", "move", &done, "cancelled"]);
    assert_eq!(itil.keys(&["--view", "overdue"]), ["INC-1"]);
    let soon = chrono_free_time(3 * 24);
    let far = chrono_free_time(10 * 24);
    let past = chrono_free_time(-24);
    for (title, start) in [("soon", &soon), ("far", &far), ("past", &past)] {
        itil.create(
            "change",
            title,
            &[
                "--set",
                "change_type=normal",
                "--set",
                &format!("planned_start={start}"),
            ],
        );
    }
    assert_eq!(itil.keys(&["--view", "coming_up"]), ["CHG-1"]);
}

fn chrono_free_time(hours_from_now: i64) -> String {
    let seconds = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs() as i64
        + hours_from_now * 3600;
    let days = seconds.div_euclid(86_400);
    let rest = seconds.rem_euclid(86_400);
    // civil from days (Howard Hinnant)
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let year = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = if month <= 2 { year + 1 } else { year };
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:00Z",
        rest / 3600,
        rest % 3600 / 60
    )
}
