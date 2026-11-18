//! What the type commands print: the same facts as text for people and as one JSON object.

use kernel::{FieldDefinition, RecordType};
use serde_json::{Value, json};

use crate::report::Report;

pub struct TypeList(pub Vec<RecordType>);

impl Report for TypeList {
    fn human(&self) -> String {
        if self.0.is_empty() {
            return "no types yet".to_owned();
        }
        let lines: Vec<String> = self.0.iter().map(headline).collect();
        lines.join("\n")
    }

    fn json(&self) -> Value {
        json!({ "types": self.0 })
    }
}

pub struct TypeAdded(pub RecordType);

impl Report for TypeAdded {
    fn human(&self) -> String {
        format!("added type {}", headline(&self.0))
    }

    fn json(&self) -> Value {
        json!({ "added": self.0 })
    }
}

/// `--json` gives the type as stored.
pub struct TypeDetail(pub RecordType);

impl Report for TypeDetail {
    fn human(&self) -> String {
        let record_type = &self.0;
        let sections = [
            headline(record_type),
            section("traits", &record_type.trait_keys),
            section("own fields", &field_lines(&record_type.own_fields)),
            section("states", &[state_list(record_type)]),
            section("transitions", &transition_lines(record_type)),
            section("required on", &required_on_lines(record_type)),
        ];
        sections.join("\n")
    }

    fn json(&self) -> Value {
        json!(self.0)
    }
}

fn headline(record_type: &RecordType) -> String {
    format!(
        "{} ({}): {}",
        record_type.key, record_type.prefix, record_type.name
    )
}

/// One line for no entries, one indented line each otherwise.
fn section(title: &str, lines: &[String]) -> String {
    match lines {
        [] => format!("{title}: none"),
        [single] => format!("{title}: {single}"),
        _ => format!("{title}:\n  {}", lines.join("\n  ")),
    }
}

fn field_lines(fields: &[FieldDefinition]) -> Vec<String> {
    fields.iter().map(field_line).collect()
}

fn field_line(field: &FieldDefinition) -> String {
    let mut details = vec![field.kind.to_string()];
    if field.required {
        details.push("required".to_owned());
    }
    details.extend(field.min.map(|min| format!("min {min}")));
    details.extend(field.max.map(|max| format!("max {max}")));
    details.extend(field.after.as_ref().map(|other| format!("after {other}")));
    if !field.values.is_empty() {
        details.push(format!("values {}", field.values.join("|")));
    }
    format!("{} ({})", field.name, details.join(", "))
}

/// Each state in workflow order with its category: `new (new), on_hold (waiting)`.
fn state_list(record_type: &RecordType) -> String {
    let workflow = &record_type.workflow;
    let with_category = |state: &String| match workflow.category_of(state) {
        Some(category) => format!("{state} ({category})"),
        None => state.clone(),
    };
    let states: Vec<String> = workflow.states.iter().map(with_category).collect();
    states.join(", ")
}

fn transition_lines(record_type: &RecordType) -> Vec<String> {
    let transitions = &record_type.workflow.transitions;
    let arrow =
        |transition: &kernel::Transition| format!("{} -> {}", transition.from, transition.to);
    transitions.iter().map(arrow).collect()
}

fn required_on_lines(record_type: &RecordType) -> Vec<String> {
    let rule = |(state, names): (&String, &Vec<String>)| format!("{state}: {}", names.join(", "));
    record_type.required_on.iter().map(rule).collect()
}
