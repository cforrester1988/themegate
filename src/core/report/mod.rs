//! What a run found, in the one form that every module reports in.

pub mod fingerprint;
mod github;
mod json;
pub mod problem;
mod text;

use std::collections::BTreeMap;
use std::env;
use std::io::{self, IsTerminal};
use std::ops::Range;
use std::path::PathBuf;

use crate::core::report::problem::Problem;

#[derive(Clone, Copy, Debug, PartialEq, Eq, clap::ValueEnum)]
pub enum Format {
    /// For people
    Text,
    /// One JSON object, for scripts and coding agents
    Json,
    /// Annotations for a GitHub Actions workflow
    Github,
}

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
    /// What tells this code from other code: every line of the place, also those
    /// after the first, without the spaces at both ends of each.
    pub all_lines: String,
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

/// Whose check it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    Shopify,
    Gate,
}

#[derive(Clone, Debug)]
pub struct Finding {
    /// The check's name, such as `UnknownFilter`.
    pub check: String,
    pub source: Source,
    pub severity: Severity,
    pub message: String,
    pub hint: Option<String>,
    pub place: Place,
    /// Whether it's about code that can't be read, so other mistakes in the same
    /// file can go unseen. The baseline never accepts such a finding.
    pub hides_others: bool,
    /// Whether the baseline accepts some findings like it, but not this many.
    pub ambiguous: bool,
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
    /// Code that Shopify's parser can't read, which can be why some are unchecked,
    /// and that no finding mentions.
    pub unread_code: Vec<Place>,
}

/// Printed with every finding that is ambiguous.
const AMBIGUOUS: &str = "The baseline accepts some findings like this one, but there are more \
                         now. gate can't tell which are new, so it shows all of them.";

#[derive(Default)]
pub struct Report {
    /// Where the theme's files are. The paths in the findings start there.
    pub theme_root: PathBuf,
    pub findings: Vec<Finding>,
    /// The files that Shopify's rules checked.
    pub files: Vec<String>,
    pub coverage: Vec<Coverage>,
    /// Whether the config loads checks written in JavaScript, which gate can't run.
    pub custom_checks_skipped: bool,
    /// How many findings were left out because the baseline accepts them.
    pub baselined: usize,
    /// How many findings the baseline accepts that weren't found.
    pub not_found: usize,
    /// The files that Shopify's parser can't get through, which can be why findings
    /// weren't found. They're only looked for when some weren't.
    pub broken_files: Vec<String>,
    /// Why the run isn't finished. A finished run has none.
    pub problems: Vec<Problem>,
}

impl Report {
    /// Puts the findings in the order that every output has, so the same theme
    /// always gives the same output.
    pub fn sort_findings(&mut self) {
        self.findings.sort_by(|a, b| {
            let (at_a, at_b) = (&a.place, &b.place);
            let key_a = (&at_a.path, at_a.start, &a.check, at_a.end, &a.message);
            let key_b = (&at_b.path, at_b.start, &b.check, at_b.end, &b.message);
            key_a.cmp(&key_b)
        });
    }

    pub fn is_finished(&self) -> bool {
        self.problems.is_empty()
    }

    /// How many accepted findings are gone. Nothing when that isn't known, because
    /// they can be in what couldn't be looked at.
    pub fn stale_baseline(&self) -> Option<usize> {
        let saw_everything = self.is_finished() && self.broken_files.is_empty();
        saw_everything.then_some(self.not_found)
    }

    /// A run that isn't finished ends with 2, whatever it found.
    pub fn exit_code(&self, fail_level: Severity) -> u8 {
        if !self.is_finished() {
            return 2;
        }
        let fails = |finding: &Finding| finding.severity <= fail_level;
        if self.findings.iter().any(fails) {
            1
        } else {
            0
        }
    }

    /// The text for standard output.
    pub fn format(&self, format: Format) -> String {
        match format {
            Format::Text => {
                let colour = io::stdout().is_terminal() && env::var_os("NO_COLOR").is_none();
                text::format(self, colour)
            }
            Format::Json => json::format(self),
            Format::Github => github::format(self),
        }
    }

    fn count(&self, severity: Severity) -> usize {
        self.findings
            .iter()
            .filter(|finding| finding.severity == severity)
            .count()
    }
}

/// The text for standard output when a run stopped before it checked anything.
pub fn format_stopped(problem: Problem, format: Format) -> String {
    if format == Format::Text {
        // The message on standard error says it all.
        return String::new();
    }
    let report = Report {
        problems: vec![problem],
        ..Report::default()
    };
    report.format(format)
}
