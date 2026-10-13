use kernel::{FieldDefinition, FieldKind, RecordType, Workflow};
use tempfile::TempDir;

use super::*;

/// Both quote characters: one is doubled in the index name, the other in the expression's path.
const QUOTED_FIELD: &str = "it's \"odd\"";

fn database_with_quoted_field(folder: &TempDir) -> Database {
    let mut database = Database::open(&folder.path().join("itil.db")).unwrap();
    let incident = RecordType::new("incident", "Incident", "INC", Workflow::chain(&["new"]))
        .with_field(FieldDefinition::new(QUOTED_FIELD, FieldKind::Number));
    database.add_type(incident, "2026-10-13T09:00:00Z").unwrap();
    database
}

#[test]
fn a_field_name_with_quotes_is_indexed_listed_whole_and_removed() {
    let folder = TempDir::new().unwrap();
    let mut database = database_with_quoted_field(&folder);

    database.add_index(QUOTED_FIELD).unwrap();
    let listed = database.indexes().unwrap();
    database.remove_index(QUOTED_FIELD).unwrap();

    assert!(listed.contains(&field_of(QUOTED_FIELD)), "{listed:?}");
    assert!(
        !database
            .indexes()
            .unwrap()
            .contains(&field_of(QUOTED_FIELD))
    );
}
