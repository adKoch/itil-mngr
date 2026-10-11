use rusqlite::{Connection, TransactionBehavior};

use crate::{Database, StorageError};

impl Database {
    /// Runs `body` in one write transaction: a change and its events are all kept, or none is.
    /// When `body` fails the transaction is dropped, which rolls it back (ADR-006).
    pub(crate) fn write<T>(
        &mut self,
        body: impl FnOnce(&Connection) -> Result<T, StorageError>,
    ) -> Result<T, StorageError> {
        let transaction = self
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let result = body(&transaction)?;
        transaction.commit()?;
        Ok(result)
    }
}
