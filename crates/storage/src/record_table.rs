//! The `records` table: the current state of every record, trait fields as JSON (ADR-005).

use kernel::{BuiltinValues, Record};
use rusqlite::{Connection, OptionalExtension, Params, Row, params};

use crate::StorageError;

const COLUMNS: &str = "id, key, type, number, title, description, state, created_at, updated_at, tags, fields, \
     scope, assignee, assignment_group, due";

pub(crate) fn insert(connection: &Connection, record: &Record) -> Result<(), StorageError> {
    connection.execute(
        &format!(
            "INSERT INTO records ({COLUMNS}) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15)"
        ),
        params![
            record.id,
            record.key,
            record.type_key,
            record.number,
            record.title,
            record.description,
            record.state,
            record.created_at,
            record.updated_at,
            serde_json::to_string(&record.tags)?,
            serde_json::to_string(&record.fields)?,
            record.builtin.scope,
            record.builtin.assignee,
            record.builtin.assignment_group,
            record.builtin.due,
        ],
    )?;
    Ok(())
}

/// Saves what events can change: title, description, state, tags, fields, built-in values and the update time.
pub(crate) fn update(connection: &Connection, record: &Record) -> Result<(), StorageError> {
    connection.execute(
        "UPDATE records SET title = ?2, description = ?3, state = ?4, updated_at = ?5, tags = ?6, fields = ?7, \
         scope = ?8, assignee = ?9, assignment_group = ?10, due = ?11 WHERE id = ?1",
        params![
            record.id,
            record.title,
            record.description,
            record.state,
            record.updated_at,
            serde_json::to_string(&record.tags)?,
            serde_json::to_string(&record.fields)?,
            record.builtin.scope,
            record.builtin.assignee,
            record.builtin.assignment_group,
            record.builtin.due,
        ],
    )?;
    Ok(())
}

pub(crate) fn find(
    connection: &Connection,
    key_or_id: &str,
) -> Result<Option<Record>, StorageError> {
    let sql = format!("SELECT {COLUMNS} FROM records WHERE id = ?1 OR key = ?1");
    let stored = connection
        .query_row(&sql, [key_or_id], read_row)
        .optional()?;
    stored.map(StoredRecord::into_record).transpose()
}

pub(crate) fn require(connection: &Connection, key_or_id: &str) -> Result<Record, StorageError> {
    find(connection, key_or_id)?.ok_or_else(|| StorageError::UnknownRecord(key_or_id.to_owned()))
}

pub(crate) fn of_type(
    connection: &Connection,
    type_key: &str,
) -> Result<Vec<Record>, StorageError> {
    let sql = format!("SELECT {COLUMNS} FROM records WHERE type = ?1 ORDER BY number");
    select(connection, &sql, [type_key])
}

/// Key order: the prefix (the key before its `-`, capital letters only), then the number, so `CHG-2` comes
/// before `CHG-10`.
pub(crate) const KEY_ORDER: &str = "substr(key, 1, instr(key, '-') - 1), number";

pub(crate) fn all(connection: &Connection) -> Result<Vec<Record>, StorageError> {
    let sql = format!("SELECT {COLUMNS} FROM records ORDER BY {KEY_ORDER}");
    select(connection, &sql, [])
}

/// The records a query selects; `selection` is what follows `FROM records`, its values bound in `parameters`.
pub(crate) fn selected(
    connection: &Connection,
    selection: &str,
    parameters: impl Params,
) -> Result<Vec<Record>, StorageError> {
    let sql = format!("SELECT {COLUMNS} FROM records {selection}");
    select(connection, &sql, parameters)
}

fn select(
    connection: &Connection,
    sql: &str,
    parameters: impl Params,
) -> Result<Vec<Record>, StorageError> {
    let mut statement = connection.prepare(sql)?;
    let stored = statement
        .query_map(parameters, read_row)?
        .collect::<Result<Vec<_>, _>>()?;
    stored.into_iter().map(StoredRecord::into_record).collect()
}

/// A row before its JSON columns are parsed.
struct StoredRecord {
    record: Record,
    tags: String,
    fields: String,
}

impl StoredRecord {
    fn into_record(self) -> Result<Record, StorageError> {
        Ok(Record {
            tags: serde_json::from_str(&self.tags)?,
            fields: serde_json::from_str(&self.fields)?,
            ..self.record
        })
    }
}

fn read_row(row: &Row) -> rusqlite::Result<StoredRecord> {
    Ok(StoredRecord {
        record: Record {
            id: row.get(0)?,
            key: row.get(1)?,
            type_key: row.get(2)?,
            number: row.get(3)?,
            title: row.get(4)?,
            description: row.get(5)?,
            state: row.get(6)?,
            created_at: row.get(7)?,
            updated_at: row.get(8)?,
            tags: Vec::new(),
            fields: Default::default(),
            builtin: Box::new(BuiltinValues {
                scope: row.get(11)?,
                assignee: row.get(12)?,
                assignment_group: row.get(13)?,
                due: row.get(14)?,
            }),
        },
        tags: row.get(9)?,
        fields: row.get(10)?,
    })
}
