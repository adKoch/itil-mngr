//! The tool, reached only by running the `itil` binary with `--json` (`wiki/pages/cli/README.md`).

use std::collections::{BTreeMap, BTreeSet};
use std::io::ErrorKind;
use std::path::PathBuf;
use std::process::{Command, Output};

use anyhow::{Context, bail};
use serde::Deserialize;
use serde_json::Value;

use crate::plan::PlannedRecord;

#[cfg(test)]
mod tests;

/// The tag that marks a record as imported from the file with the id after it, so a second run finds it.
pub const SOURCE_TAG_PREFIX: &str = "markdown:";

pub struct Itil {
    binary: PathBuf,
    database: Option<PathBuf>,
}

/// How the tool answered a command it could run: exit code 0 or 1.
pub enum Reply {
    Accepted(Value),
    /// The tool's problems, one per line of its `--json` error.
    Refused(Vec<String>),
}

/// A link a record starts, by kind and the other record's key.
#[derive(PartialEq, Eq, PartialOrd, Ord)]
pub struct Link {
    pub kind: String,
    pub target_key: String,
}

impl Itil {
    pub fn new(binary: PathBuf, database: Option<PathBuf>) -> Self {
        Self { binary, database }
    }

    /// The key of every record imported before, by the id of the file it came from.
    pub fn imported_keys(&self) -> anyhow::Result<BTreeMap<String, String>> {
        let records: Vec<ListedRecord> = self.read(&["record", "list"])?;
        let marked = records.into_iter().flat_map(|record| {
            let key = record.key;
            record.tags.into_iter().filter_map(move |tag| {
                let source_id = tag.strip_prefix(SOURCE_TAG_PREFIX)?.to_owned();
                Some((source_id, key.clone()))
            })
        });
        Ok(marked.collect())
    }

    /// A value too long for one argument is refused before the tool is run, which would fail to start.
    pub fn create(&self, record: &PlannedRecord) -> anyhow::Result<Reply> {
        let arguments = creation_arguments(record);
        let oversized = oversized_arguments(&arguments);
        if !oversized.is_empty() {
            return Ok(Reply::Refused(oversized));
        }
        self.run(&arguments)
    }

    pub fn outgoing_links(&self, key: &str) -> anyhow::Result<BTreeSet<Link>> {
        let links: LinkList = self.read(&["link", "list", key])?;
        let outgoing = links.outgoing.into_iter().map(|link| Link {
            kind: link.kind,
            target_key: link.key,
        });
        Ok(outgoing.collect())
    }

    pub fn add_link(&self, source_key: &str, link: &Link) -> anyhow::Result<Reply> {
        self.run(&[
            "link",
            "add",
            "--",
            source_key,
            &link.kind,
            &link.target_key,
        ])
    }

    /// A command that must succeed: a refusal ends the import.
    fn read<T: for<'de> Deserialize<'de>>(&self, arguments: &[&str]) -> anyhow::Result<T> {
        match self.run(arguments)? {
            Reply::Accepted(json) => Ok(serde_json::from_value(json)?),
            Reply::Refused(problems) => {
                bail!("itil {}: {}", arguments.join(" "), problems.join("; "))
            }
        }
    }

    fn run<S: AsRef<str>>(&self, arguments: &[S]) -> anyhow::Result<Reply> {
        let mut command = Command::new(&self.binary);
        command.arg("--json");
        if let Some(database) = &self.database {
            command.arg("--db").arg(database);
        }
        command.args(arguments.iter().map(AsRef::as_ref));
        match command.output() {
            Ok(output) => reply(&output),
            Err(error) if error.kind() == ErrorKind::ArgumentListTooLong => {
                Ok(Reply::Refused(vec![format!(
                    "the values together are too long for one itil command ({error})"
                )]))
            }
            Err(error) => Err(error).context(format!("cannot run {}", self.binary.display())),
        }
    }
}

/// Linux holds one argument to 128 KiB with its closing zero byte (`MAX_ARG_STRLEN`); a longer one stops the
/// tool from starting.
const MAX_ARGUMENT_BYTES: usize = 128 * 1024 - 1;

/// One problem per argument too long to pass, naming the option it belongs to.
fn oversized_arguments(arguments: &[String]) -> Vec<String> {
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

/// Every value from a file is joined to its option (`--title=<text>`) and the type follows `--`, so a text that
/// starts with `-` (a body opening with a list) is never read as an option.
fn creation_arguments(record: &PlannedRecord) -> Vec<String> {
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

/// Exit code 0 is an answer on stdout, 1 a refusal on stderr; anything else (2 is a usage error) is a fault of
/// the importer or the binary, not of a file.
fn reply(output: &Output) -> anyhow::Result<Reply> {
    match output.status.code() {
        Some(0) => Ok(Reply::Accepted(serde_json::from_slice(&output.stdout)?)),
        Some(1) => Ok(Reply::Refused(refusal_problems(&output.stderr)?)),
        _ => bail!(
            "itil failed ({}): {}",
            output.status,
            String::from_utf8_lossy(&output.stderr).trim()
        ),
    }
}

fn refusal_problems(stderr: &[u8]) -> anyhow::Result<Vec<String>> {
    let refusal: Refusal = serde_json::from_slice(stderr).with_context(|| {
        format!(
            "unreadable itil error: {}",
            String::from_utf8_lossy(stderr).trim()
        )
    })?;
    Ok(refusal.problems)
}

#[derive(Deserialize)]
struct Refusal {
    problems: Vec<String>,
}

#[derive(Deserialize)]
struct ListedRecord {
    key: String,
    tags: Vec<String>,
}

#[derive(Deserialize)]
struct LinkList {
    outgoing: Vec<ListedLink>,
}

#[derive(Deserialize)]
struct ListedLink {
    kind: String,
    key: String,
}
