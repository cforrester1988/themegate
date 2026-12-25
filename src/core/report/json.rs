//! The JSON output, for scripts and coding agents. `docs/output.md` describes it.
//!
//! Scripts depend on these names. Adding a field is fine, but renaming one,
//! removing one or changing what it means needs a higher `SCHEMA_VERSION`.

use serde_json::Map;
use serde_json::Value;
use serde_json::json;

use crate::core::report::CheckedExtension;
use crate::core::report::Coverage;
use crate::core::report::Finding;
use crate::core::report::Place;
use crate::core::report::Position;
use crate::core::report::Report;
use crate::core::report::Severity;
use crate::core::report::Source;
use crate::core::report::fingerprint::Fingerprint;
use crate::core::report::problem::Problem;
use crate::core::report::problem::ProblemCode;
use crate::core::report::rendered::Rendered;

const SCHEMA_VERSION: u32 = 1;

pub fn format(report: &Report) -> String {
    let problems: Vec<Value> = report.problems.iter().map(problem_json).collect();
    let findings: Vec<Value> = report.findings.iter().map(finding_json).collect();
    let mut unchecked = Map::new();
    for coverage in &report.coverage {
        unchecked.insert(coverage.check.clone(), unchecked_json(coverage));
    }

    if let Some(rendered) = &report.rendered {
        unchecked.insert("LiquidError".to_string(), unknown_json(rendered));
    }

    let mut output = json!({
        "schemaVersion": SCHEMA_VERSION,
        "toolVersion": env!("CARGO_PKG_VERSION"),
        "themeCheckVersion": env!("THEME_CHECK_VERSION"),
        "finished": report.is_finished(),
        "problems": problems,
        // Shopify's library doesn't tell when one of its own rules fails.
        "shopifyChecksVerified": false,
        "customChecksSkipped": report.custom_checks_skipped,
        "findings": findings,
        "unchecked": unchecked,
        "summary": {
            "errors": report.count(Severity::Error),
            "warnings": report.count(Severity::Warning),
            "infos": report.count(Severity::Info),
            "filesChecked": report.files.len(),
            "baselined": report.baselined,
            "staleBaseline": report.stale_baseline(),
        },
    });
    if !report.unclear_arguments.is_empty() {
        output["unclearArguments"] = report.unclear_arguments.iter().map(place_json).collect();
    }
    if let Some(extensions) = &report.extensions {
        output["extensions"] = extensions.iter().map(extension_json).collect();
    }
    if let Some(rendered) = &report.rendered {
        output["rendered"] = rendered_json(rendered);
    }
    // The `#` spreads the object over several lines.
    format!("{output:#}\n")
}

fn extension_json(extension: &CheckedExtension) -> Value {
    json!({ "path": extension.path, "filesChecked": extension.files })
}

fn problem_json(problem: &Problem) -> Value {
    let code = match problem.code {
        ProblemCode::WrongOptions => "wrong-options",
        ProblemCode::NoTheme => "no-theme",
        ProblemCode::BadConfig => "bad-config",
        ProblemCode::BadBaseline => "bad-baseline",
        ProblemCode::BadDefinitions => "bad-definitions",
        ProblemCode::Crashed => "crashed",
        ProblemCode::NoObjectList => "no-object-list",
        ProblemCode::NoEngine => "no-engine",
        ProblemCode::UnreadableFile => "unreadable-file",
        ProblemCode::UnreadableSchema => "unreadable-schema",
        ProblemCode::BrokenTemplate => "broken-template",
        ProblemCode::RenderStopped => "render-stopped",
        ProblemCode::BadOutput => "bad-output",
    };
    json!({ "code": code, "message": problem.message, "path": problem.path })
}

fn finding_json(finding: &Finding) -> Value {
    let source = match finding.source {
        Source::Shopify => "shopify",
        Source::Gate => "gate",
    };
    let severity = match finding.severity {
        Severity::Error => "error",
        Severity::Warning => "warning",
        Severity::Info => "info",
    };
    let mut json = json!({
        "check": finding.check,
        "source": source,
        "severity": severity,
        "message": finding.message,
        "hint": finding.hint,
        "path": finding.place.path,
        "start": position_json(finding.place.start),
        "end": position_json(finding.place.end),
        "fingerprint": Fingerprint::of(finding).short(),
        "ambiguous": finding.ambiguous,
    });
    if !finding.seen_in.is_empty() {
        json["seenIn"] = json!(finding.seen_in);
    }
    json
}

fn rendered_json(rendered: &Rendered) -> Value {
    json!({
        "templates": rendered.templates,
        "layouts": rendered.layouts,
        "sections": rendered.sections,
        "unusedSections": rendered.unused_sections,
        "outputs": rendered.outputs,
        "knownOutputs": rendered.known_outputs,
        "undecided": rendered.undecided,
        "standIns": rendered.stand_ins,
        "leftOut": rendered.left_out,
        "notUsed": rendered.not_used,
        "notRun": rendered.not_run,
    })
}

fn unchecked_json(coverage: &Coverage) -> Value {
    let unread_code: Vec<Value> = coverage.unread_code.iter().map(place_json).collect();
    json!({
        "checked": coverage.checked,
        "count": coverage.unchecked.values().sum::<usize>(),
        "reasons": coverage.unchecked,
        "unreadCode": unread_code,
    })
}

/// An error in a tag with an unknown value isn't reported, because the value can be why.
fn unknown_json(rendered: &Rendered) -> Value {
    json!({
        "checked": rendered.known_outputs,
        "count": rendered.unknown.values().sum::<usize>(),
        "reasons": rendered.unknown,
        "unreadCode": [],
    })
}

fn place_json(place: &Place) -> Value {
    json!({
        "path": place.path,
        "start": position_json(place.start),
        "end": position_json(place.end),
    })
}

fn position_json(position: Position) -> Value {
    json!({ "line": position.line, "column": position.column })
}
