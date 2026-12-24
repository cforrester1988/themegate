//! Finds an app's theme app extensions. Whatever keeps one from being found is a
//! problem, so a run that missed one never looks clean.

use std::collections::BTreeSet;
use std::path::Path;

use crate::core::project::app_files::describes_theme_extension;
use crate::core::project::app_files::extension_directories;
use crate::core::project::app_files::is_app_file;
use crate::core::project::app_files::is_extension_file;
use crate::core::project::extension_folders::USUAL_FOLDER;
use crate::core::project::extension_folders::names_in;
use crate::core::project::extension_folders::search;
use crate::core::report::problem::Problem;
use crate::core::report::problem::ProblemCode;
use crate::core::report::problem::add_problem;

#[derive(Default)]
pub struct Extensions {
    /// The folders of the theme app extensions, as paths from the app's folder.
    pub folders: BTreeSet<String>,
    pub problems: Vec<Problem>,
}

/// Follows every `shopify.app*.toml`, because each can name other folders and nothing says
/// which one counts.
pub fn find_extensions(app: &Path) -> Result<Extensions, Problem> {
    let names = names_in(app).map_err(|error| Problem::unreadable(".", &error.to_string()))?;
    let mut found = Extensions::default();
    for file in names.iter().filter(|name| is_app_file(name)) {
        let mut directories = extension_directories(app, file).unwrap_or_else(|reason| {
            let effect = "gate doesn't know which folders to search for extensions";
            found.add_problem(file, &format!("{effect}: {reason}"));
            Vec::new()
        });
        if directories.is_empty() {
            directories.push(USUAL_FOLDER.to_string());
        }
        for directory in directories {
            found.add_directory(app, file, &directory);
        }
    }
    Ok(found)
}

impl Extensions {
    fn add_directory(&mut self, app: &Path, app_file: &str, directory: &str) {
        let Some(search) = search(app, directory) else {
            let message = format!(
                "`extension_directories` names {directory}, and there's no such folder. Correct \
                 the path or take it out"
            );
            self.add_problem(app_file, &message);
            return;
        };
        for problem in search.problems {
            add_problem(&mut self.problems, problem);
        }
        for file in search.files {
            self.add_file(app, &file);
        }
    }

    /// `file` describes an extension. Only that of a theme app extension counts.
    pub fn add_file(&mut self, app: &Path, file: &str) {
        let folder = file.rsplit_once('/').map_or(".", |(folder, _)| folder);
        match describes_theme_extension(app, file) {
            Ok(true) => {
                self.folders.insert(folder.to_string());
            }
            Ok(false) => {}
            Err(reason) => {
                let effect = "it isn't known whether this is a theme app extension";
                self.add_problem(file, &format!("{effect}, so it wasn't checked: {reason}"));
            }
        }
    }

    fn add_problem(&mut self, file: &str, message: &str) {
        let problem = Problem {
            path: Some(file.to_string()),
            ..Problem::new(ProblemCode::UnreadableFile, format!("{file}: {message}"))
        };
        // Two app files can lead to the same extension.
        if !self.problems.contains(&problem) {
            self.problems.push(problem);
        }
    }
}

/// An error unless there's a theme app extension in `folder` itself.
pub fn expect_theme_extension(folder: &Path) -> Result<(), Problem> {
    let names = names_in(folder).map_err(|error| Problem::unreadable(".", &error.to_string()))?;
    let mut found = Extensions::default();
    for file in names.iter().filter(|name| is_extension_file(name)) {
        found.add_file(folder, file);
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
