//! The default output: each finding with its line of code, then a summary.
//!
//! The first line of a finding keeps one form, because `scripts/parity.py` and
//! `tests/reference_themes.rs` read it: `path:line:column: severity[Check]: message`.

use annotate_snippets::{AnnotationKind, Level, Renderer, Snippet};

use crate::core::report::Coverage;
use crate::core::report::Finding;
use crate::core::report::Place;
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
    for coverage in &report.coverage {
        text.push_str(&format_coverage(coverage));
        text.push('\n');
    }
    if !report.problems.is_empty() {
        text.push_str("This run isn't finished, so there can be more to find.\n");
    }
    text
}

fn format_finding(finding: &Finding, renderer: &Renderer) -> String {
    let level = match finding.severity {
        Severity::Error => Level::ERROR,
        Severity::Warning => Level::WARNING,
        Severity::Info => Level::INFO,
    };
    let Place {
        path, start, code, ..
    } = &finding.place;
    let shown_code = Snippet::source(code.text.as_str())
        .line_start(start.line)
        .annotation(AnnotationKind::Primary.span(code.marked.clone()));

    let mut parts = level
        .primary_title(finding.message.as_str())
        .id(finding.check.as_str())
        .element(shown_code);
    if let Some(hint) = &finding.hint {
        parts = parts.element(Level::HELP.message(hint.as_str()));
    }

    // The place is written here and not by the renderer, which counts columns in
    // characters where VS Code counts UTF-16 units.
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

fn format_coverage(coverage: &Coverage) -> String {
    let Coverage {
        check,
        looks_at,
        checked,
        unchecked,
        unnoticed_code,
    } = coverage;
    let unchecked: usize = unchecked.values().sum();
    let mut text = format!("{check}, {looks_at}: {checked} checked, {unchecked} not checked");
    if unchecked > 0
        && let Some(first) = unnoticed_code.first()
    {
        text.push_str(&format!(
            "\nShopify's parser can't read this, which can leave {looks_at} unchecked: {}",
            format_code(first)
        ));
        if unnoticed_code.len() > 1 {
            text.push_str(&format!(" (and {} more)", unnoticed_code.len() - 1));
        }
    }
    text
}

fn format_code(place: &Place) -> String {
    let code = place.code.text.get(place.code.marked.clone()).unwrap_or("");
    format!("{}:{}: {code}", place.path, place.start.line)
}

fn count(number: usize, word: &str) -> String {
    let ending = if number == 1 { "" } else { "s" };
    format!("{number} {word}{ending}")
}
