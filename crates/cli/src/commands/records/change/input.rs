//! What `record set` is given, checked before the database is opened.

use clap::Args as ClapArgs;
use kernel::RecordEdit;

use super::super::builtin_options::BuiltinOptions;
use crate::failure::Failure;

/// The most changes one command takes, so the input stays bounded.
const MAX_CHANGES: usize = 100;

/// The heading of every refused set, whether a value could not be read or the kernel refused the record.
pub(super) const SET_REFUSED: &str = "the changes cannot be made";

#[derive(ClapArgs)]
pub struct SetArgs {
    /// The record's key (CHG-1) or id
    pub(super) record: String,
    /// A new title
    #[arg(long)]
    title: Option<String>,
    /// A new description; an empty one removes it
    #[arg(long)]
    description: Option<String>,
    /// A tag to add; may be given several times
    #[arg(long = "tag", value_name = "TAG")]
    tags: Vec<String>,
    /// A tag to remove; may be given several times
    #[arg(long = "untag", value_name = "TAG")]
    untags: Vec<String>,
    #[command(flatten)]
    builtin: BuiltinOptions,
    /// A field value as name=value (lists are comma separated); may be given several times
    #[arg(long = "set", value_name = "NAME=VALUE")]
    pub(super) assignments: Vec<String>,
    /// A field to clear; may be given several times
    #[arg(long = "clear", value_name = "NAME")]
    pub(super) cleared: Vec<String>,
}

impl SetArgs {
    /// Refuses no change, too many, and a name given to two options that undo each other.
    pub(super) fn check(&self) -> Result<(), Failure> {
        self.check_change_count()?;
        self.check_given_twice()
    }

    /// The title, description, tag and built-in edits, in that order: added tags, then removed ones.
    pub(super) fn base_edits(&self) -> Vec<RecordEdit> {
        let title = self.title.clone().map(RecordEdit::Title);
        let description = self.description.clone().map(RecordEdit::Description);
        let tagged = self.tags.iter().cloned().map(RecordEdit::Tag);
        let untagged = self.untags.iter().cloned().map(RecordEdit::Untag);
        title
            .into_iter()
            .chain(description)
            .chain(tagged)
            .chain(untagged)
            .chain(self.builtin.edits())
            .collect()
    }

    fn check_change_count(&self) -> Result<(), Failure> {
        let base = usize::from(self.title.is_some()) + usize::from(self.description.is_some());
        let count = base
            + self.tags.len()
            + self.untags.len()
            + self.builtin.given().count()
            + self.assignments.len()
            + self.cleared.len();
        if count == 0 {
            return Err(Failure::rejected(
                "give at least one --title, --description, --tag, --untag, --scope, --assignee, \
                 --group, --due, --set or --clear",
                Vec::new(),
            ));
        }
        if count > MAX_CHANGES {
            return Err(Failure::rejected(
                format!("give at most {MAX_CHANGES} changes in one command, not {count}"),
                Vec::new(),
            ));
        }
        Ok(())
    }

    /// The clears come after the sets and the removed tags after the added ones, so a name given to both would
    /// silently lose the first.
    fn check_given_twice(&self) -> Result<(), Failure> {
        let set_names: Vec<&str> = self
            .assignments
            .iter()
            .filter_map(|assignment| assignment.split_once('=').map(|(name, _)| name))
            .collect();
        let mut problems = given_to_both(&set_names, &self.cleared, "--set or --clear");
        let option_names: Vec<&str> = self
            .builtin
            .given()
            .map(|(value, _)| value.name())
            .collect();
        problems.extend(given_to_both(
            &option_names,
            &self.cleared,
            "its option or --clear",
        ));
        let tags: Vec<&str> = self.tags.iter().map(String::as_str).collect();
        problems.extend(given_to_both(&tags, &self.untags, "--tag or --untag"));
        if problems.is_empty() {
            return Ok(());
        }
        Err(Failure::rejected(SET_REFUSED, problems))
    }
}

fn given_to_both(first: &[&str], second: &[String], options: &str) -> Vec<String> {
    second
        .iter()
        .filter(|name| first.contains(&name.as_str()))
        .map(|name| format!("{name}: give either {options}, not both"))
        .collect()
}
