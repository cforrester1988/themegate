//! The output for GitHub Actions: a line for each finding, which GitHub shows as
//! an annotation beside the code. The form is described under "Workflow commands
//! for GitHub Actions" in GitHub's documentation.

use std::path::Path;

use crate::core::project::app_paths::full_path;
use crate::core::report::AMBIGUOUS;
use crate::core::report::Finding;
use crate::core::report::NO_EXTENSION;
use crate::core::report::Report;
use crate::core::report::Severity;
use crate::core::report::problem::Problem;

pub fn format(report: &Report) -> String {
    let mut text = String::new();
    for problem in &report.problems {
        text.push_str(&format_problem(problem));
    }
    if report.has_nothing_to_check() {
        text.push_str(&format!("::notice title=gate::{NO_EXTENSION}\n"));
    }
    for finding in &report.findings {
        text.push_str(&format_finding(finding, &report.theme_root));
    }
    text
}

fn format_problem(problem: &Problem) -> String {
    let message = escape_message(&problem.message);
    format!("::error title=gate didn't finish::{message}\n")
}

fn format_finding(finding: &Finding, theme_root: &Path) -> String {
    let level = match finding.severity {
        Severity::Error => "error",
        Severity::Warning => "warning",
        Severity::Info => "notice",
    };
    // The theme can be anywhere in the repository. GitHub turns a full path into
    // one that starts at the repository, so it finds the file.
    let file = full_path(theme_root, &finding.place.path);
    let file = escape_property(&file.to_string_lossy());
    let title = escape_property(&finding.check);
    let place = format_place(finding);

    let mut message = finding.message.clone();
    if let Some(hint) = &finding.hint {
        message.push_str(&format!("\n{hint}"));
    }
    if !finding.seen_in.is_empty() {
        message.push_str(&format!("\nSeen in {}", finding.seen_in.join(", ")));
    }
    if finding.ambiguous {
        message.push_str(&format!("\n{AMBIGUOUS}"));
    }
    let message = escape_message(&message);
    format!("::{level} file={file},{place},title={title}::{message}\n")
}

/// GitHub ignores the columns of a place that goes on over several lines, and the
/// whole place when it ends before it starts, as it can for a tag that's never closed.
fn format_place(finding: &Finding) -> String {
    let (start, end) = (finding.place.start, finding.place.end);
    let (line, column) = (start.line, start.column);
    if end.line > line {
        format!("line={line},endLine={}", end.line)
    } else if end >= start {
        format!(
            "line={line},endLine={line},col={column},endColumn={}",
            end.column
        )
    } else {
        format!("line={line},col={column}")
    }
}

fn escape_message(text: &str) -> String {
    // The percent sign first, or it would change what the others are replaced by.
    text.replace('%', "%25")
        .replace('\r', "%0D")
        .replace('\n', "%0A")
}

/// In a property, a comma would start the next one, and two colons the message.
fn escape_property(text: &str) -> String {
    escape_message(text).replace(':', "%3A").replace(',', "%2C")
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::format_finding;
    use crate::core::report::Finding;
    use crate::core::report::Place;
    use crate::core::report::Position;
    use crate::core::report::Severity;
    use crate::core::report::Source;
    use crate::core::report::code::Code;

    fn annotation(start: (usize, usize), end: (usize, usize)) -> String {
        let to_position = |(line, column)| Position { line, column };
        let finding = Finding {
            check: "Example".to_string(),
            source: Source::Gate,
            severity: Severity::Info,
            message: "50% off: a, b\r\n::error::no".to_string(),
            hint: Some("Did you mean `c`?".to_string()),
            seen_in: Vec::new(),
            place: Place {
                path: "snippets/a, 5%: b.liquid".to_string(),
                start: to_position(start),
                end: to_position(end),
                code: Code::new(&"".into(), 0, 0),
            },
            hides_others: false,
            ambiguous: false,
        };
        format_finding(&finding, Path::new("/repository/theme"))
    }

    #[test]
    fn characters_with_a_meaning_are_escaped() {
        assert_eq!(
            annotation((3, 5), (3, 9)),
            "::notice file=/repository/theme/snippets/a%2C 5%25%3A b.liquid,\
             line=3,endLine=3,col=5,endColumn=9,title=Example\
             ::50%25 off: a, b%0D%0A::error::no%0ADid you mean `c`?\n"
        );
    }

    #[test]
    fn a_place_has_only_what_github_accepts() {
        assert!(annotation((3, 5), (4, 1)).contains(",line=3,endLine=4,title="));
        assert!(annotation((3, 5), (1, 1)).contains(",line=3,col=5,title="));
    }
}
