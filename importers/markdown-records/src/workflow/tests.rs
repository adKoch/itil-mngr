use super::*;

fn workflow(states: &[&str], transitions: &[(&str, &str)]) -> Workflow {
    Workflow {
        states: states.iter().map(|state| (*state).to_owned()).collect(),
        transitions: transitions
            .iter()
            .map(|(from, to)| Transition {
                from: (*from).to_owned(),
                to: (*to).to_owned(),
            })
            .collect(),
    }
}

fn task_workflow() -> Workflow {
    workflow(
        &["open", "in_progress", "done", "cancelled"],
        &[
            ("open", "in_progress"),
            ("in_progress", "done"),
            ("open", "cancelled"),
            ("in_progress", "cancelled"),
        ],
    )
}

#[test]
fn the_steps_follow_the_transitions_to_the_target() {
    let steps = task_workflow().steps("open", "done").unwrap();

    assert_eq!(steps, ["in_progress", "done"]);
}

#[test]
fn the_fewest_moves_are_taken() {
    let steps = task_workflow().steps("open", "cancelled").unwrap();

    assert_eq!(steps, ["cancelled"]);
}

#[test]
fn a_record_in_the_target_state_needs_no_move() {
    assert!(task_workflow().steps("open", "open").unwrap().is_empty());
}

#[test]
fn a_state_no_transition_leads_to_cannot_be_reached() {
    let one_way = workflow(&["a", "b", "c"], &[("a", "b"), ("c", "b")]);

    assert!(one_way.steps("a", "c").is_none());
    assert!(task_workflow().steps("done", "open").is_none());
}

#[test]
fn a_cycle_ends_the_search() {
    let cycle = workflow(&["a", "b", "c"], &[("a", "b"), ("b", "a")]);

    assert!(cycle.steps("a", "c").is_none());
}

#[test]
fn only_the_workflows_states_are_known() {
    assert!(task_workflow().has_state("done"));
    assert!(!task_workflow().has_state("closed"));
}
