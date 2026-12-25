//! Finds every file that a check could open by its path, such as `snippets/a/b.liquid` for
//! `{% render 'a/b' %}`. Hidden files and those behind any link are among them, which
//! `all_files.rs` leaves out as Shopify's search for files does.

use std::collections::HashSet;
use std::collections::VecDeque;
use std::fs;
use std::fs::DirEntry;
use std::io;
use std::path::Path;
use std::path::PathBuf;

use crate::core::project::all_files::Found;
use crate::core::project::all_files::path_in;
use crate::core::project::files::theme_folders;

struct Folder {
    /// From the theme's root, with the links in it.
    path: String,
    /// Where it really is.
    real_path: PathBuf,
}

/// Each folder is looked into once, however many links lead to it, so links can't lead in a
/// circle.
pub fn find_files_by_path(theme_root: &Path) -> Found {
    let mut found = Found::default();
    let mut seen = HashSet::new();
    let mut to_visit = VecDeque::new();
    for path in theme_folders() {
        // One that isn't there has no files.
        if let Ok(real_path) = fs::canonicalize(theme_root.join(path)) {
            let path = path.to_string();
            to_visit.push_back(Folder { path, real_path });
        }
    }
    while let Some(folder) = to_visit.pop_front() {
        // Other files count in the assets, so there it's another visit.
        if !seen.insert((is_asset(&folder.path), folder.real_path.clone())) {
            continue;
        }
        match entries_of(&folder.real_path) {
            Ok(entries) => {
                for entry in entries {
                    add_entry(&folder, &entry, &mut found, &mut to_visit);
                }
            }
            Err(error) => {
                let reason = error.to_string();
                found.unreadable_folders.push((folder.path, reason));
            }
        }
    }
    found
}

fn entries_of(folder: &Path) -> io::Result<Vec<DirEntry>> {
    fs::read_dir(folder)?.collect()
}

fn add_entry(
    parent: &Folder,
    entry: &DirEntry,
    found: &mut Found,
    to_visit: &mut VecDeque<Folder>,
) {
    let name = entry.file_name().to_string_lossy().into_owned();
    let path = path_in(&parent.path, &name);
    if counts(&path, &name) {
        // Even a folder, because rules only ask whether there's something with that name.
        found.files.push(path.clone());
    }
    let kind = entry.file_type();
    let is_real_folder = kind.as_ref().is_ok_and(|kind| kind.is_dir());
    let is_link = kind.as_ref().is_ok_and(|kind| kind.is_symlink());
    let real_path = if is_link {
        fs::canonicalize(entry.path()).ok()
    } else {
        Some(entry.path())
    };
    if let Some(real_path) = real_path
        && (is_real_folder || is_link && real_path.is_dir())
    {
        to_visit.push_back(Folder { path, real_path });
    }
}

fn counts(path: &str, name: &str) -> bool {
    if is_asset(path) {
        // Editors keep what isn't saved yet in hidden files.
        return !name.starts_with('.') || name.ends_with(".css") || name.ends_with(".js");
    }
    name.ends_with(".liquid") || name.ends_with(".json")
}

/// Also for the folder itself.
fn is_asset(path: &str) -> bool {
    path.split('/').next() == Some("assets")
}
