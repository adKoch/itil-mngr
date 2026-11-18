//! The rules of the base record (ADR-004): its title is what lists and histories show, and a tag is a name to
//! find records by, so neither may be empty or blank, and a record holds each tag once. Its built-in values follow
//! the modes of their built-in traits (REQ-002 §2.1).

use super::{NewRecord, RecordEdit};
use crate::builtin::{BuiltinEdit, BuiltinRules, BuiltinValue, problems_of_given};
use crate::problem::{Problem, Reason};

/// The title, every tag and every built-in value of a new record.
pub(super) fn problems_of_new(new: &NewRecord, rules: &BuiltinRules) -> Vec<Problem> {
    let mut problems = title_problems(&new.title);
    problems.extend(new.tags.iter().flat_map(|tag| tag_problems(tag)));
    problems.extend(problems_of_given(rules, new.builtin.held()));
    problems
}

/// A record holds each tag once, in the order first given. Records stored with a repeated tag still load:
/// nothing checks it on read.
pub(super) fn each_tag_once(tags: Vec<String>) -> Vec<String> {
    let mut held: Vec<String> = Vec::with_capacity(tags.len());
    for tag in tags {
        if !held.contains(&tag) {
            held.push(tag);
        }
    }
    held
}

/// Only the titles, tags and built-in values the edits give: a record an earlier version saved with a blank title,
/// or one that got a value while its built-in trait was on, can still be changed.
pub(super) fn problems_of_edits(edits: &[RecordEdit], rules: &BuiltinRules) -> Vec<Problem> {
    let mut problems = text_problems_of_edits(edits);
    problems.extend(problems_of_given(rules, builtin_values_given(edits)));
    problems
}

fn text_problems_of_edits(edits: &[RecordEdit]) -> Vec<Problem> {
    edits
        .iter()
        .flat_map(|edit| match edit {
            RecordEdit::Title(title) => title_problems(title),
            RecordEdit::Tag(tag) | RecordEdit::Untag(tag) => tag_problems(tag),
            RecordEdit::Description(_) | RecordEdit::Field(_) | RecordEdit::Builtin(_) => {
                Vec::new()
            }
        })
        .collect()
}

/// Clearing a value gives none, so it is never refused.
fn builtin_values_given(edits: &[RecordEdit]) -> impl Iterator<Item = (BuiltinValue, &str)> {
    edits.iter().filter_map(|edit| match edit {
        RecordEdit::Builtin(BuiltinEdit {
            value,
            text: Some(text),
        }) => Some((*value, text.as_str())),
        _ => None,
    })
}

fn title_problems(title: &str) -> Vec<Problem> {
    required("title", title)
}

/// Named after the `--tag` option, so a refusal points at what was given.
fn tag_problems(tag: &str) -> Vec<Problem> {
    required("tag", tag)
}

fn required(name: &str, text: &str) -> Vec<Problem> {
    if text.trim().is_empty() {
        vec![Problem::new(name, Reason::Required)]
    } else {
        Vec::new()
    }
}
