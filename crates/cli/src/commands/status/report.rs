//! How the dashboard is printed: each view under its name with its records, or why it shows none.

use kernel::Record;
use serde_json::{Value, json};

use crate::report::Report;

/// What running one view of the dashboard gave.
pub enum Outcome {
    Records(Vec<Record>),
    /// The view compares with me, and nobody is named.
    SkippedWithoutMe,
    /// The view was refused when it ran; the refusal as `record list --view` gives it.
    Refused(String),
}

pub struct Section {
    pub key: String,
    pub name: String,
    pub outcome: Outcome,
}

pub struct Dashboard {
    sections: Vec<Section>,
}

impl Dashboard {
    pub fn new(sections: Vec<Section>) -> Self {
        Self { sections }
    }

    fn skips_a_view(&self) -> bool {
        self.sections
            .iter()
            .any(|section| matches!(section.outcome, Outcome::SkippedWithoutMe))
    }
}

const SKIPPED: &str = "skipped: it compares with me, who is not set";
/// The text of `db/settings.rs`, which this command cannot reach.
const HOW_TO_SET_ME: &str = "to see them, set ITIL_USER or run `itil db set me <user>`";

impl Report for Dashboard {
    /// The views apart by a blank line; when one was skipped, a last line says how to name me.
    fn human(&self) -> String {
        if self.sections.is_empty() {
            return "no views in the dashboard".to_owned();
        }
        let mut blocks: Vec<String> = self.sections.iter().map(section_text).collect();
        if self.skips_a_view() {
            blocks.push(HOW_TO_SET_ME.to_owned());
        }
        blocks.join("\n\n")
    }

    /// One object per view: `key`, `name` and `records`, or `skipped` or `refused` with the reason.
    fn json(&self) -> Value {
        let views: Vec<Value> = self.sections.iter().map(section_json).collect();
        json!({ "views": views })
    }
}

fn section_text(section: &Section) -> String {
    let heading = format!("{} ({})", section.name, section.key);
    let body = match &section.outcome {
        Outcome::Records(records) if records.is_empty() => vec!["  no records".to_owned()],
        Outcome::Records(records) => record_rows(records),
        Outcome::SkippedWithoutMe => vec![format!("  {SKIPPED}")],
        Outcome::Refused(reason) => vec![format!("  refused: {reason}")],
    };
    std::iter::once(heading)
        .chain(body)
        .collect::<Vec<_>>()
        .join("\n")
}

/// The line `record list` prints, indented under the view's name.
fn record_rows(records: &[Record]) -> Vec<String> {
    let width = records
        .iter()
        .map(|record| record.key.len())
        .max()
        .unwrap_or(0);
    records
        .iter()
        .map(|record| {
            format!(
                "  {:width$}  {:<12}  {}",
                record.key, record.state, record.title
            )
        })
        .collect()
}

fn section_json(section: &Section) -> Value {
    let mut object = json!({ "key": section.key, "name": section.name });
    let (name, value) = match &section.outcome {
        Outcome::Records(records) => ("records", json!(records)),
        Outcome::SkippedWithoutMe => ("skipped", json!(SKIPPED)),
        Outcome::Refused(reason) => ("refused", json!(reason)),
    };
    object[name] = value;
    object
}

/// The answer of `itil status set`: the views the dashboard now shows, in order.
pub struct DashboardSet {
    keys: Vec<String>,
}

impl DashboardSet {
    pub fn new(keys: Vec<String>) -> Self {
        Self { keys }
    }
}

impl Report for DashboardSet {
    fn human(&self) -> String {
        format!("the dashboard now shows {}", self.keys.join(", "))
    }

    fn json(&self) -> Value {
        json!({ "dashboard": self.keys })
    }
}
