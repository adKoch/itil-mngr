//! Shared by the conflict binary tests (TSK-053): reservations of a resource under a trait "booking" whose
//! exclusive rule is added through `itil trait add`, in a temporary database file.

#![allow(dead_code)] // each test file uses a part of it

#[path = "support/mod.rs"]
mod support;

use std::process::Output;

use serde_json::Value;
use support::Sandbox;

/// A trait with a user field "holder" and the rule; `BOOKING` without the holder field.
pub const HELD_BOOKING: &str = r#"
key = "booking"
name = "Booking"

[[fields]]
name = "holder"
kind = "user_reference"
"#;

pub const BOOKING: &str = r#"
key = "booking"
name = "Booking"
"#;

const WINDOW: &str = r#"
[[fields]]
name = "resource"
kind = "text"

[[fields]]
name = "start"
kind = "datetime"

[[fields]]
name = "end"
kind = "datetime"

[exclusive]
on = ["resource"]
start = "start"
end = "end"
"#;

const RESERVATION: &str = r#"
key = "reservation"
name = "Reservation"
prefix = "RSV"
trait_keys = ["booking"]

[workflow]
states = ["new", "closed"]
transitions = [{ from = "new", to = "closed" }]
"#;

/// `itil --db <the sandbox's database>` in a sandbox of its own.
pub struct Reservations {
    sandbox: Sandbox,
}

impl Reservations {
    /// A database holding the type "reservation" over the trait `booking` (a heading and fields).
    pub fn new(booking: &str) -> Self {
        let reservations = Self {
            sandbox: Sandbox::new(),
        };
        let trait_file = reservations.write("booking.toml", &format!("{booking}{WINDOW}"));
        let type_file = reservations.write("reservation.toml", RESERVATION);
        reservations.succeeds(&["trait", "add", &trait_file]);
        reservations.succeeds(&["type", "add", &type_file]);
        reservations
    }

    /// Creates a reservation of `resource` from `start` to `end` (`HH:MM` on 2026-11-18), with `extra` options.
    pub fn reserve(&self, resource: &str, (start, end): (&str, &str), extra: &[&str]) -> Output {
        let resource = format!("resource={resource}");
        let start = format!("start={}", time(start));
        let end = format!("end={}", time(end));
        let mut arguments = vec!["record", "create", "reservation", "--title", "Reserve"];
        arguments.extend(["--set", &resource, "--set", &start, "--set", &end]);
        arguments.extend(extra);
        self.run(&arguments)
    }

    pub fn succeeds(&self, arguments: &[&str]) {
        let output = self.run(arguments);
        assert!(output.status.success(), "{arguments:?}: {output:?}");
    }

    pub fn run(&self, arguments: &[&str]) -> Output {
        let database = self.sandbox.path("itil.db");
        let mut command = self.sandbox.itil();
        command.arg("--db").arg(database).args(arguments);
        command.output().expect("itil runs")
    }

    fn write(&self, name: &str, text: &str) -> String {
        let path = self.sandbox.path(name);
        std::fs::write(&path, text).expect("the file is written");
        path.display().to_string()
    }
}

/// A time on 2026-11-18 (`HH:MM`, UTC) as a datetime field holds it.
pub fn time(clock: &str) -> String {
    format!("2026-11-18T{clock}:00Z")
}

pub fn exit_code(output: &Output) -> Option<i32> {
    output.status.code()
}

pub fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

pub fn stderr_json(output: &Output) -> Value {
    serde_json::from_slice(&output.stderr).expect("stderr is one JSON object")
}
