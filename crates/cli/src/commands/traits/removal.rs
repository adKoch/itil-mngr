//! `trait remove`: the impact first, the removal only with `--yes`.

use kernel::RequiredOnRule;
use serde_json::{Value, json};
use storage::{RecordsHolding, RemovalImpact};

use crate::context::Context;
use crate::failure::Failure;
use crate::report::Report;

pub fn show_impact(context: &Context, key: &str) -> Result<(), Failure> {
    let impact = context.open_database()?.database.plan_trait_removal(key)?;
    context.print(&RemovalReport::planned(impact))
}

pub fn remove(context: &Context, key: &str) -> Result<(), Failure> {
    let mut opened = context.open_database()?;
    let impact = opened.database.remove_trait(key, &context.now())?;
    context.print(&RemovalReport::done(impact))
}

struct RemovalReport {
    impact: RemovalImpact,
    removed: bool,
}

impl RemovalReport {
    fn planned(impact: RemovalImpact) -> Self {
        Self {
            impact,
            removed: false,
        }
    }

    fn done(impact: RemovalImpact) -> Self {
        Self {
            impact,
            removed: true,
        }
    }

    fn impact_lines(&self) -> Vec<String> {
        let plan = &self.impact.plan;
        let mut lines = vec![
            format!(
                "types using \"{}\": {}",
                plan.trait_key,
                list_or_none(&plan.types)
            ),
            format!("fields cleared: {}", list_or_none(&plan.cleared_fields)),
        ];
        lines.extend(self.rule_lines());
        lines.extend(self.holding_lines());
        lines
    }

    fn rule_lines(&self) -> Vec<String> {
        let describe = |rule: &RequiredOnRule| {
            format!(
                "required_on rule: {} in state {} names {}",
                rule.type_key,
                rule.state,
                rule.fields.join(", ")
            )
        };
        self.impact.plan.rules.iter().map(describe).collect()
    }

    fn holding_lines(&self) -> Vec<String> {
        let describe = |holding: &RecordsHolding| {
            format!(
                "records of {} holding values: {}",
                holding.type_key, holding.records
            )
        };
        let holdings = &self.impact.records_holding_values;
        holdings.iter().map(describe).collect()
    }

    fn verdict(&self) -> String {
        let key = &self.impact.plan.trait_key;
        if self.removed {
            format!("removed trait \"{key}\"")
        } else {
            format!("nothing changed; run `itil trait remove {key} --yes` to remove it")
        }
    }
}

fn list_or_none(items: &[String]) -> String {
    if items.is_empty() {
        "none".to_owned()
    } else {
        items.join(", ")
    }
}

impl Report for RemovalReport {
    fn human(&self) -> String {
        let mut lines = self.impact_lines();
        lines.push(self.verdict());
        lines.join("\n")
    }

    fn json(&self) -> Value {
        let plan = &self.impact.plan;
        let holding: Vec<Value> = self
            .impact
            .records_holding_values
            .iter()
            .map(|each| json!({ "type": each.type_key, "records": each.records }))
            .collect();
        json!({
            "trait": plan.trait_key,
            "removed": self.removed,
            "types": plan.types,
            "cleared_fields": plan.cleared_fields,
            "rules": plan.rules,
            "records_holding_values": holding,
        })
    }
}
