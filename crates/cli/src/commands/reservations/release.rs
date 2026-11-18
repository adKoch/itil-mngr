//! `itil release <reservation>`: ends a running reservation now and moves it to its done state, as `record set` and
//! `record move` would, so the resource is free from now on.

use clap::Args as ClapArgs;
use jiff::Timestamp;
use kernel::{FieldEdit, RecordEdit};
use serde_json::Value;

use super::output::ReservationSaved;
use super::reservation::{OpenReservation, field};
use crate::context::Context;
use crate::failure::Failure;

#[derive(ClapArgs)]
pub struct ReleaseArgs {
    /// The reservation's key (RSV-7) or id
    reservation: String,
}

pub fn release(args: ReleaseArgs, context: &Context) -> Result<(), Failure> {
    let now = context.local_now()?.now;
    let at = context.now();
    let mut opened = context.open_database()?;
    let database = &mut opened.database;
    let reservation = OpenReservation::find(database, &args.reservation, "released")?;
    let done = reservation.done_state()?;
    let key = reservation.record.key.clone();
    let mut end = reservation.time(field::END)?;
    if is_running(&reservation, now)? {
        database.change_record(&key, vec![end_edit(now)], &at)?;
        end = now;
    }
    database.move_record(&key, &done, &at)?;
    let end = context.time_writer().write(end);
    context.print(&ReservationSaved {
        line: format!("{key} released; it ends at {end}"),
        record: database.record(&key)?,
    })
}

/// Only a running window ends now. One not yet started keeps its end, as an end before the start is refused; one
/// already over keeps it too, as moving it to now would lengthen it.
fn is_running(reservation: &OpenReservation, now: Timestamp) -> Result<bool, Failure> {
    Ok(reservation.time(field::START)? < now && now < reservation.time(field::END)?)
}

fn end_edit(now: Timestamp) -> RecordEdit {
    RecordEdit::Field(FieldEdit::set(field::END, Value::from(now.to_string())))
}
