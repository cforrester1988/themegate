//! `gate render`: renders the parts of a theme's pages and reports what goes wrong.

mod asked;
mod findings;
mod language_run;
mod languages;
mod outcome;
mod output_folder;
mod output_names;
mod summary;

use std::collections::BTreeSet;
use std::path::PathBuf;

use crate::core::crash::catch_crash;
use crate::core::engine::Engine;
use crate::core::engine::installed_folder;
use crate::core::engine::store::own_data::add_data_of_theme;
use crate::core::engine::store::sample::sample_store;
use crate::core::error::Error;
use crate::core::message::print_message;
use crate::core::objects::list::ObjectList;
use crate::core::page::PageChoice;
use crate::core::page::Role;
use crate::core::page::read_pages;
use crate::core::project;
use crate::core::project::Project;
use crate::core::project::theme_of_files::find_theme_of;
use crate::core::report::Format;
use crate::core::report::Report;
use crate::core::report::Severity;
use crate::core::report::problem::Problem;
use crate::core::report::problem::ProblemCode;
use crate::core::shopify::theme_setup::ThemeSetup;
use crate::core::shopify::theme_setup::set_up;
use crate::render::asked::Asked;
use crate::render::findings::Checks;
use crate::render::language_run::LanguageRun;
use crate::render::languages::choose_languages;
use crate::render::outcome::report_on;
use crate::render::output_folder::OutputFolder;
use crate::render::output_names::OutputNames;

/// What the user asks for.
pub struct Wanted {
    /// A theme's folder or files in one.
    pub paths: Vec<PathBuf>,
    /// The only language to render, such as `fr`.
    pub language: Option<String>,
    /// The folder that gets the HTML.
    pub output: Option<PathBuf>,
}

/// Returns the text to print and the code to end with, or the problem that kept anything
/// from being rendered.
pub fn run(wanted: &Wanted, fail_level: Severity, format: Format) -> Result<(String, u8), Problem> {
    let (folder, named) = theme_and_files(&wanted.paths)?;
    let setup = set_up(&folder)?;
    project::expect_theme(&setup.config.theme_root)?;
    let output = wanted
        .output
        .as_deref()
        .map(OutputFolder::open)
        .transpose()?;
    // Reading a file can bring down Shopify's library (AR7).
    let language = wanted.language.as_deref();
    let rendered =
        catch_crash(|| render_theme(&setup, named.as_ref(), language)).map_err(|message| {
            let message = format!("gate crashed while rendering the theme. Its message: {message}");
            Problem::new(ProblemCode::Crashed, message)
        })?;
    let (mut report, files) = rendered?;
    let is_finished = report.problems.is_empty();
    if let Some(output) = &output
        && is_finished
        && let Err(problem) = output.write(&files)
    {
        report.problems.push(problem);
    }
    for problem in &report.problems {
        print_message(&format!("Not finished: {}", problem.message));
    }
    if output.is_some() && !is_finished {
        print_message("The folder for the HTML is as it was, because the run isn't finished");
    }
    Ok((report.format(format), report.exit_code(fail_level)))
}

/// The folder of the theme, and the files that the user named, by their path in it.
fn theme_and_files(paths: &[PathBuf]) -> Result<(PathBuf, Option<BTreeSet<String>>), Problem> {
    if let [path] = paths
        && !path.is_file()
    {
        // A path to nothing is more likely to be a file when it has an ending.
        if !path.exists() && path.extension().is_some() {
            find_theme_of(paths)?;
        }
        let Project::Theme(folder) = project::find_project(path)? else {
            let message = "gate render needs a theme. The blocks of an app are part of a page \
                           only in a theme that uses them";
            return Err(Problem::new(ProblemCode::NoTheme, message));
        };
        return Ok((folder, None));
    }
    if let Some(folder) = paths.iter().find(|path| path.is_dir()) {
        let message = format!(
            "{} is a folder. Name either one theme's folder or files in a theme",
            folder.display()
        );
        return Err(Problem::new(ProblemCode::WrongOptions, message));
    }
    let (folder, files) = find_theme_of(paths)?;
    Ok((folder, Some(files)))
}

/// Gives the HTML too, with the path that each piece gets in the output folder.
fn render_theme(
    setup: &ThemeSetup,
    named: Option<&BTreeSet<String>>,
    language: Option<&str>,
) -> Result<(Report, Vec<(String, String)>), Problem> {
    let theme_root = &setup.config.theme_root;
    let checks =
        Checks::read(&setup.config).map_err(|error| Problem::new(ProblemCode::BadConfig, error))?;
    let list = ObjectList::read(&setup.object_list).map_err(no_object_list)?;
    let mut store = sample_store(&list).map_err(no_object_list)?;
    add_data_of_theme(&mut store, theme_root, &list)?;
    let languages = choose_languages(theme_root, &store, language)?;

    let no_engine = |error: Error| Problem::new(ProblemCode::NoEngine, error);
    let engine = Engine::load(&installed_folder().map_err(no_engine)?).map_err(no_engine)?;
    let mut runs = Vec::new();
    let mut not_used = Vec::new();
    for language in &languages.rendered {
        let is_first = runs.is_empty();
        let wanted = PageChoice {
            language,
            states: is_first,
            skips_unchanged: true,
            strict_names: checks.need_strict_names(),
        };
        let mut pages = read_pages(
            theme_root,
            &setup.object_list,
            &list,
            store.clone(),
            &wanted,
        )?;
        if let Some(named) = named {
            // It's the same in every language.
            not_used = pages.mark_what_uses(named);
            pages.drop_unneeded();
        }
        let is_default = *language == languages.default;
        let run = LanguageRun::render(&engine, pages, language, is_first, is_default);
        runs.push(run.map_err(no_engine)?);
    }

    let files = html_files(&runs);
    let mut report = report_on(runs, setup, &checks);
    if let Some(rendered) = &mut report.rendered {
        // For a whole run, `leftOut` names the section groups.
        let is_asked = |file: &String| match named {
            Some(named) => named.contains(file),
            None => file.ends_with(".liquid"),
        };
        rendered
            .not_run
            .retain(|file| is_asked(file) && !not_used.contains(file));
        rendered.not_used = not_used;
        rendered.has_named_files = named.is_some();
        for language in &languages.without_texts {
            let reason = format!("the language {language}, which the theme has no file for");
            rendered.left_out.insert(reason, 1);
        }
    }
    Ok((report, files))
}

fn html_files(runs: &[LanguageRun]) -> Vec<(String, String)> {
    let mut names = OutputNames::default();
    let mut files = Vec::new();
    for run in runs {
        // The first one is in the folder itself, so that it can be compared with other runs.
        let language = (!run.is_first).then_some(run.language.as_str());
        for ((part, asked), result) in run.pages.parts.iter().zip(&run.asked).zip(&run.results) {
            if let Ok(rendered) = result
                && *asked != Asked::No
                && part.role == Role::Wanted
            {
                files.push((names.name_for(part, language), rendered.text.clone()));
            }
        }
    }
    files
}

/// Only a list from Shopify that is newer than gate can bring this about.
fn no_object_list(reason: impl ToString) -> Problem {
    let reason = reason.to_string();
    let message = format!("gate can't use Shopify's object list. Update gate. {reason}");
    Problem::new(ProblemCode::NoObjectList, message)
}
