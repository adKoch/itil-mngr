//! REQ-002 record list filters, sort and limit: TSK-031, 036 through the binary.

mod v02_support;

use v02_support::Itil;

#[test]
fn field_filters_combine_and_compare_as_numbers() {
    let itil = Itil::with_pack();
    itil.create(
        "incident",
        "A",
        &[
            "--set",
            "configuration_item=pg-main-01",
            "--set",
            "priority=2",
        ],
    );
    itil.create(
        "incident",
        "B",
        &[
            "--set",
            "configuration_item=pg-main-01",
            "--set",
            "priority=4",
        ],
    );
    itil.create(
        "incident",
        "C",
        &["--set", "configuration_item=auth-01", "--set", "priority=1"],
    );
    itil.create("incident", "D", &["--set", "configuration_item=pg-main-01"]);
    assert_eq!(
        itil.keys(&[
            "--type",
            "incident",
            "--where",
            "configuration_item=pg-main-01",
            "--where",
            "priority<=2"
        ]),
        ["INC-1"]
    );
    assert_eq!(
        itil.keys(&["--where", "priority>=2", "--where", "priority<4"]),
        ["INC-1"]
    );
    assert_eq!(
        itil.keys(&["--where", "priority!="]),
        ["INC-1", "INC-2", "INC-3"]
    );
    assert_eq!(itil.keys(&["--where", "priority="]), ["INC-4"]);
    // the text output is key order of the same records
    let text = itil
        .ok(&[
            "record",
            "list",
            "--type",
            "incident",
            "--where",
            "priority<=2",
        ])
        .stdout;
    assert!(
        text.contains("INC-1") && text.contains("INC-3") && !text.contains("INC-2"),
        "{text}"
    );
}

#[test]
fn numbers_in_list_filters_are_not_compared_as_text() {
    // 10 > 9 as numbers, "10" < "9" as text; priority is limited to 1..4 so use a custom number field
    let itil = Itil::empty();
    let trait_file = itil.file(
        "n.toml",
        "key = \"n\"\nname = \"N\"\n[[fields]]\nname = \"weight\"\nkind = \"number\"\n",
    );
    itil.ok(&["trait", "add", &trait_file]);
    let ty = itil.file("t.toml", "key = \"thing\"\nname = \"Thing\"\nprefix = \"THG\"\ntrait_keys = [\"n\"]\n[workflow]\nstates = [\"a\", \"b\"]\ntransitions = [{ from = \"a\", to = \"b\" }]\n[workflow.categories]\na = \"new\"\nb = \"done\"\n");
    itil.ok(&["type", "add", &ty]);
    for w in ["9", "10", "100", "2"] {
        itil.create("thing", w, &["--set", &format!("weight={w}")]);
    }
    assert_eq!(itil.keys(&["--where", "weight>9"]), ["THG-2", "THG-3"]);
    assert_eq!(
        itil.keys(&["--sort", "-weight", "--limit", "3"]),
        ["THG-3", "THG-2", "THG-1"]
    );
}

#[test]
fn datetimes_compare_as_instants() {
    let itil = Itil::with_pack();
    // 10:00+02:00 is 08:00Z, earlier than 09:00Z although it sorts later as text
    itil.create(
        "change",
        "early",
        &[
            "--set",
            "change_type=normal",
            "--set",
            "planned_start=2026-10-15T10:00:00+02:00",
        ],
    );
    itil.create(
        "change",
        "late",
        &[
            "--set",
            "change_type=normal",
            "--set",
            "planned_start=2026-10-15T09:30:00Z",
        ],
    );
    assert_eq!(
        itil.keys(&["--where", "planned_start<2026-10-15T09:00:00Z"]),
        ["CHG-1"]
    );
}

#[test]
fn category_tag_builtins_and_text_filter_together_and_alone() {
    let itil = dataset_without_junk();
    assert_eq!(
        itil.keys(&["--category", "new"]),
        ["INC-1", "INC-2", "INC-3"]
    );
    assert_eq!(itil.keys(&["--category", "active"]), Vec::<String>::new());
    assert_eq!(itil.keys(&["--tag", "prod"]), ["INC-1", "INC-2"]);
    assert_eq!(itil.keys(&["--assignee", "adam"]), ["INC-1"]);
    assert_eq!(itil.keys(&["--unassigned"]), ["INC-3"]);
    assert_eq!(itil.keys(&["--scope", "checkout"]), ["INC-1", "INC-2"]);
    assert_eq!(itil.keys(&["--due-before", "2026-11-15T00:00Z"]), ["INC-1"]);
    assert_eq!(itil.keys(&["--text", "CHECKOUT"]), ["INC-1", "INC-2"]);
    assert_eq!(
        itil.keys(&[
            "--category",
            "new",
            "--tag",
            "prod",
            "--scope",
            "checkout",
            "--text",
            "slow",
            "--assignee",
            "eve"
        ]),
        ["INC-2"]
    );
    assert_eq!(
        itil.keys(&["--tag", "prod", "--text", "auth"]),
        Vec::<String>::new()
    );
    itil.ok(&["record", "move", "INC-1", "in_progress"]);
    assert_eq!(itil.keys(&["--category", "active"]), ["INC-1"]);
    assert_eq!(
        itil.keys(&["--category", "active", "--category", "new"]),
        ["INC-1", "INC-2", "INC-3"]
    );
}

fn dataset_without_junk() -> Itil {
    let itil = Itil::with_pack();
    itil.ok(&["builtin", "set", "scope", "on"]);
    itil.ok(&["scope", "add", "checkout", "--name", "Checkout"]);
    itil.ok(&["scope", "add", "auth", "--name", "Auth"]);
    itil.create(
        "incident",
        "Checkout down",
        &[
            "--set",
            "priority=1",
            "--tag",
            "prod",
            "--assignee",
            "adam",
            "--scope",
            "checkout",
            "--due",
            "2026-11-01T12:00Z",
        ],
    );
    itil.create(
        "incident",
        "Checkout slow",
        &[
            "--set",
            "priority=3",
            "--tag",
            "prod",
            "--assignee",
            "eve",
            "--scope",
            "checkout",
            "--due",
            "2026-12-01T12:00Z",
        ],
    );
    itil.create(
        "incident",
        "Auth flaky",
        &["--set", "priority=2", "--scope", "auth"],
    );
    itil
}

#[test]
fn sort_and_limit_apply_in_order_in_the_database() {
    let itil = dataset_without_junk();
    assert_eq!(
        itil.keys(&["--sort", "priority"]),
        ["INC-1", "INC-3", "INC-2"]
    );
    assert_eq!(
        itil.keys(&["--sort", "-priority", "--limit", "2"]),
        ["INC-2", "INC-3"]
    );
    itil.ok(&["record", "set", "INC-1", "--title", "touched"]);
    assert_eq!(
        itil.keys(&["--sort", "-updated", "--limit", "1"]),
        ["INC-1"]
    );
    assert_eq!(
        itil.keys(&["--sort", "priority", "--sort", "-updated", "--limit", "5"])
            .len(),
        3
    );
}

#[test]
fn bad_filters_are_refused_naming_them() {
    let itil = dataset_without_junk();
    for (args, needle) in [
        (vec!["--where", "colour=red"], "colour"),
        (vec!["--category", "sleeping"], "sleeping"),
        (vec!["--where", "priority=high"], "priority"),
        (vec!["--where", "due=notatime"], "due"),
        (
            vec!["--where", "configuration_item<a"],
            "configuration_item",
        ),
    ] {
        let mut all = vec!["record", "list"];
        all.extend(args.iter());
        let run = itil.refused(&all);
        assert!(run.stderr.contains(needle), "{args:?}: {}", run.stderr);
    }
}
