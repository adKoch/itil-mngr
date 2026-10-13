//! Built-in events and values read back what was written and refuse unknown keys (ADR-011).

use crate::builtin::BuiltinValue;

use super::*;

#[test]
fn a_builtin_event_and_a_record_with_values_read_back_what_was_written() {
    let mut record = change_in_state("new");
    record.builtin.scope = Some("network".into());
    let event = RecordEvent::BuiltinChanged {
        id: "id-1".into(),
        value: BuiltinValue::Group,
        from: Some("dba".into()),
        to: None,
        at: T1.into(),
    };

    for event in [event, record.creation_event()] {
        let json = serde_json::to_string(&event).unwrap();
        assert_eq!(serde_json::from_str::<RecordEvent>(&json).unwrap(), event);
    }
}

#[test]
fn a_builtin_event_refuses_unknown_keys_and_a_record_without_values_still_reads() {
    let event = r#"{"event":"builtin_changed","id":"id-1","value":"due","from":null,"to":null,
        "at":"2026-10-13T10:00:00Z","by":"adam"}"#;
    let record_0_1 = serde_json::to_value(change_in_state("new")).unwrap();

    assert!(serde_json::from_str::<RecordEvent>(event).is_err());
    assert!(record_0_1.get("builtin").is_none());
    let read: Record = serde_json::from_value(record_0_1).unwrap();
    assert!(read.builtin.is_empty());
}
