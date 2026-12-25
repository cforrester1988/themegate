//! Finds an app's theme app extensions. Whatever keeps one from being found is a
//! problem, so a run that missed one never looks clean.

use std::collections::BTreeSet;
use std::path::Path;

use crate::core::project::app_files::describes_theme_extension;
use crate::core::project::app_files::extension_directories;
use crate::core::project::app_files::is_app_file;
use crate::core::project::app_files::is_extension_file;
use crate::core::project::extension_folders::names_in;
use crate::core::project::extension_folders::search;
use crate::core::report::problem::Problem;
use crate::core::report::problem::ProblemCode;

/// Where an app has its extensions when it doesn't say. The first is what Shopify's
/// documentation gives, and the others are how apps write it.
pub const USUAL_DIRECTORIES: [&str; 3] = ["extensions", "extensions/*", "extensions/**"];

#[derive(Default)]
pub struct Extensions {
    /// The folders of the theme app extensions, as paths from the app's folder.
    pub folders: BTreeSet<String>,
    pub problems: Vec<Problem>,
}

/// Follows every `shopify.app*.toml`, because each can name other folders and nothing says
/// which one counts. The app's own folder can hold an extension too.
pub fn find_extensions(app: &Path) -> Result<Extensions, Problem> {
    let names = names_in(app).map_err(|error| Problem::unreadable(".", &error.to_string()))?;
    let mut found = Extensions::default();
    for file in &names {
        if is_app_file(file) {
            found.add_app_file(app, file);
        } else if is_extension_file(file) {
            found.add_extension_file(app, file);
        }
    }
    Ok(found)
}

impl Extensions {
    fn add_app_file(&mut self, app: &Path, file: &str) {
        let mut directories = extension_directories(app, file).unwrap_or_else(|reason| {
            let effect = "gate doesn't know which folders to search for extensions";
            self.add_problem(unusable(file, &format!("{effect}: {reason}")));
            Vec::new()
        });
        if directories.is_empty() {
            directories.push(USUAL_DIRECTORIES[0].to_string());
        }
        for directory in directories {
            let search = search(app, &directory);
            let plain = directory.trim_start_matches("./").trim_end_matches('/');
            let is_usual = USUAL_DIRECTORIES.contains(&plain);
            // An app without extensions often has no folder for them either.
            if !search.has_fitting_folder && search.problems.is_empty() && !is_usual {
                let advice = if has_slash_in_braces(&directory) {
                    "gate can't read a `/` between braces. Write one entry for each"
                } else {
                    "Correct it or take it out"
                };
                let message = format!(
                    "`extension_directories` names {directory}, and no folder fits that. {advice}"
                );
                self.add_problem(unusable(file, &message));
            }
            for problem in search.problems {
                self.add_problem(problem);
            }
            for file in search.files {
                self.add_extension_file(app, &file);
            }
        }
    }

    /// Only a theme app extension counts.
    fn add_extension_file(&mut self, app: &Path, file: &str) {
        let folder = file.rsplit_once('/').map_or(".", |(folder, _)| folder);
        match describes_theme_extension(app, file) {
            Ok(true) => {
                self.folders.insert(folder.to_string());
            }
            Ok(false) => {}
            Err(reason) => {
                let effect = "it isn't known whether this is a theme app extension";
                let message = format!("{effect}, so it wasn't checked: {reason}");
                self.add_problem(unusable(file, &message));
            }
        }
    }

    /// Two app files can lead to the same problem.
    fn add_problem(&mut self, problem: Problem) {
        if !self.problems.contains(&problem) {
            self.problems.push(problem);
        }
    }
}

/// As in `{apps,packages/ui}/extensions`.
fn has_slash_in_braces(directory: &str) -> bool {
    let after_braces = directory.split('{').skip(1);
    let mut in_braces = after_braces.filter_map(|rest| rest.split('}').next());
    in_braces.any(|text| text.contains('/'))
}

fn unusable(file: &str, message: &str) -> Problem {
    Problem {
        path: Some(file.to_string()),
        ..Problem::new(ProblemCode::UnreadableFile, format!("{file}: {message}"))
    }
}

/// An error unless there's a theme app extension in `folder` itself.
pub fn expect_theme_extension(folder: &Path) -> Result<(), Problem> {
    let names = names_in(folder).map_err(|error| Problem::unreadable(".", &error.to_string()))?;
    let mut found = Extensions::default();
    for file in names.iter().filter(|name| is_extension_file(name)) {
        found.add_extension_file(folder, file);
    }
    if !found.folders.is_empty() {
        return Ok(());
    }
    let other_type = Problem::new(
        ProblemCode::NoTheme,
        format!(
            "{} holds an extension of another type. gate checks only theme app extensions",
            folder.display()
        ),
    );
    Err(found.problems.into_iter().next().unwrap_or(other_type))
}
