//! What the reserve commands print: one line, and in JSON the record as the record commands print it.

use kernel::Record;
use serde_json::{Value, json};

use crate::report::Report;

pub struct ReservationSaved {
    pub record: Record,
    pub line: String,
}

impl Report for ReservationSaved {
    fn human(&self) -> String {
        self.line.clone()
    }

    /// `{"id", "key", "record"}`, the object `record create`, `set` and `move` print.
    fn json(&self) -> Value {
        let record = serde_json::to_value(&self.record)
            .expect("a record is made of strings and JSON values");
        json!({ "id": self.record.id, "key": self.record.key, "record": record })
    }
}
