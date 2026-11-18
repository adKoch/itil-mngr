//! A workflow: the states of a type, the moves between them and each state's category.

mod category;

#[cfg(test)]
mod tests;

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::TypeError;

pub use category::StateCategory;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Transition {
    pub from: String,
    pub to: String,
}

/// The first state is where a new record starts. Every state has one category (REQ-002 §2.4).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "WorkflowForm")]
pub struct Workflow {
    pub states: Vec<String>,
    pub transitions: Vec<Transition>,
    /// State name to its category.
    pub categories: BTreeMap<String, StateCategory>,
}

/// The workflow as files and storage hold it. Without `categories` (a type stored by 0.1) they are derived.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct WorkflowForm {
    states: Vec<String>,
    transitions: Vec<Transition>,
    categories: Option<BTreeMap<String, String>>,
}

impl TryFrom<WorkflowForm> for Workflow {
    type Error = TypeError;

    fn try_from(form: WorkflowForm) -> Result<Self, TypeError> {
        let categories = match form.categories {
            Some(named) => category::parsed(named)?,
            None => category::derived(&form.states, &form.transitions),
        };
        Ok(Workflow {
            states: form.states,
            transitions: form.transitions,
            categories,
        })
    }
}

impl Workflow {
    /// States in order, each allowed to move to the next one only; the categories are derived from the chain.
    pub fn chain(states: &[&str]) -> Self {
        let states: Vec<String> = states.iter().map(|state| (*state).to_owned()).collect();
        let transitions: Vec<Transition> = states
            .windows(2)
            .map(|pair| Transition {
                from: pair[0].clone(),
                to: pair[1].clone(),
            })
            .collect();
        let categories = category::derived(&states, &transitions);
        Workflow {
            states,
            transitions,
            categories,
        }
    }

    pub fn with_transition(mut self, from: &str, to: &str) -> Self {
        self.transitions.push(Transition {
            from: from.to_owned(),
            to: to.to_owned(),
        });
        self
    }

    pub fn with_category(mut self, state: &str, category: StateCategory) -> Self {
        self.categories.insert(state.to_owned(), category);
        self
    }

    pub fn initial_state(&self) -> Option<&str> {
        self.states.first().map(String::as_str)
    }

    pub fn has_state(&self, state: &str) -> bool {
        self.states.iter().any(|known| known == state)
    }

    pub fn category_of(&self, state: &str) -> Option<StateCategory> {
        self.categories.get(state).copied()
    }

    pub fn allows(&self, from: &str, to: &str) -> bool {
        self.transitions
            .iter()
            .any(|transition| transition.from == from && transition.to == to)
    }

    /// States exist once each, every transition joins two of them, and each state has one category.
    pub fn check(&self) -> Result<(), TypeError> {
        if self.states.is_empty() {
            return Err(TypeError::WorkflowWithoutStates);
        }
        self.check_states_unique()?;
        self.transitions.iter().try_for_each(|transition| {
            self.check_known(&transition.from)?;
            self.check_known(&transition.to)
        })?;
        self.check_categories()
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

    fn check_categories(&self) -> Result<(), TypeError> {
        if let Some(state) = self
            .states
            .iter()
            .find(|state| !self.categories.contains_key(*state))
        {
            return Err(TypeError::StateWithoutCategory {
                state: state.clone(),
            });
        }
        self.categories
            .keys()
            .try_for_each(|state| self.check_known(state))
    }
}
