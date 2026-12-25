//! The default output: each finding with its line of code, then a summary.
//!
//! The first line of a finding keeps one form, because `scripts/parity.py` and
//! `tests/reference_themes.rs` read it: `path:line:column: severity[Check]: message`.

use std::ops::Range;

use annotate_snippets::{AnnotationKind, Level, Renderer, Snippet};

use crate::core::report::AMBIGUOUS;
use crate::core::report::Coverage;
use crate::core::report::Finding;
use crate::core::report::NO_EXTENSION;
use crate::core::report::Place;
use crate::core::report::Report;
use crate::core::report::Severity;
use crate::core::report::rendered::Rendered;

/// In bytes. Several times the 140 characters that the renderer shows, so that it still
/// sees that the line goes on and writes `...` there.
const NEAR: usize = 1_000;

const NOT_FINISHED: &str = "This run isn't finished, so there can be more to find.\n";

pub fn format(report: &Report, colour: bool) -> String {
    let mut text = format_findings(&report.findings, colour);
    text.push_str(&format_extensions(report));
    text.push_str(&format_summary(report));
    text.push('\n');
    if let Some(rendered) = &report.rendered {
        text.push_str(&format_rendered(rendered));
    }
    text.push_str(&format_baseline(report));
    for coverage in &report.coverage {
        text.push_str(&format_coverage(coverage));
        text.push('\n');
    }
    text.push_str(&format_unclear_arguments(&report.unclear_arguments));
    if !report.is_finished() {
        text.push_str(NOT_FINISHED);
    }
    text
}

/// Each finding with its line of code.
pub fn format_findings(findings: &[Finding], colour: bool) -> String {
    let renderer = if colour {
        Renderer::styled()
    } else {
        Renderer::plain()
    };
    let mut text = String::new();
    for finding in findings {
        text.push_str(&format_finding(finding, &renderer));
        text.push_str("\n\n");
    }
    text
}

/// How many findings there are, on one line, and whether there can be more.
pub fn format_total(report: &Report) -> String {
    let mut text = format_nothing_to_check(report);
    // "0 errors" would look like a clean result of a run that didn't look at anything.
    if report.is_finished() || !report.files.is_empty() {
        text.push_str(&format_summary(report));
        text.push('\n');
    }
    if !report.is_finished() {
        text.push_str(NOT_FINISHED);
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
    let (near_code, marked) = cut_far_away(code.first_line(), code.marked());
    let shown_code = Snippet::source(near_code)
        .line_start(start.line)
        .annotation(AnnotationKind::Primary.span(marked));

    let mut parts = level
        .primary_title(finding.message.as_str())
        .id(finding.check.as_str())
        .element(shown_code);
    if let Some(hint) = &finding.hint {
        parts = parts.element(Level::HELP.message(hint.as_str()));
    }
    if !finding.seen_in.is_empty() {
        parts = parts.element(Level::NOTE.message(seen_in(&finding.seen_in)));
    }
    if finding.ambiguous {
        parts = parts.element(Level::NOTE.message(AMBIGUOUS));
    }

    // The place is written here and not by the renderer, which counts columns in
    // characters where VS Code counts UTF-16 units.
    let rendered = renderer.render(&[parts]);
    format!("{path}:{}:{}: {rendered}", start.line, start.column)
}

/// Leaves out what's far away from the marked part of a line. The renderer shows only what
/// is near it too, but first goes through the whole line, for every finding in it. On a
/// theme with long lines from a page builder, that took most of the run.
fn cut_far_away(line: &str, marked: Range<usize>) -> (&str, Range<usize>) {
    let from = line.floor_char_boundary(marked.start.saturating_sub(NEAR));
    let to = line.floor_char_boundary(marked.end + NEAR);
    (&line[from..to], marked.start - from..marked.end - from)
}

/// Names what was checked, so an extension that's missing here stands out. Empty for a theme.
fn format_extensions(report: &Report) -> String {
    let mut text = format_nothing_to_check(report);
    for extension in report.extensions.iter().flatten() {
        let files = count(extension.files, "file");
        text.push_str(&format!(
            "Theme app extension {}: {files}\n",
            extension.path
        ));
    }
    text
}

/// Empty when there was something.
fn format_nothing_to_check(report: &Report) -> String {
    if report.has_nothing_to_check() {
        format!("{NO_EXTENSION}\n")
    } else {
        String::new()
    }
}

/// How many places of a finding, and how many causes, are written out.
const MOST_LISTED: usize = 10;

fn seen_in(places: &[String]) -> String {
    let listed = places.iter().take(MOST_LISTED);
    let listed: Vec<&str> = listed.map(String::as_str).collect();
    let mut text = format!("seen in {}", listed.join(", "));
    if places.len() > MOST_LISTED {
        text.push_str(&format!(" and {} more", places.len() - MOST_LISTED));
    }
    text
}

fn format_summary(report: &Report) -> String {
    let looked_at = match &report.rendered {
        Some(rendered) => format!(
            "Rendered {}, {}, {} and {}",
            count(rendered.templates, "template"),
            count(rendered.layouts, "layout"),
            count(rendered.sections, "section"),
            count(rendered.unused_sections, "unused section"),
        ),
        None => format!("Checked {}", count(report.files.len(), "file")),
    };
    format!(
        "{looked_at}: {}, {}, {}",
        count(report.count(Severity::Error), "error"),
        count(report.count(Severity::Warning), "warning"),
        count(report.count(Severity::Info), "info"),
    )
}

/// What a clean run doesn't show.
fn format_rendered(rendered: &Rendered) -> String {
    let Rendered {
        outputs,
        known_outputs,
        undecided,
        stand_ins,
        ..
    } = rendered;
    let mut text = format!(
        "Known values: {known_outputs} of {}",
        count(*outputs, "output")
    );
    if let Some(percent) = (known_outputs * 100).checked_div(*outputs) {
        text.push_str(&format!(" ({percent}%)"));
    }
    text.push('\n');
    if rendered.languages.len() > 1 {
        text.push_str(&format!("Languages: {}\n", rendered.languages.join(", ")));
    }
    let causes = rendered.most_frequent_causes();
    if !causes.is_empty() {
        text.push_str("Unknown, with the number of places in the theme:\n");
    }
    for (cause, places) in causes.iter().take(MOST_LISTED) {
        text.push_str(&format!("{places:>6}  {cause}\n"));
    }
    if causes.len() > MOST_LISTED {
        let more = count(causes.len() - MOST_LISTED, "other cause");
        text.push_str(&format!("        and {more}, which --format json lists\n"));
    }
    if *undecided > 0 {
        let places = count(*undecided, "place");
        text.push_str(&format!(
            "An unknown value decides what runs in {places}, so other code can run there on Shopify\n"
        ));
    }
    if *stand_ins > 0 {
        let objects = count(*stand_ins, "object");
        text.push_str(&format!(
            "{objects} of the real store replaced by one of the sample store\n"
        ));
    }
    for (what, times) in &rendered.left_out {
        text.push_str(&format!("Left out: {what} ({times})\n"));
    }
    for file in &rendered.not_used {
        text.push_str(&format!("Nothing that gate renders uses {file}\n"));
    }
    text.push_str(&format_not_run(rendered));
    text.push_str(
        "gate finds some mistakes. Only Shopify's preview shows whether a page is right\n",
    );
    text
}

/// A mistake in these files isn't found.
fn format_not_run(rendered: &Rendered) -> String {
    let files = &rendered.not_run;
    if files.is_empty() {
        return String::new();
    }
    if !rendered.has_named_files {
        let files = count(files.len(), "Liquid file");
        return format!("No code ran in {files}, which --format json lists under notRun\n");
    }
    let lines = files.iter().map(|file| {
        format!("No code ran in {file}, because no page got to the place that uses it\n")
    });
    lines.collect()
}

/// Empty when the baseline changed nothing.
fn format_baseline(report: &Report) -> String {
    let mut text = String::new();
    if !report.accepted.is_empty() {
        let left_out = count(report.accepted.len(), "accepted finding");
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

/// The way to get more checked: a `{% doc %}` in the snippet, or something clearer in its place.
fn format_unclear_arguments(arguments: &[Place]) -> String {
    let Some(first) = arguments.first() else {
        return String::new();
    };
    format!(
        "gate can't tell what {} for snippets, which leaves code in them unchecked. The first is {}\n",
        match arguments.len() {
            1 => "1 argument holds".to_string(),
            more => format!("{more} arguments hold"),
        },
        format_code(first)
    )
}

fn format_code(place: &Place) -> String {
    let code = &place.code.first_line()[place.code.marked()];
    format!("{}:{}: {code}", place.path, place.start.line)
}

fn count(number: usize, word: &str) -> String {
    let ending = if number == 1 { "" } else { "s" };
    format!("{number} {word}{ending}")
}

#[cfg(test)]
mod tests {
    use super::NEAR;
    use super::cut_far_away;

    #[test]
    fn keeps_the_mark_and_what_is_near_it() {
        // Characters of two bytes, and one lies across each place to cut at.
        let around = "é".repeat(NEAR);
        let line = format!("{around}x{{{{ a }}}}x{around}");
        let start = around.len() + 1;

        let (near_code, marked) = cut_far_away(&line, start..start + 7);

        assert_eq!(&near_code[marked.clone()], "{{ a }}");
        assert!(marked.start >= NEAR && near_code.len() - marked.end >= NEAR - 1);
        assert!(near_code.len() < 2 * NEAR + 10);
        assert_eq!(cut_far_away("{{ a }}", 3..4), ("{{ a }}", 3..4));
    }
}
