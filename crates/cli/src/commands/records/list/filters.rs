//! The filter, sort and limit options of `record list`, turned into the parts of a `Query`. A command takes a
//! bounded number of each, so a huge query is refused naming the limit instead of failing in the database.

use clap::Args as ClapArgs;
use kernel::{
    BuiltinValue, Condition, FieldDefinition, LocalNow, Operand, Query, StateCategory, Test,
};
use serde_json::Value;

use super::super::values::read_typed_time;
use super::reading::{read_filters, sort_of};
use crate::failure::Failure;

/// The most `--where`, `--category` or `--tag` options one command takes.
pub(super) const MAX_REPEATED: usize = 50;
/// The most `--sort` keys one command takes.
pub(super) const MAX_SORT_KEYS: usize = 10;
/// The longest `--text`, in characters; SQLite refuses a `LIKE` pattern over 50,000 bytes.
pub(super) const MAX_TEXT: usize = 1000;

#[derive(ClapArgs, Default)]
pub struct FilterArgs {
    /// Only records whose value compares: name=value, name!=value, name<value, name<=value, name>value,
    /// name>=value; name= for no value, name!= for any value
    #[arg(long = "where", value_name = "FILTER")]
    filters: Vec<String>,
    /// Only records in a state of this category (new, active, waiting, done, cancelled)
    #[arg(long, value_name = "CATEGORY")]
    category: Vec<String>,
    /// Only records with this tag
    #[arg(long, value_name = "TAG")]
    tag: Vec<String>,
    /// Only records assigned to this user
    #[arg(long, value_name = "USER", conflicts_with = "unassigned")]
    assignee: Option<String>,
    /// Only records with no assignee
    #[arg(long)]
    unassigned: bool,
    /// Only records in this scope
    #[arg(long, value_name = "SCOPE")]
    scope: Option<String>,
    /// Only records due before this time, for example +2h, tomorrow or 2026-11-20T09:00Z
    #[arg(long, value_name = "TIME")]
    due_before: Option<String>,
    /// Only records whose title contains this text (ASCII letters in any case)
    #[arg(long, value_name = "TEXT")]
    text: Option<String>,
    /// Sort by this name, descending with a leading "-"; give it again for the next key
    #[arg(long, value_name = "NAME", allow_hyphen_values = true)]
    sort: Vec<String>,
    /// List at most this many records
    #[arg(long, value_name = "N")]
    limit: Option<u32>,
}

impl FilterArgs {
    /// Refuses, naming the option and its limit, before the database is opened.
    pub fn check_bounds(&self) -> Result<(), Failure> {
        let counts = [
            ("--where", self.filters.len(), MAX_REPEATED),
            ("--category", self.category.len(), MAX_REPEATED),
            ("--tag", self.tag.len(), MAX_REPEATED),
            ("--sort", self.sort.len(), MAX_SORT_KEYS),
        ];
        if let Some((option, _, most)) = counts.into_iter().find(|(_, given, most)| given > most) {
            let message = format!("{option} can be given at most {most} times");
            return Err(Failure::rejected(message, Vec::new()));
        }
        self.check_text_length()
    }

    fn check_text_length(&self) -> Result<(), Failure> {
        match &self.text {
            Some(text) if text.chars().count() > MAX_TEXT => Err(Failure::rejected(
                format!("--text can be at most {MAX_TEXT} characters long"),
                Vec::new(),
            )),
            _ => Ok(()),
        }
    }

    /// The query with these options added; a name is read by the kind of the field it names in `fields`, a typed
    /// time (`--due-before +2h`, `--where "planned_start<today 18:00"`) at `local`.
    pub fn narrow(
        &self,
        query: Query,
        fields: &[FieldDefinition],
        local: &LocalNow,
    ) -> Result<Query, Failure> {
        let mut query = query;
        query.categories = categories(&self.category)?;
        query.conditions = read_filters(&self.filters, fields, local)?;
        let due_before = self.read_due_before(local)?;
        query.conditions.extend(self.builtin_conditions(due_before));
        query.tags = self.tag.clone();
        query.title_contains = self.text.clone();
        query.sort = self.sort.iter().map(|key| sort_of(key, fields)).collect();
        query.limit = self.limit;
        Ok(query)
    }

    fn read_due_before(&self, local: &LocalNow) -> Result<Option<Value>, Failure> {
        let Some(text) = &self.due_before else {
            return Ok(None);
        };
        match read_typed_time(text, local) {
            Ok(moment) => Ok(Some(Value::String(moment))),
            Err(reason) => Err(Failure::rejected(
                format!("--due-before: {reason}"),
                Vec::new(),
            )),
        }
    }

    fn builtin_conditions(&self, due_before: Option<Value>) -> Vec<Condition> {
        let text = |given: &Option<String>| given.clone().map(Value::String);
        let tests = [
            (BuiltinValue::Assignee, text(&self.assignee).map(Test::Eq)),
            (
                BuiltinValue::Assignee,
                self.unassigned.then_some(Test::Empty),
            ),
            (BuiltinValue::Scope, text(&self.scope).map(Test::Eq)),
            (BuiltinValue::Due, due_before.map(Test::Lt)),
        ];
        let given = tests
            .into_iter()
            .filter_map(|(value, test)| Some((value, test?)));
        let condition = |(value, test)| Condition {
            on: Operand::Builtin(value),
            test,
        };
        given.map(condition).collect()
    }
}

/// Every unknown category is named, with the ones there are.
fn categories(names: &[String]) -> Result<Vec<StateCategory>, Failure> {
    let unknown: Vec<String> = names
        .iter()
        .filter(|name| StateCategory::parse(name).is_none())
        .map(|name| {
            format!(
                "there is no category \"{name}\"; the categories are {}",
                all_categories()
            )
        })
        .collect();
    if !unknown.is_empty() {
        return Err(Failure::rejected("the categories cannot be read", unknown));
    }
    Ok(names
        .iter()
        .filter_map(|name| StateCategory::parse(name))
        .collect())
}

fn all_categories() -> String {
    let names: Vec<&str> = StateCategory::ALL
        .iter()
        .map(|category| category.name())
        .collect();
    names.join(", ")
}

#[cfg(test)]
mod tests;
