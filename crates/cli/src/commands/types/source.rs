//! Reading a type from the file the owner gives; the kernel's types refuse unknown keys (ADR-011).

use std::path::Path;

use kernel::RecordType;

use crate::failure::Failure;
use crate::toml_problem::toml_problem;

pub fn read_type_file(path: &Path) -> Result<RecordType, Failure> {
    let text = std::fs::read_to_string(path).map_err(|cause| unreadable(path, &cause))?;
    parse(path, &text).map_err(|reason| invalid(path, &reason))
}

fn parse(path: &Path, text: &str) -> Result<RecordType, String> {
    if is_json(path) {
        serde_json::from_str(text).map_err(|cause| cause.to_string())
    } else {
        toml::from_str(text).map_err(|cause| toml_problem(&cause, text))
    }
}

fn is_json(path: &Path) -> bool {
    path.extension()
        .is_some_and(|extension| extension == "json")
}

fn unreadable(path: &Path, cause: &std::io::Error) -> Failure {
    let message = format!("cannot read {}: {cause}", path.display());
    Failure::rejected(message, Vec::new())
}

fn invalid(path: &Path, reason: &str) -> Failure {
    let message = format!("{} is not a valid type file", path.display());
    let problem = format!("{message}: {reason}");
    Failure::rejected(message, vec![problem])
}
