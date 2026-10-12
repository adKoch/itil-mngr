//! A workflow: the states of a type and the moves between them.

use serde::{Deserialize, Serialize};

use super::TypeError;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Transition {
    pub from: String,
    pub to: String,
}

/// The first state is where a new record starts.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Workflow {
    pub states: Vec<String>,
    pub transitions: Vec<Transition>,
}

impl Workflow {
    /// States in order, each allowed to move to the next one only.
    pub fn chain(states: &[&str]) -> Self {
        let transitions = states
            .windows(2)
            .map(|pair| Transition {
                from: pair[0].to_owned(),
                to: pair[1].to_owned(),
            })
            .collect();
        Workflow {
            states: states.iter().map(|state| (*state).to_owned()).collect(),
            transitions,
        }
    }

    pub fn with_transition(mut self, from: &str, to: &str) -> Self {
        self.transitions.push(Transition {
            from: from.to_owned(),
            to: to.to_owned(),
        });
        self
    }

    pub fn initial_state(&self) -> Option<&str> {
        self.states.first().map(String::as_str)
    }

    pub fn has_state(&self, state: &str) -> bool {
        self.states.iter().any(|known| known == state)
    }

    pub fn allows(&self, from: &str, to: &str) -> bool {
        self.transitions
            .iter()
            .any(|transition| transition.from == from && transition.to == to)
    }

    /// States exist once each, and every transition joins two of them.
    pub fn check(&self) -> Result<(), TypeError> {
        if self.states.is_empty() {
            return Err(TypeError::WorkflowWithoutStates);
        }
        self.check_states_unique()?;
        self.transitions.iter().try_for_each(|transition| {
            self.check_known(&transition.from)?;
            self.check_known(&transition.to)
        })
    }

    pub(super) fn check_known(&self, state: &str) -> Result<(), TypeError> {
        if self.has_state(state) {
            return Ok(());
        }
        Err(TypeError::UnknownState {
            state: state.to_owned(),
        })
    }

    fn check_states_unique(&self) -> Result<(), TypeError> {
        for (position, state) in self.states.iter().enumerate() {
            if self.states[..position].contains(state) {
                return Err(TypeError::StateRepeated {
                    state: state.clone(),
                });
            }
        }
        Ok(())
    }
}
