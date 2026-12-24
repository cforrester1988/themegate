//! `gate render`: renders the sections of a theme's pages and reports what goes wrong.

mod findings;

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
use crate::core::page::PlacedSection;
use crate::core::page::ThemePages;
use crate::core::page::read_pages;
use crate::core::project;
use crate::core::project::Project;
use crate::core::report::Format;
use crate::core::report::Report;
use crate::core::report::Severity;
use crate::core::report::problem::Problem;
use crate::core::report::problem::ProblemCode;
use crate::core::report::problem::add_problem;
use crate::core::report::rendered;
use crate::core::shopify::theme_setup::ThemeSetup;
use crate::core::shopify::theme_setup::set_up;
use crate::render::findings::Checks;
use crate::render::findings::Findings;
use crate::render::findings::path_of;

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
    let renders: Vec<Render> = pages
        .sections
        .iter()
        .map(|one| one.render.clone())
        .collect();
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

/// `results` are in the order of the pages' sections.
fn report_on(
    pages: &ThemePages,
    results: Vec<Result<Rendered, Error>>,
    setup: &ThemeSetup,
    checks: &Checks,
) -> Report {
    let mut problems = pages.problems.clone();
    let mut findings = Findings::default();
    let mut summary = rendered::Rendered {
        stand_ins: pages.stand_ins,
        ..rendered::Rendered::default()
    };
    // A snippet can be on many pages, and each place counts once.
    let mut unknown_places = BTreeSet::new();
    let mut undecided_places = BTreeSet::new();
    let mut files = BTreeSet::new();
    let mut templates = BTreeSet::new();
    for (section, result) in pages.sections.iter().zip(results) {
        let rendered = match result {
            Ok(rendered) => rendered,
            Err(error) => {
                add_problem(&mut problems, stopped(section, &error));
                continue;
            }
        };
        summary.sections += 1;
        summary.known_outputs += rendered.outputs.known;
        summary.outputs += rendered.outputs.known + rendered.outputs.unknown;
        templates.insert(&section.template);
        files.insert(format!("{}.liquid", section.render.name));
        let seen_in = format!("{} ({})", section.template, section.name);
        for error in rendered.errors {
            if error.kind == ErrorKind::Internal {
                add_problem(&mut problems, fault_of_gate(&error, &seen_in));
            } else {
                findings.add(error, &seen_in);
            }
        }
        for value in rendered.unknown_values {
            unknown_places.insert((value.cause, value.name, value.line));
        }
        for place in rendered.undecided_places {
            undecided_places.insert((place.name, place.line));
        }
    }

    summary.templates = templates.len();
    summary.undecided = undecided_places.len();
    for (cause, ..) in unknown_places {
        *summary.unknown.entry(cause).or_default() += 1;
    }
    for reason in &pages.left_out {
        *summary.left_out.entry(reason.clone()).or_default() += 1;
    }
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

fn stopped(section: &PlacedSection, error: &Error) -> Problem {
    let message = format!(
        "In {}, the section {}: {error}",
        section.template, section.name
    );
    Problem {
        path: Some(format!("{}.liquid", section.render.name)),
        ..Problem::new(ProblemCode::RenderStopped, message)
    }
}
