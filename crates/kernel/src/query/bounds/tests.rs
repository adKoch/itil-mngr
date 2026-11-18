use crate::fixtures::catalog_with_change;

use super::super::{Condition, Operand, Query, QueryError, Test};
use super::{MAX_CONDITIONS, MAX_ITEMS, MAX_SORT_KEYS};

fn present(count: usize) -> Vec<Condition> {
    let condition = Condition {
        on: Operand::Created,
        test: Test::Present,
    };
    vec![condition; count]
}

fn planned(query: Query) -> Result<(), QueryError> {
    let (library, catalog) = catalog_with_change();
    query.plan(&catalog, &library).map(drop)
}

#[test]
fn any_of_alternatives_count_with_the_conditions() {
    let at_bound = Query {
        conditions: present(MAX_CONDITIONS / 2),
        any_of: vec![present(MAX_CONDITIONS / 2)],
        ..Query::new()
    };
    let over = Query::new().with_any(present(MAX_CONDITIONS + 1));

    assert_eq!(planned(at_bound), Ok(()));
    assert_eq!(
        planned(over),
        Err(QueryError::TooLarge {
            part: "conditions",
            most: MAX_CONDITIONS
        })
    );
}

#[test]
fn too_many_tags_or_sort_keys_are_refused_naming_the_part() {
    let tags = Query {
        tags: vec!["prod".to_owned(); MAX_ITEMS + 1],
        ..Query::new()
    };
    let sort = Query {
        sort: vec![Query::new().sorted_by(Operand::Created).sort[0].clone(); MAX_SORT_KEYS + 1],
        ..Query::new()
    };

    let tags_error = planned(tags).unwrap_err().to_string();
    let sort_error = planned(sort).unwrap_err().to_string();

    assert_eq!(tags_error, "a query holds at most 100 tags");
    assert_eq!(sort_error, "a query holds at most 10 sort keys");
}

#[test]
fn a_title_text_over_its_bound_is_refused() {
    let query = Query::new().title_containing(&"a".repeat(1001));

    let error = planned(query).unwrap_err();

    assert!(
        matches!(
            error,
            QueryError::TooLarge {
                part: "title characters",
                ..
            }
        ),
        "{error}"
    );
}
