//! A new record moved to the state its file's status translates to, one transition at a time, so each move is in
//! its history (owner, 2026-10-12: 3a). A record imported before is not moved: a changed file is not re-imported.

use std::collections::BTreeMap;
use std::path::Path;

use crate::itil::{Itil, Reply};
use crate::plan::Status;
use crate::report::Report;
use crate::workflow::Workflow;

/// A record just created, still in its type's first state.
pub struct NewRecord<'a> {
    pub path: &'a Path,
    pub key: &'a str,
    pub type_key: &'a str,
    pub state: &'a str,
}

pub struct StateMoves<'a> {
    itil: &'a Itil,
    /// Each type's workflow, asked for once per run.
    workflows: BTreeMap<String, Workflow>,
}

impl<'a> StateMoves<'a> {
    pub fn new(itil: &'a Itil) -> Self {
        Self {
            itil,
            workflows: BTreeMap::new(),
        }
    }

    /// A status without a state, or a state the workflow cannot reach, is refused and the record is not moved.
    pub fn move_to_status(
        &mut self,
        record: &NewRecord,
        status: &Status,
        report: &mut Report,
    ) -> anyhow::Result<()> {
        match self.steps(record, status)? {
            Ok(steps) => self.take_steps(record, &steps, report),
            Err(problem) => {
                report.refused(record.path, &[problem, stays(record.key, record.state)]);
                Ok(())
            }
        }
    }

    /// The states to move through, or why the status gives none.
    fn steps(
        &mut self,
        record: &NewRecord,
        status: &Status,
    ) -> anyhow::Result<Result<Vec<String>, String>> {
        let value = &status.value;
        let Some(state) = &status.state else {
            return Ok(Err(format!(
                "status {value:?}: the mapping names no state for it"
            )));
        };
        let type_key = record.type_key;
        let workflow = self.workflow(type_key)?;
        if !workflow.has_state(state) {
            return Ok(Err(format!(
                "status {value:?}: the {type_key} workflow has no state {state}"
            )));
        }
        let from = record.state;
        let steps = workflow.steps(from, state);
        Ok(steps.ok_or_else(|| {
            format!("status {value:?}: the {type_key} workflow cannot reach {state} from {from}")
        }))
    }

    fn workflow(&mut self, type_key: &str) -> anyhow::Result<&Workflow> {
        if !self.workflows.contains_key(type_key) {
            let workflow = self.itil.workflow(type_key)?;
            self.workflows.insert(type_key.to_owned(), workflow);
        }
        Ok(&self.workflows[type_key])
    }

    /// A move the tool refuses (a field a state requires is missing) stops the record where it is.
    fn take_steps(
        &self,
        record: &NewRecord,
        steps: &[String],
        report: &mut Report,
    ) -> anyhow::Result<()> {
        let mut state = record.state;
        for step in steps {
            match self.itil.move_record(record.key, step)? {
                Reply::Accepted(_) => report.moved(record.path, record.key, step),
                Reply::Refused(mut problems) => {
                    problems.push(stays(record.key, state));
                    report.refused(record.path, &problems);
                    return Ok(());
                }
            }
            state = step;
        }
        Ok(())
    }
}

fn stays(key: &str, state: &str) -> String {
    format!("{key} stays in {state}")
}
