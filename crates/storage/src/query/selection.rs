//! Turns a query plan into the SQL after `FROM records`. Every value from the query is a bound parameter; the SQL
//! text holds only this module's words and column names.

mod condition;

use kernel::{PlannedSort, QueryPlan, TypeState};
use rusqlite::types::Value;

use crate::record_table::KEY_ORDER;
use condition::Expression;

/// `WHERE ... ORDER BY ... LIMIT ...` with its parameters in the order their `?` appear.
pub(super) struct Selection {
    pub(super) sql: String,
    pub(super) parameters: Vec<Value>,
}

pub(super) fn of(plan: &QueryPlan) -> Selection {
    let filter = filter(plan);
    let order = order(&plan.sort);
    let mut selection = Selection {
        sql: format!(
            "WHERE {} ORDER BY {}",
            filter.joined(" AND "),
            order.joined(", ")
        ),
        parameters: [filter.parameters, order.parameters].concat(),
    };
    if let Some(limit) = plan.limit {
        selection.sql.push_str(" LIMIT ?");
        selection.parameters.push(Value::Integer(limit.into()));
    }
    selection
}

/// Every part of the plan narrows the records, so the pieces are joined with `AND`; an `any_of` group is one piece.
fn filter(plan: &QueryPlan) -> Fragment {
    let mut filter = Fragment::default();
    filter.require_any_type(&plan.types);
    if let Some(states) = &plan.states {
        filter.require_any_state(states);
    }
    for condition in &plan.conditions {
        filter.push(Expression::of_condition(condition));
    }
    for group in &plan.any_of {
        filter.push(Expression::any_of(group));
    }
    plan.tags.iter().for_each(|tag| filter.require_tag(tag));
    if let Some(text) = &plan.title_contains {
        filter.require_title_text(text);
    }
    filter
}

/// Records without a value come last in both directions; key order breaks ties.
fn order(sort: &[PlannedSort]) -> Fragment {
    let mut order = Fragment::default();
    for by in sort {
        let value = Expression::of_sort(by);
        let direction = if by.descending { " DESC" } else { "" };
        let sql = format!("({}) IS NULL, {}{direction}", value.sql, value.sql);
        let parameters = [value.parameters.clone(), value.parameters].concat();
        order.push(Expression { sql, parameters });
    }
    order.push(Expression::fixed(KEY_ORDER));
    order
}

/// SQL pieces and the values their `?` stand for, in order.
#[derive(Default)]
struct Fragment {
    pieces: Vec<String>,
    parameters: Vec<Value>,
}

impl Fragment {
    fn push(&mut self, piece: Expression) {
        self.pieces.push(piece.sql);
        self.parameters.extend(piece.parameters);
    }

    /// No piece at all selects every record.
    fn joined(&self, separator: &str) -> String {
        if self.pieces.is_empty() {
            return "1".to_owned();
        }
        self.pieces.join(separator)
    }

    fn require_any_type(&mut self, types: &[String]) {
        if types.is_empty() {
            return;
        }
        let marks = vec!["?"; types.len()].join(", ");
        let parameters = types.iter().map(|key| Value::Text(key.clone())).collect();
        self.push(Expression {
            sql: format!("type IN ({marks})"),
            parameters,
        });
    }

    /// No state at all (no reached state has a category asked for) selects nothing.
    fn require_any_state(&mut self, states: &[TypeState]) {
        if states.is_empty() {
            return self.push(Expression::fixed("0"));
        }
        let rows = vec!["(?, ?)"; states.len()].join(", ");
        let pairs = states.iter().flat_map(|pair| [&pair.type_key, &pair.state]);
        self.push(Expression {
            sql: format!("(type, state) IN (VALUES {rows})"),
            parameters: pairs.map(|text| Value::Text(text.clone())).collect(),
        });
    }

    fn require_tag(&mut self, tag: &str) {
        self.push(Expression {
            sql: "EXISTS (SELECT 1 FROM json_each(records.tags) WHERE value = ?)".to_owned(),
            parameters: vec![Value::Text(tag.to_owned())],
        });
    }

    /// `LIKE` ignores case for ASCII letters; `%`, `_` and `\` in the text are matched as themselves.
    fn require_title_text(&mut self, title_text: &str) {
        let escaped = title_text
            .replace('\\', "\\\\")
            .replace('%', "\\%")
            .replace('_', "\\_");
        self.push(Expression {
            sql: "title LIKE ? ESCAPE '\\'".to_owned(),
            parameters: vec![Value::Text(format!("%{escaped}%"))],
        });
    }
}
