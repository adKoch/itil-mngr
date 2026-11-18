use kernel::BuiltinValue;

use super::Describer;
use crate::context::TimeWriter;

#[test]
fn a_due_that_is_an_exact_time_is_written_for_people() {
    let times = TimeWriter::utc();
    let describer = Describer { times: &times };

    let due = Some("2026-11-19T08:00:00Z");
    let changed = describer.describe_builtin_change(BuiltinValue::Due, None, due);

    assert_eq!(changed, "due: (none) -> 19.11.2026 08:00 UTC");
}

#[test]
fn a_due_that_is_no_exact_time_stays_quoted_text() {
    let times = TimeWriter::utc();
    let describer = Describer { times: &times };

    let changed = describer.describe_builtin_change(BuiltinValue::Due, Some("soon"), None);

    assert_eq!(changed, "due: \"soon\" -> (none)");
}
