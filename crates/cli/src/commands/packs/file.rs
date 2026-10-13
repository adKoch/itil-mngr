//! The export file: every trait with its origin and version, every type and every view, in the kernel's serde
//! form. Unknown keys are refused when it is read (ADR-011).

use std::fmt::Display;
use std::io::Read;
use std::path::Path;

use kernel::{RecordType, Trait, View};
use serde::{Deserialize, Serialize};
use storage::Pack;

use crate::failure::Failure;
use crate::toml_problem::toml_problem;

/// The name that stands for stdin or stdout instead of a file.
pub const STANDARD_STREAM: &str = "-";

/// What a pack file holds: the traits and types storage takes as a `Pack`, and the views over them
/// (REQ-002 §2.6).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Setup {
    pub pack: Pack,
    pub views: Vec<View>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct PackFile {
    #[serde(default)]
    traits: Vec<Trait>,
    #[serde(default)]
    types: Vec<RecordType>,
    /// Left out when empty, so a setup without views is written as before views travelled with it.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    views: Vec<View>,
}

/// The TOML text of the traits, types and views, in that order since each uses the ones before.
pub fn pack_text(setup: &Setup) -> Result<String, Failure> {
    let file = PackFile {
        traits: setup.pack.traits.clone(),
        types: setup.pack.types.clone(),
        views: setup.views.clone(),
    };
    toml::to_string(&file).map_err(|error| unexportable(&error))
}

fn unexportable(error: &toml::ser::Error) -> Failure {
    Failure::rejected(
        format!("cannot write the traits, types and views as TOML: {error}"),
        Vec::new(),
    )
}

/// Reads the file, or stdin for `-`.
pub fn read_pack_file(path: &Path) -> Result<Setup, Failure> {
    let text = read_text(path).map_err(|error| unreadable(path, &error))?;
    parse_pack(&text).map_err(|reason| invalid(path, &reason))
}

/// The traits, types and views of an export file's text; the reason names the line of a problem.
pub fn parse_pack(text: &str) -> Result<Setup, String> {
    let file: PackFile = toml::from_str(text).map_err(|error| toml_problem(&error, text))?;
    let pack = Pack {
        traits: file.traits,
        types: file.types,
    };
    Ok(Setup {
        pack,
        views: file.views,
    })
}

fn read_text(path: &Path) -> std::io::Result<String> {
    if path == Path::new(STANDARD_STREAM) {
        let mut text = String::new();
        std::io::stdin().read_to_string(&mut text)?;
        Ok(text)
    } else {
        std::fs::read_to_string(path)
    }
}

fn unreadable(path: &Path, reason: &dyn Display) -> Failure {
    let message = format!("cannot read {}: {reason}", path.display());
    Failure::rejected(message, Vec::new())
}

fn invalid(path: &Path, reason: &str) -> Failure {
    let message = format!("{} is not a valid pack file", path.display());
    let problem = format!("{message}: {reason}");
    Failure::rejected(message, vec![problem])
}

#[cfg(test)]
mod tests;
