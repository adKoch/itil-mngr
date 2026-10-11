//! The storage adapter: keeps kernel records in SQLite (ADR-009).
//!
//! It finds the database file, brings its schema up to date and hands out record numbers per type (ADR-004).

mod database;
mod error;
mod location;
mod migrations;
mod numbering;

pub use database::Database;
pub use error::StorageError;
pub use location::{Environment, resolve_database_path};
pub use migrations::LATEST_VERSION;
