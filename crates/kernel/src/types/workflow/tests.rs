use super::*;

fn read(json: &str) -> Result<Workflow, String> {
    serde_json::from_str(json).map_err(|cause| cause.to_string())
}

#[test]
fn a_workflow_without_categories_gets_them_from_its_shape() {
    let stored = r#"{"states":["new","work","hold","closed","cancelled"],"transitions":[
        {"from":"new","to":"work"},{"from":"work","to":"hold"},{"from":"hold","to":"closed"},
        {"from":"work","to":"cancelled"}]}"#;

    let workflow = read(stored).unwrap();

    let category = |state| workflow.category_of(state).unwrap();
    assert_eq!(category("new"), StateCategory::New);
    assert_eq!(category("work"), StateCategory::Active);
    assert_eq!(category("hold"), StateCategory::Active);
    assert_eq!(category("closed"), StateCategory::Done);
    assert_eq!(category("cancelled"), StateCategory::Cancelled);
    assert_eq!(workflow.check(), Ok(()));
}

#[test]
fn categories_given_are_kept_and_read_back_as_written() {
    let given = r#"{"states":["open","parked"],"transitions":[],
        "categories":{"open":"new","parked":"waiting"}}"#;

    let workflow = read(given).unwrap();
    let written = serde_json::to_string(&workflow).unwrap();

    assert_eq!(workflow.category_of("parked"), Some(StateCategory::Waiting));
    assert_eq!(read(&written).unwrap(), workflow);
}

#[test]
fn an_unknown_category_is_refused_naming_the_state() {
    let given = r#"{"states":["open"],"transitions":[],"categories":{"open":"pending"}}"#;

    let refusal = read(given).unwrap_err();

    assert!(
        refusal.contains("state \"open\": no category \"pending\""),
        "{refusal}"
    );
}

#[test]
fn a_state_left_without_a_category_is_refused_naming_it() {
    let given = r#"{"states":["open","done"],"transitions":[],"categories":{"open":"new"}}"#;

    let refusal = read(given).unwrap().check().unwrap_err();

    assert_eq!(
        refusal,
        TypeError::StateWithoutCategory {
            state: "done".into()
        }
    );
    assert!(
        refusal
            .to_string()
            .contains("state \"done\" has no category")
    );
}

#[test]
fn a_category_for_a_state_the_workflow_lacks_is_refused() {
    let workflow = Workflow::chain(&["new", "closed"]).with_category("gone", StateCategory::Done);

    assert_eq!(
        workflow.check(),
        Err(TypeError::UnknownState {
            state: "gone".into()
        })
    );
}

#[test]
fn a_workflow_with_an_unknown_key_is_refused_when_read() {
    let stored = r#"{"states":["new"],"transitions":[],"category":{"new":"new"}}"#;

    assert!(read(stored).is_err());
}
