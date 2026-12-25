//! Runs again after every save, for `--watch`. What a run does is up to the caller.
//!
//! It looks at the files, waits until they're quiet, runs, and looks again. When something
//! changed during the run, the result can be a mix of old and new, so it's thrown away.

pub mod files;
mod known;
mod look;
mod places;
mod print;
pub mod starter;

use std::io;
use std::path::Path;
use std::time::Duration;

use crate::core::report::Report;
use crate::core::report::problem::Problem;
use crate::core::report::problem::ProblemCode;
use crate::core::report::watched::SinceLast;
use crate::core::watch::files::WatchedFiles;
use crate::core::watch::known::Known;
use crate::core::watch::print::Printer;
use crate::core::watch::starter::end_with_starter;

pub use print::Style;

/// After this long without a quiet moment, a result says so. Silence would look like a save
/// without mistakes.
const LONGEST_WAIT: Duration = Duration::from_secs(10);

/// What one run gave.
pub struct Outcome {
    /// Or the problem that kept anything from being looked at.
    pub result: Result<Report, Problem>,
    /// Whether a file can't be parsed. It hides findings in itself and in files that use it.
    pub has_broken_files: bool,
    /// For standard error.
    pub messages: String,
}

/// `run` gives nothing when `have_changed` told it that its result isn't needed any more.
///
/// It comes back only when it can't go on: when the first run wasn't possible, which it has
/// printed, or with an error when a result can't be printed.
pub fn watch(
    path: &Path,
    uses_baseline: bool,
    style: Style,
    mut run: impl FnMut(&mut WatchedFiles) -> Option<Outcome>,
) -> io::Result<()> {
    end_with_starter();
    let mut printer = Printer::new(style);
    let mut files = WatchedFiles::new(path, uses_baseline);
    let mut known = None;
    loop {
        printer.begin_run()?;
        let outcome = run(&mut files);
        if let Some(outcome) = outcome
            && !files.look()
        {
            if let (None, Err(problem)) = (&known, &outcome.result) {
                return printer.print_stopped(problem.clone(), &outcome.messages);
            }
            print_outcome(outcome, &mut known, files.changed(), &mut printer)?;
            files.forget_changes();
            files.wait_for_change();
        }
        wait_until_quiet(&mut files, known.is_some(), &mut printer)?;
    }
}

/// `known` is empty until the first result.
fn print_outcome(
    outcome: Outcome,
    known: &mut Option<Known>,
    changed: Vec<String>,
    printer: &mut Printer,
) -> io::Result<()> {
    let mut messages = outcome.messages;
    let report = outcome.result.unwrap_or_else(|problem| {
        messages.push_str(&format!("Error: {}\n", problem.message));
        only_problem(problem)
    });
    let Some(known) = known else {
        *known = Some(Known::new(&report.findings));
        return printer.print_first(&report, &messages);
    };
    let saw_everything = report.is_finished() && !outcome.has_broken_files;
    let difference = known.compare(&report.findings, saw_everything);
    let since_last = SinceLast {
        changed,
        new: Some(difference.new),
        fixed: difference.fixed,
    };
    printer.print_later(&report, &since_last, &messages)
}

/// Comes after a change.
fn wait_until_quiet(
    files: &mut WatchedFiles,
    has_result: bool,
    printer: &mut Printer,
) -> io::Result<()> {
    let mut has_told = false;
    loop {
        if !has_told && files.waiting_for() >= LONGEST_WAIT {
            print_no_quiet_moment(files, has_result, printer)?;
            has_told = true;
        }
        if files.stay_quiet() {
            return Ok(());
        }
    }
}

/// Keeps the names of the files for the next result, because nothing was run on them.
fn print_no_quiet_moment(
    files: &WatchedFiles,
    has_result: bool,
    printer: &mut Printer,
) -> io::Result<()> {
    let message =
        "Files keep changing, so there was no quiet moment to run in. gate goes on trying";
    let since_last = SinceLast {
        changed: files.changed(),
        new: has_result.then(Vec::new),
        fixed: None,
    };
    let report = only_problem(Problem::new(ProblemCode::FilesKeepChanging, message));
    printer.print_later(&report, &since_last, &format!("Not finished: {message}\n"))
}

fn only_problem(problem: Problem) -> Report {
    Report {
        problems: vec![problem],
        ..Report::default()
    }
}
