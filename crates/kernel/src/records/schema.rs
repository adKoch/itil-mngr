//! A type with its fields resolved against the trait library: what records are checked against.

use serde_json::Value;

use super::base_rules;
use super::edit::apply_edits;
use super::{FieldEdit, NewRecord, Record, RecordEdit, RecordError, RecordEvent};
use crate::builtin::BuiltinRules;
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
    builtin_rules: BuiltinRules,
}

impl Schema {
    pub fn new(record_type: &RecordType, library: &TraitLibrary) -> Result<Self, TypeError> {
        record_type.workflow.check()?;
        Ok(Schema {
            record_type: record_type.clone(),
            fields: record_type.fields(library)?,
            builtin_rules: BuiltinRules::default(),
        })
    }

    /// The modes and known names the built-in values given to records are checked against; without them every
    /// built-in trait is off.
    pub fn with_builtin_rules(mut self, rules: BuiltinRules) -> Self {
        self.builtin_rules = rules;
        self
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

    /// The new record starts in the workflow's first state and holds a repeated tag once; an empty or blank
    /// title or tag, and a built-in value the rules refuse, are refused.
    pub fn create(&self, new: NewRecord, at: &str) -> Result<Record, RecordError> {
        let mut problems = base_rules::problems_of_new(&new, &self.builtin_rules);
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
            tags: base_rules::each_tag_once(new.tags),
            fields: new.fields,
            builtin: Box::new(new.builtin),
        };
        problems.extend(self.problems(&record));
        Self::unless_any(problems).map(|()| record)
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
    /// are accepted together and a refusal lists every problem. A blank title or tag, a built-in value the rules
    /// refuse and clearing a field the type does not have are refused; an edit that leaves the record as it is
    /// gives no event.
    pub fn change_record(
        &self,
        record: &Record,
        edits: Vec<RecordEdit>,
        at: &str,
    ) -> Result<Vec<RecordEvent>, RecordError> {
        let mut problems = base_rules::problems_of_edits(&edits, &self.builtin_rules);
        problems.extend(self.unknown_clearing_problems(&edits));
        let mut changed = record.clone();
        let events = apply_edits(&mut changed, edits, at);
        problems.extend(self.problems(&changed));
        Self::unless_any(problems).map(|()| events)
    }

    /// Field edits only, checked like `change_record`.
    pub fn change_fields(
        &self,
        record: &Record,
        edits: Vec<FieldEdit>,
        at: &str,
    ) -> Result<Vec<RecordEvent>, RecordError> {
        let edits = edits.into_iter().map(RecordEdit::Field).collect();
        self.change_record(record, edits, at)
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
    fn unknown_clearing_problems(&self, edits: &[RecordEdit]) -> Vec<Problem> {
        let cleared = edits.iter().filter_map(|edit| match edit {
            RecordEdit::Field(field_edit) if field_edit.is_clearing() => Some(&field_edit.field),
            _ => None,
        });
        self.unknown_field_problems_of(cleared)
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
