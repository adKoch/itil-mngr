//! `itil extend <reservation>`: moves the end of an open reservation, as `record set --set end=…` would; the
//! exclusive window is checked again, so an end into a held window exits with 3.

use clap::Args as ClapArgs;
use kernel::{FieldEdit, RecordEdit};
use serde_json::Value;

use super::output::ReservationSaved;
use super::reservation::{OpenReservation, field};
use super::window::EndOptions;
use crate::context::Context;
use crate::failure::Failure;

#[derive(ClapArgs)]
pub struct ExtendArgs {
    /// The reservation's key (RSV-8) or id
    reservation: String,
    #[command(flatten)]
    end: EndOptions,
}

pub fn extend(args: ExtendArgs, context: &Context) -> Result<(), Failure> {
    let end = args.end.read(&context.local_now()?)?;
    let mut opened = context.open_database()?;
    let database = &mut opened.database;
    let reservation = OpenReservation::find(database, &args.reservation, "extended")?;
    let new_end = end.after(reservation.time(field::END)?)?;
    let key = reservation.record.key;
    let edit = FieldEdit::set(field::END, Value::from(new_end.to_string()));
    database.change_record(&key, vec![RecordEdit::Field(edit)], &context.now())?;
    context.print(&ReservationSaved {
        line: format!("{key} ends at {}", context.time_writer().write(new_end)),
        record: database.record(&key)?,
    })
}
