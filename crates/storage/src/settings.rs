//! Local settings in the `settings` table (REQ-002 §2.5): one text value per name, such as who "me" is. They are
//! the database's own, not managed data, so changing one logs no event.

use rusqlite::{Connection, params};
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::{Map, Value};

use crate::{Database, StorageError};

/// Every setting a database may hold; a stored name the tool does not know is refused on read (ADR-011).
#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    /// The user who runs the commands, unless `ITIL_USER` names one.
    #[serde(default)]
    pub me: Option<String>,
    /// The keys of the views `itil status` shows, in order; `None` until it is set. Kept as one text, the keys
    /// apart by a space: a view key holds no whitespace.
    #[serde(default, deserialize_with = "keys_apart_by_spaces")]
    pub dashboard: Option<Vec<String>>,
}

/// The name of one setting, as `itil db set <name>` takes it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Setting {
    Me,
}

impl Setting {
    pub const ALL: [Setting; 1] = [Setting::Me];

    pub fn name(self) -> &'static str {
        match self {
            Setting::Me => "me",
        }
    }

    pub fn named(name: &str) -> Option<Setting> {
        Setting::ALL
            .into_iter()
            .find(|setting| setting.name() == name)
    }
}

impl Database {
    /// The stored settings; a setting never written reads as `None`.
    pub fn settings(&self) -> Result<Settings, StorageError> {
        read_settings(&self.connection)
    }

    /// Stores the value, replacing an earlier one, in one immediate transaction. The value is kept as given.
    pub fn set_setting(&mut self, setting: Setting, value: &str) -> Result<(), StorageError> {
        self.store_setting(setting.name(), value)
    }

    /// Stores the views `itil status` shows, replacing the earlier ones; which keys name a view is the caller's
    /// check. Not a `Setting`: `itil db set` does not take it.
    pub fn set_dashboard(&mut self, view_keys: &[String]) -> Result<(), StorageError> {
        self.store_setting(DASHBOARD, &view_keys.join(" "))
    }

    fn store_setting(&mut self, name: &str, value: &str) -> Result<(), StorageError> {
        self.write(|connection| {
            connection.execute(
                "INSERT INTO settings (name, value) VALUES (?1, ?2)
                 ON CONFLICT (name) DO UPDATE SET value = excluded.value",
                params![name, value],
            )?;
            Ok(())
        })
    }
}

/// The row name of `Settings::dashboard`.
const DASHBOARD: &str = "dashboard";

fn keys_apart_by_spaces<'de, D>(deserializer: D) -> Result<Option<Vec<String>>, D::Error>
where
    D: Deserializer<'de>,
{
    let text: Option<String> = Option::deserialize(deserializer)?;
    let keys = |text: String| text.split_whitespace().map(str::to_owned).collect();
    Ok(text.map(keys))
}

/// Reads the rows as one JSON object, so `Settings` refuses a name it does not know.
fn read_settings(connection: &Connection) -> Result<Settings, StorageError> {
    let mut statement = connection.prepare("SELECT name, value FROM settings")?;
    let rows = statement
        .query_map([], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
        })?
        .collect::<Result<Vec<_>, _>>()?;
    let object: Map<String, Value> = rows
        .into_iter()
        .map(|(name, value)| (name, Value::String(value)))
        .collect();
    Ok(serde_json::from_value(Value::Object(object))?)
}
