//! `gate check`: finds mistakes in a theme, with Shopify's rules and our own checks.
//! `gate baseline` accepts what it finds.

mod metafield_value;
mod own_check;
mod property_reads;
mod runner;
mod similar_name;
mod undefined_metafield;
mod undefined_metaobject;
mod undefined_setting;
mod unknown_object_property;
mod unknown_property;
mod write_baseline;

use std::path::Path;

use crate::core::baseline::Baseline;
use crate::core::message::print_message;
use crate::core::project;
use crate::core::report::Coverage;
use crate::core::report::Format;
use crate::core::report::Place;
use crate::core::report::Report;
use crate::core::report::Severity;
use crate::core::report::problem::Problem;
use crate::core::report::problem::ProblemCode;
use crate::core::report::problem::add_problem;
use crate::core::shopify;
use crate::core::shopify::SYNTAX_RULES;
use crate::core::shopify::broken_files::find_broken_files;

pub use write_baseline::write_baseline;

/// Returns the text to print and the code to end with, or the problem that kept
/// anything from being checked.
pub fn run(
    path: &Path,
    use_baseline: bool,
    fail_level: Severity,
    format: Format,
) -> Result<(String, u8), Problem> {
    let folder = project::find_folder(path)?;
    let mut report = check_theme(&folder)?;
    if use_baseline {
        match Baseline::read(&folder) {
            Ok(Some(baseline)) => apply_baseline(&baseline, &mut report),
            Ok(None) => {}
            Err(error) => {
                let problem = Problem::new(ProblemCode::BadBaseline, error);
                report.problems.push(problem);
            }
        }
    }
    print_messages(&report);
    Ok((report.format(format), report.exit_code(fail_level)))
}

/// Tells the user on standard error what the run left out.
fn print_messages(report: &Report) {
    if report.custom_checks_skipped {
        print_message(
            "Warning: .theme-check.yml loads custom checks with `require`. They're JavaScript, \
             which gate doesn't run, so their findings are missing here.",
        );
    }
    for problem in &report.problems {
        print_message(&format!("Not finished: {}", problem.message));
    }
}

/// Everything that's found, whatever the baseline accepts. `folder` is an absolute path.
fn check_theme(folder: &Path) -> Result<Report, Problem> {
    let checked = shopify::run_checks(folder)?;
    // Only now is it known which folder the config's `root` means.
    project::expect_theme(folder, &checked.theme_root)?;
    let reported_files = &checked.files_with_reported_syntax_error;
    let object_list = checked.object_list.as_deref();
    let own = runner::run(
        &checked.theme_root,
        &checked.config,
        reported_files,
        object_list,
    )
    .map_err(|error| Problem::new(ProblemCode::BadConfig, error))?;

    let mut problems = checked.problems;
    for problem in own.problems {
        add_problem(&mut problems, problem);
    }
    let mut report = Report {
        theme_root: checked.theme_root,
        findings: [checked.findings, own.findings].concat(),
        files: checked.files,
        coverage: own.coverage,
        custom_checks_skipped: checked.skipped_javascript,
        problems,
        ..Report::default()
    };
    report.sort_findings();
    Ok(report)
}

/// Also tells what the user can't see from the findings that are left.
fn apply_baseline(baseline: &Baseline, report: &mut Report) {
    let left_out = baseline.leave_out_accepted(report);
    for finding in left_out {
        if SYNTAX_RULES.contains(&finding.check.as_str()) {
            name_unread_code(&finding.place, &mut report.coverage);
        }
    }
    if report.not_found > 0 {
        report.broken_files = find_broken_files(&report.theme_root, &report.files);
    }
}

/// No finding tells the user about this code any more, so the checks that may have
/// left something undecided because of it have to.
fn name_unread_code(place: &Place, coverage: &mut [Coverage]) {
    for one_check in coverage {
        // Two rules can report the same code.
        if !one_check.unchecked.is_empty() && !one_check.unread_code.contains(place) {
            one_check.unread_code.push(place.clone());
        }
    }
}
