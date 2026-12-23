//! `gate baseline write`: accepts the findings that a theme has now.

use std::path::Path;

use crate::check::check_theme;
use crate::check::print_messages;
use crate::core::baseline::Baseline;
use crate::core::message::print_message;
use crate::core::project;
use crate::core::report::Finding;
use crate::core::report::Format;
use crate::core::report::problem::Problem;
use crate::core::report::problem::ProblemCode;

/// Returns the text to print and the code to end with, or the problem that kept it
/// from starting. The file changes only when the code is 0.
pub fn write_baseline(path: &Path, accept_new: bool) -> Result<(String, u8), Problem> {
    let bad_baseline = |error| Problem::new(ProblemCode::BadBaseline, error);
    let folder = project::find_folder(path)?;
    let old = Baseline::read(&folder).map_err(bad_baseline)?;

    let mut report = check_theme(&folder)?;
    print_messages(&report);
    if !report.is_finished() {
        print_message("The baseline wasn't written, because there can be more to find.");
        return Ok((String::new(), 2));
    }

    let mut new = Baseline::accepting(&report.findings);
    // The first time, asking for the file is what accepts the findings.
    let may_add = accept_new || old.is_none();
    let old = old.unwrap_or_default();
    new.keep_unseen(&old, &report.findings);
    // What stays in the report isn't accepted yet.
    old.leave_out_accepted(&mut report);
    let has_new = report.findings.iter().any(|finding| !finding.hides_others);
    if has_new && !may_add {
        print_message(
            "The baseline wasn't written, because these findings are new. Fix them, or accept \
             them too with `gate baseline write --accept-new`.",
        );
        return Ok((report.format(Format::Text), 1));
    }

    new.write(&folder).map_err(bad_baseline)?;
    let removed = report.stale_baseline;
    let text = format!(
        "Wrote {}.\nAccepted findings: {} ({} added, {removed} taken out)\n{}",
        Baseline::path_in(&folder).display(),
        new.total(),
        new.total() + removed - old.total(),
        describe_refused(&report.findings),
    );
    Ok((text, 0))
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
