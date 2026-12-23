//! The default output: each finding with its line of code, then a summary.
//!
//! The first line of a finding keeps one form, because `scripts/parity.py` and
//! `tests/reference_themes.rs` read it: `path:line:column: severity[Check]: message`.

use annotate_snippets::{AnnotationKind, Level, Renderer, Snippet};

use crate::core::report::AMBIGUOUS;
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
    text.push_str(&format_baseline(report));
    for coverage in &report.coverage {
        text.push_str(&format_coverage(coverage));
        text.push('\n');
    }
    if !report.is_finished() {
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
    if finding.ambiguous {
        parts = parts.element(Level::NOTE.message(AMBIGUOUS));
    }

    // The place is written here and not by the renderer, which counts columns in
    // characters where VS Code counts UTF-16 units.
    let rendered = renderer.render(&[parts]);
    format!("{path}:{}:{}: {rendered}", start.line, start.column)
}

fn format_summary(report: &Report) -> String {
    format!(
        "Checked {}: {}, {}, {}",
        count(report.files.len(), "file"),
        count(report.count(Severity::Error), "error"),
        count(report.count(Severity::Warning), "warning"),
        count(report.count(Severity::Info), "info"),
    )
}

/// Empty when the baseline changed nothing.
fn format_baseline(report: &Report) -> String {
    let mut text = String::new();
    if report.baselined > 0 {
        let left_out = count(report.baselined, "accepted finding");
        text.push_str(&format!("Baseline: {left_out} left out\n"));
    }
    let stale = report.stale_baseline().unwrap_or(0);
    if stale > 0 {
        let stale = count(stale, "accepted finding");
        text.push_str(&format!(
            "Baseline: {stale} not found any more. `gate baseline write` takes such findings out\n"
        ));
    }
    text
}

fn format_coverage(coverage: &Coverage) -> String {
    let Coverage {
        check,
        looks_at,
        checked,
        unchecked,
        unread_code,
    } = coverage;
    let unchecked: usize = unchecked.values().sum();
    let mut text = format!("{check}, {looks_at}: {checked} checked, {unchecked} not checked");
    if let Some(percent) = (checked * 100).checked_div(checked + unchecked) {
        text.push_str(&format!(" ({percent}% checked)"));
    }
    if let Some(first) = unread_code.first() {
        text.push_str(&format!(
            "\nShopify's parser can't read this, which can leave {looks_at} unchecked: {}",
            format_code(first)
        ));
        if unread_code.len() > 1 {
            text.push_str(&format!(" (and {} more)", unread_code.len() - 1));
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
