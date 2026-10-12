//! The rules of the base record (ADR-004): its title is what lists and histories show, and a tag is a name to
//! find records by, so neither may be empty or blank.

use super::{NewRecord, RecordEdit};
use crate::problem::{Problem, Reason};

/// The title and every tag of a new record.
pub(super) fn problems_of_new(new: &NewRecord) -> Vec<Problem> {
    let mut problems = title_problems(&new.title);
    problems.extend(new.tags.iter().flat_map(|tag| tag_problems(tag)));
    problems
}

/// Only the titles and tags the edits give: a record an earlier version saved with a blank title can still be
/// changed.
pub(super) fn problems_of_edits(edits: &[RecordEdit]) -> Vec<Problem> {
    edits
        .iter()
        .flat_map(|edit| match edit {
            RecordEdit::Title(title) => title_problems(title),
            RecordEdit::Tag(tag) | RecordEdit::Untag(tag) => tag_problems(tag),
            RecordEdit::Description(_) | RecordEdit::Field(_) => Vec::new(),
        })
        .collect()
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
