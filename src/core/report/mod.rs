//! What a run found, in the one form that every module reports in.

pub mod text;

use std::collections::BTreeMap;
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

/// The first line of a place.
#[derive(Clone, Debug, PartialEq)]
pub struct CodeLine {
    pub text: String,
    /// The part that belongs to the place, in bytes of `text`.
    pub marked: Range<usize>,
}

/// A piece of code in one of the theme's files.
#[derive(Clone, Debug, PartialEq)]
pub struct Place {
    /// Relative to the theme's root, with `/` between folders.
    pub path: String,
    pub start: Position,
    pub end: Position,
    pub code: CodeLine,
}

#[derive(Clone, Debug)]
pub struct Finding {
    /// The check's name, such as `UnknownFilter`.
    pub check: String,
    pub severity: Severity,
    pub message: String,
    pub hint: Option<String>,
    pub place: Place,
}

/// How much one of our checks could decide.
#[derive(Debug, PartialEq)]
pub struct Coverage {
    pub check: String,
    /// What the check looks at, such as `settings reads`.
    pub looks_at: String,
    pub checked: usize,
    /// How many it couldn't decide, for each reason.
    pub unchecked: BTreeMap<String, usize>,
    /// Code that can be the cause, though no finding says anything about it.
    pub unnoticed_code: Vec<Place>,
}

pub struct Report {
    findings: Vec<Finding>,
    files_checked: usize,
    coverage: Vec<Coverage>,
    /// Why the run isn't finished. A finished run has none.
    pub problems: Vec<String>,
}

impl Report {
    /// Sorts the findings, so the same theme always gives the same output.
    pub fn new(
        mut findings: Vec<Finding>,
        files_checked: usize,
        coverage: Vec<Coverage>,
        problems: Vec<String>,
    ) -> Report {
        findings.sort_by(|a, b| {
            let (at_a, at_b) = (&a.place, &b.place);
            let key_a = (&at_a.path, at_a.start, &a.check, at_a.end, &a.message);
            let key_b = (&at_b.path, at_b.start, &b.check, at_b.end, &b.message);
            key_a.cmp(&key_b)
        });
        Report {
            findings,
            files_checked,
            coverage,
            problems,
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
