//! Reading a view from a file; the kernel decides whether its query is acceptable.

use std::fmt::Display;
use std::path::Path;

use kernel::View;

use crate::failure::Failure;
use crate::toml_problem::toml_problem;

/// The file holds the view as it is stored: `key`, `name`, `description`, `query` and
/// `columns`; unknown keys are refused (ADR-011).
pub fn read_view_file(path: &Path) -> Result<View, Failure> {
    let text = std::fs::read_to_string(path).map_err(|error| unreadable(path, &error))?;
    parse(path, &text).map_err(|reason| unreadable(path, &reason))
}

fn parse(path: &Path, text: &str) -> Result<View, String> {
    if path
        .extension()
        .is_some_and(|extension| extension == "json")
    {
        serde_json::from_str(text).map_err(|error| error.to_string())
    } else {
        toml::from_str(text).map_err(|error| toml_problem(&error, text))
    }
}

fn unreadable(path: &Path, reason: &dyn Display) -> Failure {
    Failure::rejected(
        format!("cannot read {}: {reason}", path.display()),
        Vec::new(),
    )
}
