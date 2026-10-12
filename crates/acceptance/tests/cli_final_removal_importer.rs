//! Final testing: trait removal and restore over several types and many records on the built ITIL pack (REQ-001
//! §2.2), and the importer mapping the playground-style prefix `REQ-` to the pack's `service_request` (§3).

mod m3_support;

use m3_support::Itil;

#[test]
fn removing_a_pack_free_custom_trait_clears_every_record_of_every_type_and_restore_returns_them() {
    let itil = Itil::with_pack();
    let risk = itil.file(
        "risk.toml",
        "key = \"risk\"\nname = \"Risk\"\n[[fields]]\nname = \"risk_score\"\nkind = \"number\"\n",
    );
    itil.ok(&["trait", "add", &risk]);
    let ty = |key: &str, prefix: &str| {
        format!(
            "key = \"{key}\"\nname = \"{key}\"\nprefix = \"{prefix}\"\ntrait_keys = [\"risk\"]\n\
             [workflow]\nstates = [\"a\", \"b\"]\ntransitions = [{{ from = \"a\", to = \"b\" }}]\n\
             [required_on]\nb = [\"risk_score\"]\n"
        )
    };
    for (key, prefix) in [("alpha", "ALP"), ("beta", "BET")] {
        let file = itil.file(&format!("{key}.toml"), &ty(key, prefix));
        itil.ok(&["type", "add", &file]);
        for n in 0..12 {
            itil.ok(&[
                "record",
                "create",
                key,
                "--title",
                "t",
                "--set",
                &format!("risk_score={n}"),
            ]);
        }
    }
    let plan = itil.ok_json(&["trait", "remove", "risk"]);
    assert_eq!(plan["removed"], false);
    assert_eq!(plan["rules"].as_array().unwrap().len(), 2, "{plan}");
    let held: u64 = plan["records_holding_values"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| e["records"].as_u64().unwrap())
        .sum();
    assert_eq!(held, 24, "{plan}");
    itil.ok(&["trait", "remove", "risk", "--yes"]);
    for record in itil.ok_json(&["record", "list"]).as_array().unwrap() {
        assert!(record["fields"].as_object().unwrap().is_empty(), "{record}");
    }
    // The type no longer requires the removed field.
    itil.ok(&["record", "move", "ALP-1", "b"]);
    itil.ok(&["trait", "restore", "risk", "--yes"]);
    let beta = itil.ok_json(&["record", "show", "BET-8"]);
    assert_eq!(beta["record"]["fields"]["risk_score"], 7);
}

#[test]
fn the_importer_maps_req_and_rel_files_to_the_pack_types_and_keeps_their_links() {
    use std::process::Command;
    let manifest = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../importers/markdown-records/Cargo.toml");
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".into());
    assert!(
        Command::new(cargo)
            .args(["build", "--locked", "--quiet", "--manifest-path"])
            .arg(&manifest)
            .status()
            .unwrap()
            .success()
    );
    let importer = manifest
        .parent()
        .unwrap()
        .join("target/debug/markdown-records");
    let itil = Itil::with_pack();
    let notes = itil.folder.path().join("notes");
    std::fs::create_dir(&notes).unwrap();
    std::fs::write(
        notes.join("REQ-001.md"),
        "---\nid: REQ-001\ntitle: A request\n---\nbody\n",
    )
    .unwrap();
    std::fs::write(
        notes.join("REL-001.md"),
        "---\nid: REL-001\ntitle: A release\nresolves: REQ-001\n---\n",
    )
    .unwrap();
    let mapping = itil.file(
        "map.toml",
        "[[types]]\nid_prefix = \"REQ-\"\ntype = \"service_request\"\n[[types]]\nid_prefix = \"REL-\"\ntype = \"release\"\n[links]\nresolves = \"resolves\"\n",
    );
    let output = Command::new(importer)
        .arg(&notes)
        .args(["--mapping", &mapping, "--itil"])
        .arg(assert_cmd::cargo::cargo_bin("itil"))
        .arg("--db")
        .arg(&itil.db)
        .env("HOME", itil.folder.path())
        .env_remove("ITIL_DB")
        .output()
        .unwrap();
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let links = itil.ok_json(&["link", "list", "REL-1"]);
    assert_eq!(links["outgoing"][0]["key"], "REQ-1", "{links}");
    assert_eq!(
        itil.ok_json(&["record", "show", "REQ-1"])["record"]["type"],
        "service_request"
    );
}
