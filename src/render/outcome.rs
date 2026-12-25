//! Turns what the engine gives back for each part into the report: mistakes, problems and counts.

use std::collections::BTreeSet;

use crate::core::engine::ErrorKind;
use crate::core::engine::LiquidError;
use crate::core::engine::Rendered;
use crate::core::error::Error;
use crate::core::page::Role;
use crate::core::page::ThemePages;
use crate::core::page::layouts::Layout;
use crate::core::report::Report;
use crate::core::report::problem::Problem;
use crate::core::report::problem::ProblemCode;
use crate::core::report::problem::add_problem;
use crate::core::shopify::theme_setup::ThemeSetup;
use crate::render::asked::Asked;
use crate::render::asked::layout_of;
use crate::render::findings::Checks;
use crate::render::findings::Findings;
use crate::render::findings::path_of;
use crate::render::summary::Summary;

/// `results` are in the order of the pages' parts.
pub fn report_on(
    pages: &ThemePages,
    asked: &[Asked],
    results: Vec<Result<Rendered, Error>>,
    setup: &ThemeSetup,
    checks: &Checks,
) -> Report {
    let mut problems = pages.problems.clone();
    let mut findings = Findings::default();
    let mut summary = Summary::default();
    let mut files = BTreeSet::new();
    let asks_in_vain = who_asks_in_vain(pages, asked);
    for (index, ((part, result), asked)) in pages.parts.iter().zip(results).zip(asked).enumerate() {
        if *asked == Asked::No {
            continue;
        }
        let place = part.place();
        let rendered = match result {
            Ok(rendered) => rendered,
            Err(error) => {
                add_problem(&mut problems, stopped(&part.render.name, &place, &error));
                summary.add_begun_files(part, pages.files_of(part));
                continue;
            }
        };
        if part.role == Role::OnlyAsks {
            // Its mistake can be the reason that the wanted part isn't on the page.
            if asks_in_vain.contains(&index) {
                for error in rendered.errors {
                    if error.kind == ErrorKind::Internal {
                        add_problem(&mut problems, fault_of_gate(&error, &place));
                    } else {
                        findings.add(error, part);
                    }
                }
            }
            continue;
        }
        files.insert(format!("{}.liquid", part.render.name));
        for file in rendered.asked_for.keys() {
            if !pages.asked_files.contains(file) {
                add_problem(&mut problems, not_there(file, &place));
            }
        }
        // In other states it's the same layout.
        if !part.layout_tags.is_empty() && part.state.is_none() {
            match layout_of(part, &rendered) {
                Ok(Layout::File(file)) if !pages.shared.files.contains_key(&file) => {
                    add_problem(&mut problems, not_there(&file, &place));
                }
                Ok(_) => {}
                Err(reason) => {
                    summary.leave_out(format!("the layout of {place}, because {reason}"))
                }
            }
        }
        summary.add(part, &rendered);
        for error in rendered.errors {
            if error.kind == ErrorKind::Internal {
                add_problem(&mut problems, fault_of_gate(&error, &place));
            } else if *asked == Asked::Maybe {
                summary.add_doubtful(error);
            } else {
                findings.add(error, part);
            }
        }
    }

    let summary = summary.for_report(pages, asked);
    let mut report = Report {
        theme_root: setup.config.theme_root.clone(),
        findings: findings.for_report(&pages.shared.files, &setup.config.theme_root, checks),
        files: files.into_iter().collect(),
        rendered: Some(summary),
        problems,
        ..Report::default()
    };
    report.sort_findings();
    report
}

/// The places of the parts, such as layouts, that were rendered to ask for another one and
/// didn't put it on the page.
fn who_asks_in_vain(pages: &ThemePages, asked: &[Asked]) -> BTreeSet<usize> {
    let parts = pages.parts.iter().zip(asked);
    let missing = parts.filter(|(_, asked)| **asked == Asked::No);
    let askers = missing.filter_map(|(part, _)| part.asked_by.as_ref());
    askers.map(|asked_by| asked_by.part).collect()
}

/// Ruby failed where it shouldn't, so what the tag prints isn't known.
fn fault_of_gate(error: &LiquidError, seen_in: &str) -> Problem {
    let path = path_of(&error.name);
    let line = error.line.unwrap_or(1);
    let message = format!(
        "{path}:{line}: gate or Liquid itself failed at this tag, in {seen_in}, so what it prints \
         isn't known. That's rarely a mistake in the theme. Its message: {}",
        error.message
    );
    Problem {
        path: Some(path),
        ..Problem::new(ProblemCode::Crashed, message)
    }
}

fn stopped(name: &str, place: &str, error: &Error) -> Problem {
    Problem {
        path: Some(path_of(name)),
        ..Problem::new(
            ProblemCode::RenderStopped,
            format!("{place} didn't finish: {error}"),
        )
    }
}

/// Shopify prints an error in its place.
fn not_there(file: &str, place: &str) -> Problem {
    Problem {
        path: Some(file.to_string()),
        ..Problem::new(
            ProblemCode::BrokenTemplate,
            format!("{place} asks for {file}, which isn't there"),
        )
    }
}
