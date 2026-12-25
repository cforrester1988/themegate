//! Prints the runs of `--watch` as the user asked for them.

use std::io;
use std::io::Write;

use crate::core::message::print_message;
use crate::core::report::Format;
use crate::core::report::Report;
use crate::core::report::problem::Problem;
use crate::core::report::watched::SinceLast;
use crate::core::report::watched::format_problem;
use crate::core::report::watched::format_stopped_line;

/// An editor's task looks for these two lines. docs/output.md promises them.
const BEGIN: &str = "Run begins\n";
const END: &str = "Run ends\n";

/// How to print each run.
#[derive(Clone, Copy, PartialEq)]
pub enum Style {
    /// For people: after the first run only what's new, what's fixed and the total.
    Changes,
    /// For editors: every finding each time, between two lines that never change.
    Everything,
    /// For programs: one JSON object on one line.
    Json,
}

pub struct Printer {
    style: Style,
    /// Whether the line for the beginning is printed and the one for the end isn't yet.
    has_begun: bool,
    /// The messages of the last result.
    last_messages: String,
}

impl Printer {
    pub fn new(style: Style) -> Printer {
        Printer {
            style,
            has_begun: false,
            last_messages: String::new(),
        }
    }

    /// A run that was given up has no end. The next one goes on under the same line.
    pub fn begin_run(&mut self) -> io::Result<()> {
        if self.style != Style::Everything || self.has_begun {
            return Ok(());
        }
        self.has_begun = true;
        print(BEGIN)
    }

    /// The first run prints what the command prints without `--watch`.
    pub fn print_first(&mut self, report: &Report, messages: &str) -> io::Result<()> {
        if self.style == Style::Changes {
            self.print_messages(messages, false);
            return print(&report.format(Format::Text));
        }
        self.print_later(report, &SinceLast::default(), messages)
    }

    pub fn print_later(
        &mut self,
        report: &Report,
        since_last: &SinceLast,
        messages: &str,
    ) -> io::Result<()> {
        // Why a run isn't finished matters each time. A warning about the config doesn't.
        self.print_messages(messages, report.is_finished());
        match self.style {
            Style::Changes => print(&report.format_since_last(since_last)),
            Style::Everything => self.end_run(report.format_everything()),
            Style::Json => print(&report.format_line(since_last)),
        }
    }

    /// For a first run that wasn't possible.
    pub fn print_stopped(&mut self, problem: Problem, messages: &str) -> io::Result<()> {
        self.print_messages(messages, false);
        print_message(&format!("Error: {}", problem.message));
        match self.style {
            Style::Changes => Ok(()),
            Style::Everything => self.end_run(format_problem(&problem)),
            Style::Json => print(&format_stopped_line(problem)),
        }
    }

    /// The result with `files-keep-changing` can come when no run has begun.
    fn end_run(&mut self, text: String) -> io::Result<()> {
        self.begin_run()?;
        self.has_begun = false;
        print(&(text + END))
    }

    fn print_messages(&mut self, messages: &str, only_if_new: bool) {
        let is_known = messages == self.last_messages;
        if !messages.is_empty() && !(only_if_new && is_known) {
            print_message(messages.trim_end());
        }
        self.last_messages = messages.to_string();
    }
}

/// At once, because someone may be waiting for it.
fn print(text: &str) -> io::Result<()> {
    let mut stdout = io::stdout();
    stdout.write_all(text.as_bytes())?;
    stdout.flush()
}
