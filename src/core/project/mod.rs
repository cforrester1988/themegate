//! Tells what a folder holds: a theme, an app or one of an app's extensions.

pub mod all_files;
pub mod app_files;
pub mod app_paths;
pub mod extension_folders;
pub mod files;
pub mod files_by_path;
pub mod find_extensions;
pub mod replace_file;
pub mod schema_text;
pub mod theme_of_files;
mod toml_file;

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::core::project::app_files::is_app_file;
use crate::core::project::app_files::is_extension_file;
use crate::core::report::problem::Problem;
use crate::core::report::problem::ProblemCode;
use crate::core::shopify::config;

/// The folders that Shopify's CLI looks for to recognise a theme.
pub const THEME_FOLDERS: [&str; 3] = ["config", "layout", "templates"];

/// What the user asked to check. Every folder is an absolute path.
pub enum Project {
    /// A theme, or a folder whose config has a `root` that points to one.
    Theme(PathBuf),
    /// One extension of an app. Whether it's a theme app extension isn't known yet.
    Extension(PathBuf),
    App(PathBuf),
}

/// Whose files are in a folder that is checked. An app itself has none to check.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FolderKind {
    Theme,
    Extension,
}

impl Project {
    pub fn folder(&self) -> &Path {
        match self {
            Project::Theme(folder) | Project::Extension(folder) | Project::App(folder) => folder,
        }
    }
}

/// A folder can hold several of these. A theme comes first, and an app before its own
/// extensions. Any other folder is refused before all the files in it are searched.
pub fn find_project(path: &Path) -> Result<Project, Problem> {
    let folder = match fs::canonicalize(path) {
        Ok(folder) if folder.is_dir() => folder,
        Err(error) if error.kind() == io::ErrorKind::PermissionDenied => {
            return Err(locked(path, &error));
        }
        _ => return Err(no_theme(format!("There's no folder at {}", path.display()))),
    };
    refuse_locked(&folder)?;
    if is_theme(&folder) {
        return Ok(Project::Theme(folder));
    }
    if holds_app(&folder) && !config_points_elsewhere(&folder) {
        return Ok(Project::App(folder));
    }
    // An app whose config points elsewhere also gets here. What's checked then is the
    // extension in the same folder, or the theme that the config means.
    if has_file(&folder, is_extension_file) {
        return Ok(Project::Extension(folder));
    }
    if !has_config(&folder) {
        expect_theme(&folder)?;
    }
    Ok(Project::Theme(folder))
}

/// Whether there's an app in the folder, whatever else is.
pub fn holds_app(folder: &Path) -> bool {
    has_file(folder, is_app_file)
}

pub fn has_config(folder: &Path) -> bool {
    folder.join(".theme-check.yml").exists()
}

/// Whether the folder's config has a `root`, which asks for a check of the theme there, also
/// when a build hasn't made it yet. A config that can't be used counts too, because the check
/// of a theme says what's wrong with it.
fn config_points_elsewhere(folder: &Path) -> bool {
    has_config(folder) && config::root_of(folder).is_none_or(|root| root != folder)
}

fn is_theme(folder: &Path) -> bool {
    THEME_FOLDERS.iter().all(|name| folder.join(name).is_dir())
}

/// An error unless there's a theme at `theme_root`, which is the folder itself or
/// where its config's `root` points.
pub fn expect_theme(theme_root: &Path) -> Result<(), Problem> {
    refuse_locked(theme_root)?;
    if is_theme(theme_root) {
        return Ok(());
    }
    Err(no_theme(format!(
        "{} isn't a theme or an app: a theme has the folders config, layout and templates, and \
         an app has a file shopify.app.toml",
        theme_root.display()
    )))
}

/// An error unless `root`, where the config of the extension in `folder` points, is a
/// folder of that extension. Without this, a wrong `root` would seem to have no mistakes.
pub fn expect_extension(folder: &Path, root: &Path) -> Result<(), Problem> {
    refuse_locked(root)?;
    if root.starts_with(folder) && root.is_dir() {
        return Ok(());
    }
    Err(Problem::new(
        ProblemCode::BadConfig,
        format!(
            "The `root` in {} has to be a folder of the extension",
            folder.join(".theme-check.yml").display()
        ),
    ))
}

fn no_theme(message: String) -> Problem {
    Problem::new(ProblemCode::NoTheme, message)
}

/// Without this, a theme that may not be read would seem to be no theme.
fn refuse_locked(folder: &Path) -> Result<(), Problem> {
    let names = fs::read_dir(folder).map(drop);
    // The names can be readable while what they stand for isn't.
    let content = fs::metadata(folder.join(THEME_FOLDERS[0])).map(drop);
    for result in [names, content] {
        if let Err(error) = result
            && error.kind() == io::ErrorKind::PermissionDenied
        {
            return Err(locked(folder, &error));
        }
    }
    Ok(())
}

fn locked(folder: &Path, error: &io::Error) -> Problem {
    let message = format!("The folder {} can't be read: {error}", folder.display());
    Problem {
        path: Some(".".to_string()),
        ..Problem::new(ProblemCode::UnreadableFile, message)
    }
}

fn has_file(folder: &Path, is_wanted: fn(&str) -> bool) -> bool {
    let Ok(entries) = fs::read_dir(folder) else {
        return false;
    };
    let mut entries = entries.flatten();
    entries.any(|entry| is_wanted(&entry.file_name().to_string_lossy()))
}
