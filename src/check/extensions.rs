//! Checks an app's theme app extensions and puts what it finds in one report.

use std::path::Path;

use crate::check::check_folder;
use crate::core::project::FolderKind;
use crate::core::project::app_paths::full_path;
use crate::core::project::find_extensions::expect_theme_extension;
use crate::core::project::find_extensions::find_extensions;
use crate::core::report::CheckedExtension;
use crate::core::report::Report;
use crate::core::report::problem::Problem;

/// Fails only when the app's folder can't be read. An extension that can't be checked is a
/// problem in the report, beside what was found in the others.
pub fn check_app(app: &Path) -> Result<Report, Problem> {
    let found = find_extensions(app)?;
    let mut report = Report {
        theme_root: app.to_path_buf(),
        extensions: Some(Vec::new()),
        problems: found.problems,
        ..Report::default()
    };
    for folder in &found.folders {
        let root = full_path(app, folder);
        match check_folder(&root, FolderKind::Extension) {
            Ok(extension) => {
                let others = found.folders.iter().filter(|other| *other != folder);
                report.add_extension(folder, &root, extension, &others.collect::<Vec<_>>());
            }
            Err(problem) => report.problems.push(Problem {
                message: format!("{folder} wasn't checked: {}", problem.message),
                path: Some(folder.clone()),
                ..problem
            }),
        }
    }
    report.sort_findings();
    Ok(report)
}

/// Checks the extension in the folder itself. Its paths start there, as a theme's do.
pub fn check_extension(folder: &Path) -> Result<Report, Problem> {
    expect_theme_extension(folder)?;
    let mut report = check_folder(folder, FolderKind::Extension)?;
    report.extensions = Some(vec![CheckedExtension {
        path: ".".to_string(),
        files: report.files.len(),
    }]);
    Ok(report)
}
