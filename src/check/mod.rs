//! `gate check`: finds mistakes in a theme.

use std::env;
use std::io::{self, IsTerminal};
use std::path::Path;
use std::process::ExitCode;

use crate::core::error::Error;
use crate::core::message::print_message;
use crate::core::project;
use crate::core::report::Report;
use crate::core::report::Severity;
use crate::core::report::text;
use crate::core::shopify;

/// Returns the text to print and the code to end with.
pub fn run(path: &Path, fail_level: Severity) -> Result<(String, ExitCode), Error> {
    let folder = project::find_folder(path)?;
    let checked = shopify::run_checks(&folder)?;
    // Only now is it known which folder the config's `root` means.
    project::expect_theme(&folder, &checked.theme_root)?;

    if checked.skipped_javascript {
        print_message(
            "Warning: .theme-check.yml loads custom checks with `require`. They're JavaScript, \
             which gate doesn't run, so their findings are missing here.",
        );
    }

    let report = Report::new(checked.findings, checked.files.len());
    let colour = io::stdout().is_terminal() && env::var_os("NO_COLOR").is_none();
    let code = if report.reaches(fail_level) { 1 } else { 0 };
    Ok((text::format(&report, colour), ExitCode::from(code)))
}
