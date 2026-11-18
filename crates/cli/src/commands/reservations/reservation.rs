//! A reservation as the pack defines it (`wiki/pages/metamodel/itil-pack/reservations.md`): the type `reserve`
//! creates, the trait whose fields the commands read and write, and the open reservation `release` and `extend`
//! change.

use jiff::Timestamp;
use kernel::{Record, RecordType, StateCategory};
use storage::{Database, StorageError};

use crate::failure::Failure;

/// The pack type `reserve` creates.
pub const RESERVATION_TYPE: &str = "reservation";
/// The trait a record needs for `release` and `extend`, whatever its type.
const RESERVATION_TRAIT: &str = "reservation";

/// The fields of the reservation trait.
pub mod field {
    pub const RESOURCE: &str = "resource";
    pub const HOLDER: &str = "holder";
    pub const START: &str = "start";
    pub const END: &str = "end";
    pub const PURPOSE: &str = "purpose";
}

/// A record with the reservation trait in an open state (category new or active), the only one that holds a window.
pub struct OpenReservation {
    pub record: Record,
    record_type: RecordType,
}

impl OpenReservation {
    /// The reservation with this key or id; `ending` says what the command would do to it (`released`), for the
    /// refusal of a record that is no reservation or is no longer open.
    pub fn find(database: &Database, key_or_id: &str, ending: &str) -> Result<Self, Failure> {
        let record = database.record(key_or_id)?;
        let catalog = database.type_catalog()?;
        let record_type = catalog.get(&record.type_key).cloned();
        let record_type =
            record_type.ok_or_else(|| StorageError::UnknownType(record.type_key.clone()))?;
        if !record_type
            .trait_keys
            .iter()
            .any(|key| key == RESERVATION_TRAIT)
        {
            return Err(refused(format!("{} is not a reservation", record.key)));
        }
        let reservation = OpenReservation {
            record,
            record_type,
        };
        reservation.require_open(ending)?;
        Ok(reservation)
    }

    fn require_open(&self, ending: &str) -> Result<(), Failure> {
        let category = self.record_type.workflow.category_of(&self.record.state);
        if matches!(category, Some(StateCategory::New | StateCategory::Active)) {
            return Ok(());
        }
        let Record { key, state, .. } = &self.record;
        Err(refused(format!(
            "{key} is {state}; only an open reservation can be {ending}"
        )))
    }

    /// The time a datetime field of the reservation holds.
    pub fn time(&self, name: &str) -> Result<Timestamp, Failure> {
        let value = self
            .record
            .fields
            .get(name)
            .and_then(|value| value.as_str());
        let time = value.and_then(|text| text.parse::<Timestamp>().ok());
        time.ok_or_else(|| refused(format!("{} holds no time in {name}", self.record.key)))
    }

    /// The first state of category done the workflow allows a move to from the current state.
    pub fn done_state(&self) -> Result<String, Failure> {
        let workflow = &self.record_type.workflow;
        let mut states = workflow.states.iter();
        let done = states.find(|state| {
            workflow.category_of(state) == Some(StateCategory::Done)
                && workflow.allows(&self.record.state, state)
        });
        let Record { key, state, .. } = &self.record;
        let missing = || refused(format!("{key} cannot move from {state} to a done state"));
        done.cloned().ok_or_else(missing)
    }
}

fn refused(message: String) -> Failure {
    Failure::rejected(message, Vec::new())
}
