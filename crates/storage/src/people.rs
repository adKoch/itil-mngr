//! Users and groups in the `users` and `groups` tables (REQ-002 §2.1): the kernel's `People` decides, storage keeps
//! each addition with its schema event in one immediate transaction (ADR-006). A group's members live in its JSON.

use kernel::{Group, People, User};
use rusqlite::{Connection, TransactionBehavior, params};
use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::schema_changes::log_schema_change;
use crate::{Database, StorageError};

/// Why a user or group change was refused: the kernel refused it, or storage failed.
#[derive(Debug, thiserror::Error)]
pub enum PeopleChangeError {
    #[error("{0}")]
    Refused(#[from] kernel::PeopleError),
    #[error(transparent)]
    Storage(#[from] StorageError),
}

impl Database {
    /// Every user and group, in the order added; the kernel checks them again as they are read (ADR-011).
    pub fn people(&self) -> Result<People, StorageError> {
        read_people(&self.connection)
    }

    /// Adds a user and logs a `user_added` schema event.
    pub fn add_user(&mut self, user: User, at: &str) -> Result<(), PeopleChangeError> {
        self.change_people(|connection, people| {
            people.add_user(user.clone())?;
            insert(connection, "users", &user.key, &user)?;
            Ok(log_schema_change(connection, "user_added", &user, at)?)
        })
    }

    /// Adds a group and logs a `group_added` schema event.
    pub fn add_group(&mut self, group: Group, at: &str) -> Result<(), PeopleChangeError> {
        self.change_people(|connection, people| {
            people.add_group(group.clone())?;
            insert(connection, "groups", &group.key, &group)?;
            Ok(log_schema_change(connection, "group_added", &group, at)?)
        })
    }

    /// Adds a known user to a known group and logs a `group_member_added` schema event; returns the group.
    pub fn add_group_member(
        &mut self,
        group: &str,
        user: &str,
        at: &str,
    ) -> Result<Group, PeopleChangeError> {
        self.change_people(|connection, people| {
            let added = people.add_member(group, user)?;
            let edited =
                people
                    .group(group)
                    .cloned()
                    .ok_or_else(|| kernel::PeopleError::UnknownGroup {
                        key: group.to_owned(),
                    })?;
            replace_group(connection, &edited)?;
            log_schema_change(connection, "group_member_added", &added, at)?;
            Ok(edited)
        })
    }

    /// Not `Database::write`: its body can only fail with a `StorageError`, which has no kernel refusal of people.
    fn change_people<T>(
        &mut self,
        body: impl FnOnce(&Connection, &mut People) -> Result<T, PeopleChangeError>,
    ) -> Result<T, PeopleChangeError> {
        let transaction = self
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(StorageError::from)?;
        let mut people = read_people(&transaction)?;
        let result = body(&transaction, &mut people)?;
        transaction.commit().map_err(StorageError::from)?;
        Ok(result)
    }
}

fn read_people(connection: &Connection) -> Result<People, StorageError> {
    let users = read_rows(connection, "users")?;
    let groups = read_rows(connection, "groups")?;
    People::from_stored(users, groups).map_err(|refusal| {
        StorageError::Json(<serde_json::Error as serde::de::Error>::custom(refusal))
    })
}

/// The definitions of a table of people, in the order added; `table` is one of this file's names, never input.
fn read_rows<T: DeserializeOwned>(
    connection: &Connection,
    table: &str,
) -> Result<Vec<T>, StorageError> {
    let mut statement =
        connection.prepare(&format!("SELECT definition FROM {table} ORDER BY rowid"))?;
    let rows = statement.query_map([], |row| row.get::<_, String>(0))?;
    let definitions = rows.collect::<Result<Vec<_>, _>>()?;
    let parsed = definitions.iter().map(|text| serde_json::from_str(text));
    Ok(parsed.collect::<Result<_, _>>()?)
}

fn insert(
    connection: &Connection,
    table: &str,
    key: &str,
    definition: &impl Serialize,
) -> Result<(), StorageError> {
    let sql = format!("INSERT INTO {table} (name, definition) VALUES (?1, ?2)");
    connection.execute(&sql, params![key, serde_json::to_string(definition)?])?;
    Ok(())
}

fn replace_group(connection: &Connection, group: &Group) -> Result<(), StorageError> {
    connection.execute(
        "UPDATE groups SET definition = ?2 WHERE name = ?1",
        params![group.key, serde_json::to_string(group)?],
    )?;
    Ok(())
}
