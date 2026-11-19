//! Exclusive time windows on write (REQ-003 §2.1): a record whose window under a trait's rule overlaps an open
//! record with the same key is refused. The kernel decides what overlaps; storage chooses whom to compare, in one
//! query inside the write's transaction, so two processes cannot both write overlapping windows (ADR-006).

mod candidates;
#[cfg(test)]
mod tests;

use kernel::{
    ExclusiveWindow, FieldKind, Record, RecordType, StateCategory, Trait, TraitLibrary, TypeCatalog,
};
use rusqlite::Connection;
use serde::Serialize;
use serde_json::{Map, Value};

use crate::StorageError;

/// An open record whose window a refused write would overlap.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct HeldWindow {
    pub id: String,
    pub key: String,
    /// The trait whose rule the windows share.
    pub trait_key: String,
    /// The values of the rule's key fields, by field name: what the windows compete for.
    pub on: Map<String, Value>,
    pub start: String,
    pub end: String,
    /// Who holds the window: the record's value of the trait's first user-reference field, else its assignee.
    pub holder: Option<String>,
}

impl std::fmt::Display for HeldWindow {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            formatter,
            "{} from {} to {}",
            self.key, self.start, self.end
        )
    }
}

/// The definitions the check reads: the rules come from the library, the types and states from the catalog.
pub(crate) struct Rules<'a> {
    pub(crate) library: &'a TraitLibrary,
    pub(crate) catalog: &'a TypeCatalog,
}

impl Rules<'_> {
    /// Refuses `after` when its window overlaps an open record under any rule of its type. A rule is checked only
    /// when the write asks for a window anew: a new record, a changed key, start or end, or a move from a state
    /// that is not open. So records that overlapped before a rule existed stay as stored until one of them moves.
    pub(crate) fn check(
        &self,
        connection: &Connection,
        before: Option<&Record>,
        after: &Record,
    ) -> Result<(), StorageError> {
        let Some(record_type) = self.catalog.get(&after.type_key) else {
            return Ok(());
        };
        let mut held: Vec<HeldWindow> = Vec::new();
        for trait_rule in rules_of(record_type, self.library) {
            if self.asks_anew(trait_rule.rule, before, after) {
                let windows = self.conflicts_under(connection, &trait_rule, after)?;
                add_new(&mut held, windows);
            }
        }
        refuse_any(held)
    }

    /// The open records whose window overlaps the record's under one rule, as the refusal names them.
    fn conflicts_under(
        &self,
        connection: &Connection,
        trait_rule: &TraitRule,
        record: &Record,
    ) -> Result<Vec<HeldWindow>, StorageError> {
        let candidates = self.candidates(connection, trait_rule, record)?;
        let conflicts = trait_rule.rule.conflicts(record, &candidates, self.catalog);
        let windows = conflicts
            .into_iter()
            .map(|other| HeldWindow::of(other, trait_rule));
        Ok(windows.collect())
    }

    fn asks_anew(&self, rule: &ExclusiveWindow, before: Option<&Record>, after: &Record) -> bool {
        let Some(before) = before else {
            return is_open(after, self.catalog);
        };
        let mut window_fields = rule.on.iter().chain([&rule.start, &rule.end]);
        let moved = window_fields.any(|field| before.fields.get(field) != after.fields.get(field));
        is_open(after, self.catalog) && (moved || !is_open(before, self.catalog))
    }
}

/// A rule and the trait declaring it, which a refusal names, with the trait's field naming the holder.
struct TraitRule<'a> {
    trait_key: &'a str,
    rule: &'a ExclusiveWindow,
    holder_field: Option<&'a str>,
}

/// The type's traits that declare a rule, in the type's order.
fn rules_of<'a>(
    record_type: &'a RecordType,
    library: &'a TraitLibrary,
) -> impl Iterator<Item = TraitRule<'a>> {
    record_type.trait_keys.iter().filter_map(|trait_key| {
        let declaring = library.get(trait_key)?;
        let rule = declaring.exclusive.as_ref()?;
        Some(TraitRule {
            trait_key: trait_key.as_str(),
            rule,
            holder_field: user_field(declaring),
        })
    })
}

/// The trait's first field that names a user, in the trait's order.
fn user_field(declaring: &Trait) -> Option<&str> {
    let mut fields = declaring.fields.iter();
    let field = fields.find(|field| field.kind == FieldKind::UserReference)?;
    Some(field.name.as_str())
}

/// Open as the kernel counts it: a state of category new or active.
fn is_open(record: &Record, catalog: &TypeCatalog) -> bool {
    let record_type = catalog.get(&record.type_key);
    record_type.is_some_and(|record_type| is_open_state(record_type, &record.state))
}

fn is_open_state(record_type: &RecordType, state: &str) -> bool {
    let category = record_type.workflow.category_of(state);
    matches!(category, Some(StateCategory::New | StateCategory::Active))
}

/// A record conflicting under two rules with the same window is named once.
fn add_new(held: &mut Vec<HeldWindow>, windows: impl IntoIterator<Item = HeldWindow>) {
    for window in windows {
        if !held.contains(&window) {
            held.push(window);
        }
    }
}

fn refuse_any(held: Vec<HeldWindow>) -> Result<(), StorageError> {
    if held.is_empty() {
        Ok(())
    } else {
        Err(StorageError::WindowConflict { held })
    }
}

impl HeldWindow {
    fn of(record: &Record, trait_rule: &TraitRule) -> Self {
        let time = |field: &str| {
            let value = record.fields.get(field).and_then(Value::as_str);
            value.unwrap_or_default().to_owned()
        };
        HeldWindow {
            id: record.id.clone(),
            key: record.key.clone(),
            trait_key: trait_rule.trait_key.to_owned(),
            on: key_values(record, trait_rule.rule),
            start: time(&trait_rule.rule.start),
            end: time(&trait_rule.rule.end),
            holder: holder_of(record, trait_rule.holder_field),
        }
    }
}

/// The record's values of the rule's key fields; the record holds a window, so it has them all.
fn key_values(record: &Record, rule: &ExclusiveWindow) -> Map<String, Value> {
    let pair = |field: &String| Some((field.clone(), record.fields.get(field)?.clone()));
    rule.on.iter().filter_map(pair).collect()
}

/// The user field's value when the trait has one and the record fills it; otherwise the assignee, or none.
fn holder_of(record: &Record, holder_field: Option<&str>) -> Option<String> {
    let user = holder_field.and_then(|field| record.fields.get(field)?.as_str());
    let holder = user.or(record.builtin.assignee.as_deref());
    holder.map(str::to_owned)
}
