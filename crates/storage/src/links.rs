//! Linking records: the kernel decides, storage writes the link and its event together (ADR-006).

use std::str::FromStr;

use kernel::{Link, LinkEvent, RelationKind};
use rusqlite::Connection;

use crate::{Database, StorageError, event_log, link_table, record_table};

/// The record at the other end of a link.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RelatedRecord {
    pub kind: RelationKind,
    pub id: String,
    pub key: String,
}

/// The links of one record: those it starts and those that point at it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecordLinks {
    pub outgoing: Vec<RelatedRecord>,
    pub incoming: Vec<RelatedRecord>,
}

impl Database {
    /// Links `source` to `target` by the named kind; the event is logged on the source.
    pub fn add_link(
        &mut self,
        source: &str,
        kind: &str,
        target: &str,
        at: &str,
    ) -> Result<LinkEvent, StorageError> {
        self.write(|connection| {
            let link = resolve(connection, source, kind, target)?;
            let existing = link_table::outgoing(connection, &link.source)?;
            let event = link.clone().add_to(&existing, at)?;
            link_table::insert(connection, &link, at)?;
            event_log::append_for_link(connection, &link.source, &event)?;
            Ok(event)
        })
    }

    pub fn remove_link(
        &mut self,
        source: &str,
        kind: &str,
        target: &str,
        at: &str,
    ) -> Result<LinkEvent, StorageError> {
        self.write(|connection| {
            let link = resolve(connection, source, kind, target)?;
            let existing = link_table::outgoing(connection, &link.source)?;
            let event = link.clone().remove_from(&existing, at)?;
            link_table::delete(connection, &link)?;
            event_log::append_for_link(connection, &link.source, &event)?;
            Ok(event)
        })
    }

    /// The links the record starts and receives, oldest first.
    pub fn links_of(&self, key_or_id: &str) -> Result<RecordLinks, StorageError> {
        let record = record_table::require(&self.connection, key_or_id)?;
        let outgoing = link_table::outgoing(&self.connection, &record.id)?;
        let incoming = link_table::incoming(&self.connection, &record.id)?;
        Ok(RecordLinks {
            outgoing: related(&self.connection, &outgoing, |link| &link.target)?,
            incoming: related(&self.connection, &incoming, |link| &link.source)?,
        })
    }

    /// The link events of the record as source, oldest first; `events_of` leaves them out.
    pub fn link_events_of(&self, key_or_id: &str) -> Result<Vec<LinkEvent>, StorageError> {
        let record = record_table::require(&self.connection, key_or_id)?;
        event_log::read_link_events(&self.connection, &record.id)
    }
}

/// Turns the keys or ids and the kind name the caller gave into a link between ids.
fn resolve(
    connection: &Connection,
    source: &str,
    kind: &str,
    target: &str,
) -> Result<Link, StorageError> {
    let kind = RelationKind::from_str(kind)?;
    let source = record_table::require(connection, source)?;
    let target = record_table::require(connection, target)?;
    Ok(Link::new(&source.id, kind, &target.id))
}

fn related(
    connection: &Connection,
    links: &[Link],
    other_end: impl Fn(&Link) -> &String,
) -> Result<Vec<RelatedRecord>, StorageError> {
    let describe = |link: &Link| {
        let record = record_table::require(connection, other_end(link))?;
        Ok(RelatedRecord {
            kind: link.kind,
            id: record.id,
            key: record.key,
        })
    };
    links.iter().map(describe).collect()
}
