//! `itil reserve <resource>`: creates an open reservation of the pack's `reservation` type, as `record create` would.

use clap::Args as ClapArgs;
use jiff::Timestamp;
use kernel::{LocalNow, NewRecord};
use serde_json::Value;
use storage::Database;

use super::output::ReservationSaved;
use super::reservation::{RESERVATION_TYPE, field};
use super::window::{EndOptions, read_option_time};
use crate::context::Context;
use crate::failure::{Failure, HOW_TO_SET_ME};

#[derive(ClapArgs)]
pub struct ReserveArgs {
    /// The record to reserve, by key (RES-1) or id; any record can be reserved
    resource: String,
    /// When the reservation starts: now, +2h, today 14:00, ISO 8601
    #[arg(
        long,
        value_name = "TIME",
        default_value = "now",
        allow_hyphen_values = true
    )]
    from: String,
    #[command(flatten)]
    end: EndOptions,
    /// Who holds it; me when not given
    #[arg(long, value_name = "USER")]
    holder: Option<String>,
    /// Why it is reserved
    #[arg(long)]
    purpose: Option<String>,
}

/// From when until when the resource is held.
struct Window {
    start: Timestamp,
    end: Timestamp,
}

pub fn reserve(args: ReserveArgs, context: &Context) -> Result<(), Failure> {
    let window = read_window(&args, &context.local_now()?)?;
    let mut opened = context.open_database()?;
    let resource = opened.database.record(&args.resource)?.key;
    let holder = holder_of(&args, context, &opened.database)?;
    let draft = draft_of(&args, &resource, &holder, &window);
    let record = opened
        .database
        .create_record(RESERVATION_TYPE, draft, &context.now())?;
    context.print(&ReservationSaved {
        line: record.key.clone(),
        record,
    })
}

/// The window is read before the database is opened, so an unreadable time changes nothing.
fn read_window(args: &ReserveArgs, local: &LocalNow) -> Result<Window, Failure> {
    let start = read_option_time("--from", &args.from, local)?;
    let end = args.end.read(local)?.after(start)?;
    Ok(Window { start, end })
}

/// `--holder`, else me; with neither the reservation would have no holder, so it is refused saying how to set me.
fn holder_of(
    args: &ReserveArgs,
    context: &Context,
    database: &Database,
) -> Result<String, Failure> {
    if let Some(holder) = &args.holder {
        return Ok(holder.clone());
    }
    let me = context.me(database)?;
    me.map(|me| me.user).ok_or_else(no_holder)
}

fn no_holder() -> Failure {
    let message = format!("a reservation needs a holder: pass --holder, or {HOW_TO_SET_ME}");
    Failure::rejected(message, Vec::new())
}

/// The title names the resource and the holder, so `record list` and `itil status` rows read on their own.
fn draft_of(args: &ReserveArgs, resource: &str, holder: &str, window: &Window) -> NewRecord {
    let draft = NewRecord::new("", 0, &format!("{resource} for {holder}"))
        .with_field(field::RESOURCE, Value::from(resource))
        .with_field(field::HOLDER, Value::from(holder))
        .with_field(field::START, Value::from(window.start.to_string()))
        .with_field(field::END, Value::from(window.end.to_string()));
    match &args.purpose {
        Some(purpose) => draft.with_field(field::PURPOSE, Value::from(purpose.as_str())),
        None => draft,
    }
}
