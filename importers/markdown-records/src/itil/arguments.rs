//! The arguments of `itil record create` for a planned record, and those too long to pass.

#[cfg(test)]
mod tests;

use super::SOURCE_TAG_PREFIX;
use crate::plan::PlannedRecord;

/// Every value from a file is joined to its option (`--title=<text>`) and the type follows `--`, so a text that
/// starts with `-` (a body opening with a list) is never read as an option.
pub(super) fn creation_arguments(record: &PlannedRecord) -> Vec<String> {
    let mut arguments = vec!["record".to_owned(), "create".to_owned()];
    arguments.push(format!("--title={}", record.title));
    if !record.description.is_empty() {
        arguments.push(format!("--description={}", record.description));
    }
    arguments.push(format!("--tag={SOURCE_TAG_PREFIX}{}", record.source_id));
    for value in &record.values {
        arguments.push(format!("--set={}={}", value.field, value.text));
    }
    arguments.extend(["--".to_owned(), record.type_key.clone()]);
    arguments
}

/// Linux holds one argument to 128 KiB with its closing zero byte (`MAX_ARG_STRLEN`); a longer one stops the
/// tool from starting.
const MAX_ARGUMENT_BYTES: usize = 128 * 1024 - 1;

/// One problem per argument too long to pass, naming the option it belongs to.
pub(super) fn oversized_arguments(arguments: &[String]) -> Vec<String> {
    arguments
        .iter()
        .filter(|argument| argument.len() > MAX_ARGUMENT_BYTES)
        .map(|argument| {
            format!(
                "{} is {} bytes; one itil argument holds at most {MAX_ARGUMENT_BYTES}",
                option_of(argument),
                argument.len()
            )
        })
        .collect()
}

/// `--description` of `--description=<text>`, `--set=impact` of `--set=impact=<text>`.
fn option_of(argument: &str) -> &str {
    let value_start = match argument.strip_prefix("--set=") {
        Some(setting) => setting.find('=').map(|end| end + "--set=".len()),
        None => argument.find('='),
    };
    &argument[..value_start.unwrap_or(argument.len())]
}
