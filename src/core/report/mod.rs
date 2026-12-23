//! What a run found, in the one form that every module reports in.

pub mod text;

use std::ops::Range;

/// From most to least serious, so `Error < Warning`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, clap::ValueEnum)]
pub enum Severity {
    Error,
    Warning,
    Info,
}

/// A place in a file as VS Code shows it: lines and columns count from 1, and
/// columns count UTF-16 units, so `é` is one column wide and most emoji two.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Position {
    pub line: usize,
    pub column: usize,
}

/// The first line a finding points at.
#[derive(Clone, Debug, PartialEq)]
pub struct CodeLine {
    pub text: String,
    /// The part the finding is about, in bytes of `text`.
    pub marked: Range<usize>,
}

#[derive(Clone, Debug)]
pub struct Finding {
    /// The check's name, such as `UnknownFilter`.
    pub check: String,
    pub severity: Severity,
    pub message: String,
    pub hint: Option<String>,
    /// Relative to the theme's root, with `/` between folders.
    pub path: String,
    pub start: Position,
    pub end: Position,
    pub code: CodeLine,
}

pub struct Report {
    findings: Vec<Finding>,
    files_checked: usize,
}

impl Report {
    /// Sorts the findings, so the same theme always gives the same output.
    pub fn new(mut findings: Vec<Finding>, files_checked: usize) -> Report {
        findings.sort_by(|a, b| {
            let key_a = (&a.path, a.start, &a.check, a.end, &a.message);
            let key_b = (&b.path, b.start, &b.check, b.end, &b.message);
            key_a.cmp(&key_b)
        });
        Report {
            findings,
            files_checked,
        }
    }

    /// Whether any finding is at least as serious as `level`.
    pub fn reaches(&self, level: Severity) -> bool {
        self.findings
            .iter()
            .any(|finding| finding.severity <= level)
    }

    fn count(&self, severity: Severity) -> usize {
        self.findings
            .iter()
            .filter(|finding| finding.severity == severity)
            .count()
    }
}
