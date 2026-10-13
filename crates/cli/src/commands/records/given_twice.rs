//! A name given to two options whose edits overlap: the later edit would silently undo the earlier one, so the
//! command refuses before the database is opened.

/// The names of `--set name=value`; an assignment without `=` is left to the value reader to refuse.
pub fn assigned_names(assignments: &[String]) -> Vec<&str> {
    assignments
        .iter()
        .filter_map(|assignment| assignment.split_once('=').map(|(name, _)| name))
        .collect()
}

/// One problem for each name of `second` that `first` holds too, naming the two options.
pub fn given_to_both(first: &[&str], second: &[&str], options: &str) -> Vec<String> {
    second
        .iter()
        .filter(|name| first.contains(name))
        .map(|name| format!("{name}: give either {options}, not both"))
        .collect()
}
