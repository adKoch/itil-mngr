//! Importing a file of traits, types and views: all of it or nothing, every conflict named (REQ-001 §2.7,
//! REQ-002 §2.6).

mod import;

use kernel::View;
use rusqlite::TransactionBehavior;

use crate::definitions;
use crate::views::read_views;
use crate::{Database, Pack, StorageError, ViewsError};

use self::import::Import;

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
