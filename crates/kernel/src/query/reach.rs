//! Checks a query against the types it reaches and turns it into a `QueryPlan`.

use crate::builtin::BuiltinValue;
use crate::field::{FieldDefinition, FieldKind};
use crate::traits::TraitLibrary;
use crate::types::{RecordType, TypeCatalog};

use super::plan::{PlannedCondition, PlannedSort, QueryPlan, TypeState};
use super::test_plan::{planned_test, value_kind};
use super::{Condition, Operand, Query, QueryError, Sort};

pub(super) fn plan(
    query: &Query,
    catalog: &TypeCatalog,
    library: &TraitLibrary,
) -> Result<QueryPlan, QueryError> {
    let reach = Reach::of(query, catalog, library)?;
    let any_of = query.any_of.iter().map(|group| reach.alternatives(group));
    let sort = query.sort.iter().map(|sort| reach.sort(sort));
    Ok(QueryPlan {
        types: query.types.clone(),
        states: reach.states(query)?,
        conditions: reach.conditions(&query.conditions)?,
        any_of: any_of.collect::<Result<_, _>>()?,
        tags: query.tags.clone(),
        title_contains: query.title_contains.clone(),
        sort: sort.collect::<Result<_, _>>()?,
        limit: query.limit,
    })
}

/// The types a query reaches, each with its fields.
struct Reach<'c> {
    types: Vec<ReachedType<'c>>,
}

struct ReachedType<'c> {
    record_type: &'c RecordType,
    fields: Vec<FieldDefinition>,
}

impl<'c> Reach<'c> {
    /// The types the query names, or every type when it names none.
    fn of(
        query: &Query,
        catalog: &'c TypeCatalog,
        library: &TraitLibrary,
    ) -> Result<Self, QueryError> {
        let named: Vec<&RecordType> = if query.types.is_empty() {
            catalog.types().iter().collect()
        } else {
            let known = query.types.iter().map(|key| known_type(catalog, key));
            known.collect::<Result<_, _>>()?
        };
        let reached = named.into_iter().map(|record_type| {
            let fields = record_type.fields(library)?;
            Ok(ReachedType {
                record_type,
                fields,
            })
        });
        let types = reached.collect::<Result<_, QueryError>>()?;
        Ok(Reach { types })
    }

    fn states(&self, query: &Query) -> Result<Option<Vec<TypeState>>, QueryError> {
        if query.states.is_empty() && query.categories.is_empty() {
            return Ok(None);
        }
        if let Some(unknown) = query.states.iter().find(|state| !self.has_state(state)) {
            return Err(QueryError::UnknownState(unknown.clone()));
        }
        let matching = self
            .types
            .iter()
            .flat_map(|reached| matching_states(reached.record_type, query));
        Ok(Some(matching.collect()))
    }

    fn has_state(&self, state: &str) -> bool {
        let has = |reached: &ReachedType| reached.record_type.workflow.has_state(state);
        self.types.iter().any(has)
    }

    fn conditions(&self, conditions: &[Condition]) -> Result<Vec<PlannedCondition>, QueryError> {
        let planned = conditions.iter().map(|condition| self.condition(condition));
        planned.collect()
    }

    fn alternatives(&self, group: &[Condition]) -> Result<Vec<PlannedCondition>, QueryError> {
        if group.is_empty() {
            return Err(QueryError::EmptyAnyOf);
        }
        self.conditions(group)
    }

    fn condition(&self, condition: &Condition) -> Result<PlannedCondition, QueryError> {
        let kind = self.kind_of(&condition.on)?;
        let test = planned_test(&condition.on, &kind, &condition.test)?;
        Ok(PlannedCondition {
            operand: condition.on.clone(),
            as_instant: value_kind(&kind) == &FieldKind::Datetime,
            in_list: matches!(kind, FieldKind::List(_)),
            test,
        })
    }

    fn sort(&self, sort: &Sort) -> Result<PlannedSort, QueryError> {
        let kind = self.kind_of(&sort.by)?;
        if let FieldKind::List(_) = kind {
            let operand = sort.by.name().to_owned();
            return Err(QueryError::NotSortable { operand, kind });
        }
        Ok(PlannedSort {
            by: sort.by.clone(),
            as_instant: kind == FieldKind::Datetime,
            descending: sort.descending,
        })
    }

    fn kind_of(&self, operand: &Operand) -> Result<FieldKind, QueryError> {
        match operand {
            Operand::Field(name) => self.field_kind(name),
            Operand::Builtin(BuiltinValue::Due) | Operand::Created | Operand::Updated => {
                Ok(FieldKind::Datetime)
            }
            Operand::Builtin(_) => Ok(FieldKind::Text),
        }
    }

    /// Field names are unique across traits and types (ADR-005), so every reached type that has the field gives
    /// it the same kind.
    fn field_kind(&self, name: &str) -> Result<FieldKind, QueryError> {
        self.types
            .iter()
            .flat_map(|reached| &reached.fields)
            .find(|field| field.name == name)
            .map(|field| field.kind.clone())
            .ok_or_else(|| QueryError::UnknownField(name.to_owned()))
    }
}

fn known_type<'c>(catalog: &'c TypeCatalog, key: &str) -> Result<&'c RecordType, QueryError> {
    catalog
        .get(key)
        .ok_or_else(|| QueryError::UnknownType(key.to_owned()))
}

/// The type's states that are among the query's states (if it names any) and in its categories (if it names any).
fn matching_states<'q>(
    record_type: &'q RecordType,
    query: &'q Query,
) -> impl Iterator<Item = TypeState> + 'q {
    let workflow = &record_type.workflow;
    let named = |state: &&String| query.states.is_empty() || query.states.contains(state);
    let in_category = |state: &&String| {
        let category = workflow.category_of(state);
        query.categories.is_empty()
            || category.is_some_and(|category| query.categories.contains(&category))
    };
    let pair = |state: &String| TypeState {
        type_key: record_type.key.clone(),
        state: state.clone(),
    };
    workflow
        .states
        .iter()
        .filter(named)
        .filter(in_category)
        .map(pair)
}
