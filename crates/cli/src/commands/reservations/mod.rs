//! `itil reserve`, `itil release` and `itil extend` (REQ-003 §2.4, TSK-055): shortcuts over the record commands for
//! the pack's reservations, so they leave the same records, events and history as `record create`, `set` and
//! `move`. The exclusive window of the reservation trait refuses a taken window with exit code 3.

mod extend;
mod output;
mod release;
mod reservation;
mod reserve;
mod window;

pub use extend::{ExtendArgs, extend};
pub use release::{ReleaseArgs, release};
pub use reserve::{ReserveArgs, reserve};
