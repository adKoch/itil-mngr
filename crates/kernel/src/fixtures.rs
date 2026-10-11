//! Builders shared by the unit tests of types and records.

use crate::field::{FieldDefinition, FieldKind};
use crate::traits::{Trait, TraitLibrary};
use crate::types::{RecordType, TypeCatalog, Workflow};

pub fn library() -> TraitLibrary {
    let assignable = Trait::new("assignable", "Assignable")
        .with_field(FieldDefinition::new("assignee", FieldKind::UserReference));
    let planned_window = Trait::new("planned_window", "Planned window")
        .with_field(FieldDefinition::new("planned_start", FieldKind::Datetime))
        .with_field(FieldDefinition::new("planned_end", FieldKind::Datetime).after("planned_start"))
        .with_field(FieldDefinition::new("backout_plan", FieldKind::Markdown));
    let mut library = TraitLibrary::new();
    library.add_base(assignable).unwrap();
    library.add_base(planned_window).unwrap();
    library
}

pub fn change_type() -> RecordType {
    let workflow = Workflow::chain(&["new", "assess", "authorize", "scheduled"]);
    RecordType::new("change", "Change", "CHG", workflow)
        .with_trait("assignable")
        .with_trait("planned_window")
        .with_field(
            FieldDefinition::new("change_type", FieldKind::Enum).with_values(&[
                "standard",
                "normal",
                "emergency",
            ]),
        )
        .requiring_on("authorize", &["backout_plan"])
}

pub fn catalog_with_change() -> (TraitLibrary, TypeCatalog) {
    let library = library();
    let mut catalog = TypeCatalog::new();
    catalog.add(change_type(), &library).unwrap();
    (library, catalog)
}
