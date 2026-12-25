//! One check for `--watch`, as a program of its own.
//!
//! Shopify's library checks a whole theme in one call that can't be interrupted. A program can
//! simply be stopped when a newer save makes its result useless, and it gives back all its
//! memory. It's gate itself, started with a command that the help doesn't list.

use std::env;
use std::ffi::OsStr;
use std::io;
use std::io::Read;
use std::path::Path;
use std::path::PathBuf;
use std::process::Child;
use std::process::Command;
use std::process::ExitStatus;
use std::process::Stdio;
use std::sync::mpsc;
use std::sync::mpsc::RecvTimeoutError;
use std::thread;
use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::check::check_and_leave_out_accepted;
use crate::check::print_messages;
use crate::core::report::Report;
use crate::core::report::problem::Problem;
use crate::core::report::problem::ProblemCode;
use crate::core::report::transfer::SentReport;
use crate::core::shopify::broken_files::find_broken_files;
use crate::core::watch::Outcome;
use crate::core::watch::files::WatchedFiles;
use crate::core::watch::starter::end_with_starter;

/// How the program is asked for one check. `main.rs` has a command with this name.
pub const COMMAND: &str = "check-for-watch";

const BETWEEN_QUESTIONS: Duration = Duration::from_millis(50);

/// What the program prints.
#[derive(Serialize, Deserialize)]
struct Answer {
    result: Result<SentReport, Problem>,
    has_broken_files: bool,
}

/// The side of the program. Its messages go to standard error as usual.
pub fn answer(path: &Path, uses_baseline: bool) -> Result<String, serde_json::Error> {
    end_with_starter();
    let result = check_and_leave_out_accepted(path, uses_baseline);
    let mut has_broken_files = false;
    if let Ok(report) = &result {
        print_messages(report);
        has_broken_files = !find_broken_files(&report.theme_root, &report.files).is_empty();
    }
    serde_json::to_string(&Answer {
        result: result.map(SentReport::new),
        has_broken_files,
    })
}

/// The checks that one `gate check --watch` starts, one after the other.
pub struct Checks {
    pub path: PathBuf,
    pub uses_baseline: bool,
    /// Whether an earlier check got Shopify's newest object list. The library would ask for it
    /// again each time, which takes up to 0.3 s and tells GitHub when someone works.
    pub has_list: bool,
}

impl Checks {
    /// Nothing when a file changed before the check was done.
    pub fn run(&mut self, files: &mut WatchedFiles) -> Option<Outcome> {
        let outcome = self.run_once(files)?;
        if self.has_list && lacks_list(&outcome.result) {
            // The saved copy was removed or damaged, so it has to come from Shopify again.
            self.has_list = false;
            return self.run_once(files);
        }
        Some(outcome)
    }

    fn run_once(&mut self, files: &mut WatchedFiles) -> Option<Outcome> {
        let program = match self.start() {
            Ok(program) => program,
            Err(error) => {
                let reason = format!("it can't be started: {error}");
                return Some(no_answer(&reason, String::new()));
            }
        };
        let (output, messages, status) = wait_for(program, files)?;
        let answer: Answer = match serde_json::from_slice(&output) {
            Ok(answer) => answer,
            Err(_) => return Some(no_answer(&how_it_ended(status), messages)),
        };
        let result = answer.result.map(SentReport::into_report);
        self.has_list |= result.as_ref().is_ok_and(|report| report.has_newest_list);
        Some(Outcome {
            result,
            has_broken_files: answer.has_broken_files,
            messages,
        })
    }

    fn start(&self) -> io::Result<Child> {
        let mut command = Command::new(env::current_exe()?);
        command.arg(COMMAND);
        if !self.uses_baseline {
            command.arg("--no-baseline");
        }
        if self.has_list {
            // With a place that has no list, the library takes the copy that it saved.
            command.env("SHOPIFY_TLD_ROOT", "/no-list-here");
        }
        // The path can start with a dash.
        command.args([OsStr::new("--"), self.path.as_os_str()]);
        command
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
    }
}

/// What the program printed, its messages and how it ended. Nothing when it was stopped because
/// a file changed.
fn wait_for(
    mut program: Child,
    files: &mut WatchedFiles,
) -> Option<(Vec<u8>, String, Option<ExitStatus>)> {
    // Both are read at the same time, because the program waits when nobody reads one of them.
    let output = read_beside(program.stdout.take());
    let messages = read_beside(program.stderr.take());
    let output = loop {
        match output.recv_timeout(BETWEEN_QUESTIONS) {
            Ok(output) => break output,
            Err(RecvTimeoutError::Disconnected) => break Vec::new(),
            Err(RecvTimeoutError::Timeout) => {}
        }
        if files.have_changed() {
            // It fails only when the program has ended by itself.
            let _ = program.kill();
            let _ = program.wait();
            return None;
        }
    };
    let status = program.wait().ok();
    let messages = messages.recv().unwrap_or_default();
    let messages = String::from_utf8_lossy(&messages).into_owned();
    Some((output, messages, status))
}

/// Reads all of it in a thread, and sends it at the end.
fn read_beside(pipe: Option<impl Read + Send + 'static>) -> mpsc::Receiver<Vec<u8>> {
    let (sender, receiver) = mpsc::channel();
    thread::spawn(move || {
        let mut content = Vec::new();
        if let Some(mut pipe) = pipe {
            // What was read before an error can't be used, and then counts as no answer.
            let _ = pipe.read_to_end(&mut content);
        }
        // Nobody waits for it when the program was stopped.
        let _ = sender.send(content);
    });
    receiver
}

fn lacks_list(result: &Result<Report, Problem>) -> bool {
    result.as_ref().is_ok_and(|report| {
        let mut problems = report.problems.iter();
        problems.any(|problem| problem.code == ProblemCode::NoObjectList)
    })
}

fn how_it_ended(status: Option<ExitStatus>) -> String {
    match status {
        Some(status) => format!("it ended without a result ({status})"),
        None => "it ended without a result".to_string(),
    }
}

fn no_answer(reason: &str, messages: String) -> Outcome {
    let message = format!(
        "The check crashed, so the theme wasn't checked: {reason}. A file with thousands of \
         brackets inside each other can bring that about. If gate was updated in the meantime, \
         start it again"
    );
    Outcome {
        result: Err(Problem::new(ProblemCode::Crashed, message)),
        has_broken_files: false,
        messages,
    }
}
