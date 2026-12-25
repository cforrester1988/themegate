//! `gate render`: renders the parts of a theme's pages and reports what goes wrong.

mod asked;
mod findings;
mod summary;

use std::collections::BTreeSet;
use std::path::Path;

use crate::core::crash::catch_crash;
use crate::core::engine::Engine;
use crate::core::engine::ErrorKind;
use crate::core::engine::LiquidError;
use crate::core::engine::Render;
use crate::core::engine::Rendered;
use crate::core::engine::installed_folder;
use crate::core::engine::side_by_side::engines_for_this_computer;
use crate::core::engine::store::sample::sample_store;
use crate::core::error::Error;
use crate::core::message::print_message;
use crate::core::objects::list::ObjectList;
use crate::core::page::ThemePages;
use crate::core::page::layouts::Layout;
use crate::core::page::read_pages;
use crate::core::project;
use crate::core::project::Project;
use crate::core::report::Format;
use crate::core::report::Report;
use crate::core::report::Severity;
use crate::core::report::problem::Problem;
use crate::core::report::problem::ProblemCode;
use crate::core::report::problem::add_problem;
use crate::core::shopify::theme_setup::ThemeSetup;
use crate::core::shopify::theme_setup::set_up;
use crate::render::asked::Asked;
use crate::render::asked::layout_of;
use crate::render::asked::who_is_asked_for;
use crate::render::findings::Checks;
use crate::render::findings::Findings;
use crate::render::findings::path_of;
use crate::render::summary::Summary;

/// Returns the text to print and the code to end with, or the problem that kept anything
/// from being rendered.
pub fn run(path: &Path, fail_level: Severity, format: Format) -> Result<(String, u8), Problem> {
    let Project::Theme(folder) = project::find_project(path)? else {
        let message = "gate render needs a theme. The blocks of an app are part of a page only \
                       in a theme that uses them";
        return Err(Problem::new(ProblemCode::NoTheme, message));
    };
    let setup = set_up(&folder)?;
    project::expect_theme(&setup.config.theme_root)?;
    // Reading a file can bring down Shopify's library (AR7).
    let report = catch_crash(|| render_theme(&setup)).map_err(|message| {
        let message = format!("gate crashed while rendering the theme. Its message: {message}");
        Problem::new(ProblemCode::Crashed, message)
    })??;
    for problem in &report.problems {
        print_message(&format!("Not finished: {}", problem.message));
    }
    Ok((report.format(format), report.exit_code(fail_level)))
}

fn render_theme(setup: &ThemeSetup) -> Result<Report, Problem> {
    let theme_root = &setup.config.theme_root;
    let checks =
        Checks::read(&setup.config).map_err(|error| Problem::new(ProblemCode::BadConfig, error))?;
    let list = ObjectList::read(&setup.object_list).map_err(no_object_list)?;
    let store = sample_store(&list).map_err(no_object_list)?;
    let pages = read_pages(
        theme_root,
        &setup.object_list,
        &list,
        store,
        checks.need_strict_names(),
    )?;

    let no_engine = |error: Error| Problem::new(ProblemCode::NoEngine, error);
    let engine = Engine::load(&installed_folder().map_err(no_engine)?).map_err(no_engine)?;
    let renders: Vec<Render> = pages.parts.iter().map(|one| one.render.clone()).collect();
    let engines = engines_for_this_computer();
    let results = engine
        .render_side_by_side(&pages.shared, &renders, engines)
        .map_err(no_engine)?;
    Ok(report_on(&pages, results, setup, &checks))
}

/// Only a list from Shopify that is newer than gate can bring this about.
fn no_object_list(reason: impl ToString) -> Problem {
    let reason = reason.to_string();
    let message = format!("gate can't use Shopify's object list. Update gate. {reason}");
    Problem::new(ProblemCode::NoObjectList, message)
}

/// `results` are in the order of the pages' parts.
fn report_on(
    pages: &ThemePages,
    results: Vec<Result<Rendered, Error>>,
    setup: &ThemeSetup,
    checks: &Checks,
) -> Report {
    let asked = who_is_asked_for(pages, &results);
    let mut problems = pages.problems.clone();
    let mut findings = Findings::default();
    let mut summary = Summary::default();
    let mut files = BTreeSet::new();
    for ((part, result), asked) in pages.parts.iter().zip(results).zip(&asked) {
        if *asked == Asked::No {
            continue;
        }
        let place = part.place();
        let rendered = match result {
            Ok(rendered) => rendered,
            Err(error) => {
                add_problem(&mut problems, stopped(&part.render.name, &place, &error));
                continue;
            }
        };
        files.insert(format!("{}.liquid", part.render.name));
        for file in rendered.asked_for.keys() {
            if !pages.asked_files.contains(file) {
                add_problem(&mut problems, not_there(file, &place));
            }
        }
        if !part.layout_tags.is_empty() {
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
                findings.add(error, &place);
            }
        }
    }

    let summary = summary.for_report(pages, &asked);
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
