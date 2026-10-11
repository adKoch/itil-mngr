use super::*;

const MAPPING: &str = r#"
id = "ref"

[[types]]
id_prefix = "TSK-"
type = "task"
fields = { effort = "impact" }

[[types]]
id_prefix = "T"
type = "incident"

[links]
requirement = "relates_to"
"#;

#[test]
fn the_first_rule_whose_prefix_matches_picks_the_type() {
    let mapping = Mapping::parse(MAPPING).unwrap();

    assert_eq!(mapping.type_for("TSK-001").unwrap().type_key, "task");
    assert_eq!(mapping.type_for("T-9").unwrap().type_key, "incident");
    assert!(mapping.type_for("CHG-1").is_none());
}

#[test]
fn keys_left_out_take_their_defaults() {
    let mapping = Mapping::parse(MAPPING).unwrap();

    assert_eq!(mapping.id, "ref");
    assert_eq!(mapping.title, "title");
    assert!(!mapping.description_from_body);
    assert_eq!(mapping.links["requirement"], "relates_to");
}

#[test]
fn an_unknown_key_is_refused_by_name() {
    let error = Mapping::parse("titel = \"name\"").unwrap_err();

    assert!(format!("{error:#}").contains("titel"), "{error:#}");
}
