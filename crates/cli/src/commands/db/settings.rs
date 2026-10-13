//! `itil db set <name> <value>` and the "me" line of `itil db info` (REQ-002 §2.5).

use serde_json::{Value, json};
use storage::Setting;

use crate::context::{Context, Me, MeSource};
use crate::failure::Failure;
use crate::report::Report;

/// How to name me, shown when nobody is named.
const HOW_TO_SET_ME: &str = "set ITIL_USER or run `itil db set me <user>`";

/// Stores the value; a blank one is refused, since it could never match a record's value.
pub fn set(setting: Setting, value: String, context: &Context) -> Result<(), Failure> {
    if value.trim().is_empty() {
        let message = format!("{} cannot be blank", setting.name());
        return Err(Failure::rejected(message, Vec::new()));
    }
    let mut opened = context.open_database()?;
    opened.database.set_setting(setting, &value)?;
    let overridden_by = context.me_from_environment().map(str::to_owned);
    context.print(&SettingSet {
        setting,
        value,
        overridden_by,
    })
}

pub fn setting_named(name: &str) -> Result<Setting, String> {
    let names: Vec<&str> = Setting::ALL.iter().map(|setting| setting.name()).collect();
    Setting::named(name).ok_or_else(|| format!("expected one of {}", names.join(", ")))
}

/// The "me" line of `db info`: who, and where it was said, or how to say it.
pub fn me_line(me: Option<&Me>) -> String {
    match me {
        Some(Me { user, source }) => format!("me: {user} ({})", source_words(*source)),
        None => format!("me: not set; {HOW_TO_SET_ME}"),
    }
}

fn source_words(source: MeSource) -> &'static str {
    match source {
        MeSource::Environment => "from ITIL_USER",
        MeSource::Database => "from the database",
    }
}

struct SettingSet {
    setting: Setting,
    value: String,
    /// `ITIL_USER`, which wins over the stored me while it is set.
    overridden_by: Option<String>,
}

impl Report for SettingSet {
    fn human(&self) -> String {
        let line = format!("{} is now {}", self.setting.name(), self.value);
        match (&self.overridden_by, self.setting) {
            (Some(user), Setting::Me) => format!("{line}\nITIL_USER ({user}) wins while it is set"),
            (None, Setting::Me) => line,
        }
    }

    fn json(&self) -> Value {
        json!({ "setting": self.setting.name(), "value": self.value })
    }
}
