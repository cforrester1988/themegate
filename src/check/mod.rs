//! `gate check`: finds mistakes in a theme, with Shopify's rules and our own checks.

mod own_check;
mod runner;
mod similar_name;
mod undefined_setting;

use std::path::Path;

use crate::core::message::print_message;
use crate::core::project;
use crate::core::report::Format;
use crate::core::report::Report;
use crate::core::report::Severity;
use crate::core::report::problem::Problem;
use crate::core::report::problem::ProblemCode;
use crate::core::report::problem::add_problem;
use crate::core::shopify;

/// Returns the text to print and the code to end with, or the problem that kept
/// anything from being checked.
pub fn run(path: &Path, fail_level: Severity, format: Format) -> Result<(String, u8), Problem> {
    let report = check_theme(path)?;
    if report.custom_checks_skipped {
        print_message(
            "Warning: .theme-check.yml loads custom checks with `require`. They're JavaScript, \
             which gate doesn't run, so their findings are missing here.",
        );
    }
    for problem in &report.problems {
        print_message(&format!("Not finished: {}", problem.message));
    }
    Ok((report.format(format), report.exit_code(fail_level)))
}

fn check_theme(path: &Path) -> Result<Report, Problem> {
    let no_theme = |error| Problem::new(ProblemCode::NoTheme, error);
    let folder = project::find_folder(path).map_err(no_theme)?;
    let checked = shopify::run_checks(&folder)?;
    // Only now is it known which folder the config's `root` means.
    project::expect_theme(&folder, &checked.theme_root).map_err(no_theme)?;
    let own = runner::run(&checked.theme_root, &checked.config)
        .map_err(|error| Problem::new(ProblemCode::BadConfig, error))?;

    let mut problems = checked.problems;
    for problem in own.problems {
        add_problem(&mut problems, problem);
    }
    let mut report = Report {
        theme_root: checked.theme_root,
        findings: [checked.findings, own.findings].concat(),
        files_checked: checked.files.len(),
        coverage: own.coverage,
        custom_checks_skipped: checked.skipped_javascript,
        problems,
    };
    report.sort_findings();
    Ok(report)
}
