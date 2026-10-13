//! Record queries answered in the database (REQ-002 §2.2): the kernel checks the query, this adapter turns its
//! plan into one SQL statement with bound values, so no record is read only to be dropped.

mod selection;

#[cfg(test)]
mod tests;

use kernel::{Query, QueryError, Record, microseconds_since_epoch};
use rusqlite::Connection;
use rusqlite::functions::{Context, FunctionFlags};
use rusqlite::params_from_iter;

use crate::definitions::load_definitions;
use crate::{Database, StorageError, record_table};

/// The SQL function that gives a stored datetime text its instant, so datetimes compare as moments, not as text.
const INSTANT_FUNCTION: &str = "itil_instant";

/// Why a query gave no records: the kernel refused it (naming the part), or storage failed.
#[derive(Debug, thiserror::Error)]
pub enum RecordQueryError {
    #[error("{0}")]
    Refused(#[from] QueryError),
    #[error(transparent)]
    Storage(#[from] StorageError),
}

impl Database {
    /// The records the query selects, in its order (key order by default), at most its limit.
    pub fn query_records(&self, query: &Query) -> Result<Vec<Record>, RecordQueryError> {
        let definitions = load_definitions(&self.connection)?;
        let plan = query.plan(&definitions.catalog, &definitions.library)?;
        register_instant_function(&self.connection).map_err(StorageError::from)?;
        let selection = selection::of(&plan);
        let parameters = params_from_iter(&selection.parameters);
        Ok(record_table::selected(
            &self.connection,
            &selection.sql,
            parameters,
        )?)
    }
}

fn register_instant_function(connection: &Connection) -> rusqlite::Result<()> {
    let flags = FunctionFlags::SQLITE_UTF8 | FunctionFlags::SQLITE_DETERMINISTIC;
    connection.create_scalar_function(INSTANT_FUNCTION, 1, flags, instant_of_argument)
}

/// NULL for no value and for a stored value that is no time (possible in a record invalid under today's rules).
fn instant_of_argument(context: &Context) -> rusqlite::Result<Option<i64>> {
    let text = context.get_raw(0).as_str().ok();
    Ok(text.and_then(microseconds_since_epoch))
}
