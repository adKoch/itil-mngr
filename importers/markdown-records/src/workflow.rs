//! A type's workflow as `itil type show` prints it, and the moves that bring a record from one state to another.

#[cfg(test)]
mod tests;

use std::collections::{BTreeMap, VecDeque};

use serde::Deserialize;

#[derive(Deserialize)]
pub struct Workflow {
    pub states: Vec<String>,
    pub transitions: Vec<Transition>,
}

#[derive(Deserialize)]
pub struct Transition {
    pub from: String,
    pub to: String,
}

impl Workflow {
    /// The states a record passes through, the target last, by the fewest moves; empty when it is there already.
    /// `None` when no chain of transitions leads from `from` to `to`.
    pub fn steps(&self, from: &str, to: &str) -> Option<Vec<String>> {
        let came_from = self.reached_from(from);
        let mut steps = Vec::new();
        let mut state = to;
        while state != from {
            steps.push(state.to_owned());
            state = came_from.get(state)?;
        }
        steps.reverse();
        Some(steps)
    }

    pub fn has_state(&self, state: &str) -> bool {
        self.states.iter().any(|known| known == state)
    }

    /// Breadth first from `from`: every reachable state with the state it is first reached from.
    fn reached_from<'a>(&'a self, from: &'a str) -> BTreeMap<&'a str, &'a str> {
        let mut came_from = BTreeMap::new();
        let mut queue = VecDeque::from([from]);
        while let Some(state) = queue.pop_front() {
            for transition in self
                .transitions
                .iter()
                .filter(|transition| transition.from == state)
            {
                let next = transition.to.as_str();
                if next != from && !came_from.contains_key(next) {
                    came_from.insert(next, state);
                    queue.push_back(next);
                }
            }
        }
        came_from
    }
}
