//! `gate check`: finds mistakes in a theme or an app's theme extensions, with Shopify's
//! rules and our own checks.
//! `gate baseline` accepts what it finds.

mod computed_key;
mod extensions;
mod from_callers;
mod metafield_value;
mod own_check;
pub mod own_program;
mod property_reads;
mod runner;
mod similar_name;
mod undefined_metafield;
mod undefined_metaobject;
mod undefined_setting;
mod unknown_object_property;
mod unknown_property;
mod write_baseline;

use std::io;
use std::path::Path;

use crate::check::extensions::check_app;
use crate::check::extensions::check_extension;
use crate::check::own_program::Checks;
use crate::core::baseline::Baseline;
use crate::core::message::print_message;
use crate::core::project;
use crate::core::project::FolderKind;
use crate::core::project::Project;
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
use crate::core::watch;
use crate::core::watch::Style;

pub use write_baseline::write_baseline;

/// Returns the text to print and the code to end with, or the problem that kept
/// anything from being checked.
pub fn run(
    path: &Path,
    use_baseline: bool,
    fail_level: Severity,
    format: Format,
) -> Result<(String, u8), Problem> {
    let report = check_and_leave_out_accepted(path, use_baseline)?;
    print_messages(&report);
    Ok((report.format(format), report.exit_code(fail_level)))
}

/// Checks again after every save, and comes back only when it can't go on.
pub fn watch(path: &Path, use_baseline: bool, style: Style) -> io::Result<()> {
    let mut checks = Checks {
        path: path.to_path_buf(),
        uses_baseline: use_baseline,
        has_list: false,
    };
    watch::watch(path, use_baseline, style, |files| checks.run(files))
}

fn check_and_leave_out_accepted(path: &Path, use_baseline: bool) -> Result<Report, Problem> {
    let project = project::find_project(path)?;
    let mut report = check_project(&project)?;
    // An app has one baseline for all its extensions, so there's none for a single one.
    if use_baseline && !matches!(project, Project::Extension(_)) {
        match Baseline::read(project.folder()) {
            Ok(Some(baseline)) => apply_baseline(&baseline, &mut report),
            Ok(None) => {}
            Err(error) => {
                let problem = Problem::new(ProblemCode::BadBaseline, error);
                report.problems.push(problem);
            }
        }
    }
    Ok(report)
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

/// Everything that's found, whatever the baseline accepts.
fn check_project(project: &Project) -> Result<Report, Problem> {
    match project {
        Project::Theme(folder) => {
            if project::holds_app(folder) {
                print_message(
                    "Warning: there's an app in this folder too, and its extensions weren't \
                     checked. To check one, give its own folder.",
                );
            }
            check_folder(folder, FolderKind::Theme)
        }
        Project::Extension(folder) => {
            if project::holds_app(folder) {
                print_message(
                    "Warning: the `root` in .theme-check.yml is for the extension in this folder, \
                     so the app's other extensions weren't checked. Take out the `root` to check \
                     them all.",
                );
            }
            check_extension(folder)
        }
        Project::App(folder) => {
            if project::has_config(folder) {
                print_message(
                    "Warning: the .theme-check.yml in the app's folder isn't used for extensions \
                     in other folders. Each follows the one in its own folder.",
                );
            }
            check_app(folder)
        }
    }
}

/// `folder` is the absolute path of a theme or of one theme app extension.
fn check_folder(folder: &Path, kind: FolderKind) -> Result<Report, Problem> {
    let checked = shopify::run_checks(folder)?;
    // Only now is it known which folder the config's `root` means.
    match kind {
        FolderKind::Theme => project::expect_theme(&checked.theme_root)?,
        FolderKind::Extension => project::expect_extension(folder, &checked.theme_root)?,
    }
    let reported_files = &checked.files_with_reported_syntax_error;
    let object_list = checked.object_list.as_deref();
    let own = runner::run(
        kind,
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
        unclear_arguments: own.unclear_arguments,
        custom_checks_skipped: checked.skipped_javascript,
        has_newest_list: checked.has_newest_list,
        problems,
        ..Report::default()
    };
    report.sort_findings();
    Ok(report)
}

/// Also tells what the user can't see from the findings that are left.
fn apply_baseline(baseline: &Baseline, report: &mut Report) {
    baseline.leave_out_accepted(report);
    for finding in &report.accepted {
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
