//! REQ-002 views, `itil status` and the pack: TSK-038, 039, 044, 045, 047 through the binary.

mod v02_support;

use v02_support::Itil;

const URGENT: &str = r#"
key = "my_urgent"
name = "My urgent"
[query]
categories = ["active", "new"]
any_of = [[
    { on = { field = "priority" }, test = { le = 2 } },
]]
sort = [{ by = { field = "priority" } }]
limit = 20
"#;

const MINE: &str = r#"
key = "my_own"
name = "My own"
[query]
conditions = [{ on = { builtin = "assignee" }, test = "me" }]
"#;

const MY_GROUPS: &str = r#"
key = "my_groups_view"
name = "My groups"
[query]
conditions = [{ on = { builtin = "assignment_group" }, test = "my_groups" }]
"#;

#[test]
fn a_view_is_added_run_listed_shown_and_removed() {
    let itil = Itil::with_pack();
    itil.create("incident", "p1", &["--set", "priority=1"]);
    itil.create("incident", "p3", &["--set", "priority=3"]);
    itil.create("incident", "p2", &["--set", "priority=2"]);
    itil.create("incident", "closed p1", &["--set", "priority=1"]);
    itil.ok(&["record", "move", "INC-4", "cancelled"]);
    let file = itil.file("urgent.toml", URGENT);
    let added = itil.ok(&["view", "add", &file]).stdout;
    assert!(added.starts_with("added view"), "{added}");
    assert_eq!(itil.keys(&["--view", "my_urgent"]), ["INC-1", "INC-3"]);
    assert!(
        itil.ok(&["view", "list"])
            .stdout
            .contains("my_urgent  My urgent")
    );
    assert!(
        itil.ok(&["view", "show", "my_urgent"])
            .stdout
            .contains("query:")
    );
    assert_eq!(
        itil.ok_json(&["view", "show", "my_urgent"])["key"],
        "my_urgent"
    );
    assert!(itil.event_kinds().iter().any(|k| k.contains("view")));
    // --view cannot be mixed with filters
    assert_eq!(
        itil.run(&["record", "list", "--view", "my_urgent", "--tag", "x"])
            .code,
        2
    );
    itil.ok(&["view", "remove", "my_urgent"]);
    assert!(!itil.ok(&["view", "list"]).stdout.contains("my_urgent"));
    itil.refused(&["record", "list", "--view", "my_urgent"]);
}

#[test]
fn views_are_checked_when_added() {
    let itil = Itil::with_pack();
    let before = itil.ok(&["view", "list"]).stdout;
    for (text, needle) in [
        (
            "key = \"v\"\nname = \"V\"\n[query]\nconditions = [{ on = { field = \"colour\" }, test = { eq = \"red\" } }]\n",
            "colour",
        ),
        (
            "key = \"v\"\nname = \"V\"\n[query]\ncategories = [\"sleeping\"]\n",
            "sleeping",
        ),
        (
            "key = \"v\"\nname = \"V\"\nflavour = 1\n[query]\ncategories = [\"new\"]\n",
            "flavour",
        ),
        (
            "key = \"v\"\nname = \"V\"\n[query]\nconditions = [{ on = { field = \"priority\" }, test = { ge = { now = \"-yesterday\" } } }]\n",
            "",
        ),
        (
            "key = \"v\"\nname = \"V\"\n[query]\nconditions = [{ on = { field = \"priority\" }, test = \"my_groups\" }]\n",
            "",
        ),
    ] {
        let file = itil.file("bad.toml", text);
        let run = itil.refused(&["view", "add", &file]);
        assert!(run.stderr.contains(needle), "{text}: {}", run.stderr);
    }
    assert_eq!(itil.ok(&["view", "list"]).stdout, before);
}

#[test]
fn me_in_a_view_lists_my_records_and_is_refused_without_me() {
    let itil = Itil::with_pack();
    itil.create("incident", "adam's", &["--assignee", "adam"]);
    itil.create("incident", "eve's", &["--assignee", "eve"]);
    let file = itil.file("mine.toml", MINE);
    itil.ok(&["view", "add", &file]);
    assert_eq!(itil.keys_as(Some("adam"), &["--view", "my_own"]), ["INC-1"]);
    assert_eq!(itil.keys_as(Some("eve"), &["--view", "my_own"]), ["INC-2"]);
    let run = itil.refused(&["record", "list", "--view", "my_own"]);
    assert!(
        run.stderr.contains("ITIL_USER") && run.stderr.contains("db set me"),
        "{}",
        run.stderr
    );
    itil.ok(&["db", "set", "me", "adam"]);
    assert_eq!(itil.keys(&["--view", "my_own"]), ["INC-1"]);
    // ITIL_USER wins over the database
    assert_eq!(itil.keys_as(Some("eve"), &["--view", "my_own"]), ["INC-2"]);
}

#[test]
fn the_groups_of_me_select_the_records_of_those_groups_only() {
    let itil = Itil::with_pack();
    for u in ["adam", "zed"] {
        itil.ok(&["user", "add", u]);
    }
    for g in ["dba", "ops", "dev"] {
        itil.ok(&["group", "add", g]);
    }
    itil.ok(&["group", "add-member", "dba", "adam"]);
    itil.ok(&["group", "add-member", "ops", "adam"]);
    itil.ok(&["group", "add-member", "dev", "zed"]);
    for g in ["dba", "ops", "dev"] {
        itil.create("incident", g, &["--group", g]);
    }
    itil.create("incident", "nogroup", &[]);
    let file = itil.file("g.toml", MY_GROUPS);
    itil.ok(&["view", "add", &file]);
    assert_eq!(
        itil.keys_as(Some("adam"), &["--view", "my_groups_view"]),
        ["INC-1", "INC-2"]
    );
    assert_eq!(
        itil.keys_as(Some("zed"), &["--view", "my_groups_view"]),
        ["INC-3"]
    );
    assert!(
        itil.keys_as(Some("stranger"), &["--view", "my_groups_view"])
            .is_empty()
    );
    let run = itil.refused(&["record", "list", "--view", "my_groups_view"]);
    assert!(run.stderr.contains("ITIL_USER"), "{}", run.stderr);
}
