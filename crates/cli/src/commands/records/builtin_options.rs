//! `--scope`, `--assignee`, `--group` and `--due`: the built-in values of a record (REQ-002 §2.1). The kernel
//! decides whether the database's modes allow them.

use clap::Args as ClapArgs;
use kernel::{BuiltinEdit, BuiltinValue, KnownNames, RecordEdit};

#[derive(ClapArgs)]
pub struct BuiltinOptions {
    /// The record's scope; the built-in trait scope must be on
    #[arg(long, value_name = "SCOPE")]
    scope: Option<String>,
    /// Who works on the record; the built-in trait assignment must be on
    #[arg(long, value_name = "USER")]
    assignee: Option<String>,
    /// The group that works on the record; the built-in trait assignment must be on
    #[arg(long = "group", value_name = "GROUP")]
    group: Option<String>,
    /// When the record is due, for example 2026-11-01T12:00Z; the built-in trait due must be on
    #[arg(long, value_name = "TIME")]
    due: Option<String>,
}

impl BuiltinOptions {
    /// Each value given, in the order scope, assignee, group, due.
    pub fn given(&self) -> impl Iterator<Item = (BuiltinValue, &str)> {
        [
            (BuiltinValue::Scope, &self.scope),
            (BuiltinValue::Assignee, &self.assignee),
            (BuiltinValue::Group, &self.group),
            (BuiltinValue::Due, &self.due),
        ]
        .into_iter()
        .filter_map(|(value, text)| Some((value, text.as_deref()?)))
    }

    pub fn edits(&self) -> impl Iterator<Item = RecordEdit> {
        self.given()
            .map(|(value, text)| RecordEdit::Builtin(BuiltinEdit::set(value, text)))
    }
}

/// The names the edits give, taken as known. The CLI cannot read the database's known names, so a check of edits
/// that will not be saved leaves a name it does not know to the check that saves (`change::read_edits`).
pub fn given_as_known(edits: &[RecordEdit]) -> KnownNames {
    let mut known = KnownNames::default();
    for edit in edits {
        let RecordEdit::Builtin(BuiltinEdit {
            value,
            text: Some(text),
        }) = edit
        else {
            continue;
        };
        let names = match value {
            BuiltinValue::Scope => &mut known.scopes,
            BuiltinValue::Assignee => &mut known.users,
            BuiltinValue::Group => &mut known.groups,
            BuiltinValue::Due => continue,
        };
        names.push(text.clone());
    }
    known
}
