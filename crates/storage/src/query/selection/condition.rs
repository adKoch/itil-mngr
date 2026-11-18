//! The SQL of one condition or sort value: where a record keeps the value and how it compares.

use kernel::{
    BuiltinValue, Comparison, Literal, Operand, PlannedCondition, PlannedSort, PlannedTest,
};
use rusqlite::types::Value;

use crate::indexes::field_value_sql;
use crate::query::INSTANT_FUNCTION;

/// A piece of SQL and the values of its `?`, in order.
pub(super) struct Expression {
    pub(super) sql: String,
    pub(super) parameters: Vec<Value>,
}

impl Expression {
    pub(super) fn fixed(sql: &str) -> Self {
        let parameters = Vec::new();
        Expression {
            sql: sql.to_owned(),
            parameters,
        }
    }

    pub(super) fn of_sort(sort: &PlannedSort) -> Self {
        let value = Expression::of_operand(&sort.by);
        if sort.as_instant {
            return value.into_instant();
        }
        value
    }

    /// The group's conditions joined with `OR`, in brackets so the `AND` around it keeps them together.
    pub(super) fn any_of(group: &[PlannedCondition]) -> Self {
        let tests: Vec<Expression> = group.iter().map(Expression::of_condition).collect();
        let pieces: Vec<String> = tests.iter().map(|test| format!("({})", test.sql)).collect();
        let sql = format!("({})", pieces.join(" OR "));
        let parameters = tests.into_iter().flat_map(|test| test.parameters).collect();
        Expression { sql, parameters }
    }

    pub(super) fn of_condition(condition: &PlannedCondition) -> Self {
        let value = Expression::of_operand(&condition.operand);
        if condition.in_list {
            return value.list_test(condition);
        }
        let value = if condition.as_instant {
            value.into_instant()
        } else {
            value
        };
        value.value_test(&condition.test)
    }

    /// A field is read from the record's JSON `fields` by a path written in the SQL, as its index has it: SQLite
    /// matches a bound path to no index. The plan accepted the name, and `field_value_sql` escapes its quotes.
    fn of_operand(operand: &Operand) -> Self {
        match operand {
            Operand::Field(name) => Expression::fixed(&field_value_sql(name)),
            Operand::Builtin(value) => Expression::fixed(builtin_column(*value)),
            Operand::Created => Expression::fixed("created_at"),
            Operand::Updated => Expression::fixed("updated_at"),
        }
    }

    fn into_instant(self) -> Self {
        let sql = format!("{INSTANT_FUNCTION}({})", self.sql);
        Expression { sql, ..self }
    }

    fn value_test(self, test: &PlannedTest) -> Self {
        let value = &self.sql;
        let (sql, literal) = match test {
            PlannedTest::Empty => (format!("{value} IS NULL"), None),
            PlannedTest::Present => (format!("{value} IS NOT NULL"), None),
            PlannedTest::Compare {
                comparison,
                literal,
            } => (
                format!("{value} {} ?", operator(*comparison)),
                Some(literal),
            ),
        };
        self.replaced_by(sql, literal)
    }

    /// `Ne` on a list: no item is equal; any other comparison: some item compares.
    fn list_test(self, condition: &PlannedCondition) -> Self {
        let list = &self.sql;
        let items = format!("SELECT 1 FROM json_each({list}) WHERE {}", item(condition));
        let length = format!("coalesce(json_array_length({list}), 0)");
        let (sql, literal) = match &condition.test {
            PlannedTest::Empty => (format!("{length} = 0"), None),
            PlannedTest::Present => (format!("{length} > 0"), None),
            PlannedTest::Compare {
                comparison: Comparison::Ne,
                literal,
            } => (format!("NOT EXISTS ({items} = ?)"), Some(literal)),
            PlannedTest::Compare {
                comparison,
                literal,
            } => {
                let operator = operator(*comparison);
                (format!("EXISTS ({items} {operator} ?)"), Some(literal))
            }
        };
        self.replaced_by(sql, literal)
    }

    /// The test's SQL around this value, which keeps its parameters; the literal's `?` comes last.
    fn replaced_by(mut self, sql: String, literal: Option<&Literal>) -> Self {
        self.sql = sql;
        self.parameters.extend(literal.map(value_of));
        self
    }
}

/// An item of a list, as `json_each` names it.
fn item(condition: &PlannedCondition) -> String {
    match condition.as_instant {
        true => format!("{INSTANT_FUNCTION}(value)"),
        false => "value".to_owned(),
    }
}

/// The columns of schema 5 that hold the built-in values.
fn builtin_column(value: BuiltinValue) -> &'static str {
    match value {
        BuiltinValue::Scope => "scope",
        BuiltinValue::Assignee => "assignee",
        BuiltinValue::Group => "assignment_group",
        BuiltinValue::Due => "due",
    }
}

/// `Ne` also holds for a record without a value: `IS NOT` treats NULL as a value.
fn operator(comparison: Comparison) -> &'static str {
    match comparison {
        Comparison::Eq => "=",
        Comparison::Ne => "IS NOT",
        Comparison::Lt => "<",
        Comparison::Le => "<=",
        Comparison::Gt => ">",
        Comparison::Ge => ">=",
    }
}

/// JSON `true` and `false` are 1 and 0 in SQLite's JSON functions, so a bool binds as an integer.
fn value_of(literal: &Literal) -> Value {
    match literal {
        Literal::Text(text) => Value::Text(text.clone()),
        Literal::Integer(integer) => Value::Integer(*integer),
        Literal::Real(real) => Value::Real(*real),
        Literal::Bool(flag) => Value::Integer(i64::from(*flag)),
    }
}
