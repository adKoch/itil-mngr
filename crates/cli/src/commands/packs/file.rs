//! The export file: every trait with its origin and version, and every type, in the kernel's serde form.
//! Unknown keys are refused when it is read (ADR-011).

use std::fmt::Display;
use std::io::Read;
use std::path::Path;

use kernel::{RecordType, Trait};
use serde::{Deserialize, Serialize};
use storage::Pack;

use crate::failure::Failure;

/// The name that stands for stdin or stdout instead of a file.
pub const STANDARD_STREAM: &str = "-";

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct PackFile {
    #[serde(default)]
    traits: Vec<Trait>,
    #[serde(default)]
    types: Vec<RecordType>,
}

/// The TOML text of the traits and types, traits first since the types use them.
pub fn pack_text(pack: &Pack) -> Result<String, Failure> {
    let file = PackFile {
        traits: pack.traits.clone(),
        types: pack.types.clone(),
    };
    toml::to_string(&file).map_err(|error| unexportable(&error))
}

fn unexportable(error: &toml::ser::Error) -> Failure {
    Failure::rejected(
        format!("cannot write the traits and types as TOML: {error}"),
        Vec::new(),
    )
}

/// Reads the file, or stdin for `-`.
pub fn read_pack_file(path: &Path) -> Result<Pack, Failure> {
    let text = read_text(path).map_err(|error| unreadable(path, &error))?;
    parse_pack(&text).map_err(|reason| invalid(path, &reason))
}

/// The traits and types of an export file's text; the reason names the line of a problem.
pub fn parse_pack(text: &str) -> Result<Pack, String> {
    let file: PackFile = toml::from_str(text).map_err(|error| toml_problem(&error, text))?;
    Ok(Pack {
        traits: file.traits,
        types: file.types,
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

/// The parser's own report spans several lines of source excerpt; one line says it as well.
fn toml_problem(error: &toml::de::Error, text: &str) -> String {
    match error.span() {
        Some(span) => {
            let line = text[..span.start].matches('\n').count() + 1;
            format!("{} (line {line})", error.message().trim_end())
        }
        None => error.message().trim_end().to_owned(),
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
