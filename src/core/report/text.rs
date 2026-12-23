//! The default output: each finding with its line of code, then a summary.
//!
//! The first line of a finding keeps one form, because `scripts/parity.py` and
//! `tests/reference_themes.rs` read it: `path:line:column: severity[Check]: message`.

use annotate_snippets::{AnnotationKind, Level, Renderer, Snippet};

use crate::core::report::Finding;
use crate::core::report::Report;
use crate::core::report::Severity;

pub fn format(report: &Report, colour: bool) -> String {
    let renderer = if colour {
        Renderer::styled()
    } else {
        Renderer::plain()
    };

    let mut text = String::new();
    for finding in &report.findings {
        text.push_str(&format_finding(finding, &renderer));
        text.push_str("\n\n");
    }
    text.push_str(&format_summary(report));
    text.push('\n');
    text
}

fn format_finding(finding: &Finding, renderer: &Renderer) -> String {
    let level = match finding.severity {
        Severity::Error => Level::ERROR,
        Severity::Warning => Level::WARNING,
        Severity::Info => Level::INFO,
    };
    let code = Snippet::source(finding.code.text.as_str())
        .line_start(finding.start.line)
        .annotation(AnnotationKind::Primary.span(finding.code.marked.clone()));

    let mut parts = level
        .primary_title(finding.message.as_str())
        .id(finding.check.as_str())
        .element(code);
    if let Some(hint) = &finding.hint {
        parts = parts.element(Level::HELP.message(hint.as_str()));
    }

    // The place is written here and not by the renderer, which counts columns in
    // characters where VS Code counts UTF-16 units.
    let Finding { path, start, .. } = finding;
    let rendered = renderer.render(&[parts]);
    format!("{path}:{}:{}: {rendered}", start.line, start.column)
}

fn format_summary(report: &Report) -> String {
    format!(
        "Checked {}: {}, {}, {}",
        count(report.files_checked, "file"),
        count(report.count(Severity::Error), "error"),
        count(report.count(Severity::Warning), "warning"),
        count(report.count(Severity::Info), "info"),
    )
}

fn count(number: usize, word: &str) -> String {
    let ending = if number == 1 { "" } else { "s" };
    format!("{number} {word}{ending}")
}
