//! A rule that cannot work is refused when its trait is added: every named field must be the trait's own, and
//! the window must run between two different datetime fields.

use super::ExclusiveWindow;
use crate::field::{FieldDefinition, FieldKind};
use crate::traits::TraitError;

impl ExclusiveWindow {
    /// The first problem of the rule against the fields of its trait.
    pub(crate) fn check(&self, fields: &[FieldDefinition]) -> Result<(), TraitError> {
        if self.on.is_empty() {
            return Err(TraitError::ExclusiveWithoutKey);
        }
        for key in &self.on {
            find(fields, key)?;
        }
        check_window_field(fields, &self.start)?;
        check_window_field(fields, &self.end)?;
        if self.start == self.end {
            return Err(TraitError::ExclusiveWindowEmpty {
                field: self.start.clone(),
            });
        }
        Ok(())
    }
}

fn check_window_field(fields: &[FieldDefinition], name: &str) -> Result<(), TraitError> {
    let field = find(fields, name)?;
    if field.kind != FieldKind::Datetime {
        return Err(TraitError::ExclusiveWindowNotDatetime {
            field: name.to_owned(),
            kind: field.kind.clone(),
        });
    }
    Ok(())
}

fn find<'a>(fields: &'a [FieldDefinition], name: &str) -> Result<&'a FieldDefinition, TraitError> {
    fields
        .iter()
        .find(|field| field.name == name)
        .ok_or_else(|| TraitError::ExclusiveFieldUnknown {
            field: name.to_owned(),
        })
}
