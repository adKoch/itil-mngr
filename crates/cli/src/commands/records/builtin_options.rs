//! `--scope`, `--assignee`, `--group` and `--due`: the built-in values of a record (REQ-002 §2.1). The kernel
//! decides whether the database's modes allow them.

use clap::Args as ClapArgs;
use kernel::{BuiltinEdit, BuiltinValue, KnownNames, LocalNow, RecordEdit};

use super::given_twice::{assigned_names, given_to_both};
use super::values::read_typed_time;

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
    /// When the record is due, for example +2h, tomorrow 09:00 or 2026-11-01T12:00Z; the built-in trait due must
    /// be on
    #[arg(long, value_name = "TIME")]
    due: Option<String>,
    /// Not an option: set by `read_times` when `--due` cannot be read.
    // `Box<str>`, not `String`: the `record` arguments are at clippy's large-enum-variant limit in `cli.rs`.
    #[arg(skip)]
    unreadable_due: Option<Box<str>>,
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

    /// The options with `--due` read as a typed time at `local` (`+2h`, `tomorrow 09:00`, REQ-003 §2.2), so the
    /// record stores an exact time. An unreadable `--due` is left out and its problem kept (`unreadable_due`), so a
    /// command can list it with its other problems.
    pub fn read_times(self, local: &LocalNow) -> Self {
        let Some(text) = &self.due else {
            return self;
        };
        match read_typed_time(text, local) {
            Ok(due) => Self {
                due: Some(due),
                ..self
            },
            Err(reason) => Self {
                due: None,
                unreadable_due: Some(format!("--due: {reason}").into()),
                ..self
            },
        }
    }

    /// Why `--due` could not be read by `read_times`, naming the option, the input and the forms read.
    pub fn unreadable_due(&self) -> Option<&str> {
        self.unreadable_due.as_deref()
    }

    /// The names of the values given, as `--set` and `--clear` write them (`assignment_group` for `--group`).
    pub fn names(&self) -> Vec<&'static str> {
        self.given().map(|(value, _)| value.name()).collect()
    }

    /// A value given both by its option and by `--set`: one would silently win, so each is refused by name. A 0.1
    /// type with an `assignee` field is refused too, since the database is not open yet to tell them apart.
    pub fn also_assigned(&self, assignments: &[String]) -> Vec<String> {
        given_to_both(
            &self.names(),
            &assigned_names(assignments),
            "its option or --set",
        )
    }

    /// A value given both by its option and by `--clear`: the clear would silently undo the option.
    pub fn also_cleared(&self, cleared: &[&str]) -> Vec<String> {
        given_to_both(&self.names(), cleared, "its option or --clear")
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
