//! TSK-022 through the binary: `itil trait restore`.

mod m3_support;

use m3_support::{Itil, with_widget};

fn widget_with_value(itil: &Itil, value: &str) {
    itil.ok(&[
        "record",
        "create",
        "widget",
        "--title",
        "w",
        "--set",
        &format!("vendor_name={value}"),
    ]);
}

#[test]
fn the_restore_shows_its_impact_first_and_changes_nothing() {
    let itil = with_widget();
    widget_with_value(&itil, "Acme");
    itil.ok(&["trait", "remove", "vendor", "--yes"]);
    let history = itil.ok(&["record", "history", "WDG-1"]).stdout;
    let run = itil.ok(&["trait", "restore", "vendor"]);
    for part in ["widget", "vendor_name", "WDG-1"] {
        assert!(run.stdout.contains(part), "{part}: {}", run.stdout);
    }
    assert!(itil.ok(&["trait", "list"]).stdout.contains("no traits"));
    assert!(
        !itil
            .ok(&["record", "show", "WDG-1"])
            .stdout
            .contains("Acme")
    );
    assert_eq!(itil.ok(&["record", "history", "WDG-1"]).stdout, history);
}

#[test]
fn the_restore_brings_trait_attachment_rules_and_values_back_and_keeps_them() {
    let itil = with_widget();
    widget_with_value(&itil, "Acme");
    let before = itil.ok(&["type", "show", "widget"]).stdout;
    itil.ok(&["trait", "remove", "vendor", "--yes"]);
    assert!(
        !itil
            .ok(&["type", "show", "widget"])
            .stdout
            .contains("vendor_name")
    );
    itil.ok(&["trait", "restore", "vendor", "--yes"]);
    assert_eq!(itil.ok(&["type", "show", "widget"]).stdout, before);
    assert!(itil.ok(&["trait", "list"]).stdout.contains("vendor"));
    // every command is a new process: this is the reopened database
    assert!(
        itil.ok(&["record", "show", "WDG-1"])
            .stdout
            .contains("vendor_name: \"Acme\"")
    );
    let history = itil.ok(&["record", "history", "WDG-1"]).stdout;
    assert!(history.contains("(none) -> \"Acme\""), "{history}");
    itil.ok(&["record", "set", "WDG-1", "--clear", "vendor_name"]);
    let rule = itil.refused(&["record", "move", "WDG-1", "done"]);
    assert!(rule.stderr.contains("vendor_name"), "{}", rule.stderr);
}

#[test]
fn a_clash_since_the_removal_is_refused_and_nothing_changes() {
    let itil = with_widget();
    widget_with_value(&itil, "Acme");
    itil.ok(&["trait", "remove", "vendor", "--yes"]);
    let taker = "key = \"supplier\"\nname = \"Supplier\"\n[[fields]]\nname = \"vendor_name\"\nkind = \"text\"\n";
    let file = itil.file("supplier.toml", taker);
    itil.ok(&["trait", "add", &file]);
    let before = itil.ok(&["--json", "pack", "export", "-"]).stdout;
    let run = itil.refused(&["trait", "restore", "vendor", "--yes"]);
    assert!(run.stderr.contains("vendor_name"), "{}", run.stderr);
    assert_eq!(itil.ok(&["--json", "pack", "export", "-"]).stdout, before);

    let again = with_widget();
    again.ok(&["trait", "remove", "vendor", "--yes"]);
    let same_key = again.file("vendor.toml", m3_support::VENDOR);
    again.ok(&["trait", "add", &same_key]);
    let run = again.refused(&["trait", "restore", "vendor", "--yes"]);
    assert!(run.stderr.contains("vendor"), "{}", run.stderr);
}

#[test]
fn only_a_removed_trait_can_be_restored_and_the_latest_removal_wins() {
    let itil = with_widget();
    for key in ["vendor", "nothing_by_this_name"] {
        let run = itil.refused(&["trait", "restore", key, "--yes"]);
        assert!(run.stderr.contains(key), "{}", run.stderr);
    }
    widget_with_value(&itil, "Acme");
    itil.ok(&["trait", "remove", "vendor", "--yes"]);
    itil.ok(&["trait", "restore", "vendor", "--yes"]);
    itil.ok(&["record", "set", "WDG-1", "--set", "vendor_name=Beta"]);
    itil.ok(&["trait", "remove", "vendor", "--yes"]);
    itil.ok(&["trait", "restore", "vendor", "--yes"]);
    let shown = itil.ok(&["record", "show", "WDG-1"]).stdout;
    assert!(
        shown.contains("\"Beta\"") && !shown.contains("Acme"),
        "{shown}"
    );
    let present = itil.refused(&["trait", "restore", "vendor", "--yes"]);
    assert!(present.stderr.contains("vendor"), "{}", present.stderr);
}
