//! A type with its fields resolved against the trait library: what records are checked against.

use serde_json::Value;

use super::edit::apply_edits;
use super::{FieldEdit, NewRecord, Record, RecordError, RecordEvent};
use crate::field::FieldDefinition;
use crate::problem::{Problem, Reason};
use crate::traits::TraitLibrary;
use crate::types::{RecordType, TypeError};
use crate::validation::validate;

/// Every change is checked as the whole record it would leave behind: its fields, its unknown
/// fields and the `required_on` rule of its state. Times come from the caller.
#[derive(Debug, Clone)]
pub struct Schema {
    record_type: RecordType,
    fields: Vec<FieldDefinition>,
}

impl Schema {
    pub fn new(record_type: &RecordType, library: &TraitLibrary) -> Result<Self, TypeError> {
        record_type.workflow.check()?;
        Ok(Schema {
            record_type: record_type.clone(),
            fields: record_type.fields(library)?,
        })
    }

    pub fn fields(&self) -> &[FieldDefinition] {
        &self.fields
    }

    /// Every problem of the record, all at once.
    pub fn problems(&self, record: &Record) -> Vec<Problem> {
        let mut problems = validate(&self.fields, &record.fields);
        problems.extend(self.unknown_field_problems(record));
        problems.extend(self.required_on_problems(record));
        problems
    }

    /// The new record starts in the workflow's first state. Its title is checked here only: no change edits a
    /// title (an edit of a `title` field is refused as unknown), so a record keeps the title it was created with.
    pub fn create(&self, new: NewRecord, at: &str) -> Result<Record, RecordError> {
        let state = self
            .record_type
            .workflow
            .initial_state()
            .unwrap_or_default();
        let record = Record {
            id: new.id,
            key: self.record_type.key_of(new.number),
            type_key: self.record_type.key.clone(),
            number: new.number,
            title: new.title,
            description: new.description,
            state: state.to_owned(),
            created_at: at.to_owned(),
            updated_at: at.to_owned(),
            tags: new.tags,
            fields: new.fields,
        };
        let mut problems = Self::title_problems(&record.title);
        problems.extend(self.problems(&record));
        Self::unless_any(problems).map(|()| record)
    }

    /// The base record's title (ADR-004) is what lists and histories show, so an empty or blank one is refused.
    fn title_problems(title: &str) -> Vec<Problem> {
        if title.trim().is_empty() {
            vec![Problem::new("title", Reason::Required)]
        } else {
            Vec::new()
        }
    }

    /// A change is refused with every problem it has, or accepted when it has none.
    fn unless_any(problems: Vec<Problem>) -> Result<(), RecordError> {
        if problems.is_empty() {
            Ok(())
        } else {
            Err(RecordError::Invalid { problems })
        }
    }

    /// Applies the edits in order and checks the record they leave behind once, so edits valid only together
    /// are accepted together and a refusal lists every problem. Clearing a field the type does not have is
    /// refused; an edit that leaves a value as it is gives no event.
    pub fn change_fields(
        &self,
        record: &Record,
        edits: Vec<FieldEdit>,
        at: &str,
    ) -> Result<Vec<RecordEvent>, RecordError> {
        let mut problems = self.unknown_clearing_problems(&edits);
        let mut changed = record.clone();
        let events = apply_edits(&mut changed, edits, at);
        problems.extend(self.problems(&changed));
        Self::unless_any(problems).map(|()| events)
    }

    /// One edit, checked like `change_fields`; `None` when it leaves the value as it is.
    pub fn change_field(
        &self,
        record: &Record,
        edit: FieldEdit,
        at: &str,
    ) -> Result<Option<RecordEvent>, RecordError> {
        let events = self.change_fields(record, vec![edit], at)?;
        Ok(events.into_iter().next())
    }

    pub fn move_to(
        &self,
        record: &Record,
        state: &str,
        at: &str,
    ) -> Result<RecordEvent, RecordError> {
        if !self.record_type.workflow.allows(&record.state, state) {
            return Err(RecordError::TransitionNotAllowed {
                from: record.state.clone(),
                to: state.to_owned(),
            });
        }
        let event = RecordEvent::Moved {
            id: record.id.clone(),
            from: record.state.clone(),
            to: state.to_owned(),
            at: at.to_owned(),
        };
        self.accept_event(record, event)
    }

    fn accept_event(
        &self,
        record: &Record,
        event: RecordEvent,
    ) -> Result<RecordEvent, RecordError> {
        let mut changed = record.clone();
        changed.apply(&event);
        Self::unless_any(self.problems(&changed)).map(|()| event)
    }

    fn unknown_field_problems(&self, record: &Record) -> Vec<Problem> {
        self.unknown_field_problems_of(record.fields.keys())
    }

    /// Setting an unknown field leaves it in the record, where `problems` finds it; clearing one does not.
    fn unknown_clearing_problems(&self, edits: &[FieldEdit]) -> Vec<Problem> {
        let cleared = edits.iter().filter(|edit| edit.is_clearing());
        self.unknown_field_problems_of(cleared.map(|edit| &edit.field))
    }

    fn unknown_field_problems_of<'a>(
        &self,
        names: impl Iterator<Item = &'a String>,
    ) -> Vec<Problem> {
        names
            .filter(|name| !self.has_field(name))
            .map(|name| Problem::new(name, Reason::UnknownField))
            .collect()
    }

    fn has_field(&self, name: &str) -> bool {
        self.fields.iter().any(|field| field.name == name)
    }

    fn required_on_problems(&self, record: &Record) -> Vec<Problem> {
        let required = self.record_type.required_on.get(&record.state);
        required
            .into_iter()
            .flatten()
            .filter(|name| record.fields.get(*name).is_none_or(Value::is_null))
            .map(|name| {
                let state = record.state.clone();
                Problem::new(name, Reason::RequiredOnState { state })
            })
            .collect()
    }
}
