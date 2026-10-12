use super::moment;

#[test]
fn times_are_ordered_as_timestamps_not_as_text() {
    let whole_second = "2026-10-11T09:00:00Z";
    let half_second_later = "2026-10-11T09:00:00.5Z";

    assert!(moment(whole_second) < moment(half_second_later));
}
