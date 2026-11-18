//! Indexes on request (REQ-002 §2.3): an index on one field's value in `fields`, so a query testing that field
//! searches instead of reading every record. SQLite keeps them in its schema; no table of ours lists them.

#[cfg(test)]
mod tests;

use kernel::{BuiltinValue, Operand, Query, QueryError, Test};
use rusqlite::{Connection, TransactionBehavior};

use crate::definitions::load_definitions;
use crate::{Database, StorageError};

/// Every index on a field is named this, then the field's name; the built-in columns' are `records_by_<column>`.
const FIELD_INDEX_PREFIX: &str = "records_by_field_";

/// A value of a record kept in an index: a built-in column (indexed by the schema) or a field (on request).
#[derive(Debug, Clone, PartialEq)]
pub enum IndexedValue {
    Builtin(BuiltinValue),
    Field(String),
}

/// Why an index could not be added or removed; each refusal names the value.
#[derive(Debug, thiserror::Error)]
pub enum IndexError {
    #[error("no type has a field \"{0}\"")]
    UnknownField(String),
    #[error("\"{0}\" is already indexed")]
    AlreadyIndexed(String),
    #[error("\"{0}\" is not indexed")]
    NotIndexed(String),
    #[error("\"{0}\" is a built-in value; its index cannot be removed")]
    BuiltinIndex(String),
    #[error("{0}")]
    Refused(QueryError),
    #[error(transparent)]
    Storage(#[from] StorageError),
}

impl From<rusqlite::Error> for IndexError {
    fn from(error: rusqlite::Error) -> Self {
        IndexError::Storage(error.into())
    }
}

impl Database {
    /// The built-in values first, in the kernel's order, then the indexed fields by name.
    pub fn indexes(&self) -> Result<Vec<IndexedValue>, StorageError> {
        read_indexes(&self.connection)
    }

    /// Indexes the field's value. The field must be one the kernel knows, as a query would (a field of a type).
    pub fn add_index(&mut self, field: &str) -> Result<(), IndexError> {
        // Not `Database::write`: its body can only fail with a `StorageError`, which has no refusal of an index.
        let transaction = self
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        check_known_field(&transaction, field)?;
        if read_indexes(&transaction)?.contains(&field_of(field)) {
            return Err(IndexError::AlreadyIndexed(field.to_owned()));
        }
        let sql = format!(
            "CREATE INDEX {} ON records ({})",
            index_name(field),
            field_value_sql(field)
        );
        transaction.execute(&sql, [])?;
        transaction.commit()?;
        Ok(())
    }

    /// Drops the field's index; the field need not be known any more (its trait may have been removed).
    pub fn remove_index(&mut self, field: &str) -> Result<(), IndexError> {
        let transaction = self
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        if !read_indexes(&transaction)?.contains(&field_of(field)) {
            return Err(match BuiltinValue::named(field) {
                Some(_) => IndexError::BuiltinIndex(field.to_owned()),
                None => IndexError::NotIndexed(field.to_owned()),
            });
        }
        transaction.execute(&format!("DROP INDEX {}", index_name(field)), [])?;
        transaction.commit()?;
        Ok(())
    }
}

/// How a query reads the field's value: the same expression, or SQLite does not use the index.
pub(crate) fn field_value_sql(field: &str) -> String {
    let path = format!("$.\"{field}\"");
    format!("json_extract(fields, '{}')", path.replace('\'', "''"))
}

/// The query's own check, so a field is indexed exactly when a query may test it. A built-in value's name that no
/// field holds is indexed already, by the schema.
fn check_known_field(connection: &Connection, field: &str) -> Result<(), IndexError> {
    let definitions = load_definitions(connection)?;
    let query = Query::new().with(Operand::field(field), Test::Present);
    match query.plan(&definitions.catalog, &definitions.library) {
        Ok(_) => Ok(()),
        Err(QueryError::UnknownField(name)) if BuiltinValue::named(&name).is_some() => {
            Err(IndexError::AlreadyIndexed(name))
        }
        Err(QueryError::UnknownField(name)) => Err(IndexError::UnknownField(name)),
        Err(error) => Err(IndexError::Refused(error)),
    }
}

fn field_of(field: &str) -> IndexedValue {
    IndexedValue::Field(field.to_owned())
}

/// A quoted identifier: any field name gives a valid name that holds it whole.
fn index_name(field: &str) -> String {
    let name = format!("{FIELD_INDEX_PREFIX}{field}");
    format!("\"{}\"", name.replace('"', "\"\""))
}

fn read_indexes(connection: &Connection) -> Result<Vec<IndexedValue>, StorageError> {
    let mut statement = connection.prepare(
        "SELECT name FROM sqlite_schema WHERE type = 'index' AND tbl_name = 'records' ORDER BY name",
    )?;
    let names = statement
        .query_map([], |row| row.get::<_, String>(0))?
        .collect::<Result<Vec<_>, _>>()?;
    let builtins = BuiltinValue::ALL
        .into_iter()
        .filter(|value| names.contains(&format!("records_by_{}", value.name())))
        .map(IndexedValue::Builtin);
    let fields = names
        .iter()
        .filter_map(|name| name.strip_prefix(FIELD_INDEX_PREFIX))
        .map(field_of);
    Ok(builtins.chain(fields).collect())
}
