//! What a run of `--watch` prints in place of the usual output, for people and for editors.

use crate::core::report::Finding;
use crate::core::report::Report;
use crate::core::report::has_colour;
use crate::core::report::json;
use crate::core::report::problem::Problem;
use crate::core::report::text;

/// How a run differs from the one before.
#[derive(Default)]
pub struct SinceLast {
    /// The files that were saved, added or removed, as paths from the theme's root.
    pub changed: Vec<String>,
    /// Nothing on the first run.
    pub new: Option<Vec<Finding>>,
    /// Nothing on the first run, and when it isn't known.
    pub fixed: Option<Vec<Finding>>,
}

impl Report {
    /// The new findings with their code, a line for each fixed one, and the total.
    pub fn format_since_last(&self, since_last: &SinceLast) -> String {
        let new = since_last.new.as_deref().unwrap_or_default();
        let mut output = text::format_findings(new, has_colour());
        for finding in since_last.fixed.iter().flatten() {
            output.push_str(&format_fixed(finding));
        }
        output + &text::format_total(self)
    }

    /// Every finding and every problem, and the total.
    pub fn format_everything(&self) -> String {
        let mut output = String::new();
        for problem in &self.problems {
            output.push_str(&format_problem(problem));
        }
        output.push_str(&text::format_findings(&self.findings, has_colour()));
        output + &text::format_total(self)
    }

    /// One JSON object on one line.
    pub fn format_line(&self, since_last: &SinceLast) -> String {
        json::format_line(self, since_last)
    }
}

/// The JSON line for a run that stopped before it checked anything.
pub fn format_stopped_line(problem: Problem) -> String {
    let report = Report {
        problems: vec![problem],
        ..Report::default()
    };
    report.format_line(&SinceLast::default())
}

/// The place is the one it had when it was last found.
fn format_fixed(finding: &Finding) -> String {
    let (path, start) = (&finding.place.path, finding.place.start);
    format!(
        "Fixed: {path}:{}:{}: {}: {}\n",
        start.line,
        start.column,
        finding.check,
        one_line(&finding.message)
    )
}

/// In the form of a finding, which is all that an editor reads. It has no place, so the start
/// of the file has to do.
pub fn format_problem(problem: &Problem) -> String {
    let path = problem.path.as_deref().unwrap_or(".");
    let message = one_line(&problem.message);
    format!("{path}:1:1: error[{}]: {message}\n", problem.code.name())
}

fn one_line(message: &str) -> String {
    message.lines().map(str::trim).collect::<Vec<_>>().join(" ")
}
