//! How the dashboard is printed: each view under its name with its records, or why it shows none.

use kernel::{Operand, Record};
use serde_json::{Value, json};

use crate::commands::records::record_rows;
use crate::context::TimeWriter;
use crate::failure::HOW_TO_SET_ME;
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
    /// What each text row shows besides key, state and title: the view's columns.
    pub columns: Vec<Operand>,
}

/// The sections, with the times in their columns written by `times`.
pub struct Dashboard {
    sections: Vec<Section>,
    times: TimeWriter,
}

impl Dashboard {
    pub fn new(sections: Vec<Section>, times: TimeWriter) -> Self {
        Self { sections, times }
    }

    fn skips_a_view(&self) -> bool {
        self.sections
            .iter()
            .any(|section| matches!(section.outcome, Outcome::SkippedWithoutMe))
    }
}

const SKIPPED: &str = "skipped: it compares with me, who is not set";

impl Report for Dashboard {
    /// The views apart by a blank line; when one was skipped, a last line says how to name me.
    fn human(&self) -> String {
        if self.sections.is_empty() {
            return "no views in the dashboard".to_owned();
        }
        let sections = self.sections.iter();
        let mut blocks: Vec<String> = sections.map(|section| self.section_text(section)).collect();
        if self.skips_a_view() {
            blocks.push(format!("to see them, {HOW_TO_SET_ME}"));
        }
        blocks.join("\n\n")
    }

    /// One object per view: `key`, `name` and `records`, or `skipped` or `refused` with the reason.
    fn json(&self) -> Value {
        let views: Vec<Value> = self.sections.iter().map(section_json).collect();
        json!({ "views": views })
    }
}

impl Dashboard {
    fn section_text(&self, section: &Section) -> String {
        let heading = format!("{} ({})", section.name, section.key);
        let body = match &section.outcome {
            Outcome::Records(records) if records.is_empty() => vec!["  no records".to_owned()],
            Outcome::Records(records) => self.indented_rows(records, &section.columns),
            Outcome::SkippedWithoutMe => vec![format!("  {SKIPPED}")],
            Outcome::Refused(reason) => vec![format!("  refused: {reason}")],
        };
        std::iter::once(heading)
            .chain(body)
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// The lines `record list` prints, with the view's columns, indented under its name.
    fn indented_rows(&self, records: &[Record], columns: &[Operand]) -> Vec<String> {
        record_rows(records, columns, &self.times)
            .into_iter()
            .map(|row| format!("  {row}"))
            .collect()
    }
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
