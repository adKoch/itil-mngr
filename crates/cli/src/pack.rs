//! The ITIL pack: the base traits and types every new database starts with (REQ-001 §2.7). They are the
//! TOML files in `crates/cli/pack/`, in the form `itil trait add`, `itil type add` and `itil view add` read,
//! compiled in. The default views (REQ-002 §2.6) are not part of `storage::Pack`; a new database gets them after it.

mod new_database;

use kernel::{BuiltinTrait, ExclusiveWindow, FieldDefinition, RecordType, Trait, View};
use serde::Deserialize;
use storage::Pack;

pub use self::new_database::{Contents, Creation, create_database};

/// The built-in traits a new database with the pack turns on (Leader, 2026-10-13); scope stays off, and an empty
/// database has all of them off.
const BUILTINS_ON: [BuiltinTrait; 2] = [BuiltinTrait::Assignment, BuiltinTrait::Due];

/// The fields a new database with the pack indexes: the conflict check of an exclusive window finds the
/// records holding a resource through the index on its key field (TSK-050; Leader, 2026-11-18).
const INDEXED_FIELDS: [&str; 1] = ["resource"];

/// Traits first: the types use them. Each entry is the file name and its text.
const TRAIT_FILES: [(&str, &str); 6] = [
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
    (
        "reservation.toml",
        include_str!("../pack/traits/reservation.toml"),
    ),
];

const TYPE_FILES: [(&str, &str); 8] = [
    ("incident.toml", include_str!("../pack/types/incident.toml")),
    ("problem.toml", include_str!("../pack/types/problem.toml")),
    ("change.toml", include_str!("../pack/types/change.toml")),
    (
        "service_request.toml",
        include_str!("../pack/types/service_request.toml"),
    ),
    ("release.toml", include_str!("../pack/types/release.toml")),
    ("task.toml", include_str!("../pack/types/task.toml")),
    ("resource.toml", include_str!("../pack/types/resource.toml")),
    (
        "reservation.toml",
        include_str!("../pack/types/reservation.toml"),
    ),
];

/// The default views, in the order `itil status` shows them.
const VIEW_FILES: [(&str, &str); 10] = [
    ("mine.toml", include_str!("../pack/views/mine.toml")),
    (
        "group_queue.toml",
        include_str!("../pack/views/group_queue.toml"),
    ),
    ("urgent.toml", include_str!("../pack/views/urgent.toml")),
    (
        "in_flight.toml",
        include_str!("../pack/views/in_flight.toml"),
    ),
    (
        "coming_up.toml",
        include_str!("../pack/views/coming_up.toml"),
    ),
    ("stale.toml", include_str!("../pack/views/stale.toml")),
    ("overdue.toml", include_str!("../pack/views/overdue.toml")),
    ("recent.toml", include_str!("../pack/views/recent.toml")),
    (
        "known_errors.toml",
        include_str!("../pack/views/known_errors.toml"),
    ),
    ("reserved.toml", include_str!("../pack/views/reserved.toml")),
];

/// The default views, added to a new database once the pack's types are there.
pub fn itil_views() -> Vec<View> {
    VIEW_FILES.iter().map(parse_view).collect()
}

/// The pack as storage loads it; storage makes the traits base traits.
pub fn itil_pack() -> Pack {
    Pack {
        traits: TRAIT_FILES.iter().map(parse_trait).collect(),
        types: TYPE_FILES.iter().map(parse_type).collect(),
    }
}

/// The trait file form of `itil trait add`: no origin or version, which the tool sets; unknown keys
/// are refused (ADR-011). The pack keeps its own copy because the command's reader takes a path. It also
/// reads a trait's exclusive-window rule, an `[exclusive]` table in the form pack files give it (TSK-049).
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct TraitFile {
    key: String,
    name: String,
    #[serde(default)]
    description: String,
    #[serde(default)]
    fields: Vec<FieldDefinition>,
    #[serde(default)]
    exclusive: Option<ExclusiveWindow>,
}

fn parse_trait((name, text): &(&str, &str)) -> Trait {
    let parsed: TraitFile = toml::from_str(text).unwrap_or_else(|error| {
        panic!("the pack's {name} is a valid trait file (pack tests): {error}")
    });
    let mut described = Trait::new(&parsed.key, &parsed.name).with_description(&parsed.description);
    described.fields = parsed.fields;
    described.exclusive = parsed.exclusive;
    described
}

fn parse_type((name, text): &(&str, &str)) -> RecordType {
    toml::from_str(text).unwrap_or_else(|error| {
        panic!("the pack's {name} is a valid type file (pack tests): {error}")
    })
}

/// The view file form is the stored view, as `itil view add` reads it; unknown keys are refused (ADR-011).
fn parse_view((name, text): &(&str, &str)) -> View {
    toml::from_str(text).unwrap_or_else(|error| {
        panic!("the pack's {name} is a valid view file (pack tests): {error}")
    })
}

#[cfg(test)]
mod tests;
