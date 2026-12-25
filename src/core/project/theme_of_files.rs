//! Finds the theme that some files are in, for a user who names files instead of a folder.

use std::collections::BTreeSet;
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
        let path = folder.join(name);
        let path = path.strip_prefix(root).unwrap_or(&path);
        let parts = path.iter().map(|part| part.to_string_lossy());
        paths.insert(parts.collect::<Vec<_>>().join("/"));
    }
    let Some(theme) = theme else {
        return Err(no_theme("No file was named".to_string()));
    };
    Ok((folder_with_config(&theme), paths))
}

/// The theme's folder, or one above it with a config whose `root` is this theme.
fn folder_with_config(theme: &Path) -> PathBuf {
    let mut folders = theme.ancestors();
    let folder = folders.find(|folder| {
        has_config(folder) && config::root_of(folder).is_some_and(|root| root == theme)
    });
    folder.unwrap_or(theme).to_path_buf()
}
