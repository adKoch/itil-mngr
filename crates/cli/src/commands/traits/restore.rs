//! `trait restore`: undoes the last removal of a trait; the impact first, the restore only with `--yes`.

use serde_json::{Value, json};
use storage::RestoreImpact;

use crate::context::Context;
use crate::failure::Failure;
use crate::report::Report;

use super::removal::{describe_rule, list_or_none};

pub fn show_impact(context: &Context, key: &str) -> Result<(), Failure> {
    let impact = context.open_database()?.database.plan_trait_restore(key)?;
    context.print(&RestoreReport::planned(impact))
}

pub fn restore(context: &Context, key: &str) -> Result<(), Failure> {
    let mut opened = context.open_database()?;
    let impact = opened.database.restore_trait(key, &context.now())?;
    context.print(&RestoreReport::done(impact))
}

struct RestoreReport {
    impact: RestoreImpact,
    restored: bool,
}

impl RestoreReport {
    fn planned(impact: RestoreImpact) -> Self {
        Self {
            impact,
            restored: false,
        }
    }

    fn done(impact: RestoreImpact) -> Self {
        Self {
            impact,
            restored: true,
        }
    }

    fn impact_lines(&self) -> Vec<String> {
        let plan = &self.impact.plan;
        let mut lines = vec![
            format!(
                "types to use \"{}\" again: {}",
                plan.trait_key,
                list_or_none(&plan.types)
            ),
            format!("fields restored: {}", list_or_none(&plan.cleared_fields)),
        ];
        lines.extend(plan.rules.iter().map(describe_rule));
        lines.push(format!(
            "records getting values back: {}",
            list_or_none(&self.impact.records_getting_values)
        ));
        lines
    }

    fn verdict(&self) -> String {
        let key = &self.impact.plan.trait_key;
        if self.restored {
            format!("restored trait \"{key}\"")
        } else {
            format!("nothing changed; run `itil trait restore {key} --yes` to restore it")
        }
    }
}

impl Report for RestoreReport {
    fn human(&self) -> String {
        let mut lines = self.impact_lines();
        lines.push(self.verdict());
        lines.join("\n")
    }

    fn json(&self) -> Value {
        let plan = &self.impact.plan;
        json!({
            "trait": plan.trait_key,
            "restored": self.restored,
            "types": plan.types,
            "restored_fields": plan.cleared_fields,
            "rules": plan.rules,
            "records_getting_values": self.impact.records_getting_values,
        })
    }
}
