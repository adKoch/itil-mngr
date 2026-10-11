//! An edit of a custom trait, as the caller describes it.

use crate::field::FieldDefinition;

/// What to change; an absent part stays as it is. `fields` is the complete new field list, so
/// the library can tell an added field from a renamed or removed one.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TraitEdit {
    pub name: Option<String>,
    pub description: Option<String>,
    pub fields: Option<Vec<FieldDefinition>>,
}

impl TraitEdit {
    pub fn new() -> Self {
        TraitEdit::default()
    }

    pub fn with_name(mut self, name: &str) -> Self {
        self.name = Some(name.to_owned());
        self
    }

    pub fn with_description(mut self, description: &str) -> Self {
        self.description = Some(description.to_owned());
        self
    }

    pub fn with_fields(mut self, fields: Vec<FieldDefinition>) -> Self {
        self.fields = Some(fields);
        self
    }
}
