//! Finds the theme that some files are in, for a user who names files instead of a folder.

use std::collections::BTreeSet;
use std::ffi::OsStr;
use std::ffi::OsString;
use std::fs;
use std::path::Path;
use std::path::PathBuf;

use crate::core::project::has_config;
use crate::core::project::is_theme;
use crate::core::project::no_theme;
use crate::core::report::problem::Problem;
use crate::core::report::problem::ProblemCode;
use crate::core::shopify::config;

/// The theme that these files are in, and their paths from its root, such as
/// `snippets/card.liquid`. The files have to exist, in one theme.
pub fn find_theme_of(files: &[PathBuf]) -> Result<(PathBuf, BTreeSet<String>), Problem> {
    let mut theme = None;
    let mut paths = BTreeSet::new();
    for file in files {
        let shown = file.display();
        let is_file = file.is_file();
        let name = file.file_name().filter(|_| is_file);
        // Not the file itself, because a link in the theme can lead out of it.
        let parent = file
            .parent()
            .filter(|folder| !folder.as_os_str().is_empty());
        let folder = fs::canonicalize(parent.unwrap_or(".".as_ref()));
        let (Some(name), Ok(folder)) = (name, folder) else {
            return Err(Problem::new(
                ProblemCode::NoTheme,
                format!("There's no file at {shown}"),
            ));
        };
        let Some(root) = folder.ancestors().find(|folder| is_theme(folder)) else {
            return Err(no_theme(format!("{shown} isn't in a theme")));
        };
        if theme.as_ref().is_some_and(|theme| theme != root) {
            let message = format!("{shown} is in another theme than the files before it");
            return Err(Problem::new(ProblemCode::WrongOptions, message));
        }
        theme = Some(root.to_path_buf());
        let path = folder.join(name_on_disk(&folder, name));
        let path = path.strip_prefix(root).unwrap_or(&path);
        let parts = path.iter().map(|part| part.to_string_lossy());
        paths.insert(parts.collect::<Vec<_>>().join("/"));
    }
    let Some(theme) = theme else {
        return Err(no_theme("No file was named".to_string()));
    };
    Ok((folder_with_config(&theme)?, paths))
}

/// macOS and Windows find `Card.liquid` as `card.liquid` too, but the theme's files are known by
/// their own names.
fn name_on_disk(folder: &Path, name: &OsStr) -> OsString {
    let entries = fs::read_dir(folder).into_iter().flatten().flatten();
    let names: Vec<OsString> = entries.map(|entry| entry.file_name()).collect();
    let in_small_letters = |name: &OsStr| name.to_string_lossy().to_lowercase();
    if names.iter().any(|one| one == name) {
        return name.to_os_string();
    }
    let mut others = names.iter();
    let found = others.find(|one| in_small_letters(one) == in_small_letters(name));
    found.map_or(name.to_os_string(), Clone::clone)
}

/// The theme's folder, or one above it with a config whose `root` is this theme. An error when
/// the theme's own config means another folder, because the files wouldn't be rendered then.
fn folder_with_config(theme: &Path) -> Result<PathBuf, Problem> {
    let mut folders = theme.ancestors();
    let folder = folders.find(|folder| {
        has_config(folder) && config::root_of(folder).is_some_and(|root| root == theme)
    });
    if let Some(folder) = folder {
        return Ok(folder.to_path_buf());
    }
    let other = has_config(theme).then(|| config::root_of(theme)).flatten();
    match other {
        Some(other) => Err(no_theme(format!(
            "The files are in {}, but `root` in its .theme-check.yml is {}. Name the files there",
            theme.display(),
            other.display()
        ))),
        None => Ok(theme.to_path_buf()),
    }
}
