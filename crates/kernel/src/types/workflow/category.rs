//! State categories (REQ-002 §2.4): what a state means across types, whatever its name.

use std::collections::BTreeMap;
use std::fmt;

use serde::{Deserialize, Serialize};

use super::Transition;
use crate::types::TypeError;

/// The meaning of a workflow state, shared by every type.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum StateCategory {
    New,
    Active,
    Waiting,
    Done,
    Cancelled,
}

impl StateCategory {
    pub const ALL: [StateCategory; 5] = [
        StateCategory::New,
        StateCategory::Active,
        StateCategory::Waiting,
        StateCategory::Done,
        StateCategory::Cancelled,
    ];

    pub fn name(self) -> &'static str {
        match self {
            StateCategory::New => "new",
            StateCategory::Active => "active",
            StateCategory::Waiting => "waiting",
            StateCategory::Done => "done",
            StateCategory::Cancelled => "cancelled",
        }
    }

    /// The category a name stands for; `None` for an unknown name.
    pub fn parse(name: &str) -> Option<StateCategory> {
        StateCategory::ALL
            .into_iter()
            .find(|category| category.name() == name)
    }
}

impl fmt::Display for StateCategory {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.name())
    }
}

/// The categories of a workflow that gives none (a type stored by 0.1): the first state is new, a state named
/// `cancelled` (or `canceled`) is cancelled, a state with no way out is done, and every other state is active.
pub fn derived(states: &[String], transitions: &[Transition]) -> BTreeMap<String, StateCategory> {
    let category = |(position, state): (usize, &String)| {
        let leaves = transitions
            .iter()
            .any(|transition| &transition.from == state);
        let derived = if position == 0 {
            StateCategory::New
        } else if state == "cancelled" || state == "canceled" {
            StateCategory::Cancelled
        } else if leaves {
            StateCategory::Active
        } else {
            StateCategory::Done
        };
        (state.clone(), derived)
    };
    states.iter().enumerate().map(category).collect()
}

/// Category names as a type file gives them; an unknown name is refused naming its state.
pub fn parsed(
    named: BTreeMap<String, String>,
) -> Result<BTreeMap<String, StateCategory>, TypeError> {
    named
        .into_iter()
        .map(|(state, name)| match StateCategory::parse(&name) {
            Some(category) => Ok((state, category)),
            None => Err(TypeError::UnknownCategory {
                state,
                category: name,
            }),
        })
        .collect()
}
