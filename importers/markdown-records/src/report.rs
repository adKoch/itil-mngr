//! What happened to each file, printed as it happens: one line per file and link on stdout, problems on stderr.

use std::path::Path;

use crate::itil::Link;

#[derive(Debug, PartialEq, Eq)]
pub enum Outcome {
    Clean,
    /// At least one file or link was refused; the exit code is 1.
    WithProblems,
}

#[derive(Default)]
pub struct Report {
    has_problems: bool,
}

impl Report {
    pub fn created(&self, path: &Path, key: &str) {
        println!("{}: created {key}", path.display());
    }

    /// A front-matter line that is not valid YAML: the file is read, but the owner should know how (2026-10-12: 1a).
    pub fn loose_line(&self, path: &Path, line_number: usize) {
        println!(
            "{}: line {line_number} is not valid YAML, its value is the text after the first \": \"",
            path.display()
        );
    }

    pub fn moved(&self, path: &Path, key: &str, state: &str) {
        println!("{}: moved {key} to {state}", path.display());
    }

    pub fn already_imported(&self, path: &Path, key: &str) {
        println!("{}: already imported as {key}", path.display());
    }

    pub fn skipped(&self, path: &Path, reason: &str) {
        println!("{}: skipped, {reason}", path.display());
    }

    pub fn linked(&self, path: &Path, source_key: &str, link: &Link) {
        println!(
            "{}: linked {source_key} {} {}",
            path.display(),
            link.kind,
            link.target_key
        );
    }

    pub fn refused(&mut self, path: &Path, problems: &[String]) {
        self.has_problems = true;
        eprintln!("{}: refused", path.display());
        for problem in problems {
            eprintln!("  error: {problem}");
        }
    }

    pub fn outcome(&self) -> Outcome {
        if self.has_problems {
            Outcome::WithProblems
        } else {
            Outcome::Clean
        }
    }
}
