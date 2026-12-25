//! Turns what the engine gives back for each part into the report: mistakes, problems and counts.

use std::collections::BTreeSet;

use crate::core::engine::ErrorKind;
use crate::core::engine::LiquidError;
use crate::core::engine::Rendered;
use crate::core::error::Error;
use crate::core::page::PlacedPart;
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
use crate::render::language_run::LanguageRun;
use crate::render::summary::Summary;

/// `runs` has at least one language.
pub fn report_on(mut runs: Vec<LanguageRun>, setup: &ThemeSetup, checks: &Checks) -> Report {
    let mut counted = Counted::default();
    for run in &mut runs {
        // They're only needed here, and take much room.
        let results = std::mem::take(&mut run.results);
        for problem in &run.pages.problems {
            // It's the same in every language.
            if !counted.problems.contains(problem) {
                counted.problems.push(problem.clone());
            }
        }
        counted.add_run(run, results);
    }

    let files = runs.first().map(|run| &run.pages.shared.files);
    let findings = counted.findings;
    let theme_root = &setup.config.theme_root;
    let mut report = Report {
        theme_root: theme_root.clone(),
        findings: files.map_or(Vec::new(), |files| {
            findings.for_report(files, theme_root, checks)
        }),
        files: counted.files.into_iter().collect(),
        rendered: Some(counted.summary.for_report(&runs)),
        problems: counted.problems,
        ..Report::default()
    };
    report.sort_findings();
    report
}

/// What the languages of a run add up to.
#[derive(Default)]
struct Counted {
    problems: Vec<Problem>,
    findings: Findings,
    summary: Summary,
    files: BTreeSet<String>,
    /// What was said about the files that a part asks for: the part, and the file or the reason.
    /// In other states and languages it's mostly the same.
    told: BTreeSet<(String, String)>,
}

impl Counted {
    /// `results` are in the order of the pages' parts.
    fn add_run(&mut self, run: &LanguageRun, results: Vec<Result<Rendered, Error>>) {
        let asks_in_vain = who_asks_in_vain(&run.pages, &run.asked);
        let parts = run.pages.parts.iter().zip(results).zip(&run.asked);
        for (index, ((part, result), asked)) in parts.enumerate() {
            if *asked == Asked::No {
                continue;
            }
            let place = run.place_of(part);
            let rendered = match result {
                Ok(rendered) => rendered,
                Err(error) => {
                    let problem = stopped(&part.render.name, &place, &error);
                    add_problem(&mut self.problems, problem);
                    self.summary.add_begun_files(part, run.pages.files_of(part));
                    continue;
                }
            };
            if part.role == Role::OnlyAsks {
                // Its mistake can be the reason that the wanted part isn't on the page.
                if asks_in_vain.contains(&index) {
                    self.add_errors(rendered.errors, run, part);
                }
                continue;
            }
            self.files.insert(format!("{}.liquid", part.render.name));
            self.add_missing_files(run, part, &rendered);
            self.summary.add(part, &rendered);
            if *asked == Asked::Maybe {
                self.add_doubtful_errors(rendered.errors, &place);
            } else {
                self.add_errors(rendered.errors, run, part);
            }
        }
    }

    fn add_errors(&mut self, errors: Vec<LiquidError>, run: &LanguageRun, part: &PlacedPart) {
        for error in errors {
            if error.kind == ErrorKind::Internal {
                add_problem(
                    &mut self.problems,
                    fault_of_gate(&error, &run.place_of(part)),
                );
            } else {
                self.findings.add(error, run, part);
            }
        }
    }

    /// Those in a section that may not be on the page.
    fn add_doubtful_errors(&mut self, errors: Vec<LiquidError>, place: &str) {
        for error in errors {
            if error.kind == ErrorKind::Internal {
                add_problem(&mut self.problems, fault_of_gate(&error, place));
            } else {
                self.summary.add_doubtful(error);
            }
        }
    }

    /// The sections and the layout that a file asks for, when they aren't there.
    fn add_missing_files(&mut self, run: &LanguageRun, part: &PlacedPart, rendered: &Rendered) {
        let place = run.place_of(part);
        for file in rendered.asked_for.keys() {
            if !run.pages.asked_files.contains(file) && self.is_news(part, file) {
                add_problem(&mut self.problems, not_there(file, &place));
            }
        }
        if part.layout_tags.is_empty() {
            return;
        }
        match layout_of(part, rendered) {
            Ok(Layout::File(file)) if !run.pages.shared.files.contains_key(&file) => {
                if self.is_news(part, &file) {
                    add_problem(&mut self.problems, not_there(&file, &place));
                }
            }
            Ok(_) => {}
            Err(reason) if self.is_news(part, reason) => {
                let reason = format!("the layout of {place}, because {reason}");
                self.summary.leave_out(reason);
            }
            Err(_) => {}
        }
    }

    /// The usual state of the first language comes first.
    fn is_news(&mut self, part: &PlacedPart, what: &str) -> bool {
        let on_page = part.page.as_deref().unwrap_or_default();
        let part = format!("{} on {on_page}", part.written_in());
        self.told.insert((part, what.to_string()))
    }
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
