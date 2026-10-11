//! Reading a trait description from a file; the kernel decides whether it is acceptable.

use std::fmt::Display;
use std::path::Path;

use kernel::{FieldDefinition, Trait};
use serde::Deserialize;

use crate::failure::Failure;

/// What the owner writes: the trait without origin and version, which the tool sets.
/// Unknown keys are refused (ADR-011).
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct TraitFile {
    key: String,
    name: String,
    #[serde(default)]
    description: String,
    #[serde(default)]
    fields: Vec<FieldDefinition>,
}

pub fn read_trait_file(path: &Path) -> Result<Trait, Failure> {
    let text = std::fs::read_to_string(path).map_err(|error| unreadable(path, &error))?;
    let parsed = parse(path, &text).map_err(|reason| unreadable(path, &reason))?;
    Ok(describe(parsed))
}

fn parse(path: &Path, text: &str) -> Result<TraitFile, String> {
    if path
        .extension()
        .is_some_and(|extension| extension == "json")
    {
        serde_json::from_str(text).map_err(|error| error.to_string())
    } else {
        toml::from_str(text).map_err(|error| toml_problem(&error, text))
    }
}

/// The parser's own report spans several lines of source excerpt; one line says it as well.
fn toml_problem(error: &toml::de::Error, text: &str) -> String {
    match error.span() {
        Some(span) => {
            let line = text[..span.start].matches('\n').count() + 1;
            format!("{} (line {line})", error.message())
        }
        None => error.message().to_owned(),
    }
}

fn describe(parsed: TraitFile) -> Trait {
    let mut described = Trait::new(&parsed.key, &parsed.name).with_description(&parsed.description);
    described.fields = parsed.fields;
    described
}

fn unreadable(path: &Path, reason: &dyn Display) -> Failure {
    Failure::rejected(
        format!("cannot read {}: {reason}", path.display()),
        Vec::new(),
    )
}
