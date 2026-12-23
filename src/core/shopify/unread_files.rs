//! Finds the theme files that Shopify's library couldn't read. It leaves them out
//! without a word, so this looks for the same files and compares.

use std::collections::HashSet;
use std::fs::{self, DirEntry};
use std::io;
use std::path::Path;

use theme_check::path::file_uri;
use theme_check::path::normalize;

use crate::core::project::files::read_text;
use crate::core::report::problem::Problem;
use crate::core::shopify::ignored_files::IgnoredFiles;

/// `read_uris` are the addresses of the files that the library read.
pub fn find_unread_files(
    theme_root: &Path,
    read_uris: &[String],
    ignored: &IgnoredFiles,
) -> Vec<Problem> {
    let mut found = Found::default();
    add_folder(theme_root, "", true, &mut found);
    found.files.sort();

    let read: HashSet<&String> = read_uris.iter().collect();
    let mut problems = Vec::new();
    for (folder, reason) in found.unreadable_folders {
        if !ignores_all_in(&folder, ignored) {
            problems.push(Problem::unreadable(&folder, &reason));
        }
    }
    for file in found.files {
        // Written as the library writes it, which takes `%20` in a name for a space.
        let uri = normalize(&file_uri(&theme_root.join(&file).to_string_lossy()));
        if read.contains(&uri) || ignored.contains(&file) {
            continue;
        }
        let reason = match read_text(theme_root, &file) {
            Err(reason) => reason,
            Ok(_) => "it changed during the check".to_string(),
        };
        problems.push(Problem::unreadable(&file, &reason));
    }
    problems
}

/// Whether the config ignores whatever is in the folder. Nobody can see what that
/// is, so this asks for files that could be there, in the folder and one deeper.
/// A pattern such as `vendor` matches the folder but none of its files.
fn ignores_all_in(folder: &str, ignored: &IgnoredFiles) -> bool {
    ["_.liquid", "_.json", "_/_.liquid", "_/_.json"]
        .iter()
        .all(|file| ignored.contains(&path_in(folder, file)))
}

/// `folder` is empty for the theme's root.
fn path_in(folder: &str, name: &str) -> String {
    if folder.is_empty() {
        name.to_string()
    } else {
        format!("{folder}/{name}")
    }
}

/// Paths are relative to the theme's root.
#[derive(Default)]
struct Found {
    files: Vec<String>,
    /// Each with the reason.
    unreadable_folders: Vec<(String, String)>,
}

/// Goes through the folders as `glob_theme_files` in the library's
/// `src/node/mod.rs` does: hidden files and folders are skipped, and a linked
/// folder is looked into, but not the folders inside it.
fn add_folder(theme_root: &Path, folder: &str, with_subfolders: bool, found: &mut Found) {
    let entries = fs::read_dir(theme_root.join(folder));
    // One entry that can't be read counts as the whole folder.
    let entries: io::Result<Vec<DirEntry>> = entries.and_then(Iterator::collect);
    let entries = match entries {
        Ok(entries) => entries,
        Err(error) => {
            let reason = error.to_string();
            found.unreadable_folders.push((folder.to_string(), reason));
            return;
        }
    };
    for entry in entries {
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.starts_with('.') {
            continue;
        }
        let path = path_in(folder, &name);
        // The first says no for a link to a folder. The second says no in a folder
        // whose names can be listed but not opened.
        let is_real_folder = entry.file_type().is_ok_and(|kind| kind.is_dir());
        if is_real_folder || entry.path().is_dir() {
            if with_subfolders {
                add_folder(theme_root, &path, is_real_folder, found);
            }
        } else if path.ends_with(".liquid") || path.ends_with(".json") {
            found.files.push(path);
        }
    }
}
