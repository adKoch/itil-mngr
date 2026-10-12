//! TSK-021 and TSK-026 through the binary: `itil pack export` and `itil pack import`.

mod m3_support;

use m3_support::{Itil, with_widget};

fn lists(itil: &Itil) -> (serde_json::Value, serde_json::Value) {
    (
        itil.ok_json(&["trait", "list"]),
        itil.ok_json(&["type", "list"]),
    )
}

#[test]
fn an_export_holds_every_trait_with_origin_and_every_type_to_a_file_or_stdout() {
    let itil = Itil::with_pack();
    let vendor = itil.file("vendor.toml", m3_support::VENDOR);
    itil.ok(&["trait", "add", &vendor]);
    let path = itil.folder.path().join("setup.toml");
    itil.ok(&["pack", "export", path.to_str().unwrap()]);
    let text = std::fs::read_to_string(&path).unwrap();
    assert_eq!(text.matches("[[traits]]").count(), 7, "{text}");
    assert_eq!(text.matches("[[types]]").count(), 6);
    assert_eq!(text.matches("origin = \"base\"").count(), 6);
    assert_eq!(text.matches("origin = \"custom\"").count(), 1);
    assert_eq!(itil.ok(&["pack", "export", "-"]).stdout, text);
}

#[test]
fn an_export_imported_into_an_empty_database_gives_the_same_lists() {
    let source = Itil::with_pack();
    let vendor = source.file("vendor.toml", m3_support::VENDOR);
    source.ok(&["trait", "add", &vendor]);
    let widget = source.file("widget.toml", m3_support::WIDGET);
    source.ok(&["type", "add", &widget]);
    let setup = source.ok(&["pack", "export", "-"]).stdout;
    let target = Itil::empty();
    let file = target.file("setup.toml", &setup);
    target.ok(&["pack", "import", &file]);
    assert_eq!(lists(&source), lists(&target));
    assert_eq!(target.ok(&["pack", "export", "-"]).stdout, setup);
}

#[test]
fn importing_what_is_already_there_is_unchanged() {
    let itil = with_widget();
    let setup = itil.file("setup.toml", &itil.ok(&["pack", "export", "-"]).stdout);
    let before = lists(&itil);
    let run = itil.ok(&["pack", "import", &setup]);
    assert!(
        run.stdout.contains("unchanged trait vendor")
            && run.stdout.contains("unchanged type widget")
    );
    let json = itil.ok_json(&["pack", "import", &setup]);
    assert_eq!(json["added"]["traits"].as_array().unwrap().len(), 0);
    assert_eq!(json["unchanged"]["types"][0], "widget");
    assert_eq!(lists(&itil), before);
}

fn conflict_refused(file_text: &str, mentions: &[&str]) {
    let itil = with_widget();
    let before = (
        lists(&itil),
        itil.ok(&["--json", "pack", "export", "-"]).stdout,
    );
    let file = itil.file("clash.toml", file_text);
    let run = itil.refused(&["pack", "import", &file]);
    for part in mentions {
        assert!(run.stderr.contains(part), "{part}: {}", run.stderr);
    }
    let after = (
        lists(&itil),
        itil.ok(&["--json", "pack", "export", "-"]).stdout,
    );
    assert_eq!(before, after, "nothing from the file was added");
}

const NEW_TRAIT: &str = "[[traits]]\nkey = \"fresh\"\nname = \"Fresh\"\nversion = 1\norigin = \"custom\"\n[[traits.fields]]\nname = \"fresh_field\"\nkind = \"text\"\n";

#[test]
fn a_key_in_use_with_other_content_refuses_the_whole_file() {
    let different = "[[traits]]\nkey = \"vendor\"\nname = \"Other name\"\nversion = 1\norigin = \"custom\"\n[[traits.fields]]\nname = \"vendor_name\"\nkind = \"text\"\n";
    conflict_refused(&format!("{NEW_TRAIT}{different}"), &["vendor"]);
}

#[test]
fn a_field_name_in_use_refuses_the_whole_file() {
    let clash = "[[traits]]\nkey = \"supplier\"\nname = \"Supplier\"\nversion = 1\norigin = \"custom\"\n[[traits.fields]]\nname = \"vendor_name\"\nkind = \"text\"\n";
    conflict_refused(&format!("{NEW_TRAIT}{clash}"), &["vendor_name"]);
}

#[test]
fn an_unknown_key_and_an_unknown_trait_refuse_the_whole_file() {
    conflict_refused(
        &format!("{NEW_TRAIT}[[traits]]\nkey = \"x\"\nname = \"X\"\nbogus = 1\n"),
        &["bogus"],
    );
    let type_with_unknown_trait = "[[types]]\nkey = \"gadget\"\nname = \"Gadget\"\nprefix = \"GDG\"\ntrait_keys = [\"ghost\"]\n[types.workflow]\nstates = [\"new\"]\ntransitions = []\n";
    conflict_refused(&format!("{NEW_TRAIT}{type_with_unknown_trait}"), &["ghost"]);
}

#[test]
fn every_conflict_is_named_and_a_key_twice_in_one_file_is_refused() {
    let itil = with_widget();
    let setup = itil.ok(&["pack", "export", "-"]).stdout;
    let before = itil.ok(&["--json", "pack", "export", "-"]).stdout;
    let trait_block: String = setup.split("[[types]]").next().unwrap().to_owned();
    let doubled = itil.file("twice.toml", &format!("{trait_block}{trait_block}"));
    let run = itil.refused(&["pack", "import", &doubled]);
    assert!(run.stderr.contains("vendor"), "{}", run.stderr);
    assert_eq!(itil.ok(&["--json", "pack", "export", "-"]).stdout, before);
    let two = "[[traits]]\nkey = \"vendor\"\nname = \"A\"\nversion = 1\norigin = \"custom\"\nfields = []\n[[traits]]\nkey = \"widget_t\"\nname = \"B\"\nversion = 1\norigin = \"custom\"\n[[traits.fields]]\nname = \"vendor_name\"\nkind = \"text\"\n";
    let both = itil.file("both.toml", two);
    let run = itil.refused(&["pack", "import", &both]);
    assert!(
        run.stderr.contains("vendor") && run.stderr.contains("widget_t"),
        "{}",
        run.stderr
    );
}

#[test]
fn files_that_are_not_toml_are_named_on_one_error_line() {
    let itil = with_widget();
    let broken = itil.file("broken.toml", "key = \"x\nname = 1\n");
    for arguments in [["trait", "add"], ["type", "add"], ["pack", "import"]] {
        let run = itil.refused(&[arguments[0], arguments[1], &broken]);
        let lines: Vec<&str> = run.stderr.lines().collect();
        assert_eq!(lines.len(), 1, "{arguments:?}: {}", run.stderr);
        assert!(
            lines[0].starts_with("error:") && lines[0].contains("broken.toml"),
            "{}",
            lines[0]
        );
        assert!(lines[0].contains("line 1"), "{}", lines[0]);
    }
}
