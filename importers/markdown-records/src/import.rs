//! One import run: every Markdown file of the folder becomes a record, then the references between them links.
//!
//! Records come first so that a file may refer to one read after it. A record imported before is found by its
//! source tag and left as it is; its missing links are still added, so a run after a refusal completes them.

mod files;
mod states;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use anyhow::Context;
use serde_json::Value;

use crate::document::Document;
use crate::itil::{Itil, Link, Reply};
use crate::mapping::Mapping;
use crate::plan::{Plan, PlannedRecord, Reference, plan};
use crate::report::{Outcome, Report};
use states::{NewRecord, StateMoves};

pub fn import_folder(folder: &Path, mapping: &Mapping, itil: &Itil) -> anyhow::Result<Outcome> {
    let mut run = ImportRun {
        mapping,
        itil,
        keys: itil.imported_keys()?,
        files_by_id: BTreeMap::new(),
        records: Vec::new(),
        report: Report::default(),
        state_moves: StateMoves::new(itil),
    };
    for path in files::markdown_files(folder)? {
        run.import_file(path)?;
    }
    run.link_records()?;
    Ok(run.report.outcome())
}

struct ImportRun<'a> {
    mapping: &'a Mapping,
    itil: &'a Itil,
    /// The record key of every imported file, by the file's id.
    keys: BTreeMap<String, String>,
    /// The file each id was read from in this run, to refuse an id two files give.
    files_by_id: BTreeMap<String, PathBuf>,
    records: Vec<RecordFile>,
    report: Report,
    state_moves: StateMoves<'a>,
}

/// A file whose record exists, with the links it should start.
struct RecordFile {
    path: PathBuf,
    key: String,
    references: Vec<Reference>,
}

impl ImportRun<'_> {
    fn import_file(&mut self, path: PathBuf) -> anyhow::Result<()> {
        match read_document(&path) {
            Ok(Some(document)) => {
                for line_number in &document.loose_lines {
                    self.report.loose_line(&path, *line_number);
                }
                return self.import_document(path, &document);
            }
            Ok(None) => self.report.skipped(&path, "no front matter"),
            Err(problem) => self.report.refused(&path, &[problem]),
        }
        Ok(())
    }

    fn import_document(&mut self, path: PathBuf, document: &Document) -> anyhow::Result<()> {
        match plan(document, self.mapping) {
            Ok(Plan::Record(record)) => return self.import_record(path, record),
            Ok(Plan::Skipped(reason)) => self.report.skipped(&path, &reason),
            Err(problems) => self.report.refused(&path, &problems),
        }
        Ok(())
    }

    fn import_record(&mut self, path: PathBuf, record: PlannedRecord) -> anyhow::Result<()> {
        if let Some(first) = self.files_by_id.get(&record.source_id) {
            let problem = format!("the id {} is also in {}", record.source_id, first.display());
            self.report.refused(&path, &[problem]);
            return Ok(());
        }
        self.files_by_id
            .insert(record.source_id.clone(), path.clone());
        match self.keys.get(&record.source_id) {
            Some(key) => {
                self.report.already_imported(&path, key);
                self.remember(path, key.clone(), record);
                Ok(())
            }
            None => self.create(path, record),
        }
    }

    fn create(&mut self, path: PathBuf, record: PlannedRecord) -> anyhow::Result<()> {
        match self.itil.create(&record)? {
            Reply::Accepted(answer) => self.created(path, record, &answer),
            Reply::Refused(problems) => {
                self.report.refused(&path, &problems);
                Ok(())
            }
        }
    }

    fn created(
        &mut self,
        path: PathBuf,
        record: PlannedRecord,
        answer: &Value,
    ) -> anyhow::Result<()> {
        let key = answer["key"]
            .as_str()
            .context("itil record create printed no key")?
            .to_owned();
        self.report.created(&path, &key);
        self.keys.insert(record.source_id.clone(), key.clone());
        if let Some(status) = &record.status {
            let state = answer["record"]["state"]
                .as_str()
                .context("itil record create printed no state")?;
            let new_record = NewRecord {
                path: &path,
                key: &key,
                type_key: &record.type_key,
                state,
            };
            self.state_moves
                .move_to_status(&new_record, status, &mut self.report)?;
        }
        self.remember(path, key, record);
        Ok(())
    }

    fn remember(&mut self, path: PathBuf, key: String, record: PlannedRecord) {
        let references = record.references;
        self.records.push(RecordFile {
            path,
            key,
            references,
        });
    }

    fn link_records(&mut self) -> anyhow::Result<()> {
        let records = std::mem::take(&mut self.records);
        for record in records
            .iter()
            .filter(|record| !record.references.is_empty())
        {
            self.link_record(record)?;
        }
        Ok(())
    }

    /// Adds the links the record does not start yet; an id no imported file has is refused.
    fn link_record(&mut self, record: &RecordFile) -> anyhow::Result<()> {
        let existing = self.itil.outgoing_links(&record.key)?;
        for reference in &record.references {
            let Some(link) = self.link_for(reference) else {
                let problem = format!(
                    "{} {}: no imported file has this id",
                    reference.kind, reference.target_id
                );
                self.report.refused(&record.path, &[problem]);
                continue;
            };
            if !existing.contains(&link) {
                self.add_link(record, &link)?;
            }
        }
        Ok(())
    }

    fn link_for(&self, reference: &Reference) -> Option<Link> {
        let target_key = self.keys.get(&reference.target_id)?;
        Some(Link {
            kind: reference.kind.clone(),
            target_key: target_key.clone(),
        })
    }

    fn add_link(&mut self, record: &RecordFile, link: &Link) -> anyhow::Result<()> {
        match self.itil.add_link(&record.key, link)? {
            Reply::Accepted(_) => self.report.linked(&record.path, &record.key, link),
            Reply::Refused(problems) => self.report.refused(&record.path, &problems),
        }
        Ok(())
    }
}

/// A file that cannot be read or parsed is refused like one the tool refuses; the other files still go in.
fn read_document(path: &Path) -> Result<Option<Document>, String> {
    let text =
        std::fs::read_to_string(path).map_err(|error| format!("cannot read the file: {error}"))?;
    Document::parse(&text)
}
