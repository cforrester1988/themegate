//! Finds the folders that `extension_directories` in `shopify.app.toml` means.
//!
//! Shopify's documentation calls them the folders to search, with `extensions/` as the
//! usual one. How deep its CLI looks has changed between versions, and an extension that
//! gate leaves out without a word is worse than one too many. So this looks in every
//! folder that fits and in all folders inside it.

use std::collections::HashSet;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::core::project::app_files::is_extension_file;
use crate::core::report::problem::Problem;
use crate::core::shopify::path_pattern;

/// Where an app has its extensions when it doesn't say.
pub const USUAL_FOLDER: &str = "extensions";

/// The files that describe an extension, as paths from the app's folder.
#[derive(Default)]
pub struct Search {
    pub files: Vec<String>,
    pub problems: Vec<Problem>,
    /// Links can lead back to a folder above them.
    visited: HashSet<PathBuf>,
    /// The folder that a link may not leave.
    boundary: PathBuf,
}

/// `directory` is a path or a pattern, such as `extensions/*`. Nothing when it names a
/// folder that doesn't exist.
pub fn search(app: &Path, directory: &str) -> Option<Search> {
    let pattern = simplify(directory);
    let start = part_without_wildcards(&pattern);
    let mut search = Search {
        boundary: app.to_path_buf(),
        ..Search::default()
    };
    if start.starts_with("..") {
        // The app itself names a folder outside its own.
        let outside = absolute(app, &start);
        search.boundary = fs::canonicalize(&outside).unwrap_or(outside);
    }
    if absolute(app, &start).is_dir() {
        search.add_folder(app, &start);
    } else if start != USUAL_FOLDER {
        return None;
    }
    search.files.retain(|file| is_below(file, &pattern));
    Some(search)
}

impl Search {
    fn add_folder(&mut self, app: &Path, folder: &str) {
        let full_path = absolute(app, folder);
        let real_path = fs::canonicalize(&full_path).unwrap_or(full_path.clone());
        if !self.visited.insert(real_path.clone()) {
            return;
        }
        if !real_path.starts_with(&self.boundary) {
            let reason = "it's a link to a folder outside the app, which gate doesn't follow. An \
                          extension there has to be checked by its own path";
            self.problems.push(Problem::unreadable(folder, reason));
            return;
        }
        let names = match names_in(&full_path) {
            Ok(names) => names,
            Err(error) => {
                let folder = if folder.is_empty() { "." } else { folder };
                self.problems
                    .push(Problem::unreadable(folder, &error.to_string()));
                return;
            }
        };
        for name in names {
            // Shopify's CLI skips these too.
            if name.starts_with('.') || name == "node_modules" {
                continue;
            }
            let path = join(folder, &name);
            if is_extension_file(&name) {
                self.files.push(path);
            } else if full_path.join(&name).is_dir() {
                self.add_folder(app, &path);
            }
        }
    }
}

/// The path of something in the app. An app can have extensions outside its own folder,
/// as in `../shared`, and Shopify's library wants a path without `..` in it.
pub fn absolute(app: &Path, path: &str) -> PathBuf {
    let mut full_path = app.to_path_buf();
    for part in path.split('/') {
        if part == ".." {
            full_path.pop();
        } else {
            full_path.push(part);
        }
    }
    full_path
}

/// `folder` is empty for the app's own folder.
fn join(folder: &str, name: &str) -> String {
    if folder.is_empty() {
        name.to_string()
    } else {
        format!("{folder}/{name}")
    }
}

/// `./extensions/` and `web/../extensions` are both `extensions`.
fn simplify(directory: &str) -> String {
    let mut parts: Vec<&str> = Vec::new();
    for part in directory.split('/') {
        match part {
            "" | "." => {}
            ".." if parts.last().is_some_and(|last| *last != "..") => {
                parts.pop();
            }
            _ => parts.push(part),
        }
    }
    parts.join("/")
}

/// `apps` for `apps/*/extensions`.
fn part_without_wildcards(pattern: &str) -> String {
    let parts = pattern.split('/');
    let parts: Vec<&str> = parts
        .take_while(|part| !part.contains(['*', '?', '[', '{', '(']))
        .collect();
    parts.join("/")
}

/// Whether the file is in a folder that fits the pattern, or anywhere below one.
fn is_below(file: &str, pattern: &str) -> bool {
    // With a file's name after it, `extensions/**` also fits `extensions` itself.
    let pattern = join(pattern, "file");
    let mut folder = file;
    while let Some((parent, _)) = folder.rsplit_once('/') {
        folder = parent;
        if path_pattern::matches(&join(folder, "file"), &pattern) {
            return true;
        }
    }
    path_pattern::matches("file", &pattern)
}

/// Sorted, so the same app always gives the same output.
pub fn names_in(folder: &Path) -> io::Result<Vec<String>> {
    let mut names = Vec::new();
    for entry in fs::read_dir(folder)? {
        names.push(entry?.file_name().to_string_lossy().into_owned());
    }
    names.sort();
    Ok(names)
}

#[cfg(test)]
mod tests {
    use super::is_below;
    use super::simplify;

    #[test]
    fn a_directory_means_what_fits_and_all_below_it() {
        for (directory, file, expected) in [
            ("extensions/", "extensions/a/x.toml", true),
            ("./extensions", "extensions/group/a/x.toml", true),
            ("extensions/*", "extensions/a/x.toml", true),
            ("extensions/*", "extensions/group/a/x.toml", true),
            ("extensions/*", "extensions/x.toml", false),
            ("extensions/**", "extensions/x.toml", true),
            ("apps/*/extensions", "apps/one/extensions/a/x.toml", true),
            ("apps/*/extensions", "apps/one/other/a/x.toml", false),
            ("{a,b}/*", "b/c/x.toml", true),
            ("../shared/*", "../shared/a/x.toml", true),
            ("..", "../a/x.toml", true),
            ("web/../a", "a/b/x.toml", true),
            (".", "a/x.toml", true),
            ("*", "a/x.toml", true),
            ("*", "x.toml", false),
            ("!a", "b/x.toml", false),
        ] {
            let pattern = simplify(directory);
            assert_eq!(is_below(file, &pattern), expected, "{directory} {file}");
        }
    }
}
