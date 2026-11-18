//! Reading a trait description from a file; the kernel decides whether it is acceptable.

use std::fmt::Display;
use std::path::Path;

use kernel::{ExclusiveWindow, FieldDefinition, Trait};
use serde::Deserialize;

use crate::failure::Failure;
use crate::toml_problem::toml_problem;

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
    /// The same form as `[traits.exclusive]` in a pack file; the kernel checks it when the trait is added.
    #[serde(default)]
    exclusive: Option<ExclusiveWindow>,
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

fn describe(parsed: TraitFile) -> Trait {
    let mut described = Trait::new(&parsed.key, &parsed.name).with_description(&parsed.description);
    described.fields = parsed.fields;
    described.exclusive = parsed.exclusive;
    described
}

fn unreadable(path: &Path, reason: &dyn Display) -> Failure {
    Failure::rejected(
        format!("cannot read {}: {reason}", path.display()),
        Vec::new(),
    )
}
