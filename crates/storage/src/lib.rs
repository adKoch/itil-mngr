//! The storage adapter: keeps kernel traits, types and records in SQLite (ADR-009).
//!
//! It finds the database file, brings its schema up to date, hands out record numbers per type (ADR-004)
//! and persists what the kernel accepted, each change with its events in one transaction (ADR-006).

mod builtin;
mod database;
mod definitions;
mod error;
mod event_log;
mod exclusive;
mod indexes;
mod link_table;
mod links;
mod location;
mod migrations;
mod numbering;
mod pack_import;
mod pack_loading;
mod people;
mod query;
mod record_changes;
mod record_id;
mod record_table;
mod related;
mod removal;
mod restore;
mod schema_changes;
mod scopes;
mod settings;
mod transaction;
mod views;

pub use builtin::BuiltinModeError;
pub use database::Database;
pub use error::StorageError;
pub use exclusive::HeldWindow;
pub use indexes::{IndexError, IndexedValue};
pub use links::{RecordLinks, RelatedRecord};
pub use location::{Environment, resolve_database_path};
pub use migrations::LATEST_VERSION;
pub use pack_import::{ImportConflict, ImportError, Imported, PackKeys};
pub use pack_loading::{Pack, PackError};
pub use people::PeopleChangeError;
pub use query::RecordQueryError;
pub use related::{SharedValue, SharingRecord};
pub use removal::{RecordsHolding, RemovalImpact};
pub use restore::RestoreImpact;
pub use scopes::ScopesError;
pub use settings::{Setting, Settings};
pub use views::ViewsError;
