//! One look at the files that a run reads. It asks the system for the size and the times of
//! each and opens none, so it can be done several times a second.

use std::collections::BTreeSet;
use std::collections::HashMap;
use std::fs;
use std::io;
use std::os::unix::fs::MetadataExt;
use std::path::Path;
use std::path::PathBuf;
use std::time::SystemTime;

use crate::core::project::all_files::find_all_files;
use crate::core::project::app_paths::full_path;
use crate::core::project::extension_folders::names_in;
use crate::core::project::extension_folders::search;
use crate::core::project::files::theme_folders;
use crate::core::project::files_by_path::find_files_by_path;
use crate::core::watch::places::Places;

/// What was at each path. A file that a folder doesn't hold any more has no entry, or `Nothing`
/// where gate looks for it by its path.
#[derive(PartialEq)]
pub struct Look {
    // Without an order, which takes a quarter less of the time while nothing happens.
    seen: HashMap<PathBuf, Seen>,
}

#[derive(PartialEq)]
enum Seen {
    File {
        size: u64,
        written: Option<SystemTime>,
        /// The seconds and nanoseconds of the last change of anything about the file. Only this
        /// one tells of new permissions, and of another file that was moved here.
        changed: (i64, i64),
    },
    /// Where it really is, because a link can be made to point to another folder.
    Folder(PathBuf),
    Nothing,
    /// With the reason.
    Unreadable(String),
}

impl Look {
    pub fn at(places: &Places) -> Look {
        let mut look = Look {
            seen: HashMap::new(),
        };
        for path in &places.paths {
            look.add(path);
        }
        for folder in &places.toml_folders {
            look.add_toml_files(folder);
        }
        for root in &places.theme_roots {
            look.add_theme(root);
        }
        for (app, directory) in &places.searches {
            look.add_search(app, directory);
        }
        look
    }

    pub fn covers(&self, path: &Path) -> bool {
        self.seen.contains_key(path)
    }

    /// The paths where something else was seen, or something in only one of the two.
    pub fn differences(&self, other: &Look) -> BTreeSet<PathBuf> {
        // Nearly always nothing changed, and this finds out much faster than the rest.
        if self.seen == other.seen {
            return BTreeSet::new();
        }
        let is_different = |path: &&PathBuf| self.what_is_at(path) != other.what_is_at(path);
        let paths = self.seen.keys().chain(other.seen.keys());
        paths.filter(is_different).cloned().collect()
    }

    fn what_is_at(&self, path: &Path) -> &Seen {
        self.seen.get(path).unwrap_or(&Seen::Nothing)
    }

    fn add(&mut self, path: &Path) {
        if self.seen.contains_key(path) {
            return;
        }
        let seen = see(path).unwrap_or_else(|error| {
            // A link to nothing isn't the same as nothing: gate can't read it.
            if error.kind() == io::ErrorKind::NotFound && !path.is_symlink() {
                Seen::Nothing
            } else {
                Seen::Unreadable(error.to_string())
            }
        });
        self.seen.insert(path.to_path_buf(), seen);
    }

    /// Which of these a folder has tells whether it's an app or an extension.
    fn add_toml_files(&mut self, folder: &Path) {
        for name in names_in(folder).unwrap_or_default() {
            if name.ends_with(".toml") {
                self.add(&folder.join(name));
            }
        }
    }

    fn add_theme(&mut self, root: &Path) {
        self.add(root);
        // Whether one is there matters too: without some of them it's no theme.
        for name in theme_folders() {
            self.add(&root.join(name));
        }
        for found in [find_all_files(root), find_files_by_path(root)] {
            for file in found.files {
                self.add(&root.join(file));
            }
            for (folder, reason) in found.unreadable_folders {
                let folder = root.join(folder);
                if self.seen.get(&folder) != Some(&Seen::Nothing) {
                    self.seen.insert(folder, Seen::Unreadable(reason));
                }
            }
        }
    }

    /// The files that describe an extension, and whatever hides one.
    fn add_search(&mut self, app: &Path, directory: &str) {
        let search = search(app, directory);
        for file in &search.files {
            self.add(&full_path(app, file));
        }
        for problem in search.problems {
            let path = full_path(app, &problem.path.unwrap_or_default());
            self.seen.insert(path, Seen::Unreadable(problem.message));
        }
        // A folder without an extension in it leaves no other trace here. But when nothing fits
        // what `extension_directories` names, that's a problem, which the first such folder ends.
        let directory = app.join(directory);
        let fitting = if search.has_fitting_folder {
            Seen::Folder(directory.clone())
        } else {
            Seen::Nothing
        };
        self.seen.entry(directory).or_insert(fitting);
    }
}

fn see(path: &Path) -> io::Result<Seen> {
    let metadata = fs::metadata(path)?;
    if metadata.is_dir() {
        return Ok(Seen::Folder(fs::canonicalize(path)?));
    }
    Ok(Seen::File {
        size: metadata.len(),
        written: metadata.modified().ok(),
        changed: (metadata.ctime(), metadata.ctime_nsec()),
    })
}
