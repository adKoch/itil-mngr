use crate::{Database, StorageError};

impl Database {
    /// Takes the next record number of a type: 1 for the first, then 2, 3 ... (ADR-004).
    /// One statement, so two processes can never get the same number.
    // Exception to clean-code rule 6: changing the counter and reading it must be one atomic step.
    pub fn take_next_number(&self, type_name: &str) -> Result<u64, StorageError> {
        let number = self.connection.query_row(
            "INSERT INTO type_counters (type, last_number) VALUES (?1, 1)
             ON CONFLICT (type) DO UPDATE SET last_number = last_number + 1
             RETURNING last_number",
            [type_name],
            |row| row.get(0),
        )?;
        Ok(number)
    }
}
