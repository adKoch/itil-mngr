//! The ITIL pack: the base traits and types every new database starts with (REQ-001 §2.7). They are the
//! TOML files in `crates/cli/pack/`, in the form `itil trait add` and `itil type add` read, compiled in.

mod new_database;

use kernel::{BuiltinTrait, FieldDefinition, RecordType, Trait};
use serde::Deserialize;
use storage::Pack;

pub use self::new_database::{Contents, Creation, create_database};

/// The built-in traits a new database with the pack turns on (Leader, 2026-10-13); scope stays off, and an empty
/// database has all of them off.
const BUILTINS_ON: [BuiltinTrait; 2] = [BuiltinTrait::Assignment, BuiltinTrait::Due];

/// Traits first: the types use them. Each entry is the file name and its text.
const TRAIT_FILES: [(&str, &str); 5] = [
    (
        "prioritization.toml",
        include_str!("../pack/traits/prioritization.toml"),
    ),
    (
        "categorization.toml",
        include_str!("../pack/traits/categorization.toml"),
    ),
    (
        "service_context.toml",
        include_str!("../pack/traits/service_context.toml"),
    ),
    (
        "planned_window.toml",
        include_str!("../pack/traits/planned_window.toml"),
    ),
    (
        "resolution.toml",
        include_str!("../pack/traits/resolution.toml"),
    ),
];

const TYPE_FILES: [(&str, &str); 6] = [
    ("incident.toml", include_str!("../pack/types/incident.toml")),
    ("problem.toml", include_str!("../pack/types/problem.toml")),
    ("change.toml", include_str!("../pack/types/change.toml")),
    (
        "service_request.toml",
        include_str!("../pack/types/service_request.toml"),
    ),
    ("release.toml", include_str!("../pack/types/release.toml")),
    ("task.toml", include_str!("../pack/types/task.toml")),
];

/// The pack as storage loads it; storage makes the traits base traits.
pub fn itil_pack() -> Pack {
    Pack {
        traits: TRAIT_FILES.iter().map(parse_trait).collect(),
        types: TYPE_FILES.iter().map(parse_type).collect(),
    }
}

/// The trait file form of `itil trait add`: no origin or version, which the tool sets; unknown keys
/// are refused (ADR-011). The pack keeps its own copy because the command's reader takes a path.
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

fn parse_trait((name, text): &(&str, &str)) -> Trait {
    let parsed: TraitFile = toml::from_str(text).unwrap_or_else(|error| {
        panic!("the pack's {name} is a valid trait file (pack tests): {error}")
    });
    let mut described = Trait::new(&parsed.key, &parsed.name).with_description(&parsed.description);
    described.fields = parsed.fields;
    described
}

fn parse_type((name, text): &(&str, &str)) -> RecordType {
    toml::from_str(text).unwrap_or_else(|error| {
        panic!("the pack's {name} is a valid type file (pack tests): {error}")
    })
}

#[cfg(test)]
mod tests;
