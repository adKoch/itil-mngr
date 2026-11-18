//! TSK-024, TSK-054: the compiled-in pack files are in the form `itil trait add`, `type add` and `view add` read.

mod support;

use std::path::{Path, PathBuf};

use support::Sandbox;

/// In the order they can be added: the types use the traits.
const TRAIT_KEYS: [&str; 6] = [
    "prioritization",
    "categorization",
    "service_context",
    "planned_window",
    "resolution",
    "reservation",
];

const TYPE_KEYS: [&str; 8] = [
    "incident",
    "problem",
    "change",
    "service_request",
    "release",
    "task",
    "resource",
    "reservation",
];

/// The table a pack trait file gives its exclusive-window rule in; `trait add` reads it only from TSK-057.
const EXCLUSIVE_TABLE: &str = "\n[exclusive]\n";

#[test]
fn the_pack_files_are_in_the_form_trait_add_type_add_and_view_add_read() {
    let sandbox = Sandbox::new();
    let empty_database = sandbox.path("itil.db").display().to_string();
    let pack = Path::new(env!("CARGO_MANIFEST_DIR")).join("pack");
    let traits = TRAIT_KEYS.map(|key| ("trait", without_exclusive_rule(&sandbox, &pack, key)));
    let types = TYPE_KEYS.map(|key| ("type", pack.join(format!("types/{key}.toml"))));
    let view_files = std::fs::read_dir(pack.join("views")).expect("the pack has views");
    let views: Vec<_> = view_files
        .map(|file| ("view", file.unwrap().path()))
        .collect();

    for (group, file) in traits.iter().chain(&types).chain(&views) {
        sandbox
            .itil()
            .args(["--db", &empty_database, group, "add"])
            .arg(file)
            .assert()
            .success();
    }
}

/// A copy of the pack's trait file in the sandbox, cut before its exclusive-window rule if it has one (the rule
/// is the file's last table). The pack's own reader and `pack::tests` cover the rule.
fn without_exclusive_rule(sandbox: &Sandbox, pack: &Path, key: &str) -> PathBuf {
    let text = std::fs::read_to_string(pack.join(format!("traits/{key}.toml"))).unwrap();
    let kept = text.split(EXCLUSIVE_TABLE).next().unwrap_or_default();
    let copy = sandbox.path(&format!("{key}.toml"));
    std::fs::write(&copy, kept).expect("the copy is written");
    copy
}
