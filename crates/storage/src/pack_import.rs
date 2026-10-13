//! Importing a file of traits, types and views: all of it or nothing, every conflict named (REQ-001 §2.7,
//! REQ-002 §2.6).
// Over 200 lines (ADR-008 exception): the three kinds share one in-memory check, and a split into a child module
// lies outside TSK-045's scope.

use std::collections::HashSet;

use kernel::{RecordType, Trait, View, ViewError, Views};
use rusqlite::{Connection, TransactionBehavior};

use crate::definitions::{self, Definitions, Table};
use crate::schema_changes::{accepted_trait, log_schema_change};
use crate::views::{read_views, save_view};
use crate::{Database, Pack, StorageError, ViewsError};

/// What an import added, and what it found already there unchanged.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Imported {
    pub added: PackKeys,
    pub unchanged: PackKeys,
}

/// Keys of traits, types and views, in the order the file gives them.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PackKeys {
    pub traits: Vec<String>,
    pub types: Vec<String>,
    pub views: Vec<String>,
}

/// A trait, type or view of the file that cannot be imported, and why.
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
#[error("{kind} \"{key}\": {problem}")]
pub struct ImportConflict {
    pub kind: &'static str,
    pub key: String,
    pub problem: String,
}

/// Why an import was refused: every conflict in the file, a stored view that cannot be read, or a storage failure.
#[derive(Debug, thiserror::Error)]
pub enum ImportError {
    #[error("the import is refused; nothing changed")]
    Conflicts(Vec<ImportConflict>),
    #[error(transparent)]
    StoredViews(#[from] ViewsError),
    #[error(transparent)]
    Storage(#[from] StorageError),
}

impl Database {
    /// Imports a file without views; see `import_pack_with_views`.
    pub fn import_pack(&mut self, pack: &Pack, at: &str) -> Result<Imported, ImportError> {
        self.import_pack_with_views(pack, &[], at)
    }

    /// Imports traits, keeping their origin, then types, then views, in one immediate transaction. One identical
    /// to what is stored is skipped as unchanged; any conflict refuses the whole file, naming each one.
    pub fn import_pack_with_views(
        &mut self,
        pack: &Pack,
        views: &[View],
        at: &str,
    ) -> Result<Imported, ImportError> {
        // Not `Database::write`: its body can only fail with a `StorageError`, which cannot list conflicts.
        let transaction = self
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(StorageError::from)?;
        let stored_views = read_views(&transaction)?;
        let mut import = Import::new(definitions::load_definitions(&transaction)?, stored_views);
        import.take_in(pack, views);
        if !import.conflicts.is_empty() {
            return Err(ImportError::Conflicts(import.conflicts));
        }
        import.save(&transaction, at)?;
        transaction.commit().map_err(StorageError::from)?;
        Ok(import.outcome)
    }
}

/// The stored library, catalog and views, with the file's new items added in memory before anything is written.
struct Import {
    loaded: Definitions,
    views: Views,
    outcome: Imported,
    conflicts: Vec<ImportConflict>,
    /// Every key the file named so far, whatever became of it.
    named: HashSet<(Kind, String)>,
}

enum Found {
    Added,
    Unchanged,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Kind {
    Trait,
    Type,
    View,
}

impl Import {
    fn new(loaded: Definitions, views: Views) -> Self {
        Self {
            loaded,
            views,
            outcome: Imported::default(),
            conflicts: Vec::new(),
            named: HashSet::new(),
        }
    }

    /// Takes every item of the file into the in-memory library, catalog and views, noting how each was found.
    fn take_in(&mut self, pack: &Pack, views: &[View]) {
        for new_trait in &pack.traits {
            let found = self.take_in_trait(new_trait);
            self.note(Kind::Trait, &new_trait.key, found);
        }
        for record_type in &pack.types {
            let found = self.take_in_type(record_type);
            self.note(Kind::Type, &record_type.key, found);
        }
        for view in views {
            let found = self.take_in_view(view);
            self.note(Kind::View, &view.key, found);
        }
    }

    fn take_in_trait(&mut self, new_trait: &Trait) -> Result<Found, String> {
        self.refuse_named_before(Kind::Trait, &new_trait.key)?;
        let Some(stored) = self.loaded.library.get(&new_trait.key) else {
            let fields = &new_trait.fields;
            self.loaded
                .catalog
                .check_trait_fields(fields)
                .map_err(problem)?;
            let library = &mut self.loaded.library;
            definitions::add_to_library(library, new_trait.clone()).map_err(problem)?;
            return Ok(Found::Added);
        };
        unchanged_if_identical(stored == new_trait)
    }

    fn take_in_type(&mut self, record_type: &RecordType) -> Result<Found, String> {
        self.refuse_named_before(Kind::Type, &record_type.key)?;
        let Some(stored) = self.loaded.catalog.get(&record_type.key) else {
            let catalog = &mut self.loaded.catalog;
            let library = &self.loaded.library;
            catalog.add(record_type.clone(), library).map_err(problem)?;
            return Ok(Found::Added);
        };
        unchanged_if_identical(stored == record_type)
    }

    /// A new view's query is checked against the types as they will be once the file's are added.
    fn take_in_view(&mut self, view: &View) -> Result<Found, String> {
        self.refuse_named_before(Kind::View, &view.key)?;
        let Some(stored) = self.views.get(&view.key) else {
            let Definitions { catalog, library } = &self.loaded;
            let added = self.views.add(view.clone(), catalog, library);
            added.map_err(view_problem)?;
            return Ok(Found::Added);
        };
        unchanged_if_identical(stored == view)
    }

    /// A key the file names twice is a conflict, whatever the database holds.
    fn refuse_named_before(&self, kind: Kind, key: &str) -> Result<(), String> {
        if self.named.contains(&(kind, key.to_owned())) {
            return Err("the file holds it twice".to_owned());
        }
        Ok(())
    }

    fn note(&mut self, kind: Kind, key: &str, found: Result<Found, String>) {
        self.named.insert((kind, key.to_owned()));
        let keys = match found {
            Ok(Found::Added) => &mut self.outcome.added,
            Ok(Found::Unchanged) => &mut self.outcome.unchanged,
            Err(problem) => return self.conflicts.push(kind.conflict(key, problem)),
        };
        kind.keys_in(keys).push(key.to_owned());
    }

    fn save(&self, connection: &Connection, at: &str) -> Result<(), StorageError> {
        let added = &self.outcome.added;
        for key in &added.traits {
            let accepted = accepted_trait(&self.loaded.library, key)?;
            definitions::insert(connection, Table::Traits, accepted)?;
            log_schema_change(connection, "trait_added", accepted, at)?;
        }
        for key in &added.types {
            let accepted = self.loaded.catalog.get(key);
            let accepted = accepted.ok_or_else(|| StorageError::UnknownType(key.clone()))?;
            definitions::insert(connection, Table::Types, accepted)?;
            log_schema_change(connection, "type_added", accepted, at)?;
        }
        let views = self.views.views().iter();
        for view in views.filter(|view| added.views.contains(&view.key)) {
            save_view(connection, view, at)?;
        }
        Ok(())
    }
}

/// A key already stored is unchanged only with identical content.
fn unchanged_if_identical(identical: bool) -> Result<Found, String> {
    if !identical {
        return Err("the key is in use with a different content".to_owned());
    }
    Ok(Found::Unchanged)
}

fn problem(refusal: impl std::fmt::Display) -> String {
    refusal.to_string()
}

/// The conflict names the view already, so a refused query is given without the kernel's own `view "x": `.
fn view_problem(refusal: ViewError) -> String {
    match refusal {
        ViewError::Query { error, .. } => error.to_string(),
        other => other.to_string(),
    }
}

impl Kind {
    fn keys_in(self, keys: &mut PackKeys) -> &mut Vec<String> {
        match self {
            Kind::Trait => &mut keys.traits,
            Kind::Type => &mut keys.types,
            Kind::View => &mut keys.views,
        }
    }

    fn conflict(self, key: &str, problem: String) -> ImportConflict {
        let kind = match self {
            Kind::Trait => "trait",
            Kind::Type => "type",
            Kind::View => "view",
        };
        let key = key.to_owned();
        ImportConflict { kind, key, problem }
    }
}
