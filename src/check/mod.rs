//! `gate check`: finds mistakes in a theme and prints them.

use std::env;
use std::io::{self, IsTerminal, Write};
use std::path::Path;
use std::process::ExitCode;

use crate::core::error::Error;
use crate::core::project;
use crate::core::report::Severity;
use crate::core::report::text;
use crate::core::shopify;

pub fn run(path: &Path, fail_level: Severity) -> Result<ExitCode, Error> {
    let theme = project::find_theme(path)?;
    if theme.config.requires_javascript {
        eprintln!(
            "warning: .theme-check.yml loads custom checks with `require`. They're JavaScript, \
             which gate doesn't run, so their findings are missing here."
        );
    }

    let report = shopify::run_checks(&theme)?;

    let mut stdout = io::stdout().lock();
    let colour = stdout.is_terminal() && env::var_os("NO_COLOR").is_none();
    stdout
        .write_all(text::format(&report, colour).as_bytes())
        .and_then(|()| stdout.flush())
        .map_err(Error::Output)?;

    let failed = report.reaches(fail_level);
    Ok(ExitCode::from(if failed { 1 } else { 0 }))
}
