//! Finds the files that describe an extension in the folders that `extension_directories`
//! in `shopify.app.toml` means.
//!
//! It first finds the folders that fit the path or pattern, one part after the other, and
//! then looks in all folders below those. Shopify's CLI has looked less deep in some
//! versions, but an extension left out without a word is worse than one too many.
//!
//! Links are followed, except to a folder above. A folder outside the app is never opened:
//! where the search would need to, that's a problem.

use std::collections::BTreeSet;
use std::collections::HashSet;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::core::project::app_files::is_extension_file;
use crate::core::project::app_paths::path_from_app;
use crate::core::report::problem::Problem;
use crate::core::shopify::path_pattern;

const LEAVES_THE_APP: &str = "it leads to a folder outside the app, which gate doesn't open. An \
                              extension there has to be checked by its own path";

pub struct Search {
    /// Whether any folder fits, with or without an extension in it.
    pub has_fitting_folder: bool,
    /// The files that describe an extension, as paths from the app's folder without links.
    pub files: BTreeSet<String>,
    pub problems: Vec<Problem>,
    app: PathBuf,
    /// The folder to stay in: the app's, or one outside that `extension_directories` names.
    boundary: PathBuf,
}

#[derive(Clone)]
struct Folder {
    /// The way to it from the app's folder, with the links in it, for messages.
    path: String,
    /// Where it really is.
    real_path: PathBuf,
}

/// `directory` is a path or a pattern, such as `extensions/*`. `app` is a path without links.
pub fn search(app: &Path, directory: &str) -> Search {
    let mut search = Search {
        has_fitting_folder: false,
        files: BTreeSet::new(),
        problems: Vec::new(),
        app: app.to_path_buf(),
        boundary: app.to_path_buf(),
    };
    let fitting = search.fitting_folders(directory);
    search.has_fitting_folder = !fitting.is_empty();
    for folder in search.with_all_below(fitting) {
        for name in search.names_in(&folder) {
            if is_extension_file(&name) {
                let file = folder.real_path.join(name);
                search.files.insert(path_from_app(app, &file));
            }
        }
    }
    search
}

impl Search {
    fn fitting_folders(&mut self, directory: &str) -> Vec<Folder> {
        let parts = parts_of(directory);
        let mut folders = vec![Folder {
            path: ".".to_string(),
            real_path: self.app.clone(),
        }];
        // A path can start outside the app. The folder to stay in is then the last one before
        // any pattern: `../shared` for `../shared/*`.
        let mut names_boundary = parts.first() == Some(&"..");
        for part in parts {
            let is_pattern = part.contains(['*', '?', '[', '{', '(']);
            folders = if part == "**" {
                self.with_all_below(folders)
            } else if is_pattern {
                self.matching(&folders, part)
            } else {
                self.open_in_each(&folders, part)
            };
            names_boundary &= !is_pattern;
            if names_boundary && let Some(folder) = folders.first() {
                self.boundary = folder.real_path.clone();
            }
        }
        folders
    }

    fn open_in_each(&mut self, folders: &[Folder], name: &str) -> Vec<Folder> {
        let mut opened = Vec::new();
        for folder in folders {
            opened.extend(self.open(folder, name));
        }
        opened
    }

    fn matching(&mut self, folders: &[Folder], pattern: &str) -> Vec<Folder> {
        let mut matching = Vec::new();
        for folder in folders {
            for name in self.names_in(folder) {
                if path_pattern::matches(&name, pattern) {
                    matching.extend(self.open_below(folder, &name));
                }
            }
        }
        matching
    }

    /// The folders and all those inside them, each one once.
    fn with_all_below(&mut self, folders: Vec<Folder>) -> Vec<Folder> {
        let mut seen = HashSet::new();
        let mut all = Vec::new();
        let mut to_visit = folders;
        while let Some(folder) = to_visit.pop() {
            if !seen.insert(folder.real_path.clone()) {
                continue;
            }
            for name in self.names_in(&folder) {
                to_visit.extend(self.open_below(&folder, &name));
            }
            all.push(folder);
        }
        all
    }

    /// What can be a folder or describe an extension. A folder that can't be looked into has
    /// nothing, and a problem says so.
    fn names_in(&mut self, folder: &Folder) -> Vec<String> {
        let is_in_app = folder.real_path.starts_with(&self.app);
        if !is_in_app && !folder.real_path.starts_with(&self.boundary) {
            self.add_problem(&folder.path, LEAVES_THE_APP);
            return Vec::new();
        }
        let names = names_in(&folder.real_path).unwrap_or_else(|error| {
            self.add_problem(&folder.path, &error.to_string());
            Vec::new()
        });
        // Shopify's CLI skips these too.
        let is_skipped = |name: &String| name.starts_with('.') || name == "node_modules";
        names.into_iter().filter(|name| !is_skipped(name)).collect()
    }

    /// The same as `open`, but nothing for a link to a folder above, which would lead the
    /// search through the whole app.
    fn open_below(&mut self, parent: &Folder, name: &str) -> Option<Folder> {
        let folder = self.open(parent, name)?;
        let is_above = parent.real_path.starts_with(&folder.real_path);
        (!is_above).then_some(folder)
    }

    /// Nothing when there's no folder with that name. When nobody can tell, a problem says so.
    fn open(&mut self, parent: &Folder, name: &str) -> Option<Folder> {
        let path = if parent.path == "." {
            name.to_string()
        } else {
            format!("{}/{name}", parent.path)
        };
        let full_path = parent.real_path.join(name);
        match fs::canonicalize(&full_path) {
            Ok(real_path) => real_path.is_dir().then_some(Folder { path, real_path }),
            Err(error) => {
                let is_missing = error.kind() == io::ErrorKind::NotFound;
                if full_path.is_symlink() {
                    self.add_problem(&path, &format!("the link leads nowhere: {error}"));
                } else if !is_missing {
                    self.add_problem(&path, &error.to_string());
                } else if name.contains(char::REPLACEMENT_CHARACTER) {
                    self.add_problem(&path, "gate can't open a name that isn't valid UTF-8");
                }
                None
            }
        }
    }

    fn add_problem(&mut self, path: &str, reason: &str) {
        let problem = Problem::unreadable(path, reason);
        // A folder can be looked into twice.
        if !self.problems.contains(&problem) {
            self.problems.push(problem);
        }
    }
}

/// `./extensions/` and `web/../extensions` both have the one part `extensions`.
fn parts_of(directory: &str) -> Vec<&str> {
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
    parts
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
    use std::fs;
    use std::path::Path;

    use super::search;

    #[test]
    fn a_directory_means_what_fits_and_all_below_it() {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/tmp/extension-folders");
        let app = folder.join("app");
        for file in [
            "app/x",
            "app/extensions/x",
            "app/extensions/a/x",
            "app/extensions/group/b/x",
            "app/apps/one/extensions/c/x",
            "app/apps/one/other/x",
            "app/!a/x",
            "shared/d/x",
        ] {
            let file = folder.join(format!("{file}.extension.toml"));
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            fs::write(file, "").unwrap();
        }
        let app = fs::canonicalize(app).unwrap();
        let below_extensions = ["extensions/a/x", "extensions/group/b/x"];
        let all_extensions = [&below_extensions[..], &["extensions/x"]].concat();
        let in_apps = vec!["apps/one/extensions/c/x"];

        for (directory, expected) in [
            ("extensions/", all_extensions.clone()),
            ("web/.././extensions", all_extensions.clone()),
            ("extensions/**", all_extensions),
            ("extensions/*", below_extensions.to_vec()),
            ("extensions/{a,c}", vec!["extensions/a/x"]),
            ("extensions/*/b", vec!["extensions/group/b/x"]),
            ("apps/*/extensions", in_apps.clone()),
            ("apps/**/extensions", in_apps),
            ("../shared/*", vec!["../shared/d/x"]),
            ("!a", vec!["!a/x"]),
            ("apps/*/nothing", vec![]),
        ] {
            let found = search(&app, directory);
            let expected = expected.iter().map(|file| format!("{file}.extension.toml"));
            assert_eq!(found.files, expected.collect(), "{directory}");
            assert_eq!(
                found.has_fitting_folder,
                !found.files.is_empty(),
                "{directory}"
            );
            assert_eq!(found.problems, [], "{directory}");
        }
    }
}
