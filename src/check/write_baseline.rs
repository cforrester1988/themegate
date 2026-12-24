//! `gate baseline write`: accepts the findings that a theme or an app has now.

use std::path::Path;

use crate::check::apply_baseline;
use crate::check::check_project;
use crate::check::print_messages;
use crate::core::baseline::Baseline;
use crate::core::message::print_message;
use crate::core::project;
use crate::core::project::Project;
use crate::core::report::Finding;
use crate::core::report::Format;
use crate::core::report::Report;
use crate::core::report::problem::Problem;
use crate::core::report::problem::ProblemCode;

/// Returns the text to print and the code to end with, or the problem that kept it
/// from starting. The file changes only when the code is 0.
pub fn write_baseline(path: &Path, accept_new: bool) -> Result<(String, u8), Problem> {
    let bad_baseline = |error| Problem::new(ProblemCode::BadBaseline, error);
    let project = project::find_project(path)?;
    if matches!(project, Project::Extension(_)) {
        let message = "An app has one baseline for all its extensions. Give the app's folder, \
                       not the extension's.";
        return Err(Problem::new(ProblemCode::BadBaseline, message));
    }
    let folder = project.folder();
    let old = Baseline::read(folder).map_err(bad_baseline)?;

    let mut report = check_project(&project)?;
    print_messages(&report);
    if !report.is_finished() {
        print_message(
            "The baseline wasn't written, because there can be more to find. Fix what's named \
             above first. A section or block with a broken schema can also go under `ignore` in \
             .theme-check.yml, which leaves it unchecked.",
        );
        return Ok((String::new(), 2));
    }

    // The first time, asking for the file is what accepts the findings.
    let may_add = accept_new || old.is_none();
    let old = old.unwrap_or_default();
    let found = Baseline::accepting(&report.findings);
    // From here on, the report holds only what isn't accepted yet.
    apply_baseline(&old, &mut report);
    let has_new = report.findings.iter().any(|finding| !finding.hides_others);
    if has_new && !may_add {
        print_message(
            "The baseline wasn't written, because these findings are new. Fix them, or accept \
             them too with `gate baseline write --accept-new`.",
        );
        return Ok((report.format(Format::Text), 1));
    }

    let new = if report.broken_files.is_empty() {
        found
    } else {
        // What wasn't found can come back once those files are readable again.
        found.or(&old)
    };
    new.write(folder).map_err(bad_baseline)?;
    let text = format!(
        "Wrote {}.\nAccepted findings: {} ({} added, {} taken out)\n{}{}",
        Baseline::path_in(folder).display(),
        new.total(),
        new.count_missing_in(&old),
        old.count_missing_in(&new),
        describe_kept(&report),
        describe_refused(&report.findings),
    );
    Ok((text, 0))
}

/// Says why findings that weren't found are still accepted. Empty when there are none.
fn describe_kept(report: &Report) -> String {
    if report.broken_files.is_empty() {
        return String::new();
    }
    format!(
        "\n{} of them can't be seen now but may be there, because Shopify's parser can't read \
         these files. Run this again once they're fixed:\n  {}\n",
        report.not_found,
        report.broken_files.join("\n  ")
    )
}

/// Names the findings that can't be accepted. Empty when there are none.
fn describe_refused(findings: &[Finding]) -> String {
    let mut text = String::new();
    for finding in findings.iter().filter(|finding| finding.hides_others) {
        let place = &finding.place;
        text.push_str(&format!(
            "  {}:{}:{}: {}\n",
            place.path, place.start.line, place.start.column, finding.check
        ));
    }
    if text.is_empty() {
        return text;
    }
    format!(
        "\nNot accepted, because Shopify's parser can't read these files and other mistakes in \
         them stay unseen. `gate check` goes on showing them:\n{text}"
    )
}
