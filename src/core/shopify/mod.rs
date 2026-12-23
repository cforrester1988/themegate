//! The adapter: the only code that names Shopify's crates. This file runs
//! Shopify's rules and turns what they found into our findings.

pub mod config;
mod crash;
mod position;

use std::collections::HashMap;
use std::fs;
use std::path::Path;

use crate::core::error::Error;
use crate::core::project::Theme;
use crate::core::report::Finding;
use crate::core::report::Report;
use crate::core::report::Severity;

/// Runs Shopify's rules as the theme's `.theme-check.yml` sets them.
pub fn run_checks(theme: &Theme) -> Result<Report, Error> {
    let config = &theme.config;
    // `check`, not `Checker`, because only `check` reads the theme's config.
    let found = crash::catch_crash(|| theme_check::check(&theme.folder, None))?
        .map_err(|error| config.explain(&error.to_string()))?;

    let mut sources = HashMap::new();
    let mut findings = Vec::new();
    for offense in &found.offenses {
        let source = sources
            .entry(&offense.path)
            .or_insert_with(|| read_source(&offense.path));
        findings.push(to_finding(offense, source, &config.theme_root));
    }
    Ok(Report::new(findings, found.files.len()))
}

/// The file's text as Shopify's library reads it, which replaces broken characters.
fn read_source(path: &Path) -> String {
    // Unreadable here means that the file went away since the check. The finding
    // still stands, only without its line of code.
    let bytes = fs::read(path).unwrap_or_default();
    String::from_utf8_lossy(&bytes).into_owned()
}

fn to_finding(offense: &theme_check::Offense, source: &str, theme_root: &Path) -> Finding {
    let path = offense
        .path
        .strip_prefix(theme_root)
        .unwrap_or(&offense.path);
    Finding {
        check: offense.check.to_string(),
        severity: match offense.severity {
            theme_check::Severity::Error => Severity::Error,
            theme_check::Severity::Warning => Severity::Warning,
            theme_check::Severity::Info => Severity::Info,
        },
        message: offense.message.clone(),
        hint: None,
        path: path.to_string_lossy().into_owned(),
        start: position::to_position(source, offense.start.line, offense.range.start),
        end: position::to_position(source, offense.end.line, offense.range.end),
        code: position::code_line(source, offense.range.clone()),
    }
}
