//! How large a query may be. A query from a saved view is read from a file, not from options with their own
//! bounds, so the kernel refuses a query too large to run: SQLite fails on an expression deeper than 1,000 terms
//! and on more than 32,766 bound values (TSK-038 review).

use super::{Query, QueryError};

/// The most conditions a query holds, each `any_of` alternative counted; `record list` allows 50 `--where`.
const MAX_CONDITIONS: usize = 100;
/// The most items in each of `types`, `states`, `categories` and `tags`.
const MAX_ITEMS: usize = 100;
/// The most sort keys; `record list` allows as many `--sort`.
const MAX_SORT_KEYS: usize = 10;
/// The longest `title_contains`, in characters; `record list` allows as long a `--text`.
const MAX_TITLE_TEXT: usize = 1000;

/// The first part over its bound, named with the bound.
pub(super) fn check_bounds(query: &Query) -> Result<(), QueryError> {
    let alternatives: usize = query.any_of.iter().map(Vec::len).sum();
    let counts = [
        (
            "conditions",
            query.conditions.len() + alternatives,
            MAX_CONDITIONS,
        ),
        ("types", query.types.len(), MAX_ITEMS),
        ("states", query.states.len(), MAX_ITEMS),
        ("categories", query.categories.len(), MAX_ITEMS),
        ("tags", query.tags.len(), MAX_ITEMS),
        ("sort keys", query.sort.len(), MAX_SORT_KEYS),
        ("title characters", title_length(query), MAX_TITLE_TEXT),
    ];
    match counts.into_iter().find(|(_, given, most)| given > most) {
        Some((part, _, most)) => Err(QueryError::TooLarge { part, most }),
        None => Ok(()),
    }
}

fn title_length(query: &Query) -> usize {
    let text = query.title_contains.as_deref().unwrap_or_default();
    text.chars().count()
}

#[cfg(test)]
mod tests;
