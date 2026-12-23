//! `gate check`: finds mistakes in a theme.

use std::env;
use std::io::{self, IsTerminal};
use std::path::Path;
use std::process::ExitCode;

use crate::core::error::Error;
use crate::core::project;
use crate::core::report::Severity;
use crate::core::report::text;
use crate::core::shopify;

/// Returns the text to print and the code to end with.
pub fn run(path: &Path, fail_level: Severity) -> Result<(String, ExitCode), Error> {
    let theme = project::find_theme(path)?;
    if theme.config.requires_javascript {
        eprintln!(
            "warning: .theme-check.yml loads custom checks with `require`. They're JavaScript, \
             which gate doesn't run, so their findings are missing here."
        );
    }

    let report = shopify::run_checks(&theme)?;

    let colour = io::stdout().is_terminal() && env::var_os("NO_COLOR").is_none();
    let code = if report.reaches(fail_level) { 1 } else { 0 };
    Ok((text::format(&report, colour), ExitCode::from(code)))
}
